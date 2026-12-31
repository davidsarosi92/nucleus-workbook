// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Working together: sync, presence, invitations, and what is to be
//! reviewed (`PLAN.md` §§3, 9, 10). So far the rule by which two people's
//! changes of one row meet, [`merge`], the way to a hub, [`reach`], and
//! invitations, [`link`], and a device's copy of a workbook, [`copy`].
//!
//! No other part depends on this one, so a program can be built without it.

pub mod copy;
pub mod guard;
pub mod here;
pub mod link;
pub mod live;
pub mod merge;
pub mod reach;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nucleus_client::{Client, Config};
use serde_json::{Value, json};
use workbook_book::file::{self, Mark};
use workbook_book::{Desk, Fault, Id, Open, Paper, Part, Registry, Shared, Taken, arg, commands};

use link::{For, Link};
use live::Live;
use reach::{Device, Way};

/// How long nothing may be heard of the hub.
const SILENCE: Duration = Duration::from_secs(30);
/// How long a question how it stands is kept back.
const LOOK: Duration = Duration::from_secs(2);

fn text(q: &Value, name: &str) -> Result<String, Fault> {
    arg(q, name)
}

fn link_of(q: &Value) -> Result<Link, Fault> {
    text(q, "link")?.parse().map_err(|()| Fault::new("not_a_link", "that is no invitation".into()))
}

/// Once more if the hub was lost on the way: its answer may have been given.
fn again<T>(f: impl Fn() -> Result<T, Fault>) -> Result<T, Fault> {
    match f() {
        Err(e) if e.code == "hub_unreachable" => f(),
        done => done,
    }
}

/// This computer's copy, on `desk`, of the workbook `way` leads to.
pub fn copied(desk: &Desk, way: Way, name: String) -> Result<Paper, Fault> {
    let way_kept = serde_json::to_value(&way).map_err(|e| e.to_string())?;
    let kept = Shared { name, way: way_kept, over: None, paused: false };
    desk.new_shared(kept, |db| {
        let mut hub = way.connect(SILENCE).map_err(|e| Fault::new("hub_unreachable", e.to_string()))?;
        let mut device = Client::over(Box::new(db.connect()?), Config::default())?;
        // Which state of the hub it is a copy of; if that changes meanwhile, it is asked for anew.
        let state = copy::state(&mut hub)?;
        copy::take(&mut device, &mut hub)?;
        let sql =
            "INSERT INTO wb_meta VALUES ('hub', $1) ON CONFLICT (key) DO UPDATE SET value = excluded.value";
        device.rows(sql, &[state.into()])?;
        Ok(())
    })
}

fn way_of(paper: &Paper) -> Result<Way, Fault> {
    let is = paper.shared().ok_or_else(|| Fault::new("not_shared", "it is not shared".into()))?;
    serde_json::from_value(is.way.clone()).map_err(|e| e.to_string().into())
}

/// The shared workbooks that are open, each kept even with its hub.
#[derive(Default)]
struct Lives(Mutex<HashMap<Id, Arc<Live>>>);

impl Lives {
    fn lock(&self) -> MutexGuard<'_, HashMap<Id, Arc<Live>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes one in among the open ones: its number.
    fn open(&self, books: &Open, paper: Paper) -> Result<Value, Fault> {
        let way = way_of(&paper)?;
        let n = books.add(paper);
        let paper = books.get(&json!({"book": n}))?;
        if let Some(old) = self.lock().insert(paper.id(), Live::start(&paper, way, true)?) {
            old.stop();
        }
        Ok(json!(n))
    }

    fn of(&self, paper: &Paper) -> Result<Arc<Live>, Fault> {
        let is = self.lock().get(&paper.id()).cloned();
        is.ok_or_else(|| Fault::new("not_shared", "it is not shared".into()))
    }
}

/// Working together.
pub struct Share;

