// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Data sources (`PLAN.md` §17): sheets that show another workbook's or a
//! database's table, and are only read. A workbook opened from a file never
//! connects anywhere by itself: only to where the user of this computer has
//! connected before.

pub mod database;
mod keys;
pub mod place;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::{Drawn, Fault, Id, Kind, Link, Part, Registry, Taken, Waiting, Workbook, arg, commands};

use database::Reader;
use keys::Keys;
use place::From;

/// Where the user has connected to: in the program's own settings.
const SETTING: &str = "sources";

/// A place the user has agreed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Agreed {
    key: String,
    /// Its password is in the keychain.
    #[serde(default)]
    kept: bool,
}

fn agreed() -> Result<Vec<Agreed>, Fault> {
    Ok(serde_json::from_value(commands::desk()?.settings()[SETTING].clone()).unwrap_or_default())
}

fn agree(key: &str, kept: bool) -> Result<(), Fault> {
    let mut all = agreed()?;
    let kept = kept || all.iter().any(|a| a.key == key && a.kept);
    let now = Agreed { key: key.into(), kept };
    if all.contains(&now) {
        return Ok(());
    }
    all.retain(|a| a.key != key);
    all.push(now);
    commands::desk()?.set(SETTING, json!(all))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Tells whether a file is as it was, without reading it.
fn mark_of(path: &Path) -> Result<String, Fault> {
    let about = std::fs::metadata(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound { "no_file" } else { "unreachable" };
        Fault::new(code, e.to_string())
    })?;
    let at = about.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    Ok(format!("{} {}", at.map_or(0, |d| d.as_nanos()), about.len()))
}

/// The sheets of another workbook that have rows of their own.
fn sheets_of(b: &Workbook) -> Vec<Value> {
    let d = b.describe();
    let all = d["sheets"].as_array().cloned().unwrap_or_default();
    all.into_iter()
        .filter(|s| s["free"] == false && s["summary"].is_null())
        .map(|s| json!({"id": s["id"], "name": s["name"]}))
        .collect()
}

fn draw_sheet(b: &mut Workbook, sheet: Id) -> Result<Drawn, Fault> {
    if !sheets_of(b).iter().any(|s| s["id"] == json!(sheet)) {
        return Err(Fault::new("no_table", format!("no sheet {sheet}")));
    }
    b.refresh()?;
    let (view, count) = b.view(sheet)?;
    let columns = b.columns_seen(view)?;
    let rows = b.rows(view, 0, count)?;
    b.close_view(view);
    if columns.is_empty() {
        return Err(Fault::new("no_columns", "nothing in it can be shown".into()));
    }
    let kind = |k| if k == Kind::Choice { Kind::Text } else { k };
    Ok(Drawn {
        columns: columns.into_iter().map(|c| (c.name, kind(c.kind))).collect(),
        rows: rows.into_iter().map(|(id, r)| (id.to_string(), r)).collect(),
        fixed: vec![],
    })
}

/// A password that came with a request, and whether to keep it.
#[derive(Default, Deserialize)]
struct Given {
    password: Option<String>,
    #[serde(default)]
    keep: bool,
}

impl Given {
    fn of(q: &Value) -> Result<Self, Fault> {
        Ok(Self { password: arg(q, "password")?, keep: q["keep"] == true })
    }
}

/// Does `f` with the password for a place, and remembers one that was right:
/// by then the user has agreed to the place too.
fn with_key<T>(
    keys: &Keys,
    from: &From,
    given: &Given,
    f: impl FnOnce(Option<&str>) -> Result<T, Fault>,
) -> Result<T, Fault> {
    let key = from.key();
    let kept = agreed()?.iter().any(|a| a.key == key && a.kept);
    let password = given.password.clone().or_else(|| keys.get(&key, kept));
    let done = f(password.as_deref()).map_err(|e| {
        // Refused without one: it is only to be asked for.
        let asks = matches!(e.code, "login_refused" | "locked") && password.is_none();
        if asks { Fault::new("needs_password", e.text) } else { e }
    })?;
    if let Some(p) = &given.password {
        keys.set(&key, p, given.keep)?;
    }
    agree(&key, given.keep && given.password.is_some())?;
    Ok(done)
}

fn reader(from: &From, password: Option<&str>, write: bool) -> Result<Box<dyn Reader>, Fault> {
    match from {
        From::Postgres(s) => database::postgres(s, password, write),
        From::Nucleus(s) => database::nucleus(s, password, write),
        From::Book { .. } => Err("a file is no database".into()),
    }
}

/// What was read, with what was left out; none if nothing changed since `mark`.
struct Got {
    drawn: Option<Drawn>,
    left_out: Vec<String>,
    mark: Option<String>,
}

fn get(from: &From, mark: Option<&str>, password: Option<&str>, work: bool) -> Result<Got, Fault> {
    match from {
        From::Book { .. } if work => Err(Fault::new("no_key", "a file is only read".into())),
        From::Book { path, sheet } => {
            let is = mark_of(path)?;
            if mark == Some(&is) {
                return Ok(Got { drawn: None, left_out: vec![], mark: Some(is) });
            }
            let paper = commands::desk()?.peek(path, password)?;
            let drawn = paper.with(|b| draw_sheet(b, *sheet));
            paper.close(true)?;
            Ok(Got { drawn: Some(drawn?), left_out: vec![], mark: Some(is) })
        }
        From::Postgres(s) | From::Nucleus(s) => {
            let mut r = reader(from, password, false)?;
            let (drawn, left_out) = database::read(&mut *r, &s.schema, &s.table, work)?;
            Ok(Got { drawn: Some(drawn), left_out, mark: None })
        }
    }
}

