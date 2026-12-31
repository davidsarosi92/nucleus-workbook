// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! An open shared workbook kept even with its hub, for as long as it is open
//! (`PLAN.md` §5.4): one session waits there for what others change, another
//! sends what is changed here. Without the hub the workbook goes on alone.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use nucleus_client::{Client, Error, Value};
use serde::Serialize;
use serde_json::json;
use workbook_book::{Asking, Fault, Got, Made, Paper, Unsent};

use crate::copy;
use crate::reach::Way;

/// How long the hub may keep an answer back while it has nothing to say.
const WAIT: u32 = 20_000;
/// How long nothing may be heard of the hub: longer than that.
const SILENCE: Duration = Duration::from_secs(30);
/// How long an answer to what is sent may take.
const ANSWER: Duration = Duration::from_secs(15);
/// After a failure it is tried again so much later, each time the next.
const LATER: [u64; 6] = [250, 1_000, 2_000, 5_000, 10_000, 15_000];
/// How often it is looked at whether something is left to be sent.
const LOOK: Duration = Duration::from_secs(5);
/// Columns in one question to the hub, which has a longest line.
const AT_ONCE: usize = 30;

/// How a shared workbook stands with its hub.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct State {
    /// The hub answers.
    pub online: bool,
    /// How many changes made here are not there yet.
    pub waiting: usize,
    /// How many of them were not taken, and wait for the user.
    pub asks: usize,
    /// Why it is not online, if that is more than that the hub is not reached:
    /// `shut_out`, or a text.
    pub trouble: Option<String>,
    /// Rises whenever something came from others.
    pub came: u64,
    /// How long the answers are that wait to be taken: see [`Live::take`].
    pub arrived: usize,
}

#[derive(Default)]
struct Inside {
    state: State,
    /// Rises with each change of `state`.
    version: u64,
    /// Something was changed here.
    rung: bool,
    stop: bool,
    /// The hub's answers that wait to be taken, each with its number and when it was asked.
    arrived: VecDeque<(u64, String, u64)>,
    /// What became of those taken.
    taken: HashMap<u64, Result<Got, Off>>,
    last: u64,
}

/// See the module.
pub struct Live {
    paper: Weak<Paper>,
    way: Way,
    /// Answers wait until they are asked for.
    held: bool,
    inside: Mutex<Inside>,
    bell: Condvar,
}

/// Why a round ended early.
enum Off {
    /// The workbook is closed, or this is.
    Over,
    /// The hub was not reached, or was lost.
    Lost(Option<String>),
    /// It is only to be made again.
    Again,
}

impl From<Error> for Off {
    fn from(e: Error) -> Self {
        match &e {
            Error::Server(s) if s.code == "40001" => Self::Again,
            Error::Server(s) => Self::Lost(Some(format!("{}: {e}", s.code))),
            _ => Self::Lost(None),
        }
    }
}

/// What the workbook itself does not do, it does not do the next time either:
/// it is told, and tried later.
fn own(f: Fault) -> Off {
    match f.code {
        "no_book" => Off::Over,
        // A table is to be made anew, and something was written into it since
        // the hub was asked: the next question has that with it.
        _ if f.text.contains("(55000)") || f.text.contains("(40001)") => Off::Again,
        _ => Off::Lost(Some(f.text)),
    }
}

/// A session at the hub, and what is known to be there.
struct There {
    hub: Client,
    made: HashSet<(String, Option<String>)>,
}

impl Live {
    /// Keeps `paper` even with the hub `way` leads to, from now on. With `held`
    /// what comes from there waits for [`Live::take`]: a window speaks of rows
    /// by where they are, and they may not move between its looking and its asking.
    pub fn start(paper: &Arc<Paper>, way: Way, held: bool) -> Result<Arc<Self>, Fault> {
        let live = Arc::new(Self {
            paper: Arc::downgrade(paper),
            way,
            held,
            inside: Mutex::default(),
            bell: Condvar::new(),
        });
        let rung = Arc::downgrade(&live);
        let bell = Arc::new(move || {
            if let Some(l) = rung.upgrade() {
                l.lock().rung = true;
                l.bell.notify_all();
            }
        });
        paper.with(|b| b.sync_as(&live.way.device, bell))?;
        live.count(paper)?;
        for (name, waits) in [("workbook sync", true), ("workbook send", false)] {
            let of = Arc::clone(&live);
            let go = move || of.go(waits);
            std::thread::Builder::new().name(name.into()).spawn(go).map_err(|e| e.to_string())?;
        }
        Ok(live)
    }

