// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A session of the nucleus in this process that knows our functions
//! ([`crate::formula`]). The embedded edition's own knows only the engine's.

use nucleus_server::{Config, Exchange, Trust};
use std::io::{self, Read, Write};

use crate::base::Database;

/// The client's end: what it writes is answered when it reads.
pub struct Session {
    with: Answering,
    written: Vec<u8>,
    answer: io::Cursor<Vec<u8>>,
}

impl Session {
    /// A new one of `db`.
    pub fn new(db: &Database) -> Result<Self, String> {
        let kv = db.kv().ok_or("the database is closed")?;
        let config = Config {
            auth: std::sync::Arc::new(Trust),
            registry: crate::formula::inside::registry(),
            client_check: None,
            ..Config::default()
        };
        // The embedded edition counts its own from 1.
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1 << 30);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let with = Answering::new(id, move || Exchange::new(kv, config, id))?;
        Ok(Self { with, written: vec![], answer: io::Cursor::default() })
    }
}

impl Read for Session {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let n = self.answer.read(buf)?;
            if n > 0 || buf.is_empty() {
                return Ok(n);
            }
            if self.written.is_empty() {
                // Nothing was asked: nothing will come.
                return Ok(0);
            }
            let asked = std::mem::take(&mut self.written);
            self.answer = io::Cursor::new(self.with.ask(asked).ok_or(io::ErrorKind::BrokenPipe)?);
        }
    }
}

impl Write for Session {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(not(target_os = "wasi"))]
use threaded::Answering;

/// On a thread of its own, with the stack a deep statement needs.
#[cfg(not(target_os = "wasi"))]
mod threaded {
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread::JoinHandle;

    use super::Exchange;

    pub struct Answering {
        to: Option<Sender<Vec<u8>>>,
        from: Receiver<Vec<u8>>,
        thread: Option<JoinHandle<()>>,
    }

    impl Answering {
        pub fn new(id: u32, make: impl FnOnce() -> Exchange + Send + 'static) -> Result<Self, String> {
            let (to, asked) = channel::<Vec<u8>>();
            let (answers, from) = channel();
            let thread = nucleus_platform::session_thread(format!("workbook session {id}"))
                .spawn(move || {
                    let mut session = make();
                    while let Ok(bytes) = asked.recv() {
                        if answers.send(session.feed(&bytes)).is_err() || session.ended() {
                            break;
                        }
                    }
                })
                .map_err(|e| format!("a session's thread: {e}"))?;
            Ok(Self { to: Some(to), from, thread: Some(thread) })
        }

        /// None: it has ended.
        pub fn ask(&mut self, bytes: Vec<u8>) -> Option<Vec<u8>> {
            self.to.as_ref()?.send(bytes).ok()?;
            self.from.recv().ok()
        }
    }

    /// Its thread lets go of the database: the folder is free after.
    impl Drop for Answering {
        fn drop(&mut self) {
            self.to = None;
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }
}

/// A browser's page has one thread, whose stack `.cargo/config.toml` makes as large.
#[cfg(target_os = "wasi")]
struct Answering(Exchange);

#[cfg(target_os = "wasi")]
impl Answering {
    fn new(_: u32, make: impl FnOnce() -> Exchange) -> Result<Self, String> {
        Ok(Self(make()))
    }

    fn ask(&mut self, bytes: Vec<u8>) -> Option<Vec<u8>> {
        (!self.0.ended()).then(|| self.0.feed(&bytes))
    }
}
