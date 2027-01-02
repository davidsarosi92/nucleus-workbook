// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A workbook as one file.
//!
//! While a workbook is open it is a database in a folder. [`save`] writes
//! what is in it at one moment, while the work goes on, and puts the file in
//! its place only once it is whole; [`load`] fills a new database from a file.
//!
//! In the file are the parts of a nucleus backup, which nucleus gives and takes
//! one by one ([`Target`]), so no folder is made in between:
//!
//! | | |
//! |---|---|
//! | head | [`MAGIC`], the format's version, its [`Mark`], how it is locked |
//! | each part | `1`, its name's length and name, its data's length and data |
//! | end | `0`, how many parts, and a hash of the head and every part |
//!
//! With a password every part, and the end, is sealed with a key made of it
//! (PBKDF2, XChaCha20-Poly1305), together with its number, so that none can
//! be changed, left out or put elsewhere.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use nucleus_crypto::{aead, pbkdf2_sha256, sha256};
use nucleus_kv::Kv;
use nucleus_sql::backup::{BRANCH_PREFIX, Target, backup, register_target, restore};
use nucleus_sql::keys::{Custody, KeyInfo, KeyProvider, set_custody};
use serde::{Deserialize, Serialize};

use crate::Id;
use crate::base::Database;
use crate::engine::Key;

/// How every workbook file begins.
pub const MAGIC: &[u8; 8] = b"NCWBOOK\0";
/// The format written, and the newest one read.
pub const FORMAT: u32 = 1;

/// How often the password is hashed: OWASP's figure for PBKDF2 with SHA-256.
const ITERATIONS: u32 = 600_000;
/// More is not believed: the file would only keep the program busy.
const MOST_ITERATIONS: u32 = 10_000_000;
const SALT: usize = 16;
/// A nonce before what is sealed, a tag after it.
const SEAL: usize = aead::XNONCE_LEN + aead::TAG_LEN;
/// What nucleus names its parts is shorter.
const LONGEST_NAME: usize = 200;

/// Why a file was not saved or loaded.
#[derive(Debug)]
pub enum Error {
    /// It is no workbook.
    NotAWorkbook,
    /// A newer program made it, in this format.
    Newer(u32),
    /// It asks for a password, and none was given.
    Locked,
    /// Not its password.
    WrongPassword,
    /// It is cut short or changed.
    Damaged(String),
    /// The disk's or the system's error.
    Io(io::Error),
    /// The database's.
    Engine(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAWorkbook => f.write_str("not a workbook"),
            Self::Newer(v) => write!(f, "made by a newer program (format {v})"),
            Self::Locked => f.write_str("a password is needed"),
            Self::WrongPassword => f.write_str("not the password"),
            Self::Damaged(what) => write!(f, "damaged: {what}"),
            Self::Io(e) => e.fmt(f),
            Self::Engine(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::UnexpectedEof => Self::Damaged("it is cut short".into()),
            io::ErrorKind::InvalidData => Self::Damaged(e.to_string()),
            _ => Self::Io(e),
        }
    }
}

fn damaged(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Which state of which workbook a file holds. It is read without the
/// password, and tells whether somebody else has saved the file since.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    /// Of the working copy it was saved from: each opening is another.
    pub session: Option<Id>,
    /// How many changes had been made.
    pub changes: u64,
}

impl Mark {
    fn bytes(self) -> [u8; 24] {
        let mut b = [0; 24];
        b[..16].copy_from_slice(&self.session.map_or([0; 16], |s| s.0));
        b[16..].copy_from_slice(&self.changes.to_le_bytes());
        b
    }

    fn of(b: [u8; 24]) -> Self {
        let (session, changes) = b.split_at(16);
        let session: [u8; 16] = session.try_into().expect("16");
        Self {
            session: (session != [0; 16]).then_some(Id(session)),
            changes: u64::from_le_bytes(changes.try_into().expect("8")),
        }
    }
}

// ------------------------------------------------------------------ the key

/// A password made into a key. Making it takes most of a second, on purpose,
/// so a workbook keeps it while it is open and is saved with it each time.
#[derive(Clone)]
pub struct Lock {
    key: [u8; aead::KEY_LEN],
    salt: [u8; SALT],
    iterations: u32,
}

