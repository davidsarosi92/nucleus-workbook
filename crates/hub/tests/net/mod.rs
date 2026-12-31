// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A hub behind its door, and a network that can be made bad.
#![allow(dead_code)]

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::Duration;

use nucleus_client::Client;
use nucleus_embedded::{Database, MEMORY};
use nucleus_kv::Kv;
use serde_json::Value;
use workbook_hub::{Door, Identity, Rooms};
use workbook_share::reach::Way;

use crate::world::{Dice, make_hub, open, run};

pub const ANY: &str = "127.0.0.1:0";
pub const SILENCE: Duration = Duration::from_secs(5);

/// The one workbook of these tests.
pub const BOOK: &str = "book";

pub struct One(Arc<dyn Kv>);

impl Rooms for One {
    fn room(&self, name: &str) -> Option<Arc<dyn Kv>> {
        (name == BOOK).then(|| Arc::clone(&self.0))
    }
    fn join(&self, _: &Value) -> Value {
        Value::Null
    }
    fn bring(
        &self,
        _: &Value,
        _: &mut dyn FnMut() -> std::io::Result<()>,
        _: &mut dyn std::io::Read,
    ) -> Value {
        Value::Null
    }
    fn manage(&self, _: &str, _: &str, _: &Value) -> Value {
        Value::Null
    }
}

pub fn rooms(db: &Database) -> Arc<dyn Rooms> {
    Arc::new(One(db.kv().unwrap()))
}

pub struct Hub {
    pub db: Database,
    pub admin: Client,
    pub identity: Identity,
}

impl Hub {
    pub fn new() -> Self {
        let db = Database::open(MEMORY, "history=1h").unwrap();
        let mut admin = open(&db);
        make_hub(&mut admin);
        run(&mut admin, "CREATE ROLE editors");
        run(&mut admin, "GRANT SELECT, INSERT, UPDATE, DELETE ON s, wb_lost, log TO editors");
        run(&mut admin, "GRANT USAGE ON SEQUENCE log_n_seq TO editors");
        Self { db, admin, identity: Identity::new().unwrap() }
    }

    pub fn door(&self) -> Door {
        Door::open(rooms(&self.db), &self.identity, ANY.parse().unwrap()).unwrap()
    }

    /// Lets a device in, which comes by `at`.
    pub fn invite(&mut self, device: &str, at: SocketAddr) -> Way {
        run(&mut self.admin, &format!("CREATE ROLE {device} LOGIN IN ROLE editors"));
        let signed = self.identity.sign(device).unwrap();
        Way {
            at: vec![(at.ip().to_string(), at.port())],
            book: BOOK.into(),
            fingerprint: self.identity.fingerprint(),
            device: device.into(),
            certificate: signed.certificate,
            key: signed.key,
        }
    }
}

pub const GOOD: u8 = 0;
/// Each connection breaks after some bytes, and is slow.
pub const BREAKS: u8 = 1;
/// Nothing comes through any more, and nobody says so.
pub const SILENT: u8 = 2;

/// A network between the devices and `to`.
pub struct Network {
    pub at: SocketAddr,
    pub is: Arc<AtomicU8>,
    pub broken: Arc<AtomicUsize>,
}

pub fn network(to: SocketAddr, seed: u64) -> Network {
    let listener = TcpListener::bind(ANY).unwrap();
    let net = Network { at: listener.local_addr().unwrap(), is: Arc::default(), broken: Arc::default() };
    let (is, broken) = (Arc::clone(&net.is), Arc::clone(&net.broken));
    std::thread::spawn(move || {
        let mut dice = Dice(seed);
        for near in listener.incoming() {
            let near = near.unwrap();
            let Ok(far) = TcpStream::connect(to) else { continue };
            // Within the handshake, a request, an answer: small numbers and large.
            let most = 1 << (6 + dice.below(12));
            for (mut from, mut to) in [
                (near.try_clone().unwrap(), far.try_clone().unwrap()),
                (far.try_clone().unwrap(), near.try_clone().unwrap()),
            ] {
                let mut left = 1 + dice.below(most);
                let late = Duration::from_millis(dice.below(4) as u64);
                let (is, broken) = (Arc::clone(&is), Arc::clone(&broken));
                std::thread::spawn(move || {
                    let mut buf = [0; 4096];
                    while let Ok(n @ 1..) = from.read(&mut buf) {
                        match is.load(Ordering::SeqCst) {
                            SILENT => continue,
                            BREAKS => {
                                std::thread::sleep(late);
                                if n > left {
                                    // Some of it arrives.
                                    let _ = to.write_all(&buf[..left]);
                                    broken.fetch_add(1, Ordering::Relaxed);
                                    break;
                                }
                                left -= n;
                            }
                            _ => {}
                        }
                        if to.write_all(&buf[..n]).is_err() {
                            break;
                        }
                    }
                    let _ = from.shutdown(Shutdown::Both);
                    let _ = to.shutdown(Shutdown::Both);
                });
            }
        }
    });
    net
}
