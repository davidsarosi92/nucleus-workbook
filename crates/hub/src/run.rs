// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub of this computer, running. Each window is a process of its own, and
//! the service is another: whoever asks first runs the hub, and the others ask
//! it over a connection only this user can make, by a key in a file only they
//! can read.

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::{Fault, Id};

use crate::host::{Host, PORT, io as disk, secret};

/// The longest question, and the longest answer.
const LONGEST: u64 = 1 << 20;
/// After how many looks at [`IDLE`] it is looked whether a day's backup is there.
const LOOKING: u32 = 300;
/// How often it is looked whether the port still has something to be open for.
const IDLE: Duration = Duration::from_secs(2);

/// How the hub is run, in `hub.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// Its port is open.
    open: bool,
    port: u16,
    /// Where it is reached from elsewhere: names and ports.
    also: Vec<(String, u16)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { open: false, port: PORT, also: vec![] }
    }
}

impl Settings {
    fn of(root: &Path) -> Self {
        let read = std::fs::read(root.join("hub.json")).ok();
        read.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
}

/// A running one.
struct Hub {
    root: PathBuf,
    host: Host,
    settings: Mutex<Settings>,
}

/// Where the one who runs it listens, in `control.json`.
#[derive(Serialize, Deserialize)]
struct Control {
    port: u16,
    key: String,
}

/// Those of this process: one, but in tests.
static HERE: Mutex<Option<HashMap<PathBuf, Arc<Hub>>>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs the hub in `root` in this process from now on, unless another does:
/// `hub_in_use`. Again it does nothing.
pub fn run(root: &Path) -> Result<(), Fault> {
    here(root).map(drop)
}

fn here(root: &Path) -> Result<Arc<Hub>, Fault> {
    let mut all = lock(&HERE);
    let all = all.get_or_insert_default();
    if let Some(h) = all.get(root) {
        return Ok(Arc::clone(h));
    }
    let hub =
        Arc::new(Hub { root: root.into(), host: Host::at(root)?, settings: Mutex::new(Settings::of(root)) });
    let control = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(disk)?;
    let port = control.local_addr().map_err(disk)?.port();
    let mut key = [0; 32];
    getrandom::fill(&mut key).map_err(|e| e.to_string())?;
    let key = workbook_share::link::hex(&key);
    secret(&root.join("control.json"), &json!(Control { port, key: key.clone() }).to_string())
        .map_err(disk)?;
    // A port somebody else has now is told of whenever the state is asked.
    let _ = hub.settle();
    let h = Arc::clone(&hub);
    std::thread::spawn(move || {
        for s in control.incoming().flatten() {
            let (h, key) = (Arc::clone(&h), key.clone());
            std::thread::spawn(move || drop(h.serve(s, &key)));
        }
    });
    let h = Arc::clone(&hub);
    std::thread::spawn(move || {
        loop {
            h.host.back_up_today();
            for _ in 0..LOOKING {
                std::thread::sleep(IDLE);
                h.rest();
            }
        }
    });
    all.insert(root.into(), Arc::clone(&hub));
    Ok(hub)
}

impl Hub {
    /// Opens or closes the port, as it is set.
    fn settle(&self) -> Result<(), Fault> {
        let s = lock(&self.settings).clone();
        if s.open {
            self.host.open(SocketAddr::from((Ipv4Addr::UNSPECIFIED, s.port))).map(drop)
        } else {
            self.host.close();
            Ok(())
        }
    }

    /// Closes the port after the last workbook was let go.
    fn rest(&self) {
        if self.host.is_idle() {
            let new = {
                let mut s = lock(&self.settings);
                s.open = false;
                s.clone()
            };
            let _ = self.settle();
            let _ = secret(&self.root.join("hub.json"), &json!(new).to_string());
        }
    }