impl Part for Share {
    fn name(&self) -> &'static str {
        "share"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        r.command("share.link", |q| {
            let link = link_of(q)?;
            Ok(json!({"what": if link.what == For::Join { "join" } else { "share" }, "at": link.at}))
        })?;
        r.command("share.list", |_| {
            let all = commands::desk()?.shared()?;
            Ok(json!(
                all.into_iter()
                    .map(|(id, s)| json!({"id": id, "name": s.name, "over": s.over}))
                    .collect::<Vec<_>>()
            ))
        })?;
        let lives = Arc::new(Lives::default());
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.open", move |q| of.open(&books, commands::desk()?.open_shared(arg(q, "id")?)?))?;
        r.command("share.forget", |q| commands::desk()?.forget_shared(arg(q, "id")?).map(|()| Value::Null))?;
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.join", move |q| {
            let device = Device::new()?;
            let (way, name) =
                again(|| reach::join(&link_of(q)?, &device, &text(q, "person")?, &text(q, "machine")?))?;
            of.open(&books, copied(&commands::desk()?, way, name)?)
        })?;
        // The workbook stays as it was, with its file; the shared one is another.
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.bring", move |q| {
            let paper = books.get(q)?;
            let link = link_of(q)?;
            let file = commands::desk()?.root().join(format!("share-{}", Id::new()));
            let db = paper.with(|b| Ok(Arc::clone(b.engine().database())))?;
            let done = file::save(&db, &file, None, Mark::default()).map_err(Fault::from).and_then(|_| {
                let device = Device::new()?;
                again(|| {
                    let (name, person, machine) = (text(q, "name")?, text(q, "person")?, text(q, "machine")?);
                    reach::bring(&link, &device, &file, &name, &person, &machine)
                })
            });
            let _ = std::fs::remove_file(&file);
            let (way, name) = done?;
            of.open(&books, copied(&commands::desk()?, way, name)?)
        })?;
        // How it stands with its hub, once that is another than version `seen`;
        // or after a while, as whoever asks may be gone.
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.state", move |q| {
            let live = of.of(&*books.get(q)?)?;
            let (version, state) = live.state(q["seen"].as_u64().unwrap_or(0), LOOK);
            Ok(json!({"version": version, "state": state}))
        })?;
        // Takes in what has arrived from others; whether anything is another now.
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.take", move |q| {
            let paper = books.get(q)?;
            Ok(json!(of.of(&paper)?.take(&paper)?))
        })?;
        // What of one's own is not in it, and the answers to that.
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.unsent", move |q| {
            let paper = books.get(q)?;
            Ok(json!(of.of(&paper)?.count(&paper)?))
        })?;
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.pause", move |q| {
            let paper = books.get(q)?;
            of.of(&paper)?.pause(&paper, arg(q, "on")?).map(|()| Value::Null)
        })?;
        // Where the user is, for the others: in the `sheet`, the row `at` in the
        // `view`, a `column`, writing into it or not (`edits`). No sheet: not told.
        let (books, of) = (r.books(), Arc::clone(&lives));
        r.command("share.here", move |q| {
            let paper = books.get(q)?;
            let sheet: Option<Id> = arg(q, "sheet")?;
            let place = match (sheet, q["view"].as_u64(), q["at"].as_u64()) {
                (None, ..) => None,
                (_, view, at) => {
                    let row = match (view, at) {
                        (Some(view), Some(at)) => {
                            paper.with(|b| Ok(b.ids(view, at as usize, at as usize + 1)?.first().copied()))?
                        }
                        _ => None,
                    };
                    Some(here::Place { sheet, row, column: arg(q, "column")?, edits: q["edits"] == true })
                }
            };
            of.of(&paper)?.at(place);
            Ok(Value::Null)
        })?;
        // Who changed what and when, the latest first: of a `sheet`, a `row`, a
        // `column`, all where not given; a row also by the `view` and where it is `at`; `before` the entry last seen. `next` is
        // what to go on before, if there may be more.
        let books = r.books();
        r.command("share.log", move |q| {
            let paper = books.get(q)?;
            let mut ask = paper.with(|b| {
                let row = match (q["view"].as_u64(), q["at"].as_u64()) {
                    (Some(view), Some(at)) => b.ids(view, at as usize, at as usize + 1)?.first().copied(),
                    _ => arg(q, "row")?,
                };
                b.log_of(arg(q, "sheet")?, row, arg(q, "column")?)
            })?;
            (ask["do"], ask["before"]) = (json!("log"), q["before"].clone());
            let is = way_of(&paper)?.manage(&ask)?;
            let all = is.as_array().cloned().unwrap_or_default();
            let next = all.last().filter(|_| all.len() >= guard::AT_ONCE).map(|e| e["id"].clone());
            Ok(json!({"entries": paper.with(|b| b.logged(&all))?, "next": next}))
        })?;
        let (books, of) = (r.books(), lives);
        r.command("share.answer", move |q| {
            let paper = books.get(q)?;
            let which: Vec<(String, Option<String>)> = arg(q, "which")?;
            let n = paper.with(|b| b.answer_unsent(&which, q["over"] == true))?;
            of.of(&paper)?.count(&paper)?;
            Ok(json!(n))
        })?;
        // Who it is shared with, for its owners: see the hub's `managed`. An
        // invitation comes back as a link.
        let books = r.books();
        r.command("share.manage", move |q| {
            let paper = books.get(q)?;
            let way = way_of(&paper)?;
            let is = way.manage(&q["ask"])?;
            if q["ask"]["do"] != "invite" {
                return Ok(is);
            }
            let link = is.as_str().and_then(|code| way.link(code)).ok_or("the hub gave no code")?;
            Ok(json!(link.to_string()))
        })
    }
}
