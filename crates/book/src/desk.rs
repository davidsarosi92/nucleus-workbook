// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Workbooks being worked on, and the files they are kept in.
//!
//! An open workbook is a folder in the program's own data, its working copy:
//! every change is there at once. Its file is written only by saving, and the
//! folder goes when the workbook is closed. A folder found with nobody
//! working in it was left by a program that was killed.
//!
//! ```text
//! desk.lock              held while a folder is looked for or made
//! recent.json            files opened lately
//! settings.json          what the user set, for every workbook
//! open/<id>/lock         held as long as the workbook is open
//!           about.json   which file it is, and what of it is saved
//!           db/          the database
//! damaged/<id>           a working copy that could not be opened
//! ```

use std::fs::{File, TryLockError};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use nucleus_kv::Kv;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::engine::OPTIONS;
use crate::fault::Fault;
use crate::file::{self, Lock, Mark};
use crate::only_data;
use crate::workbook::Workbook;

/// Files remembered as opened lately.
const RECENT: usize = 20;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn io(e: io::Error) -> Fault {
    file::Error::from(e).into()
}

/// What `about.json` says.
#[derive(Clone, Default, Serialize, Deserialize)]
struct About {
    /// None: never saved.
    path: Option<PathBuf>,
    /// Another has the file open: this one is only looked at.
    read_only: bool,
    /// The mark of the file as it was last read or written.
    mark: Option<Mark>,
    /// The changes made until then: the rest is not in the file.
    saved: u64,
    /// The password was changed since.
    unsaved: bool,
    /// What tells its password from another.
    check: Option<Vec<u8>>,
}

impl About {
    fn read(folder: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(folder.join("about.json")).ok()?).ok()
    }

    fn write(&self, folder: &Path) -> Result<(), Fault> {
        put(&folder.join("about.json"), &serde_json::to_vec(self).expect("it is JSON")).map_err(io)
    }
}

/// Writes a small file, whole or not at all.
fn put(path: &Path, what: &[u8]) -> io::Result<()> {
    let beside = path.with_extension("new");
    let mut f = File::create(&beside)?;
    f.write_all(what)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(beside, path)
}

/// Makes a folder only its user can look into.
fn private(folder: &Path) -> io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(folder)
}

/// The same file has one name, whatever way led to it.
fn canonical(path: &Path) -> Result<PathBuf, Fault> {
    if let Ok(p) = path.canonicalize() {
        return Ok(p);
    }
    let name = path.file_name().ok_or_else(|| Fault::new("not_found", "the file has no name".into()))?;
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    Ok(folder.canonicalize().map_err(io)?.join(name))
}

/// Where a program keeps the data of its user.
pub fn data_folder() -> Option<PathBuf> {
    let of = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(own) = of("NUCLEUS_WORKBOOK_DATA") {
        return Some(own);
    }
    if cfg!(target_os = "macos") {
        return Some(of("HOME")?.join("Library/Application Support/Nucleus Workbook"));
    }
    if cfg!(windows) {
        return Some(of("LOCALAPPDATA")?.join("Nucleus Workbook"));
    }
    let share = of("XDG_DATA_HOME").or_else(|| Some(of("HOME")?.join(".local/share")));
    Some(share?.join("nucleus-workbook"))
}

/// A working copy left by a program that was killed, with changes its file
/// does not have.
#[derive(Clone, Debug, Serialize)]
pub struct Left {
    /// To ask for it by.
    pub id: Id,
    /// None: it was never saved.
    pub path: Option<PathBuf>,
    /// The seconds since 1970 when it was last worked on.
    pub at: u64,
}

/// Where the workbooks being worked on are.
#[derive(Clone, Debug)]
pub struct Desk {
    root: PathBuf,
}

