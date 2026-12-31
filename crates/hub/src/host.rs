// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A hub: a folder with its certificate, the workbooks it shares, each a
//! database of its own, and their backups. The same in the app and as a service.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nucleus_client::{Client, Config};
use nucleus_embedded::Database;
use nucleus_kv::Kv;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::file::{self, Mark};
use workbook_book::{Fault, Id};
use workbook_share::copy;
use workbook_share::link::{For, Link, hex, unhex};

use crate::door::{Door, Rooms};
use crate::people::{self, Person, Role};
use crate::{Identity, shut_out_all};

/// How a workbook's database at the hub is opened. A device that was away for
/// longer than the history gets the workbook whole, and loses nothing.
const OPTIONS: &str = "cache=128MB; history=30d";
/// The port a hub opens if nothing else is said.
pub const PORT: u16 = 7474;
/// The largest file that is taken.
const LARGEST: u64 = 16 << 30;
/// How many daily backups of a workbook are kept.
const BACKUPS: usize = 14;
/// How long the devices that are there have to hear that it is over.
const HEARING: Duration = Duration::from_millis(1500);
/// How long a workbook's files are waited for until nobody has them open.
const PATIENCE: Duration = Duration::from_secs(20);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn io(e: io::Error) -> Fault {
    Fault::new("disk", e.to_string())
}

fn hub(e: impl ToString) -> Fault {
    Fault::new("hub", e.to_string())
}

/// A folder only this user reads.
fn folder(path: &Path) -> io::Result<()> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(path)
}

/// A file only this user reads, whole or not at all.
pub(crate) fn secret(path: &Path, text: &str) -> io::Result<()> {
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&new)?;
    io::Write::write_all(&mut f, text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&new, path)
}

#[derive(Serialize, Deserialize)]
struct Pems {
    certificate: String,
    key: String,
}

/// A workbook at the hub.
struct Room {
    // Before its database, so that it ends first.
    inside: Mutex<Client>,
    db: Database,
    name: String,
}

impl Room {
    fn open(at: &Path) -> Result<Self, Fault> {
        settle(at).map_err(io)?;
        let db = Database::open(at.join("db").to_str().ok_or("the folder's name is no text")?, OPTIONS)
            .map_err(hub)?;
        let name = std::fs::read_to_string(at.join("name")).map_err(io)?;
        let inside = Mutex::new(session(&db)?);
        Ok(Self { inside, db, name })
    }
}

/// Where going back to a backup was broken off: the backup was whole before
/// anything was moved. Without this an empty database would be made there.
fn settle(at: &Path) -> io::Result<()> {
    let (db, new, old) = (at.join("db"), at.join("new"), at.join("old"));
    if !db.exists() && old.exists() {
        moved(if new.exists() { &new } else { &old }, &db)?;
    }
    for f in [&new, &old] {
        if db.exists() && f.exists() {
            // Only room is lost if it stays.
            let _ = std::fs::remove_dir_all(f);
        }
    }
    Ok(())
}

/// Renames a folder. Windows does not let one go as long as a file in it is
/// open, by whatever looks for viruses too.
fn moved(from: &Path, to: &Path) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match std::fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && start.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(50));
            }
            is => return is,
        }
    }
}

/// Closes a workbook's database once nobody asks anything of it; the workbook
/// again if somebody still does.
fn end(mut room: Arc<Room>) -> Result<(), Arc<Room>> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        match Arc::try_unwrap(room) {
            Ok(Room { inside, db, .. }) => {
                drop(inside);
                let _ = db.close();
                return Ok(());
            }
            Err(r) => room = r,
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(room)
}

fn session(db: &Database) -> Result<Client, Fault> {
    Client::over(Box::new(db.connect().map_err(hub)?), Config::default()).map_err(hub)
}

#[derive(Default)]
struct Books(Mutex<BTreeMap<String, Arc<Room>>>);