impl Lock {
    /// Of a new password.
    pub fn new(password: &str) -> io::Result<Self> {
        let mut salt = [0; SALT];
        getrandom::fill(&mut salt).map_err(io::Error::other)?;
        Ok(Self::of(password, salt, ITERATIONS))
    }

    fn of(password: &str, salt: [u8; SALT], iterations: u32) -> Self {
        Self { key: pbkdf2_sha256(password.as_bytes(), &salt, iterations), salt, iterations }
    }

    /// By this it is told from another: each has its own.
    pub(crate) fn salt(&self) -> [u8; SALT] {
        self.salt
    }

    /// What tells its password from another, to be kept beside what is not
    /// sealed with it.
    pub fn check(&self) -> io::Result<Vec<u8>> {
        let mut b = self.iterations.to_le_bytes().to_vec();
        b.extend(self.salt);
        b.extend(self.seal(0, CHECK, &[])?);
        Ok(b)
    }

    /// The lock of `password`, if it is the one `check` was made with.
    pub fn again(password: &str, check: &[u8]) -> Result<Self, Error> {
        let mut from = check;
        let n = u32::from_le_bytes(take(&mut from)?);
        let salt = take(&mut from)?;
        if n == 0 || n > MOST_ITERATIONS {
            return Err(damaged("its lock").into());
        }
        let lock = Self::of(password, salt, n);
        lock.open(0, CHECK, from).ok_or(Error::WrongPassword)?;
        Ok(lock)
    }

    /// The key of a folder, sealed.
    pub(crate) fn wrap(&self, key: &Key) -> io::Result<Vec<u8>> {
        self.seal(0, FOLDER, &key.0)
    }

    /// The key [`wrap`](Self::wrap) sealed.
    pub(crate) fn unwrap(&self, sealed: &[u8]) -> Result<Key, Error> {
        let key = self.open(0, FOLDER, sealed).and_then(|k| k.try_into().ok());
        Ok(Key(key.ok_or_else(|| damaged("the working copy's key"))?))
    }

    fn seal(&self, number: u64, name: &str, data: &[u8]) -> io::Result<Vec<u8>> {
        let mut nonce = [0; aead::XNONCE_LEN];
        getrandom::fill(&mut nonce).map_err(io::Error::other)?;
        let mut out = nonce.to_vec();
        out.extend(aead::xseal(&self.key, &nonce, &place(number, name), data));
        Ok(out)
    }

    fn open(&self, number: u64, name: &str, sealed: &[u8]) -> Option<Vec<u8>> {
        let (nonce, sealed) = sealed.split_first_chunk()?;
        aead::xopen(&self.key, nonce, &place(number, name), sealed)
    }
}

/// Never the key.
impl std::fmt::Debug for Lock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Lock")
    }
}