/// Someone at the desk: one at a time, over all programs.
struct Turn(#[allow(dead_code)] File);

/// A folder of the desk, by whether somebody works in it.
enum Found {
    InUse,
    Left(File),
}

impl Desk {
    /// The one in `root`, made if there is none.
    pub fn at(root: impl Into<PathBuf>) -> Result<Self, Fault> {
        let root = root.into();
        private(&root.join("open")).map_err(io)?;
        Ok(Self { root })
    }

    fn turn(&self) -> Result<Turn, Fault> {
        let f = File::create(self.root.join("desk.lock")).map_err(io)?;
        f.lock().map_err(io)?;
        Ok(Turn(f))
    }

    fn folder(&self, id: Id) -> PathBuf {
        self.root.join("open").join(id.to_string())
    }

    /// Every working copy there is. What was never finished is cleared away.
    fn folders(&self, _: &Turn) -> Result<Vec<(Id, About, Found)>, Fault> {
        let mut all = vec![];
        for e in std::fs::read_dir(self.root.join("open")).map_err(io)? {
            let folder = e.map_err(io)?.path();
            let id = folder.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse().ok());
            let Some(id) = id else { continue };
            let found = match File::create(folder.join("lock")) {
                Ok(f) => match f.try_lock() {
                    Ok(()) => Found::Left(f),
                    Err(TryLockError::WouldBlock) => Found::InUse,
                    Err(TryLockError::Error(e)) => return Err(io(e)),
                },
                Err(_) => continue,
            };
            match (About::read(&folder), found) {
                (Some(about), found) => all.push((id, about, found)),
                (None, Found::InUse) => {}
                (None, Found::Left(held)) => {
                    drop(held);
                    let _ = std::fs::remove_dir_all(&folder);
                }
            }
        }
        all.sort_by_key(|f| f.0);
        Ok(all)
    }

    /// A folder for a workbook, and the hold on it.
    fn make(&self) -> Result<(Id, PathBuf, File), Fault> {
        let id = Id::new();
        let folder = self.folder(id);
        private(&folder).map_err(io)?;
        let held = File::create(folder.join("lock")).map_err(io)?;
        held.lock().map_err(io)?;
        Ok((id, folder, held))
    }

    /// A new workbook, empty.
    pub fn new_book(&self) -> Result<Paper, Fault> {
        self.new_with(|_| Ok(()))
    }

    /// A new workbook that begins with what `f` puts into it: that is nothing
    /// to be saved, or undone.
    pub fn new_with(&self, f: impl FnOnce(&mut Workbook) -> Result<(), Fault>) -> Result<Paper, Fault> {
        let _turn = self.turn()?;
        let (id, folder, held) = self.make()?;
        let mut book = Workbook::open(&folder.join("db"))?;
        f(&mut book)?;
        book.forget_undo();
        let about = About { saved: book.changes()?, ..About::default() };
        self.paper(id, held, book, about, None, false)
    }

    fn paper(
        &self,
        id: Id,
        held: File,
        book: Workbook,
        about: About,
        key: Option<Lock>,
        recovered: bool,
    ) -> Result<Paper, Fault> {
        about.write(&self.folder(id))?;
        Ok(Paper {
            desk: self.clone(),
            id,
            recovered,
            saving: Mutex::new(()),
            state: Mutex::new(State { about, key }),
            book: Mutex::new(Some(book)),
            held: Some(held),
        })
    }

    /// Opens the workbook at `path`: what was being done to it when the
    /// program was killed, or its file; read only if it is open already.
    pub fn open(&self, path: &Path, password: Option<&str>) -> Result<Paper, Fault> {
        let path = canonical(path)?;
        let turn = self.turn()?;
        let mut read_only = false;
        let mut left = None;
        for (id, about, found) in self.folders(&turn)? {
            if about.path.as_ref() != Some(&path) || about.read_only {
                continue;
            }
            match found {
                Found::InUse => read_only = true,
                Found::Left(held) => left = Some((id, about, held)),
            }
        }
        if let Some((id, about, held)) = left.filter(|_| !read_only)
            && let Some(paper) = self.again(id, about, held, password)?
        {
            self.remember(&path);
            return Ok(paper);
        }
        // The password is looked at before a folder is made.
        let (id, folder, held) = self.make()?;
        match self.load(&path, password, &folder.join("db")) {
            Ok((mut book, key, mark)) => {
                let about = About {
                    path: Some(path.clone()),
                    read_only,
                    mark: Some(mark),
                    saved: book.changes()?,
                    unsaved: false,
                    check: key.as_ref().map(Lock::check).transpose().map_err(io)?,
                };
                self.remember(&path);
                self.paper(id, held, book, about, key, false)
            }
            Err(e) => {
                drop(held);
                let _ = std::fs::remove_dir_all(&folder);
                Err(e)
            }
        }
    }

    /// A new workbook that begins as the template at `path` is, or as any other
    /// workbook's file: that file is only read.
    pub fn new_from(&self, path: &Path, password: Option<&str>) -> Result<Paper, Fault> {
        let path = canonical(path)?;
        let _turn = self.turn()?;
        let (id, folder, held) = self.make()?;
        match self.load(&path, password, &folder.join("db")) {
            Ok((mut book, _, _)) => {
                let about = About { saved: book.changes()?, ..About::default() };
                self.paper(id, held, book, about, None, false)
            }
            Err(e) => {
                drop(held);
                let _ = std::fs::remove_dir_all(&folder);
                Err(e)
            }
        }
    }

    fn load(
        &self,
        path: &Path,
        password: Option<&str>,
        db: &Path,
    ) -> Result<(Workbook, Option<Lock>, Mark), Fault> {
        let options = nucleus_embedded::options(OPTIONS, false)?;
        // The engine alone, so that nothing of the file runs before it is
        // looked at.
        let kv =
            nucleus_kv::Database::open(db, options).map_err(|e| Fault::new("database", e.to_string()))?;
        let kv: Arc<dyn Kv> = Arc::new(kv);
        let (key, mark) = file::load_into(path, password, &kv)?;
        only_data::check(&kv)?;
        drop(kv);
        Ok((Workbook::open(db)?, key, mark))
    }

    /// Goes on with a working copy that was left; none if everything in it is
    /// in its file too, or it cannot be read.
    fn again(
        &self,
        id: Id,
        about: About,
        held: File,
        password: Option<&str>,
    ) -> Result<Option<Paper>, Fault> {
        let folder = self.folder(id);
        let mut book = match Workbook::open(&folder.join("db")) {
            Ok(b) => b,
            Err(_) => {
                // Not thrown away: something may still be got out of it.
                drop(held);
                private(&self.root.join("damaged")).map_err(io)?;
                std::fs::rename(&folder, self.root.join("damaged").join(id.to_string())).map_err(io)?;
                return Ok(None);
            }
        };
        if !unsaved(&mut book, &about, id)? {
            drop(book);
            drop(held);
            let _ = std::fs::remove_dir_all(&folder);
            return Ok(None);
        }
        let key = match (&about.check, password) {
            (None, _) => None,
            (Some(_), None) => return Err(file::Error::Locked.into()),
            (Some(c), Some(p)) => Some(Lock::again(p, c)?),
        };
        self.paper(id, held, book, about, key, true).map(Some)
    }

    /// The working copies left with changes no file has.
    pub fn left(&self) -> Result<Vec<Left>, Fault> {
        let turn = self.turn()?;
        let mut all = vec![];
        for (id, about, found) in self.folders(&turn)? {
            let Found::Left(held) = found else { continue };
            let folder = self.folder(id);
            // One that does not open is told about when it is asked for.
            let keep = match Workbook::open(&folder.join("db")) {
                Ok(mut b) => !about.read_only && unsaved(&mut b, &about, id)?,
                Err(_) => !about.read_only,
            };
            drop(held);
            if keep {
                let at = std::fs::metadata(folder.join("db")).and_then(|m| m.modified()).ok();
                let at = at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
                all.push(Left { id, path: about.path, at: at.map_or(0, |d| d.as_secs()) });
            } else {
                let _ = std::fs::remove_dir_all(&folder);
            }
        }
        Ok(all)
    }

    fn one_left(&self, turn: &Turn, id: Id) -> Result<(About, File), Fault> {
        let all = self.folders(turn)?.into_iter().find(|f| f.0 == id);
        match all {
            Some((_, about, Found::Left(held))) => Ok((about, held)),
            _ => Err(Fault::new("not_left", format!("nothing is left as {id}"))),
        }
    }

    /// Goes on with one of those.
    pub fn recover(&self, id: Id, password: Option<&str>) -> Result<Paper, Fault> {
        let turn = self.turn()?;
        let (about, held) = self.one_left(&turn, id)?;
        self.again(id, about, held, password)?
            .ok_or_else(|| Fault::new("damaged", "what was left cannot be read".into()))
    }

    /// Throws one of those away.
    pub fn forget(&self, id: Id) -> Result<(), Fault> {
        let turn = self.turn()?;
        drop(self.one_left(&turn, id)?);
        std::fs::remove_dir_all(self.folder(id)).map_err(io)
    }

    /// The files opened lately, the last one first.
    pub fn recent(&self) -> Vec<PathBuf> {
        let read = std::fs::read(self.root.join("recent.json")).ok();
        read.and_then(|r| serde_json::from_slice(&r).ok()).unwrap_or_default()
    }

    /// What the user set: an object, the window's to understand.
    pub fn settings(&self) -> Value {
        let read = std::fs::read(self.root.join("settings.json")).ok();
        read.and_then(|r| serde_json::from_slice(&r).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}))
    }

    /// Sets one of them; null forgets it.
    pub fn set(&self, name: &str, value: Value) -> Result<(), Fault> {
        let _turn = self.turn()?;
        let mut all = self.settings();
        if value.is_null() {
            all.as_object_mut().expect("it is one").remove(name);
        } else {
            all[name] = value;
        }
        put(&self.root.join("settings.json"), all.to_string().as_bytes()).map_err(io)
    }

    /// Puts `path` first among them. That it is not remembered stops nobody.
    fn remember(&self, path: &Path) {
        let mut all = self.recent();
        all.retain(|p| p != path);
        all.insert(0, path.into());
        all.truncate(RECENT);
        let _ = put(&self.root.join("recent.json"), &serde_json::to_vec(&all).expect("it is JSON"));
    }
}