fn place_of(link: &Link) -> Result<From, Fault> {
    serde_json::from_value(link.from.clone())
        .map_err(|e| Fault::new("newer", format!("a place of a newer program: {e}")))
}

/// Data sources.
pub struct Sources;

impl Part for Sources {
    fn name(&self) -> &'static str {
        "sources"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        let keys = Arc::new(Keys::default());
        // What can be shown there. The user asks for it, and so agrees to the place.
        let k = Arc::clone(&keys);
        r.command("sources.look", move |q| {
            let from: From = arg(q, "from")?;
            with_key(&k, &from, &Given::of(q)?, |p| match &from {
                From::Book { path, .. } => {
                    let paper = commands::desk()?.peek(path, p)?;
                    let all = paper.with(|b| Ok(sheets_of(b)));
                    paper.close(true)?;
                    Ok(json!(all?))
                }
                _ => Ok(json!(database::tables(&mut *reader(&from, p, false)?)?)),
            })
        })?;
        let (books, k) = (r.books(), Arc::clone(&keys));
        r.command("sources.add", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            let from: From = arg(q, "from")?;
            let work = q["work"] == true;
            // Read before the workbook is asked for, which goes on meanwhile.
            let got = with_key(&k, &from, &Given::of(q)?, |p| get(&from, None, p, work))?;
            let link = Link {
                from: json!(from),
                at: now(),
                every: arg(q, "every")?,
                mark: got.mark,
                ..Link::default()
            };
            let name: String = arg(q, "name")?;
            let drawn = got.drawn.unwrap_or_default();
            let (sheet, is) = paper.with(|b| {
                if work { b.add_worked(&name, drawn, link) } else { b.add_link(&name, drawn, link) }
            })?;
            Ok(json!({"sheet": sheet, "is": is, "left_out": got.left_out}))
        })?;
        // What is sent is not read again meanwhile, as it was before.
        let sending = Arc::new(Mutex::new(()));
        let at_a_time = Arc::clone(&sending);
        let (books, k) = (r.books(), Arc::clone(&keys));
        r.command("sources.send", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            let sheet: Id = arg(q, "sheet")?;
            let _one = sending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let (link, cells) = paper.with(|b| {
                let all = b.waiting(sheet)?;
                let named = |w: Waiting| Some((b.called(sheet, w.column)?.to_string(), w));
                Ok((b.link(sheet).cloned(), all.into_iter().filter_map(named).collect::<Vec<_>>()))
            })?;
            let link = link.ok_or_else(|| Fault::new("no_link", "it is from nowhere".into()))?;
            if !cells.is_empty() {
                let from = place_of(&link)?;
                if q["agree"] != true && !agreed()?.iter().any(|a| a.key == from.key()) {
                    return Err(Fault::new("not_agreed", "nobody here has connected there yet".into()));
                }
                let (From::Postgres(at) | From::Nucleus(at)) = &from else {
                    return Err("a file is only read".into());
                };
                let (done, stopped) = with_key(&k, &from, &Given::of(q)?, |p| {
                    Ok(database::write(&mut *reader(&from, p, true)?, &at.schema, &at.table, cells))
                })?;
                paper.with(|b| b.sent(sheet, done))?;
                if let Some(e) = stopped {
                    return Err(e);
                }
            }
            let (waits, asks) = paper.with(|b| b.waits(sheet))?;
            Ok(json!({"waits": waits, "asks": asks}))
        })?;
        let books = r.books();
        r.command("sources.waits", move |q| {
            let sheet: Id = arg(q, "sheet")?;
            let (waits, asks) = books.get(q)?.with(|b| b.waits(sheet))?;
            Ok(json!({"waits": waits, "asks": asks}))
        })?;
        let books = r.books();
        r.command("sources.questions", move |q| {
            let sheet: Id = arg(q, "sheet")?;
            Ok(json!(books.get(q)?.with(|b| b.questions(sheet))?))
        })?;
        let books = r.books();
        r.command("sources.answer", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            let which: Vec<(Id, Id, Option<String>)> = arg(q, "which")?;
            let n = paper.with(|b| b.answer(arg(q, "sheet")?, &which, q["over"] == true))?;
            Ok(json!(n))
        })?;
        let (books, k) = (r.books(), Arc::clone(&keys));
        r.command("sources.renew", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            let sheet: Id = arg(q, "sheet")?;
            let link = paper.with(|b| Ok(b.link(sheet).cloned()))?;
            let link = link.ok_or_else(|| Fault::new("no_link", "it is from nowhere".into()))?;
            // It can have gone elsewhere.
            let to: Option<From> = arg(q, "from")?;
            let from = match to {
                Some(f) => f,
                None => place_of(&link)?,
            };
            if q["agree"] != true && !agreed()?.iter().any(|a| a.key == from.key()) {
                return Err(Fault::new("not_agreed", "nobody here has connected there yet".into()));
            }
            let _one = at_a_time.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mark = link.mark.as_deref().filter(|_| link.from == json!(from));
            let got = with_key(&k, &from, &Given::of(q)?, |p| get(&from, mark, p, link.key.is_some()))?;
            let is =
                Link { from: json!(from), at: now(), every: link.every, mark: got.mark, ..Link::default() };
            let is = paper.with(|b| match got.drawn {
                Some(d) => Ok(json!(b.renew_link(sheet, d, is.clone())?)),
                None => Ok(Value::Null),
            })?;
            Ok(json!({"is": is, "left_out": got.left_out}))
        })?;
        let books = r.books();
        r.command("sources.every", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            paper.with(|b| b.set_link_every(arg(q, "sheet")?, arg(q, "every")?)).map(|()| Value::Null)
        })?;
        let books = r.books();
        r.command("sources.unlink", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            paper.with(|b| b.unlink(arg(q, "sheet")?)).map(|()| Value::Null)
        })
    }
}
