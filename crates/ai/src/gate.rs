// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The gate: an MCP server on this computer alone, open while the program is
//! and only if the user let assistants to a workbook. How it speaks HTTP and
//! the protocol comes from our nucleus workbench 0.8.0, `wb-core/src/gate.rs`.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::{Open, Paper};

use crate::propose::Proposals;
use crate::tools::{self, Told};

/// Where it listens, if that is free. The workbench's is 20440.
const PORT: u16 = 20450;
/// The revision without a handshake, and those with one, the newest first.
const MODERN: &[&str] = &["2026-07-28"];
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26"];
const META: &str = "io.modelcontextprotocol/";

const HEAD: usize = 16 << 10;
const BODY: usize = 4 << 20;
const CLIENTS: usize = 32;
/// Deeds kept.
const RECENT: usize = 500;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// What every window of the program keeps in common, in `kept.json`.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    token: String,
    /// The files assistants may read, wherever they are open.
    files: Vec<PathBuf>,
}

/// Something an assistant did.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Deed {
    /// Milliseconds since 1970.
    pub at: u64,
    /// The assistant, as it calls itself.
    pub agent: String,
    /// The workbook's name.
    pub book: String,
    /// What it used.
    pub tool: String,
    /// Which sheet, which columns, by what formula.
    pub asked: String,
    /// Of sheets, rows, groups: whatever it was given.
    pub count: usize,
    /// Why it was given nothing.
    pub why: String,
    /// Whether it was given anything.
    pub ok: bool,
}

/// The gate of one window's process. Each has a door of its own, by which the
/// others ask it; one of them, whichever was first, has the one assistants
/// come to, and hands on what is about a workbook of another.
struct Inner {
    books: Arc<Open>,
    proposals: Arc<Proposals>,
    folder: PathBuf,
    /// Open workbooks let in without a file.
    numbers: Mutex<HashSet<u64>>,
    doors: Mutex<Doors>,
    clients: AtomicUsize,
}

#[derive(Default)]
struct Doors {
    own: Option<Door>,
    front: Option<Door>,
    /// Sees to it that there is a front one, when another process ends too.
    keeper: bool,
    ended: bool,
}

struct Door {
    port: u16,
    closed: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// Locked as long as it is open: a port written down by a program that was
    /// killed is not asked.
    held: File,
    file: PathBuf,
}

/// It, shut until somebody is let.
pub struct Gate(Arc<Inner>);

fn random() -> Result<String, String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}

/// Written so that only this user can read it.
pub(crate) fn private(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension(format!("{}.new", std::process::id()));
    let _ = std::fs::remove_file(&new);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(&new)?.write_all(text.as_bytes())?;
    std::fs::rename(&new, path)
}