/// Whether `book` has what its file does not.
fn unsaved(book: &mut Workbook, about: &About, id: Id) -> Result<bool, Fault> {
    let mut saved = about.saved;
    // It may have been killed after the file was written, before that was noted.
    if let Some(Ok(m)) = about.path.as_deref().map(file::mark)
        && m.session == Some(id)
    {
        saved = saved.max(m.changes);
    }
    Ok(about.unsaved || book.changes()? > saved)
}

/// What an open workbook has to do with a file.
struct State {
    about: About,
    /// What it is saved with.
    key: Option<Lock>,
}

/// An open workbook.
pub struct Paper {
    desk: Desk,
    id: Id,
    recovered: bool,
    /// Held over a whole save; the workbook can be changed meanwhile.
    saving: Mutex<()>,
    state: Mutex<State>,
    /// None once it is closed.
    book: Mutex<Option<Workbook>>,
    held: Option<File>,
}

impl Paper {
    /// Does something with the workbook. Changing one that is read only is for
    /// the caller to refuse ([`writable`](Self::writable)).
    pub fn with<T>(&self, f: impl FnOnce(&mut Workbook) -> Result<T, Fault>) -> Result<T, Fault> {
        match &mut *lock(&self.book) {
            Some(b) => f(b),
            None => Err(Fault::new("no_book", "it is closed".into())),
        }
    }