/// How a file is opened: with the key at hand, or a password to make it of.
enum With<'a> {
    Lock(Option<&'a Lock>),
    Password(Option<&'a str>),
}

/// Where in the file something is, sealed with it.
fn place(number: u64, name: &str) -> Vec<u8> {
    [&number.to_le_bytes(), name.as_bytes()].concat()
}

/// The names of what is sealed beside the parts: no part is called so.
const CHECK: &str = "check";
const END: &str = "end";
const FOLDER: &str = "folder";

fn head(with: Option<&Lock>, mark: Mark) -> io::Result<Vec<u8>> {
    let mut head = MAGIC.to_vec();
    head.extend(FORMAT.to_le_bytes());
    head.extend(mark.bytes());
    let Some(lock) = with else {
        head.push(0);
        return Ok(head);
    };
    head.push(1);
    // Tells a wrong password from a damaged file.
    head.extend(lock.check()?);
    Ok(head)
}

// ------------------------------------------------------------------ writing

struct Writer<W> {
    to: W,
    lock: Option<Lock>,
    /// The hashes of the head and of each part.
    hashes: Vec<u8>,
    parts: u64,
    bytes: u64,
}

impl<W: Write> Writer<W> {
    fn new(mut to: W, with: Option<&Lock>, mark: Mark) -> io::Result<Self> {
        let head = head(with, mark)?;
        to.write_all(&head)?;
        Ok(Self {
            to,
            lock: with.cloned(),
            hashes: sha256(&head).to_vec(),
            parts: 0,
            bytes: head.len() as u64,
        })
    }

    fn part(&mut self, name: &str, data: &[u8]) -> io::Result<()> {
        let sealed;
        let data = match &self.lock {
            Some(lock) => {
                sealed = lock.seal(self.parts + 1, name, data)?;
                &sealed
            }
            None => data,
        };
        let mut before = vec![1, name.len() as u8];
        before.extend(name.as_bytes());
        before.extend((data.len() as u64).to_le_bytes());
        self.to.write_all(&before)?;
        self.to.write_all(data)?;
        self.hashes.extend(sha256(&before));
        self.hashes.extend(sha256(data));
        self.parts += 1;
        self.bytes += (before.len() + data.len()) as u64;
        Ok(())
    }

    fn end(mut self) -> io::Result<(W, u64)> {
        let mut end = self.parts.to_le_bytes().to_vec();
        end.extend(sha256(&self.hashes));
        if let Some(lock) = &self.lock {
            end = lock.seal(self.parts + 1, END, &end)?;
        }
        self.to.write_all(&[0])?;
        self.to.write_all(&end)?;
        self.to.flush()?;
        Ok((self.to, self.bytes + 1 + end.len() as u64))
    }
}

// ------------------------------------------------------------------ reading

struct Part {
    number: u64,
    at: u64,
    len: usize,
}

/// A file whose every byte has been looked at.
struct Reader {
    from: File,
    lock: Option<Lock>,
    parts: HashMap<String, Part>,
}

/// What every file begins with, and its mark.
fn begin(from: &mut impl Read) -> Result<(Vec<u8>, Mark), Error> {
    if !matches!(take::<8>(from), Ok(m) if m == *MAGIC) {
        return Err(Error::NotAWorkbook);
    }
    let mut head = MAGIC.to_vec();
    let version: [u8; 4] = take(from)?;
    match u32::from_le_bytes(version) {
        0 => return Err(damaged("its version").into()),
        v if v > FORMAT => return Err(Error::Newer(v)),
        _ => head.extend(version),
    }
    let mark: [u8; 24] = take(from)?;
    head.extend(mark);
    Ok((head, Mark::of(mark)))
}

/// The mark of the file at `path`; the rest of it is not looked at.
pub fn mark(path: &Path) -> Result<Mark, Error> {
    Ok(begin(&mut File::open(path)?)?.1)
}

fn take<const N: usize>(from: &mut impl Read) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    from.read_exact(&mut b)?;
    Ok(b)
}

