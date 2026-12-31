// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A hub: a folder with its certificate, the workbooks it shares, each a
//! database of its own, and their backups. The same in the app and as a service.

use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nucleus_client::{Client, Config};
use nucleus_embedded::Database;
use nucleus_kv::Kv;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::file::{self, Mark};
use workbook_book::{Fault, Id};
use workbook_share::link::{Link, unhex};

use crate::door::{Door, Rooms};
use crate::people::{self, Person, Role};
use crate::{Identity, shut_out_all};

/// How a workbook's database at the hub is opened. A device that was away for
/// longer than the history gets the workbook whole, and loses nothing.
const OPTIONS: &str = "cache=128MB; history=30d";
/// The port a hub opens if nothing else is said.
pub const PORT: u16 = 7474;
/// How many daily backups of a workbook are kept.
const BACKUPS: usize = 14;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn io(e: io::Error) -> Fault {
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
fn secret(path: &Path, text: &str) -> io::Result<()> {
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
        let db = Database::open(at.join("db").to_str().ok_or("the folder's name is no text")?, OPTIONS)
            .map_err(hub)?;
        let name = std::fs::read_to_string(at.join("name")).map_err(io)?;
        let inside = Mutex::new(session(&db)?);
        Ok(Self { inside, db, name })
    }
}

