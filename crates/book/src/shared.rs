// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Shared workbooks on this computer. One has no file: its working copy stays
//! in `shared/<id>`, sync keeps it up to date, and `shared.json` beside it says
//! what it is called and how its hub is reached. How is for whoever syncs; here
//! it is only kept.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use nucleus_embedded::Database;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desk::io;
use crate::desk::{About, Desk, Paper, State, private, put};
use crate::engine::{self, Engine};
use crate::file::{self, Mark};
use crate::{Fault, Id, Workbook};

/// What is kept of a shared workbook besides itself.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shared {
    /// As it is called.
    pub name: String,
    /// How its hub is reached. A secret may be in it.
    pub way: Value,
    /// Set once it is not shared with this device any more.
    #[serde(default)]
    pub over: Option<Over>,
    /// Nothing goes to and fro for now, as the user wishes.
    #[serde(default)]
    pub paused: bool,
}

/// From when on a copy is only that.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Over {
    /// Why: `ended`, its owner stopped sharing it; `out`, this device was shut out.
    pub what: String,
    /// When that was heard, in milliseconds since 1970.
    pub at: u64,
}

/// How an open shared workbook stands, which may change while it is open.
#[derive(Clone, Debug, Default)]
pub(crate) struct Standing {
    /// What its user is in it: `owner`, `editor`, `contributor`, `reader`.
    role: String,
    over: Option<Over>,
    paused: bool,
}

impl Desk {
    fn shared_folder(&self, id: Id) -> PathBuf {
        self.root().join("shared").join(id.to_string())
    }

    /// The shared workbooks here.
    pub fn shared(&self) -> Result<Vec<(Id, Shared)>, Fault> {
        let folder = self.root().join("shared");
        private(&folder).map_err(io)?;
        let mut all = vec![];
        for e in std::fs::read_dir(folder).map_err(io)? {
            let at = e.map_err(io)?.path();
            let id = at.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<Id>().ok());
            // Without it, it was never whole, or is being made.
            let is = std::fs::read(at.join("shared.json")).ok();
            let is = is.and_then(|b| serde_json::from_slice::<Shared>(&b).ok());
            all.extend(id.zip(is));
        }
        all.sort_by(|a, b| (&a.1.name, a.0).cmp(&(&b.1.name, b.0)));
        Ok(all)
    }

    /// A new one, which `fill` copies from its hub into an empty workbook.
    /// After an error nothing is left of it.
    pub fn new_shared(
        &self,
        shared: Shared,
        fill: impl FnOnce(&Database) -> Result<(), Fault>,
    ) -> Result<Paper, Fault> {
        let id = Id::new();
        let folder = self.shared_folder(id);
        private(&folder).map_err(io)?;
        let make = || {
            let b = Workbook::open(&folder.join("db"))?;
            fill(b.engine().database())?;
            drop(b);
            // As it is to be opened from now on: a copy that is not a workbook shows here.
            drop(Workbook::open(&folder.join("db"))?);
            put(&folder.join("shared.json"), &serde_json::to_vec(&shared).expect("it is JSON")).map_err(io)
        };
        if let Err(e) = make() {
            let _ = std::fs::remove_dir_all(&folder);
            return Err(e);
        }
        self.open_shared(id)
    }

    /// Opens one. A second window does not.
    pub fn open_shared(&self, id: Id) -> Result<Paper, Fault> {
        let none = || Fault::new("not_found", "no such shared workbook is here".into());
        let (_, shared) = self.shared()?.into_iter().find(|s| s.0 == id).ok_or_else(none)?;
        let folder = self.shared_folder(id);
        let held = self.hold(&folder)?;
        let book = Workbook::open(&folder.join("db"))?;
        Ok(Paper {
            desk: self.clone(),
            id,
            folder,
            standing: Mutex::new(Standing {
                role: "editor".into(),
                over: shared.over.clone(),
                paused: shared.paused,
            }),
            shared: Some(shared),
            recovered: false,
            saving: Mutex::new(()),
            first: AtomicBool::new(false),
            state: Mutex::new(State { about: About::default(), lock: None, sealed: None, key: None }),
            book: Mutex::new(Some(book)),
            held: Some(held),
        })
    }

    fn hold(&self, folder: &Path) -> Result<File, Fault> {
        let held = File::create(folder.join("lock")).map_err(io)?;
        match held.try_lock() {
            Ok(()) => Ok(held),
            Err(TryLockError::WouldBlock) => {
                Err(Fault::new("open_elsewhere", "it is open in another window".into()))
            }
            Err(TryLockError::Error(e)) => Err(io(e)),
        }
    }

    /// Deletes this computer's copy of one, with what was not sent.
    pub fn forget_shared(&self, id: Id) -> Result<(), Fault> {
        let folder = self.shared_folder(id);
        let held = self.hold(&folder)?;
        std::fs::remove_file(folder.join("shared.json")).map_err(io)?;
        drop(held);
        std::fs::remove_dir_all(&folder).map_err(io)
    }
}