/// A code by which somebody may bring a workbook: its hash, and until when.
#[derive(Clone, Serialize, Deserialize)]
struct Brings {
    code: String,
    until: u64,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn no(f: &Fault) -> Value {
    json!({"error": f.code, "text": f.text})
}

/// What the door asks.
struct Inside {
    root: PathBuf,
    /// Held over what changes them, in their file too.
    brings: Mutex<Vec<Brings>>,
    books: Books,
    identity: Identity,
    /// The last workbook was let go, and nothing waits for the port any more.
    idle: AtomicBool,
}

impl Inside {
    fn get(&self, book: &str) -> Option<Arc<Room>> {
        lock(&self.books.0).get(book).cloned()
    }
}

impl Rooms for Inside {
    fn room(&self, name: &str) -> Option<Arc<dyn Kv>> {
        self.get(name)?.db.kv()
    }

    fn join(&self, ask: &Value) -> Value {
        match self.join_by(ask) {
            Ok(Some(is)) => is,
            Ok(None) => json!({"error": "unknown"}),
            // Its own trouble, not the invitation's: that may be used again.
            Err(e) => json!({"error": "failed", "text": e.text}),
        }
    }

    fn bring(&self, ask: &Value, go: &mut dyn FnMut() -> io::Result<()>, file: &mut dyn Read) -> Value {
        self.bring_by(ask, go, file).unwrap_or_else(|e| no(&e))
    }

    fn manage(&self, name: &str, who: &str, ask: &Value) -> Value {
        let done = || {
            let id: Id = name.parse().map_err(|_| "no id")?;
            // One that is only being put back from a backup is still shared.
            let is_kept = || self.root.join("books").join(id.to_string()).join("name").exists();
            let room = self.get(name).ok_or_else(|| match is_kept() {
                true => Fault::from("not now"),
                false => Fault::new("not_shared", "it is not shared here".into()),
            })?;
            let is = people::whose(&mut lock(&room.inside), who)?;
            if ask["do"] == "make" && is.is_some_and(|(_, r)| matches!(r, Role::Owner | Role::Editor)) {
                return copy::make(&mut lock(&room.inside), &ask["made"]).map(|()| Value::Null);
            }
            if ask["do"] == "log" && is.is_some_and(|(_, r)| matches!(r, Role::Owner | Role::Editor)) {
                return people::log(&mut lock(&room.inside), ask);
            }
            if is.is_none_or(|(_, r)| r != Role::Owner) {
                return Err(Fault::new("not_owner", "only an owner may".into()));
            }
            if ask["do"] == "end" {
                drop(room);
                return self.let_go(id).map(|()| Value::Null);
            }
            self.managed(id, who, &room, ask)
        };
        done().map_or_else(|e| no(&e), |v| json!({"ok": v}))
    }
}

fn code_and_key(ask: &Value) -> Option<(Vec<u8>, Vec<u8>)> {
    let of = |n: &str| ask[n].as_str().and_then(unhex);
    of("code").zip(of("key"))
}

impl Inside {
    /// None: there is no such invitation.
    fn join_by(&self, ask: &Value) -> Result<Option<Value>, Fault> {
        let text = |n: &str| ask[n].as_str().unwrap_or_default();
        let Some((code, key)) = code_and_key(ask) else { return Ok(None) };
        // The code does not say which workbook it is for: that is asked of each.
        let all: Vec<_> = lock(&self.books.0).iter().map(|(n, r)| (n.clone(), Arc::clone(r))).collect();
        for (book, room) in all {
            let mut c = lock(&room.inside);
            match people::join(&mut c, &self.identity, &code, &key, text("person"), text("machine"))? {
                Err(people::No::Unknown) => {}
                is => return Ok(Some(people::answer(is, &book, &room.name))),
            }
        }
        Ok(None)
    }

