// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Assistants (`PLAN.md` §16). So far those from outside, which read a
//! workbook the user let them to, through [`gate`].
//!
//! No other part depends on this one, so a program can be built without it.

pub mod gate;
mod tools;

use std::sync::{Arc, OnceLock};

use serde_json::{Value, json};
use workbook_book::{Fault, Part, Registry, Taken, arg, commands};

use gate::Gate;

/// Assistants.
pub struct Ai;

impl Part for Ai {
    fn name(&self) -> &'static str {
        "ai"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        let books = r.books();
        let gate: Arc<OnceLock<Gate>> = Arc::default();
        // Made when first asked for: by then the window has told where the data is.
        let (g, b) = (Arc::clone(&gate), Arc::clone(&books));
        let gate = Arc::new(move || -> Result<Arc<OnceLock<Gate>>, Fault> {
            if g.get().is_none() {
                let _ = g.set(Gate::new(Arc::clone(&b), commands::desk()?.root()));
            }
            Ok(Arc::clone(&g))
        });
        let mut on = |name, f: fn(&Gate, &Registered, &Value) -> Result<Value, Fault>| {
            let (gate, books) = (Arc::clone(&gate), Arc::clone(&books));
            r.command(name, move |q| {
                let g = gate()?;
                f(g.get().ok_or("the gate was just made")?, &books, q)
            })
        };
        // At the program's start: open again if a file was let.
        on("agents.tend", |g, _, _| Ok(g.tend().map(|()| Value::Null)?))?;
        on("agents.status", |g, books, q| {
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
        on("agents.allow", |g, books, q| {
            g.allow(arg(q, "book")?, &*books.get(q)?, arg(q, "yes")?)?;
            Ok(Value::Null)
        })?;
        on("agents.renew", |g, _, _| Ok(g.renew().map(|()| Value::Null)?))
    }
}

type Registered = Arc<workbook_book::Open>;
