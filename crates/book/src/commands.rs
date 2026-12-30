// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What the window asks of open workbooks. `DOCS.md` lists it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::fault::Fault;
use crate::registry::{Registry, Taken};
use crate::workbook::Workbook;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The workbooks open, by number. Two are asked at the same time, one is not.
#[derive(Default)]
pub struct Open {
    books: Mutex<HashMap<u64, Arc<Mutex<Workbook>>>>,
    last: AtomicU64,
}

impl Open {
    /// Takes one in; its number.
    pub fn add(&self, book: Workbook) -> u64 {
        let n = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.books).insert(n, Arc::new(Mutex::new(book)));
        n
    }

    /// The one a request names in `book`.
    pub fn get(&self, q: &Value) -> Result<Arc<Mutex<Workbook>>, Fault> {
        let n: u64 = arg(q, "book")?;
        lock(&self.books)
            .get(&n)
            .cloned()
            .ok_or_else(|| Fault::new("no_book", format!("no workbook {n} is open")))
    }

    /// Lets it go.
    pub fn remove(&self, q: &Value) -> Result<(), Fault> {
        let n: u64 = arg(q, "book")?;
        let b = lock(&self.books).remove(&n);
        b.map(drop).ok_or_else(|| Fault::new("no_book", format!("no workbook {n} is open")))
    }
}

/// What a request gives as `name`.
pub fn arg<T: DeserializeOwned>(q: &Value, name: &str) -> Result<T, Fault> {
    serde_json::from_value(q[name].clone()).map_err(|e| format!("`{name}`: {e}").into())
}

/// Adds the commands.
pub fn register(r: &mut Registry) -> Result<(), Taken> {
    let open = Arc::new(Open::default());

    let o = Arc::clone(&open);
    r.command("book.new", move |_| Ok(json!(o.add(Workbook::in_memory()?))))?;
    let o = Arc::clone(&open);
    r.command("book.close", move |q| o.remove(q).map(|()| Value::Null))?;

    // Each of an open workbook.
    let mut on = |name, f: fn(&mut Workbook, &Value) -> Result<Value, Fault>| {
        let o = Arc::clone(&open);
        r.command(name, move |q| {
            let book = o.get(q)?;
            let mut book = lock(&book);
            f(&mut book, q)
        })
    };
    on("book.describe", |b, _| Ok(b.describe()))?;
    on("book.change", |b, q| Ok(json!({"new": b.change(&arg(q, "change")?)?})))?;
    on("book.undo", |b, _| Ok(json!(b.undo()?)))?;
    on("book.redo", |b, _| Ok(json!(b.redo()?)))?;
    on("view.open", |b, q| {
        let (view, count) = b.view(arg(q, "sheet")?)?;
        Ok(json!({"view": view, "count": count}))
    })?;
    on("view.close", |b, q| {
        b.close_view(arg(q, "view")?);
        Ok(Value::Null)
    })?;
    on("view.find", |b, q| Ok(json!(b.find(arg(q, "view")?, arg(q, "row")?)?)))?;
    on("view.rows", |b, q| {
        let view = arg(q, "view")?;
        let rows = b.rows(view, arg(q, "from")?, arg(q, "count")?)?;
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(id, values)| {
                std::iter::once(json!(id)).chain(values.into_iter().map(|v| json!(v))).collect()
            })
            .collect();
        Ok(json!({"count": b.count(view)?, "rows": rows}))
    })
}