fn kept(folder: &Path) -> Kept {
    let read = std::fs::read(folder.join("kept.json")).ok();
    read.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The lock of a door; none if somebody else has it.
fn hold(file: &Path) -> Option<File> {
    let f =
        File::options().create(true).truncate(false).write(true).open(file.with_extension("lock")).ok()?;
    f.try_lock().ok()?;
    Some(f)
}

/// The port of a door that is open.
fn port_of(file: &Path) -> Option<u16> {
    if hold(file).is_some() {
        return None;
    }
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// The port and the key by which assistants come in, if any process has let
/// one; `data` is the program's.
pub fn front(data: &Path) -> Option<(u16, String)> {
    let folder = data.join("agents");
    Some((port_of(&folder.join("front.json"))?, kept(&folder).token))
}

impl Gate {
    /// Of the workbooks open; what it keeps is within `data`.
    pub fn new(books: Arc<Open>, data: &Path) -> Self {
        Self(Arc::new(Inner {
            books,
            proposals: Arc::default(),
            folder: data.join("agents"),
            numbers: Mutex::default(),
            doors: Mutex::default(),
            clients: AtomicUsize::new(0),
        }))
    }

    /// Opens it if anything is let, shuts it if nothing is.
    pub fn tend(&self) -> Result<(), String> {
        self.0.tend()?;
        let mut d = lock(&self.0.doors);
        if d.own.is_some() && !d.keeper {
            d.keeper = true;
            let inner = Arc::downgrade(&self.0);
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    let Some(inner) = inner.upgrade() else { return };
                    let _ = inner.tend();
                    let mut d = lock(&inner.doors);
                    if d.own.is_none() {
                        d.keeper = false;
                        return;
                    }
                }
            });
        }
        Ok(())
    }

    /// Lets assistants to an open workbook, or not any more. One with a file
    /// is let again when that is opened.
    pub fn allow(&self, book: u64, paper: &Paper, yes: bool) -> Result<(), String> {
        let inner = &self.0;
        {
            let mut numbers = lock(&inner.numbers);
            if yes {
                numbers.insert(book)
            } else {
                numbers.remove(&book)
            };
        }
        if let Some(p) = paper.path() {
            inner.keep(|k| {
                k.files.retain(|f| *f != p);
                if yes {
                    k.files.push(p);
                }
            })?;
        }
        self.tend()
    }

    /// Whether assistants may read it.
    pub fn is_allowed(&self, book: u64, paper: &Paper) -> bool {
        self.0.is_allowed(book, paper)
    }

    /// The program ends.
    pub fn end(&self) {
        let mut d = lock(&self.0.doors);
        d.ended = true;
        let doors = (d.front.take(), d.own.take());
        drop(d);
        drop(doors);
    }

    /// A new key: assistants that have the old one are out.
    pub fn renew(&self) -> Result<(), String> {
        let new = random()?;
        self.0.keep(|k| k.token = new)
    }

    /// The port and the key assistants come in by, whichever process has it.
    pub fn way(&self) -> Option<(u16, String)> {
        let port = lock(&self.0.doors).front.as_ref().map(|d| d.port);
        let port = port.or_else(|| port_of(&self.0.folder.join("front.json")))?;
        Some((port, kept(&self.0.folder).token))
    }

    /// Writes down what one did, in the program too.
    pub(crate) fn write(&self, who: &str, tool: &str, told: Told, ok: bool) {
        let _ = std::fs::create_dir_all(&self.0.folder);
        self.0.write(who, tool, told, ok);
    }

    /// What assistants proposed.
    pub fn proposals(&self) -> Arc<Proposals> {
        Arc::clone(&self.0.proposals)
    }

    /// What assistants did, the last first.
    pub fn recent(&self) -> Vec<Deed> {
        let log = std::fs::read(self.0.folder.join("log")).unwrap_or_default();
        log.split(|b| *b == b'\n').rev().filter_map(|l| serde_json::from_slice(l).ok()).take(RECENT).collect()
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
        self.closed.store(true, Ordering::Relaxed);
        // Wakes the thread that waits for clients; its port is free when it is gone.
        let woken = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).is_ok();
        if let Some(t) = self.thread.take().filter(|_| woken) {
            let _ = t.join();
        }
        let _ = self.held.unlock();
    }
}

struct Http {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

struct Refusal(u16, &'static str);

fn read_http(s: &mut TcpStream, allowed: &dyn Fn(&Http) -> Result<(), Refusal>) -> Result<Http, Refusal> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > HEAD {
            return Err(Refusal(431, "the head is too long"));
        }
        match s.read(&mut chunk) {
            Ok(n) if n > 0 => buf.extend_from_slice(&chunk[..n]),
            _ => return Err(Refusal(400, "no whole request came")),
        }
    };
    let bad = || Refusal(400, "not an HTTP request");
    let head = std::str::from_utf8(&buf[..end]).map_err(|_| bad())?;
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split(' ');
    let (method, path) = (first.next().unwrap_or(""), first.next().ok_or_else(bad)?);
    let mut headers = HashMap::new();
    for l in lines {
        let (k, v) = l.split_once(':').ok_or_else(bad)?;
        // Twice the same is a way to be read in two ways.
        if headers.insert(k.to_ascii_lowercase(), v.trim().to_string()).is_some()
            && ["host", "origin", "authorization", "content-length"].contains(&&*k.to_ascii_lowercase())
        {
            return Err(bad());
        }
    }
    let mut h = Http { method: method.into(), path: path.into(), headers, body: buf.split_off(end + 4) };
    allowed(&h)?;
    if h.headers.contains_key("transfer-encoding") {
        return Err(Refusal(411, "say the content's length"));
    }
    let length: usize = h
        .headers
        .get("content-length")
        .and_then(|l| l.parse().ok())
        .ok_or(Refusal(411, "say the content's length"))?;
    if length > BODY {
        return Err(Refusal(413, "too long"));
    }
    if h.headers.get("expect").is_some_and(|e| e.eq_ignore_ascii_case("100-continue")) {
        let _ = s.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
    }
    while h.body.len() < length {
        match s.read(&mut chunk) {
            Ok(n) if n > 0 => h.body.extend_from_slice(&chunk[..n]),
            _ => return Err(Refusal(400, "the content broke off")),
        }
    }
    h.body.truncate(length);
    Ok(h)
}