    /// Refuses if it is only looked at.
    pub fn writable(&self) -> Result<(), Fault> {
        match lock(&self.state).about.read_only {
            true => Err(Fault::new("read_only", "it is open elsewhere".into())),
            false => Ok(()),
        }
    }

    /// Whether there is anything its file does not have.
    pub fn unsaved(&self) -> Result<bool, Fault> {
        let about = lock(&self.state).about.clone();
        Ok(!about.read_only && (about.unsaved || self.with(Workbook::changes)? > about.saved))
    }

    /// For the window.
    pub fn describe(&self) -> Result<Value, Fault> {
        let unsaved = self.unsaved()?;
        let s = lock(&self.state);
        Ok(json!({
            "path": s.about.path,
            "read_only": s.about.read_only,
            "password": s.about.check.is_some(),
            "unsaved": unsaved,
            "recovered": self.recovered,
        }))
    }

    /// Saves it to its file, or to another, which is its file from then on.
    /// A file somebody else wrote meanwhile is written over only if `over`.
    pub fn save(&self, to: Option<&Path>, over: bool) -> Result<(), Fault> {
        let _one = lock(&self.saving);
        let (about, key) = {
            let s = lock(&self.state);
            (s.about.clone(), s.key.clone())
        };
        let to = match to {
            Some(p) => canonical(p)?,
            None => about.path.clone().ok_or_else(|| Fault::new("no_path", "it has no file yet".into()))?,
        };
        let same = about.path.as_ref() == Some(&to);
        let mut turn = None;
        if same {
            if about.read_only {
                return Err(Fault::new("read_only", "it is open elsewhere".into()));
            }
            if !over {
                let ours =
                    |m: Mark| Some(m) == about.mark || m.session == Some(self.id) && m.changes > about.saved;
                match file::mark(&to) {
                    Ok(m) if ours(m) => {}
                    Err(file::Error::Io(e)) if e.kind() == io::ErrorKind::NotFound => {}
                    Err(file::Error::Io(e)) => return Err(io(e)),
                    _ => return Err(Fault::new("changed_outside", "the file is not as it was left".into())),
                }
            }
        } else {
            let t = self.desk.turn()?;
            let of = |(_, a, f): &(Id, About, Found)| {
                a.path.as_ref() == Some(&to) && !a.read_only && matches!(f, Found::InUse)
            };
            if self.desk.folders(&t)?.iter().any(of) {
                return Err(Fault::new("open_elsewhere", "that file is open".into()));
            }
            turn = Some(t);
        }
        // What is changed from here on may be in the file already, and is
        // taken as not saved: never the other way round.
        let (changes, db) = self.with(|b| Ok((b.changes()?, Arc::clone(b.engine().database()))))?;
        let mark = Mark { session: Some(self.id), changes };
        file::save(&db, &to, key.as_ref(), mark)?;
        let check = key.as_ref().map(Lock::check).transpose().map_err(io)?;
        {
            let mut s = lock(&self.state);
            // A password given meanwhile is not in the file.
            let newer = s.about.check != about.check;
            s.about = About {
                path: Some(to.clone()),
                read_only: false,
                mark: Some(mark),
                saved: changes,
                unsaved: newer,
                check: if newer { s.about.check.take() } else { check },
            };
            s.about.write(&self.desk.folder(self.id))?;
        }
        if turn.is_some() {
            self.desk.remember(&to);
        }
        Ok(())
    }