    fn bring_by(
        &self,
        ask: &Value,
        go: &mut dyn FnMut() -> io::Result<()>,
        file: &mut dyn Read,
    ) -> Result<Value, Fault> {
        // Asked again after an answer was lost: it is here by now.
        if let Some(is) = self.join_by(ask)? {
            return Ok(is);
        }
        let unknown = || Fault::new("unknown", "no such invitation".into());
        let (code, _) = code_and_key(ask).ok_or_else(unknown)?;
        let mut brings = lock(&self.brings);
        let hash = people::hash(&code);
        let one = brings.iter().find(|b| b.code == hash).ok_or_else(unknown)?;
        if one.until < now() {
            return Err(Fault::new("late", "it is too old".into()));
        }
        let size = ask["size"].as_u64().filter(|s| *s <= LARGEST).ok_or("no size, or too large")?;
        let got = self.root.join(format!("in-{}", Id::new()));
        let done = (|| {
            go().map_err(io)?;
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
            let mut f = o.open(&got).map_err(io)?;
            if io::copy(&mut file.take(size), &mut f).map_err(io)? != size {
                return Err("it did not come whole".into());
            }
            drop(f);
            let text = |n: &str| ask[n].as_str().unwrap_or_default();
            let (id, person) = self.take_in(&got, text("name"), text("person"))?;
            people::invite_by(&mut lock(&self.room(id)?.inside), person, &code)?;
            self.join_by(ask)?.ok_or_else(unknown)
        })();
        let _ = std::fs::remove_file(&got);
        let done = done?;
        brings.retain(|b| b.code != hash);
        self.keep(&brings)?;
        Ok(done)
    }

