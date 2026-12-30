// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A session of the nucleus in this process that knows our functions
//! ([`crate::formula`]). The embedded edition's own knows only the engine's.

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use nucleus_embedded::Database;
use nucleus_server::{Config, Exchange, Trust};

/// The client's end: what it writes is answered when it reads. The session has
/// a thread of its own, with the stack a deep statement needs.
pub struct Session {
    to: Option<Sender<Vec<u8>>>,
    from: Receiver<Vec<u8>>,
    written: Vec<u8>,
    answer: io::Cursor<Vec<u8>>,
    thread: Option<JoinHandle<()>>,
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
        let (to, asked) = channel::<Vec<u8>>();
        let (answers, from) = channel();
        // The embedded edition counts its own from 1.
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1 << 30);
        let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let thread = nucleus_platform::session_thread(format!("workbook session {id}"))
            .spawn(move || {
                let mut session = Exchange::new(kv, config, id);
                while let Ok(bytes) = asked.recv() {
                    if answers.send(session.feed(&bytes)).is_err() || session.ended() {
                        break;
                    }
                }
            })
            .map_err(|e| format!("a session's thread: {e}"))?;
        Ok(Self { to: Some(to), from, written: vec![], answer: io::Cursor::default(), thread: Some(thread) })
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
            let gone = |_| io::Error::from(io::ErrorKind::BrokenPipe);
            self.to.as_ref().ok_or(io::ErrorKind::BrokenPipe)?.send(asked).map_err(|_| gone(()))?;
            self.answer = io::Cursor::new(self.from.recv().map_err(|_| gone(()))?);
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

/// Its thread lets go of the database: the folder is free after.
impl Drop for Session {
    fn drop(&mut self) {
        self.to = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