    /// Writes a template: the workbook without its rows, and without a
    /// password.
    pub fn save_template(&self, to: &Path) -> Result<(), Fault> {
        let to = canonical(to)?;
        {
            let turn = self.desk.turn()?;
            let of =
                |(_, a, f): &(Id, About, Found)| a.path.as_ref() == Some(&to) && matches!(f, Found::InUse);
            if self.desk.folders(&turn)?.iter().any(of) {
                return Err(Fault::new("open_elsewhere", "that file is open".into()));
            }
        }
        let empty = self.with(|b| b.without_rows())?;
        file::save(empty.engine().database(), &to, None, Mark { session: None, changes: 0 })?;
        Ok(())
    }

    /// Gives it a password, or takes it away; the file has it after the next
    /// save.
    pub fn set_password(&self, password: Option<&str>) -> Result<(), Fault> {
        self.writable()?;
        let key = password.map(Lock::new).transpose().map_err(io)?;
        let check = key.as_ref().map(Lock::check).transpose().map_err(io)?;
        let mut s = lock(&self.state);
        s.key = key;
        s.about.check = check;
        s.about.unsaved = true;
        s.about.write(&self.desk.folder(self.id))
    }

    /// Closes it, and its working copy goes. With something not saved, only
    /// if that is to be lost.
    pub fn close(&self, lose: bool) -> Result<(), Fault> {
        let _one = lock(&self.saving);
        if !lose && self.unsaved()? {
            return Err(Fault::new("unsaved", "there are changes that are not saved".into()));
        }
        let _turn = self.desk.turn()?;
        lock(&self.book).take();
        // First what says that it is a workbook: with that gone, the rest is
        // cleared away sooner or later.
        let folder = self.desk.folder(self.id);
        std::fs::remove_file(folder.join("about.json")).map_err(io)
    }
}

impl Drop for Paper {
    fn drop(&mut self) {
        lock(&self.book).take();
        let folder = self.desk.folder(self.id);
        self.held.take();
        if !folder.join("about.json").exists() {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}
