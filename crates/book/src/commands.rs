// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What the window asks of open workbooks. `DOCS.md` lists it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::computed::set_ahead;
use crate::desk::{Desk, Paper, data_folder};
use crate::fault::Fault;
use crate::formula;
use crate::id::Id;
use crate::kind::Kind;
use crate::registry::{Registry, Taken};
use crate::style::Style;
use crate::template::{self, Own};
use crate::typed::Language;
use crate::workbook::{Change, Workbook};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The workbooks open, by number. Two are asked at the same time, one is not.
#[derive(Default)]
pub struct Open {
    books: Mutex<HashMap<u64, Arc<Paper>>>,
    last: AtomicU64,
}

impl Open {
    /// Takes one in; its number.
    pub fn add(&self, book: Paper) -> u64 {
        let n = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.books).insert(n, Arc::new(book));
        n
    }

    /// The one a request names in `book`.
    pub fn get(&self, q: &Value) -> Result<Arc<Paper>, Fault> {
        let n: u64 = arg(q, "book")?;
        lock(&self.books)
            .get(&n)
            .cloned()
            .ok_or_else(|| Fault::new("no_book", format!("no workbook {n} is open")))
    }

    /// All of them with their numbers, in order.
    pub fn all(&self) -> Vec<(u64, Arc<Paper>)> {
        let mut all: Vec<_> = lock(&self.books).iter().map(|(n, p)| (*n, Arc::clone(p))).collect();
        all.sort_by_key(|b| b.0);
        all
    }

    /// Closes it, unless something is not saved and not to be lost.
    pub fn close(&self, q: &Value) -> Result<(), Fault> {
        let paper = self.get(q)?;
        paper.close(q["lose"] == true)?;
        lock(&self.books).remove(&arg(q, "book")?);
        Ok(())
    }
}

/// What a request gives as `name`.
pub fn arg<T: DeserializeOwned>(q: &Value, name: &str) -> Result<T, Fault> {
    serde_json::from_value(q[name].clone()).map_err(|e| format!("`{name}`: {e}").into())
}

/// Another folder for the data than the user's, once asked for.
static ELSEWHERE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The user's own desk.
pub fn desk() -> Result<Desk, Fault> {
    if let Some(folder) = lock(&ELSEWHERE).clone() {
        return Desk::at(folder);
    }
    Desk::at(data_folder().ok_or_else(|| Fault::new("no_home", "the user has no folder for data".into()))?)
}

/// The workbook a request is of, and the other one, `with`. Never the same:
/// it would wait for itself.
fn both(open: &Open, q: &Value) -> Result<(Arc<Paper>, Arc<Paper>), Fault> {
    if q["book"] == q["with"] {
        return Err(Fault::new("same_book", "a workbook compared with itself".into()));
    }
    Ok((open.get(q)?, open.get(&json!({"book": q["with"]}))?))
}