/// A workbook in `folder`, a new one, from a file that was made of a shared
/// one's database: without what sync keeps there.
fn unshared(folder: &Path, from: &Path) -> Result<Workbook, Fault> {
    {
        // Before anybody has a session of it: only a new one can be filled.
        let name = folder.to_str().ok_or("the folder's name is no text")?;
        file::load(from, None, &Database::open(name, engine::OPTIONS)?)?;
    }
    let mut e = Engine::open(folder, None)?;
    let shapes = e.rows("SELECT name FROM nc_catalog.sync_shapes ORDER BY name", &[])?;
    for name in shapes.iter().filter_map(|r| r[0].as_ref()) {
        e.rows(&format!("SYNC DROP SHAPE {name}"), &[])?;
    }
    for t in ["nc_sync_refused", "wb_lost", "wb_who"] {
        e.rows(&format!("DROP TABLE IF EXISTS {t}"), &[])?;
    }
    drop(e);
    Workbook::open(folder)
}

impl Paper {
    /// To speak of it by, among those here.
    pub fn id(&self) -> Id {
        self.id
    }

    /// What it is shared by, if it is.
    pub fn shared(&self) -> Option<&Shared> {
        self.shared.as_ref()
    }

    fn standing(&self) -> std::sync::MutexGuard<'_, Standing> {
        self.standing.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Why a shared one is not to be changed by this user, if so. The hub
    /// would refuse it; this spares the way there.
    pub(crate) fn may_change(&self) -> Result<(), Fault> {
        let s = self.standing();
        match &s.role[..] {
            _ if self.shared.is_none() => Ok(()),
            _ if s.over.is_some() => Err(Fault::new("not_shared_now", "it is not shared any more".into())),
            "owner" | "editor" => Ok(()),
            _ => Err(Fault::new("role", format!("one who is a {} may not", s.role))),
        }
    }

    /// Refuses if no row may be added by a form.
    pub fn may_add(&self) -> Result<(), Fault> {
        let adds = {
            let s = self.standing();
            self.shared.is_some() && s.over.is_none() && s.role == "contributor"
        };
        if adds { Ok(()) } else { self.writable() }
    }

    /// Who its user is in it from now on.
    pub fn set_role(&self, role: &str) {
        self.standing().role = role.into();
    }

    /// Who its user is in it.
    pub fn role(&self) -> String {
        self.standing().role.clone()
    }

    /// Since when it is no longer shared, if so.
    pub fn over(&self) -> Option<Over> {
        self.standing().over.clone()
    }

    /// Whether nothing goes to and fro for now.
    pub fn paused(&self) -> bool {
        self.standing().paused
    }

    /// It is not shared any more: a copy, only to be looked at.
    pub fn end(&self, what: &str) -> Result<(), Fault> {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let at = at.map_or(0, |d| d.as_millis() as u64);
        self.standing().over.get_or_insert(Over { what: what.into(), at });
        self.keep_standing()
    }

    /// Has nothing go to and fro, or again.
    pub fn pause(&self, on: bool) -> Result<(), Fault> {
        self.standing().paused = on;
        self.keep_standing()
    }

    fn keep_standing(&self) -> Result<(), Fault> {
        let Some(is) = &self.shared else { return Ok(()) };
        let s = self.standing().clone();
        let is = Shared { over: s.over, paused: s.paused, ..is.clone() };
        put(&self.folder.join("shared.json"), &serde_json::to_vec(&is).expect("it is JSON")).map_err(io)
    }

    /// Writes a shared workbook as a file, which has nothing to do with it any
    /// more: what sync keeps in the database does not belong in one.
    pub(crate) fn save_copy(&self, to: &Path) -> Result<(), Fault> {
        let db = self.with(|b| Ok(std::sync::Arc::clone(b.engine().database())))?;
        let beside = self.folder.join("copy");
        let clear = || {
            let _ = std::fs::remove_dir_all(&beside);
        };
        clear();
        private(&beside).map_err(io)?;
        let write = || {
            let all = beside.join("all");
            file::save(&db, &all, None, Mark::default())?;
            {
                let mut b = unshared(&beside.join("db"), &all)?;
                let mark = Mark { session: None, changes: b.changes()? };
                file::save(b.engine().database(), to, None, mark)?;
            }
            Ok(())
        };
        let done = write();
        clear();
        done
    }
}
