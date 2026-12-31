// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Who else is in a shared workbook now, and where (`PLAN.md` §9). A word
//! passed on by the hub, which keeps none of it: losing one harms no data.
//!
//! Its two sessions at the hub are its own, so whatever becomes of them, what
//! is changed goes on.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use nucleus_client::{Client, Error, Value};
use serde::{Deserialize, Serialize};
use serde_json::json;
use workbook_book::Id;

use crate::live::Live;

/// Where it is told. Each workbook has a database of its own at the hub.
const CHANNEL: &str = "wb_here";
/// So long after one word the next goes, however fast one moves.
const APART: Duration = Duration::from_millis(200);
/// So often it is said that one is still there.
const ALIVE: Duration = Duration::from_secs(15);
/// Who was not heard of for so long is gone.
const GONE: Duration = Duration::from_secs(40);
/// How long the hub keeps an answer back, in milliseconds.
const WAIT: u32 = 1_000;
const SILENCE: Duration = Duration::from_secs(10);
/// After a failure it is tried again so much later.
const LATER: Duration = Duration::from_secs(5);
/// The most that are kept: a device could make names up.
const MOST: usize = 200;

/// Where somebody is. Never what is in it: any device hears this.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[allow(missing_docs)] // Said.
pub struct Place {
    pub sheet: Option<Id>,
    pub row: Option<Id>,
    pub column: Option<Id>,
    /// Being written into.
    #[serde(default)]
    pub edits: bool,
}

/// Somebody else who is in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Other {
    /// Which of their devices.
    pub device: String,
    /// What they are called.
    pub name: String,
    /// The number of their colour, the same for everybody.
    pub color: usize,
    /// Where they are.
    pub at: Place,
}

/// What goes through the channel.
#[derive(Serialize, Deserialize)]
struct Word {
    device: String,
    /// None: gone.
    at: Option<Place>,
    /// Just come: the others say where they are.
    #[serde(default)]
    new: bool,
}

#[derive(Default)]
struct Inside {
    /// Where the user is; none: nothing of it is told.
    mine: Option<Place>,
    /// Rises with each change of it, or when it is asked for.
    version: u64,
    others: HashMap<String, (Place, Instant)>,
}

/// See the module.
#[derive(Default)]
pub(crate) struct Here {
    inside: Mutex<Inside>,
    bell: Condvar,
}