    fn let_go(&self, book: Id) -> Result<(), Fault> {
        let room = self.room(book)?;
        people::tell_ended(&mut lock(&room.inside))?;
        if people::is_there(&mut lock(&room.inside))? {
            std::thread::sleep(HEARING);
        }
        lock(&self.books.0).remove(&book.to_string());
        shut_out_all(&mut lock(&room.inside)).map_err(hub)?;
        // Who still has it finds nothing; its folder goes at the next start then.
        let _ = end(room);
        let at = self.root.join("books").join(book.to_string());
        // Without its name it is not a workbook any more, whatever happens next.
        std::fs::remove_file(at.join("name")).map_err(io)?;
        let _ = std::fs::remove_dir_all(&at);
        let waits = lock(&self.brings).iter().any(|b| b.until > now());
        if lock(&self.books.0).is_empty() && !waits {
            self.idle.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    fn keep(&self, brings: &[Brings]) -> Result<(), Fault> {
        secret(&self.root.join("codes.json"), &json!(brings).to_string()).map_err(io)
    }

    fn room(&self, book: Id) -> Result<Arc<Room>, Fault> {
        self.get(&book.to_string())
            .ok_or_else(|| Fault::new("not_shared", "no such workbook is shared here".into()))
    }

    /// Takes a workbook in from its file, called `name`, whose owner is called
    /// `owner`. Nobody comes in before all of it is done.
    fn take_in(&self, file: &Path, name: &str, owner: &str) -> Result<(Id, Id), Fault> {
        let id = Id::new();
        let at = self.root.join("books").join(id.to_string());
        folder(&at).map_err(io)?;
        match fill(&at, file, name, owner) {
            Ok((room, person)) => {
                lock(&self.books.0).insert(id.to_string(), Arc::new(room));
                Ok((id, person))
            }
            Err(e) => {
                let _ = std::fs::remove_dir_all(&at);
                Err(e)
            }
        }
    }

    /// What an owner may ask, besides `end` and what editors may: `people`; `add`
    /// with a `name` and a `role`; `role` of a `person`; `invite` one, whose
    /// answer is a code; `drop_person`, `drop_device`.
    fn managed(&self, book: Id, who: &str, room: &Room, ask: &Value) -> Result<Value, Fault> {
        let c = &mut lock(&room.inside);
        let person = || ask["person"].as_str().and_then(|p| p.parse::<Id>().ok()).ok_or("which person?");
        let role = || ask["role"].as_str().and_then(Role::named).ok_or("which role?");
        match ask["do"].as_str().unwrap_or_default() {
            "people" => Ok(json!({"book": book, "name": room.name, "people": people::all(c)?})),
            "add" => Ok(json!(people::add(c, Some(who), ask["name"].as_str().unwrap_or_default(), role()?)?)),
            "role" => people::set_role(c, Some(who), person()?, role()?).map(|()| Value::Null),
            "invite" => Ok(json!(hex(&people::invite(c, person()?)?))),
            "drop_person" => people::drop_person(c, Some(who), person()?).map(|()| Value::Null),
            "drop_device" => {
                people::drop_device(c, ask["device"].as_str().unwrap_or_default()).map(|()| Value::Null)
            }
            other => Err(format!("no `{other}`").into()),
        }
    }
}

fn fill(at: &Path, from: &Path, name: &str, owner: &str) -> Result<(Room, Id), Fault> {
    let person = {
        let db = Database::open(at.join("db").to_str().ok_or("the folder's name is no text")?, OPTIONS)
            .map_err(hub)?;
        file::load(from, None, &db)?;
        // It may come from anybody who was given a code.
        file::check(&db)?;
        let mut c = session(&db)?;
        people::prepare(&mut c)?;
        copy::make_ready(&mut c)?;
        people::add(&mut c, None, owner, Role::Owner)?
    };
    secret(&at.join("name"), &people::tidy(name)).map_err(io)?;
    Ok((Room::open(at)?, person))
}

/// The hub on this computer.
pub struct Host {
    inside: Arc<Inside>,
    door: Mutex<Option<Door>>,
    /// One program at a time.
    _held: File,
}

impl Host {
    /// The one in `root`, made if there is none. Its port is closed.
    pub fn at(root: impl Into<PathBuf>) -> Result<Self, Fault> {
        let root = root.into();
        folder(&root.join("books")).map_err(io)?;
        let held = File::create(root.join("lock")).map_err(io)?;
        held.try_lock().map_err(|_| Fault::new("hub_in_use", "another program is this hub".into()))?;
        let file = root.join("identity.json");
        let identity = match std::fs::read(&file) {
            Ok(b) => {
                let p: Pems = serde_json::from_slice(&b).map_err(hub)?;
                Identity::read(&p.certificate, &p.key).map_err(hub)?
            }
            // Made anew only where there was none: the devices know the old one.
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let i = Identity::new().map_err(hub)?;
                let (certificate, key) = i.pem();
                let pems = Pems { certificate: certificate.into(), key: key.into() };
                secret(&file, &json!(pems).to_string()).map_err(io)?;
                i
            }
            Err(e) => return Err(io(e)),
        };
        let mut books = BTreeMap::new();
        for e in std::fs::read_dir(root.join("books")).map_err(io)? {
            let at = e.map_err(io)?.path();
            let Some(name) = at.file_name().and_then(|n| n.to_str()).map(str::to_owned) else { continue };
            if name.parse::<Id>().is_err() {
                continue;
            }
            // `name` is written last: without it, sharing was never finished.
            if at.join("name").exists() {
                books.insert(name, Arc::new(Room::open(&at)?));
            } else {
                std::fs::remove_dir_all(&at).map_err(io)?;
            }
        }
        let brings = std::fs::read(root.join("codes.json")).ok();
        let brings = brings.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let inside = Arc::new(Inside {
            root,
            brings: Mutex::new(brings),
            books: Books(Mutex::new(books)),
            identity,
            idle: AtomicBool::new(false),
        });
        Ok(Self { inside, door: Mutex::default(), _held: held })
    }

    fn room(&self, book: Id) -> Result<Arc<Room>, Fault> {
        self.inside.room(book)
    }

    /// The workbooks here, by name.
    pub fn books(&self) -> Vec<(Id, String)> {
        let all = lock(&self.inside.books.0);
        all.iter().filter_map(|(n, r)| Some((n.parse().ok()?, r.name.clone()))).collect()
    }

    /// Takes a workbook in: a copy of `from` as it is now, called `name`, whose
    /// owner is called `owner`. From elsewhere, a link brings one ([`to_share`](Self::to_share)).
    pub fn take_in(&self, from: &Database, name: &str, owner: &str) -> Result<(Id, Id), Fault> {
        let copy = self.inside.root.join(format!("in-{}", Id::new()));
        file::save(from, &copy, None, Mark::default())?;
        let done = self.inside.take_in(&copy, name, owner);
        let _ = std::fs::remove_file(&copy);
        done
    }

    /// A link by which somebody may bring one workbook here and own it.
    pub fn to_share(&self, also: &[(String, u16)]) -> Result<Link, Fault> {
        let code = people::code()?;
        let at = self.places(also)?;
        let mut all = lock(&self.inside.brings);
        let mut new: Vec<_> = all.iter().filter(|b| b.until > now()).cloned().collect();
        new.push(Brings { code: people::hash(&code), until: now() + u64::from(people::DAYS) * 86_400 });
        self.inside.keep(&new)?;
        *all = new;
        Ok(Link { what: For::Share, at, fingerprint: self.inside.identity.fingerprint(), code })
    }

    /// Where it is reached: `also`, and its own address in this network.
    fn places(&self, also: &[(String, u16)]) -> Result<Vec<(String, u16)>, Fault> {
        let at = self.open_at().ok_or_else(|| Fault::new("port", "the hub is closed".into()))?;
        let mut all = also.to_vec();
        let own = if at.ip().is_unspecified() { address() } else { Some(at.ip()) };
        all.extend(own.map(|a| (a.to_string(), at.port())));
        Ok(all)
    }

    /// Stops sharing a workbook: every session of it ends, and it is deleted
    /// here. The devices keep their copies.
    pub fn let_go(&self, book: Id) -> Result<(), Fault> {
        self.inside.let_go(book)
    }

    /// Whether the last workbook was let go since this was last asked, and
    /// nobody is to bring another: then the port has nothing to be open for.
    pub fn is_idle(&self) -> bool {
        self.inside.idle.swap(false, Ordering::SeqCst)
    }

    /// Opens the port, for every workbook here; where it is open. Again it does nothing.
    pub fn open(&self, at: SocketAddr) -> Result<SocketAddr, Fault> {
        let mut door = lock(&self.door);
        if let Some(d) = &*door {
            return Ok(d.at());
        }
        let d = Door::open(Arc::clone(&self.inside) as _, &self.inside.identity, at)
            .map_err(|e| Fault::new("port", e.to_string()))?;
        let at = d.at();
        *door = Some(d);
        Ok(at)
    }

    /// Where the port is open.
    pub fn open_at(&self) -> Option<SocketAddr> {
        lock(&self.door).as_ref().map(Door::at)
    }

    /// Closes the port and ends every session.
    pub fn close(&self) {
        let door = lock(&self.door).take();
        drop(door);
    }

    /// Everybody a workbook is shared with.
    pub fn people(&self, book: Id) -> Result<Vec<Person>, Fault> {
        people::all(&mut lock(&self.room(book)?.inside))
    }

    /// Adds somebody to be invited.
    pub fn add(&self, book: Id, name: &str, role: Role) -> Result<Id, Fault> {
        people::add(&mut lock(&self.room(book)?.inside), None, name, role)
    }

    /// Makes a person another role.
    pub fn set_role(&self, book: Id, person: Id, role: Role) -> Result<(), Fault> {
        people::set_role(&mut lock(&self.room(book)?.inside), None, person, role)
    }

    /// A link by which one more device of a person's joins, once. `also` are
    /// places the hub is reached at from elsewhere, which it cannot know.
    pub fn invite(&self, book: Id, person: Id, also: &[(String, u16)]) -> Result<Link, Fault> {
        let at = self.places(also)?;
        let code = people::invite(&mut lock(&self.room(book)?.inside), person)?;
        Ok(Link { what: For::Join, at, fingerprint: self.inside.identity.fingerprint(), code })
    }

    /// Shuts out one device.
    pub fn drop_device(&self, book: Id, device: &str) -> Result<(), Fault> {
        people::drop_device(&mut lock(&self.room(book)?.inside), device)
    }

    /// Shuts out a person.
    pub fn drop_person(&self, book: Id, person: Id) -> Result<(), Fault> {
        people::drop_person(&mut lock(&self.room(book)?.inside), None, person)
    }

    /// Backs a workbook up, its users too, as `day` (`2026-12-31`); of a day
    /// one is kept, of days the last [`BACKUPS`].
    pub fn back_up(&self, book: Id, day: &str) -> Result<PathBuf, Fault> {
        let room = self.room(book)?;
        let at = self.backups_of(book);
        folder(&at).map_err(io)?;
        let to = at.join(format!("{day}.ncwb"));
        file::save(&room.db, &to, None, Mark::default())?;
        let mut all: Vec<_> = std::fs::read_dir(&at)
            .map_err(io)?
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "ncwb"))
            .collect();
        all.sort();
        for old in &all[..all.len().saturating_sub(BACKUPS)] {
            std::fs::remove_file(old).map_err(io)?;
        }
        Ok(to)
    }