impl Reader {
    fn new(from: File, with: &With) -> Result<Self, Error> {
        let size = from.metadata()?.len();
        let mut from = io::BufReader::new(from);
        let (mut head, _) = begin(&mut from)?;
        let [locked] = take(&mut from)?;
        head.push(locked);
        let lock = match locked {
            0 => None,
            1 => {
                let iterations: [u8; 4] = take(&mut from)?;
                let salt: [u8; SALT] = take(&mut from)?;
                let check: [u8; SEAL] = take(&mut from)?;
                head.extend(iterations);
                head.extend(salt);
                head.extend(check);
                let n = u32::from_le_bytes(iterations);
                if n == 0 || n > MOST_ITERATIONS {
                    return Err(damaged("its lock").into());
                }
                let lock = match with {
                    With::Lock(Some(l)) => (*l).clone(),
                    With::Password(Some(p)) => Lock::of(p, salt, n),
                    With::Lock(None) | With::Password(None) => return Err(Error::Locked),
                };
                lock.open(0, CHECK, &check).ok_or(Error::WrongPassword)?;
                Some(lock)
            }
            _ => return Err(damaged("its lock").into()),
        };

        let mut hashes = sha256(&head).to_vec();
        let mut at = head.len() as u64;
        let mut parts = HashMap::new();
        let mut number = 0;
        loop {
            match take(&mut from)? {
                [0] => break,
                [1] => {}
                _ => return Err(damaged("where a part begins").into()),
            }
            number += 1;
            let [n] = take(&mut from)?;
            let mut name = vec![0; usize::from(n)];
            from.read_exact(&mut name)?;
            let len: [u8; 8] = take(&mut from)?;
            let before = [&[1, n], &name[..], &len].concat();
            at += before.len() as u64;
            let len = u64::from_le_bytes(len);
            // Before room is made for it.
            if len > size.saturating_sub(at) {
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
            }
            let mut data = vec![0; usize::try_from(len).map_err(|_| damaged("a part's length"))?];
            from.read_exact(&mut data)?;
            hashes.extend(sha256(&before));
            hashes.extend(sha256(&data));
            let name = String::from_utf8(name).map_err(|_| damaged("a part's name"))?;
            let part = Part { number, at, len: data.len() };
            if parts.insert(name, part).is_some() {
                return Err(damaged("a part is in it twice").into());
            }
            at += len;
        }
        let mut end = Vec::new();
        from.by_ref().take(1024).read_to_end(&mut end)?;
        if let Some(lock) = &lock {
            end = lock.open(number + 1, END, &end).ok_or_else(|| damaged("its end"))?;
        }
        let mut right = number.to_le_bytes().to_vec();
        right.extend(sha256(&hashes));
        if end != right {
            return Err(damaged("it is not what was written").into());
        }
        Ok(Self { from: from.into_inner(), lock, parts })
    }

    fn part(&mut self, name: &str) -> io::Result<Option<Vec<u8>>> {
        let Some(p) = self.parts.get(name) else { return Ok(None) };
        let mut data = vec![0; p.len];
        self.from.seek(SeekFrom::Start(p.at))?;
        self.from.read_exact(&mut data)?;
        match &self.lock {
            Some(lock) => lock.open(p.number, name, &data).map(Some).ok_or_else(|| damaged("a part of it")),
            None => Ok(Some(data)),
        }
    }
}

// ------------------------------------------------------------------ nucleus

/// What nucleus's backup writes into, or is read from.
enum Side {
    To(Option<Writer<Box<dyn Write + Send>>>),
    From(Reader),
}

/// Those in use. nucleus opens a target by its address alone, so each gets a
/// number, and what it is stays here.
static OPEN: Mutex<Option<HashMap<u64, Arc<Mutex<Side>>>>> = Mutex::new(None);

/// A [`Side`]'s number, given back when done.
struct Address(u64);

impl Address {
    fn new(side: Arc<Mutex<Side>>) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        lock(&OPEN)
            .get_or_insert_with(|| {
                register_target(SCHEME, |url| {
                    let n = url.rsplit('/').next().and_then(|n| n.parse().ok());
                    let side = n.and_then(|n: u64| lock(&OPEN).as_ref()?.get(&n).cloned());
                    Ok(Box::new(One(side.ok_or("no such file is open")?)))
                });
                HashMap::new()
            })
            .insert(n, side);
        Self(n)
    }

    fn url(&self) -> String {
        format!("{SCHEME}://{}", self.0)
    }
}

const SCHEME: &str = "workbook";

impl Drop for Address {
    fn drop(&mut self) {
        if let Some(open) = lock(&OPEN).as_mut() {
            open.remove(&self.0);
        }
    }
}

/// One file, as nucleus's place for backups.
struct One(Arc<Mutex<Side>>);

impl Target for One {
    fn list(&self, dir: &str) -> io::Result<Vec<String>> {
        let Side::From(r) = &*lock(&self.0) else { return Ok(Vec::new()) };
        let mut names: Vec<String> = r
            .parts
            .keys()
            .filter_map(|n| match dir {
                "" => n.split('/').next(),
                _ => n.strip_prefix(dir)?.strip_prefix('/'),
            })
            .map(String::from)
            .collect();
        names.sort();
        names.dedup();
        Ok(names)
    }

    fn get(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        match &mut *lock(&self.0) {
            Side::From(r) => r.part(name),
            Side::To(_) => Ok(None),
        }
    }