    fn serve(&self, s: TcpStream, key: &str) -> io::Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(10)))?;
        let mut line = String::new();
        BufReader::new((&s).take(LONGEST)).read_line(&mut line)?;
        let q: Value = serde_json::from_str(&line)?;
        let given = q["key"].as_str().unwrap_or_default();
        // Compared by their hashes, so that how long it takes tells nothing.
        if nucleus_crypto::sha256(given.as_bytes()) != nucleus_crypto::sha256(key.as_bytes()) {
            return Ok(());
        }
        let is = match self.answer(&q) {
            Ok(v) => json!({"ok": v}),
            Err(f) => json!({"error": f.code, "text": f.text}),
        };
        (&s).write_all(format!("{is}\n").as_bytes())
    }

    fn answer(&self, q: &Value) -> Result<Value, Fault> {
        let book = || q["book"].as_str().and_then(|b| b.parse::<Id>().ok()).ok_or("which workbook?");
        match q["do"].as_str().unwrap_or_default() {
            "state" => {
                let trouble = self.settle().err().map(|f| f.text);
                let s = lock(&self.settings).clone();
                let books: Vec<_> =
                    self.host.books().into_iter().map(|(id, name)| json!({"id": id, "name": name})).collect();
                Ok(json!({
                    "open": s.open, "port": self.host.open_at().map_or(s.port, |a| a.port()),
                    "also": s.also, "trouble": trouble, "books": books,
                }))
            }
            "set" => {
                let old = lock(&self.settings).clone();
                let mut new = old.clone();
                let bad = |e: serde_json::Error| Fault::from(e.to_string());
                if let Some(v) = q.get("open") {
                    new.open = serde_json::from_value(v.clone()).map_err(bad)?;
                }
                if let Some(v) = q.get("port") {
                    new.port = serde_json::from_value(v.clone()).map_err(bad)?;
                }
                if let Some(v) = q.get("also") {
                    new.also = serde_json::from_value(v.clone()).map_err(bad)?;
                }
                *lock(&self.settings) = new.clone();
                if new.port != old.port {
                    self.host.close();
                }
                if let Err(e) = self.settle() {
                    *lock(&self.settings) = old;
                    let _ = self.settle();
                    return Err(e);
                }
                secret(&self.root.join("hub.json"), &json!(new).to_string()).map_err(disk)?;
                Ok(Value::Null)
            }
            // `own`: for this very computer, which may have no network now.
            "link" => {
                let also = lock(&self.settings).also.clone();
                let mut link = self.host.to_share(&also)?;
                if q["own"] == true {
                    let port = self.host.open_at().map_or(PORT, |a| a.port());
                    link.at.insert(0, ("127.0.0.1".into(), port));
                }
                Ok(json!(link.to_string()))
            }
            "end" => {
                self.host.let_go(book()?)?;
                self.rest();
                Ok(Value::Null)
            }
            "backups" => Ok(json!(self.host.backups(book()?)?)),
            "go_back" => {
                self.host.go_back(book()?, q["day"].as_str().unwrap_or_default()).map(|()| Value::Null)
            }
            other => Err(format!("no `{other}`").into()),
        }
    }
}

/// Where the program is that starts by itself.
fn program(root: &Path) -> PathBuf {
    root.join("program").join(format!("nucleus-workbook-hub{}", std::env::consts::EXE_SUFFIX))
}

/// Puts a copy of the hub's program at `from` into its folder; says where it is.
pub fn keep_program(root: &Path, from: &Path) -> Result<PathBuf, Fault> {
    let to = program(root);
    if from == to {
        return Ok(to);
    }
    let folder = to.parent().expect("it has one");
    std::fs::create_dir_all(folder).map_err(disk)?;
    let (new, old) = (to.with_extension("new"), to.with_extension("old"));
    std::fs::copy(from, &new).map_err(disk)?;
    // One that runs cannot be written over on Windows, but it can be renamed.
    let _ = std::fs::remove_file(&old);
    if to.exists() {
        std::fs::rename(&to, &old).map_err(disk)?;
    }
    std::fs::rename(&new, &to).map_err(disk)?;
    let _ = std::fs::remove_file(&old);
    Ok(to)
}

/// After the app was updated: the hub that starts by itself, if there is one,
/// becomes that of `from`, the app's folder. True: it did.
pub fn renew(root: &Path, from: &Path) -> Result<bool, Fault> {
    let to = program(root);
    let new = from.join(to.file_name().expect("it has one"));
    if !to.exists() || !new.exists() || std::fs::read(&to).ok() == std::fs::read(&new).ok() {
        return Ok(false);
    }
    keep_program(root, &new).map(|_| true)
}

/// The codes the one who runs the hub may answer with.
fn known(code: &str) -> &'static str {
    ["port", "not_shared", "disk", "no_backup"].into_iter().find(|c| *c == code).unwrap_or("hub")
}

/// Asks the hub of `root`, whoever runs it: this process, if nobody else does.
pub fn ask(root: &Path, q: &Value) -> Result<Value, Fault> {
    let mut last = Fault::new("hub_in_use", "another program is this hub, and does not answer".into());
    // It may be starting, or ending, just now.
    for _ in 0..60 {
        match here(root) {
            Ok(h) => return h.answer(q),
            Err(f) if f.code == "hub_in_use" => {}
            Err(f) => return Err(f),
        }
        match elsewhere(root, q) {
            Ok(is) => {
                return match is["error"].as_str() {
                    Some(code) => {
                        Err(Fault::new(known(code), is["text"].as_str().unwrap_or_default().into()))
                    }
                    None => Ok(is["ok"].clone()),
                };
            }
            Err(e) => last.text = e.to_string(),
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err(last)
}

fn elsewhere(root: &Path, q: &Value) -> io::Result<Value> {
    let c: Control = serde_json::from_slice(&std::fs::read(root.join("control.json"))?)?;
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, c.port));
    let s = TcpStream::connect_timeout(&at, Duration::from_secs(2))?;
    let mut q = q.clone();
    q["key"] = json!(c.key);
    (&s).write_all(format!("{q}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new((&s).take(LONGEST)).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

/// Whether there is a hub in `root` whose port is to be open.
pub fn wanted(root: &Path) -> bool {
    root.join("identity.json").exists() && Settings::of(root).open
}
