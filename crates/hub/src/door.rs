// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The open port, while a workbook is shared, and nothing after it. One port
//! is for all of the hub's workbooks: a connection first says which it is for.
//!
//! nucleus's own `serve` offers TLS but takes who does not ask for it, and does
//! not end. Here a connection that does not go on with TLS is dropped, and
//! [`Door::close`] closes the port and every session.

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use nucleus_kv::{Kv, TxnOptions};
use nucleus_server::{Authenticator, Config};
use nucleus_tls::ServerTls;
use serde_json::{Value, json};
use workbook_share::reach::{HELLO, JOIN};

use crate::Identity;

/// How long a connection may take to say who it is.
const LOGIN: Duration = Duration::from_secs(10);
/// How long closing waits for the sessions to end.
const LEAVING: Duration = Duration::from_secs(2);
/// How often a waiting session is asked whether its device is still there;
/// the second time it is not, the session ends.
const THERE: Duration = Duration::from_millis(200);
/// Sessions at once: two for each device.
const SESSIONS: usize = 200;

/// The longest thing one that joins may say.
const LONGEST: usize = 4 << 10;

/// The workbooks behind a door.
pub trait Rooms: Send + Sync {
    /// The one called so, if it is shared.
    fn room(&self, name: &str) -> Option<Arc<dyn Kv>>;
    /// Answers one that has an invitation: who it is, and with what key.
    fn join(&self, ask: &Value) -> Value;
}

/// Devices alone, by the certificates the hub signed: no password opens it,
/// and no administrator comes in from the network.
#[derive(Debug)]
struct Devices;

impl Authenticator for Devices {
    fn describe(&self) -> String {
        "devices by their certificates".into()
    }
    // (`false` would let everyone in without one.)
    fn wants_password(&self) -> bool {
        true
    }
    fn accepts(&self, _: &dyn Kv, _: &str, _: &str) -> nucleus_sql::Result<bool> {
        Ok(false)
    }
    fn accepts_certificate(&self, kv: &dyn Kv, user: &str) -> nucleus_sql::Result<bool> {
        let txn = kv.begin(TxnOptions::read_only())?;
        let role = nucleus_sql::roles::get(&*txn, user)?;
        Ok(role.is_some_and(|r| r.login && !r.superuser && !r.createrole && !r.replication))
    }
}

type Sessions = BTreeMap<u32, (TcpStream, JoinHandle<()>)>;

#[derive(Default)]
struct Inside {
    closing: AtomicBool,
    sessions: Mutex<Sessions>,
}

impl Inside {
    fn sessions(&self) -> MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A session's place in [`Inside`]: given up however it ends, and the last
/// handle to its connection with it, or the device would not see the end.
struct Place(Arc<Inside>, u32);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.sessions().remove(&self.1);
    }
}

/// The hub's open port. Dropped, it is closed.
pub struct Door {
    at: SocketAddr,
    inside: Arc<Inside>,
    listening: Option<JoinHandle<()>>,
}

impl Door {
    /// Lets the devices of `identity` in to their `rooms`, at `at` (port 0: any free one).
    pub fn open(rooms: Arc<dyn Rooms>, identity: &Identity, at: SocketAddr) -> io::Result<Self> {
        let (certificate, key) = identity.pem();
        let tls = ServerTls::from_pem(certificate.as_bytes(), key.as_bytes())?
            .accepting_client_certificates(certificate.as_bytes())?;
        let config = Config {
            auth: Arc::new(Devices),
            max_connections: Some(SESSIONS),
            login_timeout: Some(LOGIN),
            client_check: Some(THERE),
            ..Config::default().with_registry(nucleus_embedded::registry()).with_tls(Arc::new(tls))
        };
        let behind = Arc::new(Behind { rooms, config });
        let listener = TcpListener::bind(at)?;
        let at = listener.local_addr()?;
        let inside = Arc::new(Inside::default());
        let of = Arc::clone(&inside);
        let listening = std::thread::Builder::new()
            .name("workbook hub".into())
            .spawn(move || listen(&listener, &behind, &of))?;
        Ok(Self { at, inside, listening: Some(listening) })
    }

    /// Where it is open.
    pub fn at(&self) -> SocketAddr {
        self.at
    }

    /// Closes the port and ends the sessions; the devices go on alone.
    pub fn close(mut self) {
        self.shut();
    }