/// Adds the commands.
pub fn register(r: &mut Registry) -> Result<(), Taken> {
    let open = r.books();

    let o = Arc::clone(&open);
    r.command("book.new", move |q| {
        // As a template is: one of a file, or one of the program's own.
        let (path, password): (Option<PathBuf>, Option<String>) = (arg(q, "path")?, arg(q, "password")?);
        if let Some(path) = path {
            return Ok(json!(o.add(desk()?.new_from(&path, password.as_deref())?)));
        }
        if let Some(own) = arg::<Option<Own>>(q, "template")? {
            let l = arg(q, "language")?;
            return Ok(json!(o.add(desk()?.new_with(|b| template::put(own, l, b))?)));
        }
        // With a first sheet, of this name.
        let first: Option<String> = arg(q, "sheet")?;
        let begin = |b: &mut Workbook| {
            first.map_or(Ok(()), |name| b.change(&Change::AddSheet { name, before: None }).map(drop))
        };
        Ok(json!(o.add(desk()?.new_with(begin)?)))
    })?;
    let o = Arc::clone(&open);
    r.command("book.close", move |q| o.close(q).map(|()| Value::Null))?;
    let o = Arc::clone(&open);
    r.command("book.open", move |q| {
        let (path, password): (PathBuf, Option<String>) = (arg(q, "path")?, arg(q, "password")?);
        Ok(json!(o.add(desk()?.open(&path, password.as_deref())?)))
    })?;
    let o = Arc::clone(&open);
    r.command("book.recover", move |q| {
        let password: Option<String> = arg(q, "password")?;
        Ok(json!(o.add(desk()?.recover(arg(q, "left")?, password.as_deref())?)))
    })?;
    let o = Arc::clone(&open);
    r.command("book.save", move |q| {
        let to: Option<PathBuf> = arg(q, "path")?;
        o.get(q)?.save(to.as_deref(), q["over"] == true).map(|()| Value::Null)
    })?;
    let o = Arc::clone(&open);
    r.command("book.save_template", move |q| {
        o.get(q)?.save_template(&arg::<PathBuf>(q, "path")?).map(|()| Value::Null)
    })?;
    r.command("earlier.list", |q| Ok(json!(desk()?.earlier(&arg::<PathBuf>(q, "path")?)?)))?;
    r.command("earlier.keep", |q| {
        let name: Option<String> = arg(q, "name")?;
        desk()?.keep(&arg::<PathBuf>(q, "path")?, name.as_deref()).map(|()| Value::Null)
    })?;
    r.command("earlier.drop", |q| {
        desk()?.drop_earlier(&arg::<PathBuf>(q, "path")?, arg(q, "at")?).map(|()| Value::Null)
    })?;
    r.command("earlier.go_back", |q| {
        desk()?.go_back(&arg::<PathBuf>(q, "path")?, arg(q, "at")?).map(|()| Value::Null)
    })?;
    let o = Arc::clone(&open);
    r.command("earlier.open", move |q| {
        let (path, password): (PathBuf, Option<String>) = (arg(q, "path")?, arg(q, "password")?);
        // The workbook it is of, if that is open.
        let of = if q["book"].is_null() { None } else { o.get(q)?.sealed() };
        Ok(json!(o.add(desk()?.open_earlier(&path, arg(q, "at")?, password.as_deref(), of.as_ref())?)))
    })?;
    let o = Arc::clone(&open);
    r.command("book.password", move |q| {
        let password: Option<String> = arg(q, "password")?;
        o.get(q)?.set_password(password.as_deref()).map(|()| Value::Null)
    })?;
    let o = Arc::clone(&open);
    r.command("book.describe", move |q| {
        let paper = o.get(q)?;
        let mut d = paper.with(|b| {
            if let Some(l) = arg::<Option<Language>>(q, "language")? {
                b.speak(l);
            }
            Ok(b.describe())
        })?;
        d["file"] = paper.describe()?;
        Ok(d)
    })?;
    r.command("desk.at", |q| {
        *lock(&ELSEWHERE) = arg(q, "folder")?;
        Ok(Value::Null)
    })?;
    r.command("desk.clock", |q| {
        set_ahead(arg(q, "ahead")?);
        Ok(Value::Null)
    })?;
    r.command("desk.left", |_| Ok(json!(desk()?.left()?)))?;
    r.command("desk.forget", |q| desk()?.forget(arg(q, "left")?).map(|()| Value::Null))?;
    r.command("desk.settings", |_| Ok(desk()?.settings()))?;
    r.command("desk.set", |q| {
        desk()?.set(&arg::<String>(q, "name")?, q["value"].clone()).map(|()| Value::Null)
    })?;
    r.command("desk.recent", |_| Ok(json!(desk()?.recent())))?;

    r.command("value.read", |q| {
        let (l, kind, text): (Language, Kind, String) =
            (arg(q, "language")?, arg(q, "kind")?, arg(q, "text")?);
        Ok(json!(l.read(kind, &text)?))
    })?;
    r.command("value.show", |q| {
        let (l, kind, value): (Language, Kind, String) =
            (arg(q, "language")?, arg(q, "kind")?, arg(q, "value")?);
        let style: Option<Style> = arg(q, "style")?;
        Ok(json!(l.show_as(kind, &value, &style.unwrap_or_default())))
    })?;
    // One that is read only can be looked at in any way, but that is not kept.
    let o = Arc::clone(&open);
    r.command("view.look", move |q| {
        let paper = o.get(q)?;
        let keep = paper.writable().is_ok();
        paper.with(|b| {
            let view = arg(q, "view")?;
            b.speak(arg(q, "language")?);
            b.refresh()?;
            let count = b.look(view, arg(q, "look")?, arg(q, "language")?)?;
            if keep {
                b.keep_look(view)?;
            }
            Ok(json!(count))
        })
    })?;

    r.command("formula.functions", |q| Ok(formula::describe(arg(q, "language")?)))?;

    // Each of an open workbook; those that change it are for one that is not read only.
    let o = Arc::clone(&open);
    r.command("view.below", move |q| {
        let asked = o.get(q)?.with(|b| {
            b.speak(arg(q, "language")?);
            b.refresh()?;
            b.ask_below(arg(q, "view")?)
        })?;
        Ok(json!(asked.answer()?))
    })?;
    let o = Arc::clone(&open);
    r.command("summary.read", move |q| {
        let asked = o.get(q)?.with(|b| {
            b.speak(arg(q, "language")?);
            b.refresh()?;
            let sheet = arg(q, "sheet")?;
            let shape = b.shape(sheet).cloned();
            let shape = shape.ok_or_else(|| Fault::new("not_a_summary", "it is no summary".into()))?;
            b.summarise(shape.of, &shape.ask)
        })?;
        asked.answer(arg(q, "limit")?)
    })?;
    let o = Arc::clone(&open);
    r.command("states.compare", move |q| {
        let (now, then) = both(&o, q)?;
        let (l, limit) = (arg(q, "language")?, arg(q, "limit")?);
        now.with(|a| then.with(|b| crate::compare(a, b, l, limit)))
    })?;
    let o = Arc::clone(&open);
    r.command("column.choices", {
        let o = Arc::clone(&open);
        move |q| {
            o.get(q)?.with(|b| {
                b.speak(arg(q, "language")?);
                b.choices_from(arg(q, "column")?, q["sought"].as_str().unwrap_or(""), 200)
            })
        }
    })?;
    r.command("column.bring_over", {
        let o = Arc::clone(&open);
        move |q| {
            let paper = o.get(q)?;
            paper.writable()?;
            paper.with(|b| {
                Ok(json!(b.bring_over(arg(q, "column")?, arg(q, "other")?, arg(q, "language")?)?))
            })
        }
    })?;
    r.command("column.beside", {
        let o = Arc::clone(&open);
        move |q| {
            o.get(q)?.with(|b| {
                let all = b.beside_from(arg(q, "column")?)?;
                Ok(all.iter().map(|c| json!({"id": c.id, "name": c.name})).collect())
            })
        }
    })?;
    r.command("states.take_back", move |q| {
        let (now, then) = both(&o, q)?;
        let what = arg(q, "what")?;
        now.writable()?;
        now.with(|a| then.with(|b| crate::take_back(a, b, &what))).map(|()| Value::Null)
    })?;
    let mut on = |name: &'static str, f: fn(&mut Workbook, &Value) -> Result<Value, Fault>| {
        let o = Arc::clone(&open);
        r.command(name, move |q| {
            let paper = o.get(q)?;
            let changes = [
                "enter",
                "looked_over",
                "formula",
                "paste",
                "fill",
                "empty",
                "delete_rows",
                "insert_rows",
                "replace",
                "set_kind",
                "names",
                "style",
                "clear_style",
            ];
            if name.starts_with("book.") || changes.iter().any(|c| name.strip_prefix("view.") == Some(c)) {
                paper.writable()?;
            }
            if name == "view.write_row" {
                if q["row"].is_null() { paper.may_add() } else { paper.writable() }?;
            }
            paper.with(|b| {
                if let Some(l) = arg::<Option<Language>>(q, "language")? {
                    b.speak(l);
                    b.refresh()?;
                }
                f(b, q)
            })
        })
    };
    on("book.change", |b, q| Ok(json!({"new": b.change(&arg(q, "change")?)?})))?;
    on("book.undo", |b, _| Ok(json!(b.undo()?)))?;
    on("book.redo", |b, _| Ok(json!(b.redo()?)))?;
    on("formula.read", |b, q| {
        let known = b.known_columns(arg(q, "sheet")?);
        let place = if q["summary"] == true { formula::Place::Summary } else { formula::Place::Row };
        let text: String = arg(q, "text")?;
        let f = formula::accept(&text, arg(q, "language")?, place, arg(q, "column")?, &known)?;
        Ok(json!({"stored": f.stored, "gives": f.gives.kind()}))
    })?;
    on("formula.help", |b, q| {
        let text: String = arg(q, "text")?;
        b.help(arg(q, "view")?, arg(q, "row")?, arg(q, "column")?, &text, arg(q, "caret")?)
    })?;
    on("formula.show", |b, q| {
        let known = b.known_columns(arg(q, "sheet")?);
        Ok(json!(formula::show(&arg::<String>(q, "stored")?, arg(q, "language")?, &known)?))
    })?;
    on("view.open", |b, q| {
        let sheet = arg(q, "sheet")?;
        let (view, count) = b.view(sheet)?;
        Ok(json!({"view": view, "count": count, "look": b.last_look(sheet)}))
    })?;
    on("view.close", |b, q| {
        b.close_view(arg(q, "view")?);
        Ok(Value::Null)
    })?;
    on("page.fill", |b, q| {
        let form = arg(q, "form")?;
        Ok(json!(b.fill_page(
            arg(q, "view")?,
            &form,
            arg(q, "from")?,
            arg(q, "count")?,
            arg(q, "language")?
        )?))
    })?;
    on("summary.likely", |b, q| {
        let view = arg(q, "view")?;
        let (sheet, filters) = (b.tab_of(view)?, b.how_seen(view)?.filters.clone());
        Ok(json!(b.likely(sheet, &arg::<Vec<Id>>(q, "columns")?, filters)?))
    })?;
    on("view.find", |b, q| Ok(json!(b.find(arg(q, "view")?, arg(q, "row")?)?)))?;
    on("view.enter", |b, q| {
        let cells: Vec<Vec<Option<String>>> = arg(q, "cells")?;
        b.enter(arg(q, "view")?, arg(q, "top")?, arg(q, "left")?, &cells, &arg(q, "how")?)
            .map(|()| Value::Null)
    })?;
    on("view.write_row", |b, q| {
        let cells = arg(q, "cells")?;
        b.write_row(arg(q, "view")?, arg(q, "row")?, &cells, &arg(q, "how")?).map(|()| Value::Null)
    })?;
    on("view.try_row", |b, q| {
        b.try_row(arg(q, "view")?, arg(q, "row")?, &arg(q, "cells")?, arg(q, "language")?)
    })?;
    on("view.formula", |b, q| {
        let text: String = arg(q, "text")?;
        b.enter_formula(
            arg(q, "view")?,
            (arg(q, "row")?, arg(q, "column")?),
            &text,
            &arg(q, "how")?,
            arg(q, "whole")?,
            q["over"] == true,
        )
        .map(|w| json!(w))
    })?;
    on("view.paste", |b, q| {
        let text: String = arg(q, "text")?;
        let (to, names) = b.paste(arg(q, "view")?, arg(q, "at")?, &text, &arg(q, "how")?)?;
        let mut to = json!(to);
        to["names"] = names.into();
        Ok(to)
    })?;
    on("view.fill", |b, q| {
        b.fill(arg(q, "view")?, arg(q, "from")?, arg(q, "to")?, &arg(q, "how")?).map(|()| Value::Null)
    })?;
    on("view.repeat", |b, q| {
        b.repeat(arg(q, "view")?, arg(q, "from")?, arg(q, "to")?).map(|()| Value::Null)
    })?;
    on("view.merged", |b, q| Ok(json!(b.merged(arg(q, "view")?)?)))?;
    on("view.merge", |b, q| {
        b.merge(arg(q, "view")?, arg(q, "at")?, q["apart"] == true, q["over"] == true).map(|()| Value::Null)
    })?;
    on("view.frame", |b, q| {
        let line: Option<String> = arg(q, "line")?;
        b.frame(arg(q, "view")?, arg(q, "at")?, line.as_deref()).map(|()| Value::Null)
    })?;
    on("view.empty", |b, q| b.empty(arg(q, "view")?, arg(q, "at")?).map(|()| Value::Null))?;
    on("view.delete_rows", |b, q| {
        b.delete_rows(arg(q, "view")?, arg(q, "from")?, arg(q, "to")?).map(|()| Value::Null)
    })?;
    on("view.insert_rows", |b, q| {
        b.insert_rows(arg(q, "view")?, arg(q, "at")?, arg(q, "count")?).map(|()| Value::Null)
    })?;
    on("view.left_out", |b, q| b.left_out(arg(q, "view")?, arg(q, "row")?, arg(q, "column")?))?;
    on("view.style_of", |b, q| b.look_of(arg(q, "view")?, arg(q, "row")?, arg(q, "column")?))?;
    on("view.style", |b, q| {
        b.set_style(arg(q, "view")?, arg(q, "at")?, arg(q, "level")?, &arg(q, "set")?).map(|()| Value::Null)
    })?;
    on("view.clear_style", |b, q| {
        b.clear_style(arg(q, "view")?, arg(q, "at")?, arg(q, "level")?).map(|()| Value::Null)
    })?;
    on("view.different", |b, q| {
        let limit: Option<usize> = arg(q, "limit")?;
        b.different(arg(q, "view")?, arg(q, "column")?, arg(q, "language")?, limit.unwrap_or(usize::MAX))
    })?;
    on("view.search", |b, q| {
        let from = (arg(q, "row")?, arg(q, "column")?);
        Ok(json!(b.search(
            arg(q, "view")?,
            &arg(q, "sought")?,
            from,
            q["back"] == true,
            arg(q, "language")?
        )?))
    })?;
    on("view.replace", |b, q| {
        let (with, at): (String, _) = (arg(q, "with")?, arg(q, "at")?);
        Ok(json!(b.replace(arg(q, "view")?, &arg(q, "sought")?, &with, at, arg(q, "language")?)?))
    })?;
    on("view.preview_kind", |b, q| {
        b.preview_kind(arg(q, "view")?, arg(q, "column")?, arg(q, "kind")?, arg(q, "language")?)
    })?;
    on("view.set_kind", |b, q| {
        b.set_kind(arg(q, "view")?, arg(q, "column")?, arg(q, "kind")?, arg(q, "language")?)
            .map(|()| Value::Null)
    })?;
    on("view.names", |b, q| {
        b.names_from(arg(q, "view")?, arg(q, "row")?, arg(q, "language")?).map(|()| Value::Null)
    })?;
    on("view.copy", |b, q| {
        Ok(json!(b.copy(arg(q, "view")?, arg(q, "at")?, arg(q, "language")?, q["cut"] == true)?))
    })?;
    on("view.looked_over", |b, q| b.looked_over(arg(q, "view")?, &arg(q, "at")?).map(|()| Value::Null))?;
    on("view.rows", |b, q| {
        let view = arg(q, "view")?;
        let (from, count) = (arg(q, "from")?, arg(q, "count")?);
        let looks = if q["styled"] == true {
            let ids = b.ids(view, from, from + count)?;
            Some(b.looks(view, &ids)?)
        } else {
            None
        };
        let rows = match arg::<Option<Language>>(q, "language")? {
            Some(l) => {
                let limit: Option<usize> = arg(q, "limit")?;
                b.shown(view, from, count, l, limit.unwrap_or(usize::MAX), looks.as_ref())?
            }
            None => b.rows(view, from, count)?,
        };
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(id, values)| {
                std::iter::once(json!(id)).chain(values.into_iter().map(|v| json!(v))).collect()
            })
            .collect();
        let mut is = json!({"count": b.count(view)?, "all": b.count_all(view)?, "rows": rows});
        if arg::<Option<Language>>(q, "language")?.is_some() {
            let ids = b.ids(view, from, from + count)?;
            is["reasons"] = json!(b.reasons(view, &ids)?);
            is["own"] = json!(b.own_cells(view, &ids)?);
            is["left"] = json!(b.leaving(view, &ids)?);
            is["made"] = json!(b.made(view, &ids)?);
            if b.is_free(b.sheet_of(view)?) {
                // Which stand on the right, as their columns do not tell it.
                let right = |v: &Option<String>| {
                    let kind = v.as_deref().map(|v| Kind::Free.of(v).0);
                    matches!(kind, Some(Kind::Number | Kind::Date | Kind::Moment))
                };
                let rows = b.rows(view, from, count)?;
                let at = |(_, r): &(crate::Id, Vec<Option<String>>)| -> Vec<usize> {
                    r.iter().enumerate().filter(|(_, v)| right(v)).map(|(j, _)| j).collect()
                };
                is["right"] = json!(rows.iter().map(at).collect::<Vec<_>>());
            }
        }
        if let Some(l) = looks {
            (is["styles"], is["looks"]) = (json!(l.each), json!(l.cells));
        }
        Ok(is)
    })
}