    fn put(&self, name: &str, data: &[u8]) -> io::Result<()> {
        match &mut *lock(&self.0) {
            Side::To(Some(w)) if name.len() <= LONGEST_NAME => w.part(name, data),
            _ => Err(io::Error::other("a workbook file is written once")),
        }
    }

    fn delete(&self, _: &str) -> io::Result<()> {
        Err(io::Error::other("a workbook file is written once"))
    }

    fn describe(&self) -> String {
        "the workbook file".into()
    }
}

/// nucleus does not write a backup of an encrypted database in the clear unless
/// whoever keeps its keys says so. Said here: what it gives goes into our file,
/// which is sealed with the password, or has none because the user wants none.
struct Ours;

impl Custody for Ours {
    fn dek(&self, _: &str, _: bool) -> Result<Option<nucleus_sql::keys::Key>, String> {
        Ok(None)
    }
    fn root(&self, _: bool) -> Result<Option<Arc<dyn KeyProvider>>, String> {
        Ok(None)
    }
    fn encrypt_backups(&self) -> bool {
        false
    }
    fn list(&self) -> Result<Vec<KeyInfo>, String> {
        Ok(vec![])
    }
}

// ------------------------------------------------------------------ the two

/// Writes `db`, as it is now, to `to`; how many bytes.
fn write(db: &Database, to: Box<dyn Write + Send>, with: Option<&Lock>, mark: Mark) -> Result<u64, Error> {
    // One at a time: each clears up what is kept.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = lock(&ONE);
    static KEEPS: std::sync::Once = std::sync::Once::new();
    KEEPS.call_once(|| set_custody(Some(Arc::new(Ours))));
    let kv = db.kv().ok_or_else(|| Error::Engine("the workbook is closed".into()))?;
    let engine = |e: &dyn std::fmt::Display| Error::Engine(e.to_string());
    // nucleus keeps the moment saved, for a next backup that goes on from it.
    // Here every one is whole, and what is kept would only grow the folder.
    let let_go = || -> Result<(), Error> {
        for b in kv.branches().map_err(|e| engine(&e))? {
            if b.name.starts_with(BRANCH_PREFIX) {
                kv.drop_branch(&b.name).map_err(|e| engine(&e))?;
            }
        }
        Ok(())
    };
    // Killed while saving, it is still there, and no other could be made.
    let_go()?;
    let side = Arc::new(Mutex::new(Side::To(Some(Writer::new(to, with, mark)?))));
    let address = Address::new(Arc::clone(&side));
    let done = backup(&kv, &address.url(), true, None);
    let_go()?;
    done.map_err(|e| engine(&e))?;
    let Side::To(w) = &mut *lock(&side) else { unreachable!("made so") };
    let (_, bytes) = w.take().expect("ended here alone").end()?;
    Ok(bytes)
}

/// The file written beside `path` until it is whole; gone if it never is.
struct Beside(PathBuf);

impl Beside {
    fn of(path: &Path) -> io::Result<Self> {
        let name = path.file_name().ok_or_else(|| io::Error::other("give a file's name"))?;
        let mut beside = std::ffi::OsString::from(".");
        beside.push(name);
        beside.push(format!(".saving-{}", crate::base::run()));
        Ok(Self(path.with_file_name(beside)))
    }
}

impl Drop for Beside {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Saves `db`, as it is at this moment, to `path`; how many bytes it became.
///
/// Whatever happens meanwhile, at `path` is the old file whole or the new one
/// whole. A program killed can leave one named `.<name>.saving-…` beside it.
pub fn save(db: &Database, path: &Path, with: Option<&Lock>, mark: Mark) -> Result<u64, Error> {
    let beside = Beside::of(path)?;
    let file = File::create(&beside.0)?;
    // A browser's page has no second hold of a file, and nothing to wait for on the disk.
    #[cfg(target_os = "wasi")]
    let (bytes, file) = (
        write(db, Box::new(io::BufWriter::new(file)), with, mark)?,
        File::options().write(true).open(&beside.0)?,
    );
    #[cfg(not(target_os = "wasi"))]
    let bytes = write(db, Box::new(io::BufWriter::new(file.try_clone()?)), with, mark)?;
    // On the disk, not only on its way there; then read back.
    file.sync_all()?;
    drop(file);
    Reader::new(File::open(&beside.0)?, &With::Lock(with))?;
    std::fs::rename(&beside.0, path)?;
    #[cfg(unix)]
    if let Some(dir) = path.parent() {
        let dir = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
        File::open(dir)?.sync_all()?;
    }
    Ok(bytes)
}

/// Puts a copy of the workbook at `from` in the place of `path`, whole or not
/// at all.
pub(crate) fn replace(from: &Path, path: &Path) -> Result<(), Error> {
    let beside = Beside::of(path)?;
    std::fs::copy(from, &beside.0)?;
    let f = File::options().write(true).open(&beside.0)?;
    f.set_modified(std::time::SystemTime::now())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&beside.0, path)?;
    Ok(())
}