    /// Ends it. A session that waits at the hub ends within [`WAIT`]; the
    /// workbook is not held by it.
    pub fn stop(&self) {
        self.lock().stop = true;
        self.bell.notify_all();
    }

    fn lock(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How it stands: at once if that is not version `seen`, else once it is
    /// another, or after `most`.
    pub fn state(&self, seen: u64, most: Duration) -> (u64, State) {
        let until = Instant::now() + most;
        let mut i = self.lock();
        while i.version == seen && !i.stop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            i = self.bell.wait_timeout(i, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        (i.version, i.state.clone())
    }

    fn say(&self, f: impl FnOnce(&mut State)) {
        let mut i = self.lock();
        let was = i.state.clone();
        f(&mut i.state);
        if i.state != was {
            i.version += 1;
            drop(i);
            self.bell.notify_all();
        }
    }

    /// Takes what has arrived into `paper`; whether anything is another now.
    pub fn take(&self, paper: &Paper) -> Result<bool, Fault> {
        let mut changed = false;
        loop {
            let Some((n, answer, when)) = self.lock().arrived.pop_front() else { return Ok(changed) };
            self.say(|s| s.arrived -= answer.len());
            let got = paper.with(|b| b.sync_take(&answer, when));
            changed |= got.as_ref().is_ok_and(|g| g.changed);
            self.lock().taken.insert(n, got.map_err(own));
            self.bell.notify_all();
        }
    }

    /// Takes one answer, or has it taken; what became of it.
    fn hand(&self, answer: String, when: u64) -> Result<Got, Off> {
        if !self.held {
            return self.paper()?.with(|b| b.sync_take(&answer, when)).map_err(own);
        }
        let (n, long) = {
            let mut i = self.lock();
            i.last += 1;
            let n = i.last;
            let long = answer.len();
            i.arrived.push_back((n, answer, when));
            (n, long)
        };
        self.say(|s| s.arrived += long);
        let mut i = self.lock();
        loop {
            if let Some(got) = i.taken.remove(&n) {
                return got;
            }
            if i.stop || self.paper.strong_count() == 0 {
                return Err(Off::Over);
            }
            i = self.bell.wait_timeout(i, Duration::from_secs(1)).unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// Counts anew what was not taken.
    pub fn count(&self, paper: &Paper) -> Result<Vec<Unsent>, Fault> {
        let all = paper.with(|b| b.unsent())?;
        self.say(|s| s.asks = all.len());
        Ok(all)
    }

    /// Waits for the bell, or `most`; whether it goes on.
    fn pause(&self, most: Duration, heeds_bell: bool) -> bool {
        let until = Instant::now() + most;
        let mut i = self.lock();
        while !i.stop && !(heeds_bell && i.rung) {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            i = self.bell.wait_timeout(i, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        if heeds_bell {
            i.rung = false;
        }
        !i.stop && self.paper.strong_count() > 0
    }

    fn paper(&self) -> Result<Arc<Paper>, Off> {
        if self.lock().stop { Err(Off::Over) } else { self.paper.upgrade().ok_or(Off::Over) }
    }

    fn go(&self, waits: bool) {
        let (mut there, mut failed) = (None, 0);
        loop {
            match self.round(&mut there, waits) {
                Ok(true) => failed = 0,
                Ok(false) => {
                    failed = 0;
                    if !self.pause(LOOK, true) {
                        return;
                    }
                }
                Err(Off::Over) => return,
                Err(Off::Again) => {
                    if !self.pause(Duration::from_millis(LATER[0] / 10), false) {
                        return;
                    }
                }
                Err(Off::Lost(why)) => {
                    there = None;
                    self.say(|s| (s.online, s.trouble) = (false, why));
                    let later = Duration::from_millis(LATER[failed.min(LATER.len() - 1)]);
                    failed += 1;
                    if !self.pause(later, false) {
                        return;
                    }
                }
            }
        }
    }

    /// Asks the hub once, and takes its answer; whether to ask on at once.
    fn round(&self, there: &mut Option<There>, waits: bool) -> Result<bool, Off> {
        let ask = |wait| {
            let ask = self.paper()?.with(|b| b.sync_request(wait)).map_err(own)?;
            self.say(|s| s.waiting = ask.waiting);
            Ok::<_, Off>(ask)
        };
        if !waits && ask(0)?.waiting == 0 {
            return Ok(false);
        }
        if there.is_none() {
            *there = Some(self.connect(if waits { SILENCE } else { ANSWER })?);
        }
        let t = there.as_mut().expect("it is there now");
        let q = ask(if waits { WAIT } else { 0 })?;
        self.make(t, &q)?;
        self.say(|s| (s.online, s.trouble) = (true, None));
        let answer = match t.hub.rows("SYNC $1", &[Value::Text(q.request)])?.pop().and_then(|mut r| r.pop()) {
            Some(Value::Json(s) | Value::Text(s)) => s,
            _ => return Err(Off::Lost(Some("the hub's answer is none".into()))),
        };
        let got = self.hand(answer, q.when)?;
        let paper = self.paper()?;
        let waiting = paper.with(|b| b.sync_waiting()).map_err(own)?;
        // What was not taken came with an answer, or is answered elsewhere.
        if got.changed || q.waiting > 0 {
            self.count(&paper).map_err(own)?;
        }
        self.say(|s| {
            s.waiting = waiting;
            s.came += u64::from(got.changed);
        });
        Ok(waits || got.more || waiting > 0)
    }

    fn connect(&self, silence: Duration) -> Result<There, Off> {
        // What the hub itself says no to is no matter of the network.
        let mut hub = self.way.connect(silence).map_err(|e| match e {
            Error::Server(_) => Off::Lost(Some("shut_out".into())),
            e => e.into(),
        })?;
        let state = copy::state(&mut hub)?;
        self.paper()?
            .with(|b| if b.sync_with()?.as_ref() == Some(&state) { Ok(()) } else { b.sync_anew(&state) })
            .map_err(own)?;
        let mut made = HashSet::new();
        let sql = "SELECT table_name, name FROM nc_catalog.columns WHERE table_name LIKE 's\\_%'";
        for r in hub.rows(sql, &[])? {
            if let [Value::Text(table), Value::Text(name)] = &r[..] {
                made.insert((table.clone(), None));
                made.insert((table.clone(), Some(name.clone())));
            }
        }
        Ok(There { hub, made })
    }

    /// Has the hub make what it does not have yet of the sheets here.
    fn make(&self, t: &mut There, q: &Asking) -> Result<(), Off> {
        for Made { table, fields } in &q.made {
            let is = |f: &str| t.made.contains(&(table.clone(), Some(f.into())));
            let lacks: Vec<_> = fields.iter().filter(|(f, _)| !is(f)).cloned().collect();
            if lacks.is_empty() && t.made.contains(&(table.clone(), None)) {
                continue;
            }
            let mut parts: Vec<&[_]> = lacks.chunks(AT_ONCE).collect();
            if parts.is_empty() {
                parts.push(&[]);
            }
            for fields in parts {
                let made = json!([Made { table: table.clone(), fields: fields.to_vec() }]);
                self.way.manage(&json!({"do": "make", "made": made})).map_err(|f| match f.code {
                    "hub_unreachable" => Off::Lost(None),
                    _ => Off::Lost(Some(f.text)),
                })?;
            }
            t.made.insert((table.clone(), None));
            t.made.extend(lacks.into_iter().map(|(f, _)| (table.clone(), Some(f))));
        }
        Ok(())
    }
}