    /// Backs up every workbook that has no backup of this day yet. What fails
    /// is tried again the next time.
    pub(crate) fn back_up_today(&self) {
        for (book, _) in self.books() {
            let Ok(room) = self.room(book) else { continue };
            let Ok(day) = people::today(&mut lock(&room.inside)) else { continue };
            drop(room);
            if self.backups(book).is_ok_and(|all| all.first() != Some(&day)) {
                if let Ok(room) = self.room(book) {
                    let _ = people::shorten(&mut lock(&room.inside));
                }
                let _ = self.back_up(book, &day);
            }
        }
    }

    /// The days there is a backup of, the latest first.
    pub fn backups(&self, book: Id) -> Result<Vec<String>, Fault> {
        self.room(book)?;
        let Ok(all) = std::fs::read_dir(self.backups_of(book)) else { return Ok(vec![]) };
        let mut all: Vec<_> = all
            .filter_map(|e| Some(e.ok()?.file_name().to_str()?.strip_suffix(".ncwb")?.to_owned()))
            .collect();
        all.sort_by(|a, b| b.cmp(a));
        Ok(all)
    }

    fn backups_of(&self, book: Id) -> PathBuf {
        self.inside.root.join("backups").join(book.to_string())
    }

    /// Puts the backup of a day in the place of a workbook. Its devices go on with it.
    pub fn go_back(&self, book: Id, day: &str) -> Result<(), Fault> {
        if !self.backups(book)?.iter().any(|d| d == day) {
            return Err(Fault::new("no_backup", format!("there is none of {day}")));
        }
        let backup = self.backups_of(book).join(format!("{day}.ncwb"));
        let room = self.room(book)?;
        let at = self.inside.root.join("books").join(book.to_string());
        let (new, old) = (at.join("new"), at.join("old"));
        for f in [&new, &old] {
            if f.exists() {
                std::fs::remove_dir_all(f).map_err(io)?;
            }
        }
        {
            let db =
                Database::open(new.to_str().ok_or("the folder's name is no text")?, OPTIONS).map_err(hub)?;
            file::load(&backup, None, &db)?;
            copy::another_state(&mut session(&db)?)?;
        }
        let put = |room| drop(lock(&self.inside.books.0).insert(book.to_string(), room));
        lock(&self.inside.books.0).remove(&book.to_string());
        if let Err(e) = shut_out_all(&mut lock(&room.inside)) {
            put(Arc::clone(&room));
            return Err(hub(e));
        }
        if let Err(room) = end(room) {
            put(room);
            return Err(hub("the workbook is still in use"));
        }
        let done = moved(&at.join("db"), &old).and_then(|()| moved(&new, &at.join("db")));
        if done.is_err() && !at.join("db").exists() {
            let _ = moved(&old, &at.join("db"));
        }
        // Shared on, whether it is the backup or what was there.
        put(Arc::new(Room::open(&at)?));
        done.map_err(io)
    }
}

/// This computer's address in its network. Nothing is sent: the system only
/// says which one it would send from.
fn address() -> Option<IpAddr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // An address set aside for documentation: nobody's.
    s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|a| !a.is_loopback())
}