/// Writes the workbook at `path`, open with `had`, sealed with `with`. When it
/// was written stays.
pub(crate) fn seal_again(path: &Path, had: Option<&Lock>, with: Option<&Lock>) -> Result<(), Error> {
    let file = File::open(path)?;
    let at = file.metadata()?.modified()?;
    let mark = mark(path)?;
    let mut reader = Reader::new(file, &With::Lock(had))?;
    if reader.lock.as_ref().map(Lock::salt) == with.map(Lock::salt) {
        return Ok(());
    }
    let mut names: Vec<(u64, String)> = reader.parts.iter().map(|(n, p)| (p.number, n.clone())).collect();
    names.sort_unstable();
    let beside = Beside::of(path)?;
    let mut to = Writer::new(io::BufWriter::new(File::create(&beside.0)?), with, mark)?;
    for (_, name) in names {
        let data = reader.part(&name)?.ok_or_else(|| damaged("a part of it"))?;
        to.part(&name, &data)?;
    }
    let f = to.end()?.0.into_inner().map_err(|e| Error::Io(e.into_error()))?;
    f.set_modified(at)?;
    f.sync_all()?;
    drop((f, reader));
    std::fs::rename(&beside.0, path)?;
    Ok(())
}

/// Fills `db`, which holds nothing yet, from the workbook at `path`. After an
/// error what is in it is of no use. With a password, what it is saved with.
pub fn load(path: &Path, password: Option<&str>, db: &Database) -> Result<Option<Lock>, Error> {
    let kv = db.kv().ok_or_else(|| Error::Engine("the workbook is closed".into()))?;
    let read = Whole::read(path, password)?;
    let lock = read.lock().cloned();
    read.fill(&kv)?;
    Ok(lock)
}

/// Refuses what [`load`] filled `db` with if it is more than a workbook's data,
/// before anybody has a session of it.
pub fn check(db: &Database) -> Result<(), crate::Fault> {
    let kv = db.kv().ok_or_else(|| Error::Engine("the workbook is closed".into()))?;
    crate::only_data::check(&kv)
}

/// A file found whole, before a database is made of it.
pub(crate) struct Whole {
    reader: Reader,
    /// Of the very file that was read.
    pub mark: Mark,
}

impl Whole {
    pub fn read(path: &Path, password: Option<&str>) -> Result<Self, Error> {
        Self::open(path, &With::Password(password))
    }

    /// With what another file of the same workbook is open with.
    pub fn with(path: &Path, lock: &Lock) -> Result<Self, Error> {
        Self::open(path, &With::Lock(Some(lock)))
    }

    fn open(path: &Path, with: &With) -> Result<Self, Error> {
        let mut file = File::open(path)?;
        let mark = begin(&mut file)?.1;
        file.rewind()?;
        Ok(Self { reader: Reader::new(file, with)?, mark })
    }

    /// What it is saved with.
    pub fn lock(&self) -> Option<&Lock> {
        self.reader.lock.as_ref()
    }

    /// Into the engine itself, where nothing runs yet.
    pub fn fill(self, kv: &Arc<dyn Kv>) -> Result<(), Error> {
        let address = Address::new(Arc::new(Mutex::new(Side::From(self.reader))));
        restore(kv, &nucleus_embedded::registry(), &address.url())
            .map_err(|e| Error::Engine(e.to_string()))?;
        Ok(())
    }
}