impl Here {
    fn lock(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The user is there now, or does not tell.
    pub fn at(&self, place: Option<Place>) {
        let mut i = self.lock();
        if i.mine != place {
            i.mine = place;
            i.version += 1;
            self.bell.notify_all();
        }
    }

    /// Something else is to be looked at: it may be over.
    pub fn ring(&self) {
        self.bell.notify_all();
    }

    fn ask(&self) {
        self.lock().version += 1;
        self.bell.notify_all();
    }

    /// Waits until there is something newer than `seen` to tell, or `most`.
    fn rest(&self, live: &Live, seen: u64, most: Duration) {
        let until = Instant::now() + most;
        // Nobody rings when the workbook is closed.
        while live.goes() && Instant::now() < until {
            let i = self.lock();
            if i.version != seen {
                return;
            }
            drop(self.bell.wait_timeout(i, Duration::from_millis(500)));
        }
    }
}

/// Begins to tell and to hear, as long as `live` goes on.
pub(crate) fn start(live: &Arc<Live>) -> std::io::Result<()> {
    for (name, hears) in [("workbook here", true), ("workbook there", false)] {
        let of = Arc::clone(live);
        std::thread::Builder::new().name(name.into()).spawn(move || {
            while !of.ended() {
                let done = if hears { hear(&of) } else { tell(&of) };
                if hears {
                    of.hears(vec![]);
                }
                // Paused, or the hub is away.
                let more = if done.is_ok() { Duration::from_millis(500) } else { LATER };
                let until = Instant::now() + more;
                while !of.ended() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        })?;
    }
    Ok(())
}

fn say(hub: &mut Client, word: &Word) -> Result<(), Error> {
    hub.rows(&format!("SELECT nc_notify('{CHANNEL}', $1)"), &[json!(word).to_string().into()]).map(drop)
}

fn tell(live: &Live) -> Result<(), Error> {
    if !live.goes() {
        return Ok(());
    }
    let mut hub = live.way.connect(SILENCE)?;
    let device = live.way.device.clone();
    let mut told = false;
    while live.goes() {
        let (at, version) = {
            let i = live.here.lock();
            (i.mine.clone(), i.version)
        };
        // Who tells nothing of themselves only hears: it is not told that they are here either.
        if at.is_some() || told {
            told = at.is_some();
            say(&mut hub, &Word { device: device.clone(), at, new: false })?;
        }
        std::thread::sleep(APART);
        live.here.rest(live, version, ALIVE);
    }
    if told {
        say(&mut hub, &Word { device, at: None, new: false })?;
    }
    Ok(())
}

/// Who has which device: their name, and the number of their colour.
fn names(hub: &mut Client) -> Result<HashMap<String, (String, usize)>, Error> {
    let rows = hub.rows("SELECT device, person::text, name FROM wb_who", &[])?;
    let rows: Vec<[String; 3]> = rows
        .into_iter()
        .filter_map(|r| {
            let mut r = r.into_iter().map(|v| if let Value::Text(s) = v { s } else { String::new() });
            Some([r.next()?, r.next()?, r.next()?])
        })
        .collect();
    // Their ids are by when they were let in, so nobody's changes with a new one.
    let people: Vec<String> =
        rows.iter().map(|r| r[1].clone()).collect::<BTreeSet<_>>().into_iter().collect();
    let color = |p: &String| people.binary_search(p).unwrap_or(0);
    Ok(rows.into_iter().map(|[d, p, n]| (d, (n, color(&p)))).collect())
}

fn hear(live: &Live) -> Result<(), Error> {
    if !live.goes() {
        return Ok(());
    }
    let mut hub = live.way.connect(SILENCE)?;
    hub.rows(&format!("LISTEN {CHANNEL}"), &[])?;
    live.here.lock().others.clear();
    // Those who are there say so once they are asked.
    say(&mut hub, &Word { device: live.way.device.clone(), at: None, new: true })?;
    let (mut who, mut asked) = (names(&mut hub)?, Instant::now());
    // Somebody was heard of whose name is not known yet.
    let mut unknown = false;
    while live.goes() {
        let came = hub.rows(&format!("NOTIFICATIONS WAIT {WAIT}"), &[])?;
        for word in came.iter().filter_map(|r| match r.get(1) {
            Some(Value::Text(s)) => serde_json::from_str::<Word>(s).ok(),
            _ => None,
        }) {
            if word.device == live.way.device {
                continue;
            }
            if word.new {
                live.here.ask();
            }
            let mut i = live.here.lock();
            match word.at {
                Some(at) if i.others.len() < MOST || i.others.contains_key(&word.device) => {
                    unknown |= !who.contains_key(&word.device);
                    i.others.insert(word.device, (at, Instant::now()));
                }
                Some(_) => {}
                None if word.new => {}
                None => drop(i.others.remove(&word.device)),
            }
        }
        if unknown && asked.elapsed() > Duration::from_secs(1) || asked.elapsed() > GONE {
            (who, asked, unknown) = (names(&mut hub)?, Instant::now(), false);
        }
        let mut i = live.here.lock();
        i.others.retain(|_, (_, heard)| heard.elapsed() < GONE);
        let mut all: Vec<Other> = i
            .others
            .iter()
            .filter_map(|(d, (at, _))| {
                let (name, color) = who.get(d)?.clone();
                Some(Other { device: d.clone(), name, color, at: at.clone() })
            })
            .collect();
        drop(i);
        all.sort_by(|a, b| (&a.name, &a.device).cmp(&(&b.name, &b.device)));
        live.hears(all);
    }
    Ok(())
}