/// Closes a workbook's database once nobody asks anything of it.
fn end(mut room: Arc<Room>) {
    for _ in 0..200 {
        match Arc::try_unwrap(room) {
            Ok(Room { inside, db, .. }) => {
                drop(inside);
                let _ = db.close();
                return;
            }
            Err(r) => room = r,
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn session(db: &Database) -> Result<Client, Fault> {
    Client::over(Box::new(db.connect().map_err(hub)?), Config::default()).map_err(hub)
}

#[derive(Default)]
struct Books(Mutex<BTreeMap<String, Arc<Room>>>);

/// What the door asks.
struct Inside {
    books: Books,
    identity: Identity,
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
        let text = |n: &str| ask[n].as_str().unwrap_or_default();
        let (Some(code), Some(key)) = (unhex(text("code")), unhex(text("key"))) else {
            return json!({"error": "unknown"});
        };
        // The code does not say which workbook it is for: that is asked of each.
        let all: Vec<_> = lock(&self.books.0).iter().map(|(n, r)| (n.clone(), Arc::clone(r))).collect();
        for (book, room) in all {
            let mut c = lock(&room.inside);
            match people::join(&mut c, &self.identity, &code, &key, text("person"), text("machine")) {
                Ok(Err(people::No::Unknown)) => {}
                Ok(is) => return people::answer(is, &book, &room.name),
                // Its own trouble, not the invitation's: that may be used again.
                Err(e) => {
                    eprintln!("joining: {}", e.text);
                    return json!({"error": "failed"});
                }
            }
        }
        json!({"error": "unknown"})
    }
}

/// The hub on this computer.
pub struct Host {
    root: PathBuf,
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
        let inside = Arc::new(Inside { books: Books(Mutex::new(books)), identity });
        Ok(Self { root, inside, door: Mutex::default(), _held: held })
    }

    fn room(&self, book: Id) -> Result<Arc<Room>, Fault> {
        self.inside
            .get(&book.to_string())
            .ok_or_else(|| Fault::new("not_shared", "no such workbook is shared here".into()))
    }

    /// The workbooks here, by name.
    pub fn books(&self) -> Vec<(Id, String)> {
        let all = lock(&self.inside.books.0);
        all.iter().filter_map(|(n, r)| Some((n.parse().ok()?, r.name.clone()))).collect()
    }

    /// Takes a workbook in: a copy of `from` as it is now, called `name`, whose
    /// owner is called `owner`. Nobody comes in before all of it is done.
    pub fn take_in(&self, from: &Database, name: &str, owner: &str) -> Result<(Id, Id), Fault> {
        let id = Id::new();
        let at = self.root.join("books").join(id.to_string());
        folder(&at).map_err(io)?;
        let done = self.fill(&at, from, name, owner);
        match done {
            Ok((room, person)) => {
                lock(&self.inside.books.0).insert(id.to_string(), Arc::new(room));
                Ok((id, person))
            }
            Err(e) => {
                let _ = std::fs::remove_dir_all(&at);
                Err(e)
            }
        }
    }

    fn fill(&self, at: &Path, from: &Database, name: &str, owner: &str) -> Result<(Room, Id), Fault> {
        let copy = at.join("copy");
        file::save(from, &copy, None, Mark::default())?;
        let person = {
            let db = Database::open(at.join("db").to_str().ok_or("the folder's name is no text")?, OPTIONS)
                .map_err(hub)?;
            file::load(&copy, None, &db)?;
            let mut c = session(&db)?;
            people::prepare(&mut c)?;
            people::add(&mut c, owner, Role::Owner)?
        };
        std::fs::remove_file(&copy).map_err(io)?;
        secret(&at.join("name"), name).map_err(io)?;
        Ok((Room::open(at)?, person))
    }

    /// Stops sharing a workbook: every session of it ends, and it is deleted
    /// here. The devices keep their copies.
    pub fn let_go(&self, book: Id) -> Result<(), Fault> {
        let room = self.room(book)?;
        lock(&self.inside.books.0).remove(&book.to_string());
        shut_out_all(&mut lock(&room.inside)).map_err(hub)?;
        end(room);
        let at = self.root.join("books").join(book.to_string());
        // Without its name it is not a workbook any more, whatever happens next.
        std::fs::remove_file(at.join("name")).map_err(io)?;
        let _ = std::fs::remove_dir_all(&at);
        Ok(())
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
        people::add(&mut lock(&self.room(book)?.inside), name, role)
    }

    /// A link by which one more device of a person's joins, once. `also` are
    /// places the hub is reached at from elsewhere, which it cannot know.
    pub fn invite(&self, book: Id, person: Id, also: &[(String, u16)]) -> Result<Link, Fault> {
        let at = self.open_at().ok_or_else(|| Fault::new("port", "the hub is closed".into()))?;
        let code = people::invite(&mut lock(&self.room(book)?.inside), person)?;
        let mut all = also.to_vec();
        let own = if at.ip().is_unspecified() { address() } else { Some(at.ip()) };
        all.extend(own.map(|a| (a.to_string(), at.port())));
        Ok(Link { at: all, fingerprint: self.inside.identity.fingerprint(), code })
    }

    /// Shuts out one device.
    pub fn drop_device(&self, book: Id, device: &str) -> Result<(), Fault> {
        people::drop_device(&mut lock(&self.room(book)?.inside), device)
    }

    /// Shuts out a person.
    pub fn drop_person(&self, book: Id, person: Id) -> Result<(), Fault> {
        people::drop_person(&mut lock(&self.room(book)?.inside), person)
    }

    /// Backs a workbook up, its users too, as `day` (`2026-12-31`); of a day
    /// one is kept, of days the last [`BACKUPS`].
    pub fn back_up(&self, book: Id, day: &str) -> Result<PathBuf, Fault> {
        let room = self.room(book)?;
        let at = self.root.join("backups").join(book.to_string());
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

    /// Puts a backup in the place of a workbook. Its devices go on with it.
    pub fn go_back(&self, book: Id, backup: &Path) -> Result<(), Fault> {
        let room = self.room(book)?;
        let at = self.root.join("books").join(book.to_string());
        let (new, old) = (at.join("new"), at.join("old"));
        for f in [&new, &old] {
            if f.exists() {
                std::fs::remove_dir_all(f).map_err(io)?;
            }
        }
        {
            let db =
                Database::open(new.to_str().ok_or("the folder's name is no text")?, OPTIONS).map_err(hub)?;
            file::load(backup, None, &db)?;
        }
        lock(&self.inside.books.0).remove(&book.to_string());
        shut_out_all(&mut lock(&room.inside)).map_err(hub)?;
        end(room);
        std::fs::rename(at.join("db"), &old).map_err(io)?;
        std::fs::rename(&new, at.join("db")).map_err(io)?;
        let _ = std::fs::remove_dir_all(&old);
        lock(&self.inside.books.0).insert(book.to_string(), Arc::new(Room::open(&at)?));
        Ok(())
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
