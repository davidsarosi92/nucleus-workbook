// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Assistants (`PLAN.md` §16): those from outside, which come in through
//! [`gate`], and the one in the program, [`talk`]. Both read a workbook only if
//! the user let them to it, and change nothing: they [`propose`].
//!
//! No other part depends on this one, so a program can be built without it.

pub mod gate;
pub mod propose;
pub mod provider;
pub mod talk;
mod tools;

use std::sync::{Arc, OnceLock};

use serde_json::{Value, json};
use workbook_book::{Fault, Part, Registry, Taken, arg, commands};

use gate::Gate;
use provider::Provider;
use talk::Talks;

/// Assistants.
pub struct Ai;

impl Part for Ai {
    fn name(&self) -> &'static str {
        "ai"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        let books = r.books();
        let gate: Arc<OnceLock<Here>> = Arc::default();
        // Made when first asked for: by then the window has told where the data is.
        let (g, b) = (Arc::clone(&gate), Arc::clone(&books));
        let gate = Arc::new(move || -> Result<Arc<OnceLock<Here>>, Fault> {
            if g.get().is_none() {
                let desk = commands::desk()?;
                let (gate, talks) = (Gate::new(Arc::clone(&b), desk.root()), Talks::new(desk.root()));
                let _ = g.set(Here { gate, talks });
            }
            Ok(Arc::clone(&g))
        });
        let mut on = |name, f: fn(&Here, &Registered, &Value) -> Result<Value, Fault>| {
            let (gate, books) = (Arc::clone(&gate), Arc::clone(&books));
            r.command(name, move |q| {
                let g = gate()?;
                f(g.get().ok_or("the gate was just made")?, &books, q)
            })
        };
        // At the program's start: open again if a file was let.
        on("agents.tend", |Here { gate: g, .. }, _, _| Ok(g.tend().map(|()| Value::Null)?))?;
        on("agents.status", |Here { gate: g, .. }, books, q| {
            let mut allowed = false;
            let mut withheld = vec![];
            if let Some(n) = arg::<Option<u64>>(q, "book")? {
                let paper = books.get(q)?;
                allowed = g.is_allowed(n, &paper);
                withheld = paper.with(tools::withheld)?;
            }
            let way =
                g.way().map(|(port, key)| json!({"url": format!("http://127.0.0.1:{port}/mcp"), "key": key}));
            Ok(json!({"allowed": allowed, "withheld": withheld, "way": way, "recent": g.recent()}))
        })?;
        on("agents.allow", |Here { gate: g, .. }, books, q| {
            g.allow(arg(q, "book")?, &*books.get(q)?, arg(q, "yes")?)?;
            Ok(Value::Null)
        })?;
        on("agents.renew", |Here { gate: g, .. }, _, _| Ok(g.renew().map(|()| Value::Null)?))?;
        on("proposals.count", |Here { gate: g, .. }, books, q| {
            let open: Vec<u64> = books.all().iter().map(|b| b.0).collect();
            g.proposals().only(&open);
            Ok(json!(g.proposals().count(arg(q, "book")?)))
        })?;
        on("proposals.show", |Here { gate: g, .. }, books, q| {
            let (n, l) = (arg(q, "book")?, arg(q, "language")?);
            Ok(json!(books.get(q)?.with(|b| g.proposals().show(n, b, l))?))
        })?;
        on("proposals.accept", |Here { gate: g, .. }, books, q| {
            let (n, paper) = (arg(q, "book")?, books.get(q)?);
            paper.writable()?;
            let ids: Vec<u32> = arg(q, "ids")?;
            paper.with(|b| g.proposals().accept(n, b, &ids))
        })?;
        on("proposals.decline", |Here { gate: g, .. }, _, q| {
            g.proposals().decline(arg(q, "book")?, &arg::<Vec<u32>>(q, "ids")?);
            Ok(Value::Null)
        })?;
        // The one in the program.
        on("ai.settings", |Here { talks, .. }, books, q| {
            let mut v = talks.settings();
            if let Some(n) = arg::<Option<u64>>(q, "book")? {
                v["allowed"] = json!(talks.is_allowed(n, &*books.get(q)?));
            }
            Ok(v)
        })?;
        on("ai.set", |Here { talks, .. }, _, q| {
            let key: Option<String> = arg(q, "key")?;
            talks.set(arg::<Option<Provider>>(q, "provider")?, key.as_deref(), q["keep"] == true)?;
            Ok(Value::Null)
        })?;
        on("ai.limit", |Here { talks, .. }, _, q| talks.set_limit(arg(q, "limit")?).map(|()| Value::Null))?;
        on("ai.models", |Here { talks, .. }, _, q| {
            let key: Option<String> = arg(q, "key")?;
            Ok(json!(talks.models(arg(q, "provider")?, key.as_deref())?))
        })?;
        on("ai.allow", |Here { talks, .. }, books, q| {
            talks.allow(arg(q, "book")?, &*books.get(q)?, arg(q, "yes")?)?;
            Ok(Value::Null)
        })?;
        on("ai.say", |Here { gate, talks }, books, q| {
            let open: Vec<u64> = books.all().iter().map(|b| b.0).collect();
            let (n, text) = (arg(q, "book")?, arg::<String>(q, "text")?);
            talks.say(gate, &open, n, &books.get(q)?, &text, &q["at"])?;
            Ok(Value::Null)
        })?;
        on("ai.talk", |Here { talks, .. }, _, q| Ok(talks.show(arg(q, "book")?)))?;
        on("ai.stop", |Here { talks, .. }, _, q| {
            talks.stop(arg(q, "book")?);
            Ok(Value::Null)
        })?;
        on("ai.forget", |Here { talks, .. }, _, q| {
            talks.forget(arg(q, "book")?);
            Ok(Value::Null)
        })
    }
}

type Registered = Arc<workbook_book::Open>;

/// What there is one of in a process.
struct Here {
    gate: Gate,
    talks: Talks,
}
