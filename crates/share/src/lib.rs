// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Working together: sync, presence, invitations, and what is to be
//! reviewed (`PLAN.md` §§3, 9, 10). So far the rule by which two people's
//! changes of one row meet, [`merge`], the way to a hub, [`reach`], and
//! invitations, [`link`], and a device's copy of a workbook, [`copy`].
//!
//! No other part depends on this one, so a program can be built without it.

pub mod copy;
pub mod link;
pub mod merge;
pub mod reach;

use std::sync::Arc;
use std::time::Duration;

use nucleus_client::{Client, Config};
use serde_json::{Value, json};
use workbook_book::file::{self, Mark};
use workbook_book::{Fault, Id, Paper, Part, Registry, Shared, Taken, arg, commands};

use link::{For, Link};
use reach::{Device, Way};

/// How long nothing may be heard of the hub.
const SILENCE: Duration = Duration::from_secs(30);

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

/// This computer's copy of the workbook `way` leads to.
fn copied(way: Way, name: String) -> Result<Paper, Fault> {
    let kept = Shared { name, way: serde_json::to_value(&way).map_err(|e| e.to_string())? };
    commands::desk()?.new_shared(kept, |db| {
        let mut hub = way.connect(SILENCE).map_err(|e| Fault::new("hub_unreachable", e.to_string()))?;
        copy::take(&mut Client::over(Box::new(db.connect()?), Config::default())?, &mut hub)
    })
}

fn way_of(paper: &Paper) -> Result<Way, Fault> {
    let is = paper.shared().ok_or_else(|| Fault::new("not_shared", "it is not shared".into()))?;
    serde_json::from_value(is.way.clone()).map_err(|e| e.to_string().into())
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
            Ok(json!(all.into_iter().map(|(id, s)| json!({"id": id, "name": s.name})).collect::<Vec<_>>()))
        })?;
        let books = r.books();
        r.command("share.open", move |q| {
            Ok(json!(books.add(commands::desk()?.open_shared(arg(q, "id")?)?)))
        })?;
        r.command("share.forget", |q| commands::desk()?.forget_shared(arg(q, "id")?).map(|()| Value::Null))?;
        let books = r.books();
        r.command("share.join", move |q| {
            let device = Device::new()?;
            let (way, name) =
                again(|| reach::join(&link_of(q)?, &device, &text(q, "person")?, &text(q, "machine")?))?;
            Ok(json!(books.add(copied(way, name)?)))
        })?;
        // The workbook stays as it was, with its file; the shared one is another.
        let books = r.books();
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
            Ok(json!(books.add(copied(way, name)?)))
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