fn reply(s: &mut TcpStream, code: u16, extra: &str, body: &str) {
    let word = match code {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let kind = if body.is_empty() { "" } else { "Content-Type: application/json\r\n" };
    let _ = s.write_all(
        format!(
            "HTTP/1.1 {code} {word}\r\n{kind}{extra}Content-Length: {}\r\nCache-Control: no-store\r\n\
             Connection: close\r\n\r\n{body}",
            body.len()
        )
        .as_bytes(),
    );
}

/// In a time that does not tell how much of it was right.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (a, b)| d | (a ^ b)) == 0
}

fn error(id: &Value, code: i64, message: &str, data: Value) -> Value {
    let mut e = json!({"code": code, "message": message});
    if !data.is_null() {
        e["data"] = data;
    }
    json!({"jsonrpc": "2.0", "id": id, "error": e})
}

/// An agent's name as it is shown: short, on one line.
fn plain(name: &str) -> String {
    let s: String = name.chars().filter(|c| !c.is_control()).take(40).collect();
    if s.trim().is_empty() { "An agent".into() } else { s.trim().into() }
}

/// A client's name travels in its session's id: the gate keeps no sessions.
fn session_of(name: &str) -> String {
    name.bytes().map(|b| format!("{b:02x}")).collect()
}

fn named(session: &str) -> Option<String> {
    let bytes: Option<Vec<u8>> = (0..session.len())
        .step_by(2)
        .map(|i| session.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()))
        .collect();
    bytes.and_then(|b| String::from_utf8(b).ok())
}