    fn shut(&mut self) {
        let Some(listening) = self.listening.take() else { return };
        self.inside.closing.store(true, Ordering::SeqCst);
        // Wakes it: it looks at `closing` after each connection.
        let mut here = self.at;
        if here.ip().is_unspecified() {
            here.set_ip(match here.ip() {
                IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
                IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
            });
        }
        if TcpStream::connect_timeout(&here, Duration::from_secs(5)).is_ok() {
            let _ = listening.join();
        }
        let sessions = std::mem::take(&mut *self.inside.sessions());
        for (stream, _) in sessions.values() {
            // (`shutdown` alone leaves a read that waits waiting on Windows.)
            let _ = nucleus_platform::net::shutdown_waking(stream);
        }
        // One that waits in `SYNC` sees it within two looks (`THERE`).
        let start = Instant::now();
        while start.elapsed() < LEAVING && sessions.values().any(|(_, s)| !s.is_finished()) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        self.shut();
    }
}

/// What is behind a door.
struct Behind {
    rooms: Arc<dyn Rooms>,
    config: Config,
}

fn listen(listener: &TcpListener, behind: &Arc<Behind>, inside: &Arc<Inside>) {
    for id in 1.. {
        let stream = listener.accept();
        if inside.closing.load(Ordering::SeqCst) {
            return;
        }
        let Ok((stream, _)) = stream else {
            // Out of descriptors, say: not in a hurry.
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Ok(handle) = stream.try_clone() else { continue };
        let behind = Arc::clone(behind);
        // Held until it has its place: the session gives it up under the same lock.
        let mut sessions = inside.sessions();
        // Those not logged in count as well, or they could take every thread.
        if sessions.len() >= SESSIONS {
            continue;
        }
        let of = Arc::clone(inside);
        let session = nucleus_platform::session_thread(format!("workbook device {id}")).spawn(move || {
            let _place = Place(of, id);
            let _ = serve(stream, &behind, id);
        });
        if let Ok(session) = session {
            sessions.insert(id, (handle, session));
        }
    }
}

/// What a connection says before its TLS, a byte at a time, as the rest is not
/// for us to read.
fn hello(mut stream: &TcpStream) -> io::Result<Option<String>> {
    let (mut said, mut byte) = (Vec::new(), [0]);
    while said.len() < 64 {
        if stream.read(&mut byte)? == 0 {
            return Ok(None);
        }
        if byte[0] == b'\n' {
            let said = String::from_utf8(said).ok();
            return Ok(said.and_then(|s| s.strip_prefix(HELLO).map(str::to_owned)));
        }
        said.push(byte[0]);
        // Another protocol is not waited for.
        if !HELLO.as_bytes().starts_with(&said[..said.len().min(HELLO.len())]) {
            return Ok(None);
        }
    }
    Ok(None)
}

fn serve(stream: TcpStream, behind: &Behind, id: u32) -> io::Result<()> {
    const TLS_HANDSHAKE: u8 = 0x16;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(LOGIN))?;
    let Some(to) = hello(&stream)? else { return Ok(()) };
    let mut first = [0];
    if stream.peek(&mut first)? == 0 || first[0] != TLS_HANDSHAKE {
        return Ok(());
    }
    if to == JOIN {
        return join(stream, behind);
    }
    // One that is not there is not told apart from a door that is closed.
    let Some(kv) = behind.rooms.room(&to) else { return Ok(()) };
    stream.set_read_timeout(None)?;
    nucleus_server::handle_native(stream, kv, &behind.config, id)
}

/// One question, one answer, a line each.
fn join(stream: TcpStream, behind: &Behind) -> io::Result<()> {
    stream.set_write_timeout(Some(LOGIN))?;
    let tls = behind.config.tls.as_ref().ok_or(io::ErrorKind::Unsupported)?;
    let mut s = tls.accept(stream)?.stream;
    let (mut line, mut byte) = (Vec::new(), [0]);
    while s.read(&mut byte)? == 1 && byte[0] != b'\n' {
        line.push(byte[0]);
        if line.len() > LONGEST {
            return Ok(());
        }
    }
    let answer = serde_json::from_slice(&line).map_or(json!({"error": "unknown"}), |q| behind.rooms.join(&q));
    s.write_all(format!("{answer}\n").as_bytes())?;
    s.flush()
}