impl Inner {
    /// Changes what is kept in common.
    fn keep(&self, f: impl FnOnce(&mut Kept)) -> Result<(), String> {
        std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let mut k = kept(&self.folder);
        f(&mut k);
        let path = self.folder.join("kept.json");
        private(&path, &json!(k).to_string()).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn tend(self: &Arc<Self>) -> Result<(), String> {
        let wanted = !kept(&self.folder).files.is_empty() || !self.allowed().is_empty();
        let mut d = lock(&self.doors);
        if !wanted {
            let doors = (d.front.take(), d.own.take());
            drop(d);
            drop(doors);
            return Ok(());
        }
        if d.ended {
            return Ok(());
        }
        if kept(&self.folder).token.len() != 64 {
            let new = random()?;
            self.keep(|k| k.token = new)?;
        }
        if d.own.is_none() {
            d.own = self.door(&format!("{}.json", std::process::id()), 0)?;
        }
        if d.front.is_none() {
            d.front = self.door("front.json", PORT)?;
        }
        Ok(())
    }

    /// Opens a door; none if another process has it.
    fn door(self: &Arc<Self>, name: &str, port: u16) -> Result<Option<Door>, String> {
        let file = self.folder.join(name);
        let Some(held) = hold(&file) else { return Ok(None) };
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .or_else(|_| TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))
            .map_err(|e| format!("no port on this computer: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let (own, closed) = (Arc::clone(self), Arc::new(AtomicBool::new(false)));
        let is = Arc::clone(&closed);
        let thread = std::thread::Builder::new()
            .name("assistants".into())
            .spawn(move || own.accept(&listener, &is))
            .map_err(|e| e.to_string())?;
        let door = Door { port, closed, thread: Some(thread), held, file };
        private(&door.file, &port.to_string()).map_err(|e| e.to_string())?;
        Ok(Some(door))
    }

    /// The ports of the other processes' own doors.
    fn others(&self) -> Vec<u16> {
        let own = format!("{}.json", std::process::id());
        let all = std::fs::read_dir(&self.folder).into_iter().flatten().flatten().map(|e| e.path());
        let named = |p: &PathBuf| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            name.ends_with(".json") && name.as_bytes()[0].is_ascii_digit() && name != own
        };
        let mut out = vec![];
        for p in all.filter(named) {
            match port_of(&p) {
                Some(port) => out.push(port),
                // It was killed.
                None => {
                    let _ = std::fs::remove_file(&p);
                    let _ = std::fs::remove_file(p.with_extension("lock"));
                }
            }
        }
        out
    }

    /// Asks another process of the program.
    fn ask(&self, port: u16, q: &Value) -> Option<Value> {
        let body = q.to_string();
        let token = kept(&self.folder).token;
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).ok()?;
        s.set_read_timeout(Some(Duration::from_secs(60))).ok()?;
        write!(
            s,
            "POST /own HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {token}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .ok()?;
        let mut out = vec![];
        s.read_to_end(&mut out).ok()?;
        let at = out.windows(4).position(|w| w == b"\r\n\r\n")?;
        serde_json::from_slice(&out[at + 4..]).ok()
    }

    fn accept(self: Arc<Self>, listener: &TcpListener, closed: &AtomicBool) {
        for s in listener.incoming() {
            if closed.load(Ordering::Relaxed) {
                return;
            }
            let Ok(mut s) = s else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
            let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
            if self.clients.fetch_add(1, Ordering::Relaxed) >= CLIENTS {
                self.clients.fetch_sub(1, Ordering::Relaxed);
                reply(&mut s, 503, "", "");
                continue;
            }
            let own = Arc::clone(&self);
            std::thread::spawn(move || {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| own.serve(&mut s)));
                own.clients.fetch_sub(1, Ordering::Relaxed);
                if r.is_err() {
                    reply(&mut s, 500, "", "");
                }
            });
        }
    }

    fn serve(&self, s: &mut TcpStream) {
        // Before a word of the content is read.
        let allowed = |h: &Http| {
            let host = h.headers.get("host").map_or("", |h| h.rsplit_once(':').map_or(&**h, |(h, _)| h));
            // A page in a browser, or a name made to lead here.
            if h.headers.contains_key("origin") || !["127.0.0.1", "localhost"].contains(&host) {
                return Err(Refusal(403, "only for programs on this computer"));
            }
            let key = h.headers.get("authorization").and_then(|a| {
                let (how, key) = a.split_once(' ')?;
                how.eq_ignore_ascii_case("bearer").then_some(key.trim())
            });
            if !same(key.unwrap_or(""), &kept(&self.folder).token) {
                return Err(Refusal(401, "the workbook program's key is needed: see its menu, Assistants"));
            }
            if h.path != "/mcp" && h.path != "/own" {
                return Err(Refusal(404, "it is at /mcp"));
            }
            if h.method != "POST" {
                return Err(Refusal(405, "only POST"));
            }
            Ok(())
        };
        let h = match read_http(s, &allowed) {
            Ok(h) => h,
            Err(Refusal(code, why)) => {
                let extra = match code {
                    401 => "WWW-Authenticate: Bearer\r\n",
                    405 => "Allow: POST\r\n",
                    _ => "",
                };
                return reply(s, code, extra, &json!({"error": why}).to_string());
            }
        };
        if h.path == "/own" {
            let q: Value = serde_json::from_slice(&h.body).unwrap_or_default();
            let a = if q["tool"].is_null() {
                json!(tools::books(&self.allowed()))
            } else {
                match self.do_it(
                    q["who"].as_str().unwrap_or(""),
                    q["tool"].as_str().unwrap_or(""),
                    &q["with"],
                ) {
                    Ok(t) => json!({"ok": t}),
                    Err(e) => json!({"error": e}),
                }
            };
            return reply(s, 200, "", &a.to_string());
        }
        let (code, extra, body) = self.rpc(&h);
        reply(s, code, &extra, &if body.is_null() { String::new() } else { body.to_string() });
    }

    fn rpc(&self, h: &Http) -> (u16, String, Value) {
        let no = |code, e| (code, String::new(), e);
        let Ok(q) = serde_json::from_slice::<Value>(&h.body) else {
            return no(400, error(&Value::Null, -32700, "not JSON", Value::Null));
        };
        let Some(method) = q["method"].as_str().filter(|_| q["jsonrpc"] == "2.0") else {
            // An answer to something never asked.
            if q.get("result").or(q.get("error")).is_some() {
                return no(202, Value::Null);
            }
            return no(400, error(&Value::Null, -32600, "one JSON-RPC request at a time", Value::Null));
        };
        let Some(id) = q.get("id").filter(|i| !i.is_null()) else { return no(202, Value::Null) };
        let header = |k: &str| h.headers.get(k).map(String::as_str);
        let meta = &q["params"]["_meta"];
        let asked = meta[format!("{META}protocolVersion")].as_str();
        let said = header("mcp-protocol-version");
        let modern = asked.is_some() || said.is_some_and(|v| MODERN.contains(&v));
        let supported: Vec<_> = MODERN.iter().chain(LEGACY).collect();
        let unknown = |v: &str| {
            let data = json!({"supported": supported, "requested": v});
            no(400, error(id, -32022, "Unsupported protocol version", data))
        };
        let name = q["params"]["name"].as_str();
        if modern {
            let v = asked.unwrap_or("");
            if asked.is_some() && !MODERN.contains(&v) {
                return unknown(v);
            }
            let mismatch = |k: &str, has: Option<&str>, wants: &str| {
                let m = format!("Header mismatch: {k} is {has:?}, the content says {wants:?}");
                no(400, error(id, -32020, &m, Value::Null))
            };
            if said != asked {
                return mismatch("MCP-Protocol-Version", said, v);
            }
            if header("mcp-method") != Some(method) {
                return mismatch("Mcp-Method", header("mcp-method"), method);
            }
            if method == "tools/call" && header("mcp-name") != name {
                return mismatch("Mcp-Name", header("mcp-name"), name.unwrap_or(""));
            }
        } else if let Some(v) = said.filter(|v| !LEGACY.contains(v) && method != "initialize") {
            return unknown(v);
        }
        let info = json!({"name": "nucleus-workbook", "title": "Nucleus Workbook", "version": env!("CARGO_PKG_VERSION")});
        let mut extra = String::new();
        let mut r = match method {
            "initialize" if !modern => {
                let v = q["params"]["protocolVersion"].as_str().unwrap_or("");
                let v = LEGACY.iter().find(|l| **l == v).unwrap_or(&LEGACY[0]);
                let who = plain(q["params"]["clientInfo"]["name"].as_str().unwrap_or(""));
                extra = format!("Mcp-Session-Id: {}\r\n", session_of(&who));
                json!({"protocolVersion": v, "capabilities": {"tools": {}}, "serverInfo": info,
                    "instructions": tools::INSTRUCTIONS})
            }
            "ping" if !modern => json!({}),
            "server/discover" if modern => {
                json!({"supportedVersions": supported, "capabilities": {"tools": {}},
                "_meta": {format!("{META}serverInfo"): info}, "instructions": tools::INSTRUCTIONS,
                "ttlMs": 3_600_000, "cacheScope": "private"})
            }
            "tools/list" => {
                let mut r = json!({"tools": tools::all()});
                if modern {
                    r["ttlMs"] = 3_600_000.into();
                    r["cacheScope"] = "private".into();
                }
                r
            }
            "tools/call" => {
                let who = if modern {
                    meta[format!("{META}clientInfo")]["name"].as_str().map(str::to_string)
                } else {
                    header("mcp-session-id").and_then(named)
                };
                let who = plain(&who.unwrap_or_default());
                let name = name.unwrap_or("");
                if !tools::all().as_array().is_some_and(|t| t.iter().any(|t| t["name"] == name)) {
                    return no(200, error(id, -32602, &format!("Unknown tool: {name}"), Value::Null));
                }
                let (text, bad) = match self.call(&who, name, &q["params"]["arguments"]) {
                    Ok(t) => (t, false),
                    Err(e) => (e, true),
                };
                json!({"content": [{"type": "text", "text": text}], "isError": bad})
            }
            _ => {
                let code = if modern { 404 } else { 200 };
                return no(code, error(id, -32601, &format!("Method not found: {method}"), Value::Null));
            }
        };
        if modern {
            r["resultType"] = "complete".into();
        }
        (200, extra, json!({"jsonrpc": "2.0", "id": id, "result": r}))
    }

    /// Writes down what an assistant did. Of a workbook with a password it is
    /// not told what was asked: the file is not sealed.
    fn note(&self, mut deed: Deed, secret: bool) {
        if secret {
            deed.asked.clear();
        }
        let path = self.folder.join("log");
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        let from = old.lines().count().saturating_sub(RECENT - 1);
        let mut all: String = old.lines().skip(from).flat_map(|l| [l, "\n"]).collect();
        all += &json!(deed).to_string();
        all.push('\n');
        // An assistant is answered all the same.
        let _ = private(&path, &all);
    }

    fn is_allowed(&self, book: u64, paper: &Paper) -> bool {
        lock(&self.numbers).contains(&book)
            || paper.path().is_some_and(|p| kept(&self.folder).files.contains(&p))
    }

    /// The workbooks let that are open here, by number.
    fn allowed(&self) -> Vec<(u64, Arc<Paper>)> {
        self.books.all().into_iter().filter(|(n, p)| self.is_allowed(*n, p)).collect()
    }

    /// Answers a tool, or has the process answer whose workbook it is about.
    fn call(&self, who: &str, tool: &str, a: &Value) -> Result<String, String> {
        if tool == "list_functions" {
            return self.do_it(who, tool, a);
        }
        let mut all = vec![(None, tools::books(&self.allowed()))];
        for port in self.others() {
            if let Some(books) = self.ask(port, &json!({})).and_then(|v| serde_json::from_value(v).ok()) {
                all.push((Some(port), books));
            }
        }
        if tool == "list_workbooks" {
            let books: Vec<tools::Book> = all.into_iter().flat_map(|b| b.1).collect();
            self.write(who, tool, Told { count: books.len(), ..Told::default() }, true);
            return Ok(json!({"workbooks": books}).to_string());
        }
        let each = || all.iter().flat_map(|(port, books)| books.iter().map(move |b| (*port, b)));
        let is = match &a["workbook"] {
            Value::Null if each().count() == 1 => each().next(),
            Value::Null => {
                let why =
                    if each().count() == 0 { tools::NONE } else { "Say which workbook: list_workbooks." };
                return Err(why.into());
            }
            v => {
                let v = v.as_str().unwrap_or_default();
                each()
                    .find(|b| b.1.id == v)
                    .or_else(|| each().find(|b| b.1.name.to_lowercase() == v.to_lowercase()))
            }
        };
        let Some((port, book)) = is else {
            let told = Told { why: tools::NONE.into(), ..Told::default() };
            self.write(who, tool, told, false);
            return Err(tools::NONE.into());
        };
        let mut with = a.clone();
        if with.is_null() {
            with = json!({});
        }
        with["workbook"] = json!(book.id);
        let Some(port) = port else { return self.do_it(who, tool, &with) };
        let v = self.ask(port, &json!({"who": who, "tool": tool, "with": with})).ok_or(tools::NONE)?;
        v["ok"].as_str().map(String::from).ok_or_else(|| v["error"].as_str().unwrap_or(tools::NONE).into())
    }

    fn do_it(&self, who: &str, tool: &str, a: &Value) -> Result<String, String> {
        let (answer, mut told) = tools::call(&self.allowed(), &self.proposals, who, tool, a);
        if let Err(why) = &answer {
            told.why.clone_from(why);
        }
        self.write(who, tool, told, answer.is_ok());
        answer
    }

    fn write(&self, who: &str, tool: &str, told: Told, ok: bool) {
        let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let deed = Deed {
            at,
            agent: who.into(),
            book: told.book,
            tool: tool.into(),
            asked: told.asked,
            count: told.count,
            why: told.why,
            ok,
        };
        self.note(deed, told.secret);
    }
}
