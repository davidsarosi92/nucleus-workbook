// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sheets that are a database's table to work on (`PLAN.md` §15): what is
//! written into their cells waits here until it is written there too, together
//! with what the cell held before. There it is written only if the cell still
//! holds that. Otherwise what is there now is shown, and one's own value is
//! kept as a question: write it over, or let it go.
//!
//! Sending is for the part that knows the database; here it is only kept.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::{Value, json};

use crate::Id;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::link::{Drawn, Link, Renewed};
use crate::step::{self, Cell, Column, MANY, Step};
use crate::workbook::Workbook;

/// `was` is what the database last had there; `mine` what one wrote, where it
/// was not taken, and `why`; `key` what the row was known by, if it is gone.
pub(crate) const TABLE: &str = "CREATE TABLE IF NOT EXISTS wb_waits (at text PRIMARY KEY, sheet uuid NOT NULL, \
     line uuid NOT NULL, col uuid NOT NULL, was text, mine text, asked boolean NOT NULL, why text, key text)";

/// A cell that is to be written into the database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    /// Its row.
    pub row: Id,
    /// Its column.
    pub column: Id,
    /// What the row is known by there.
    pub key: String,
    /// What the database is to have still.
    pub was: Option<String>,
    /// What is written.
    pub now: Option<String>,
}

/// What became of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sent {
    /// It is there, as this.
    There(Option<String>),
    /// Somebody else had written this meanwhile.
    Other(Option<String>),
    /// The row is no longer there.
    Gone,
    /// The database does not take it, and says why. It has what it had.
    Refused(String),
}

/// A question that waits for its answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Question {
    /// The row, and its column.
    pub row: Id,
    /// The column.
    pub column: Id,
    /// Its row by its first text that is not empty, else by its key.
    pub name: String,
    /// What the row is known by there, if it is gone.
    pub gone: Option<String>,
    /// What was there when one wrote.
    pub was: Option<String>,
    /// What one wrote.
    pub mine: Option<String>,
    /// What is there now.
    pub now: Option<String>,
    /// Why it was not taken; nothing: somebody else was first.
    pub why: Option<String>,
}

fn at(row: Id, column: Id) -> String {
    format!("{}{}", row.plain(), column.plain())
}

struct Entry {
    row: Id,
    column: Id,
    was: Option<String>,
    mine: Option<String>,
    asked: bool,
    why: Option<String>,
    key: Option<String>,
}

/// The file no longer has all of it.
fn changed(e: &mut Engine) -> Result<(), Fault> {
    e.rows("UPDATE wb_meta SET value = (value::bigint + 1)::text WHERE key = 'changes'", &[]).map(drop)
}

fn put(e: &mut Engine, sheet: Id, all: &[Entry]) -> Result<(), Fault> {
    for part in all.chunks(MANY) {
        let part: Vec<Value> = part
            .iter()
            .map(|w| {
                json!([
                    at(w.row, w.column),
                    w.row,
                    w.column,
                    w.was,
                    w.mine,
                    w.asked.to_string(),
                    w.why,
                    w.key
                ])
            })
            .collect();
        e.rows(
            "INSERT INTO wb_waits (at, sheet, line, col, was, mine, asked, why, key) \
             SELECT x->>0, $2::uuid, (x->>1)::uuid, (x->>2)::uuid, x->>3, x->>4, (x->>5)::boolean, x->>6, x->>7 \
             FROM json_array_elements($1::json) AS x ON CONFLICT (at) DO UPDATE SET was = excluded.was, \
             mine = excluded.mine, asked = excluded.asked, why = excluded.why, key = excluded.key",
            &[&Value::from(part).to_string(), &sheet.to_string()],
        )?;
    }
    if all.is_empty() { Ok(()) } else { changed(e) }
}

fn drop_all(e: &mut Engine, all: &[(Id, Id)]) -> Result<(), Fault> {
    for part in all.chunks(MANY) {
        let part: Vec<String> = part.iter().map(|(r, c)| at(*r, *c)).collect();
        let sql = "DELETE FROM wb_waits USING unnest($1::text[]) AS v(at) WHERE wb_waits.at = v.at";
        e.rows(sql, &[&format!("{{{}}}", part.join(","))])?;
    }
    if all.is_empty() { Ok(()) } else { changed(e) }
}

fn entries(e: &mut Engine, sheet: Id) -> Result<Vec<Entry>, Fault> {
    let sql = "SELECT line::text, col::text, was, mine, asked::text, why, key FROM wb_waits \
               WHERE sheet = $1::uuid ORDER BY at";
    e.rows(sql, &[&sheet.to_string()])?
        .into_iter()
        .map(|r| {
            let [row, column, was, mine, asked, why, key] =
                <[_; 7]>::try_from(r).map_err(|_| "seven are asked for")?;
            Ok(Entry {
                row: row.ok_or("no row")?.parse()?,
                column: column.ok_or("no column")?.parse()?,
                was,
                mine,
                asked: asked.as_deref() == Some("true"),
                why,
                key,
            })
        })
        .collect()
}

/// Remembers that cells of a column were written, by the step that would take
/// it back.
pub(crate) fn note(e: &mut Engine, sheet: Id, column: Id, back: &[Cell]) -> Result<(), Fault> {
    let had: HashMap<Id, Entry> =
        entries(e, sheet)?.into_iter().filter(|w| w.column == column).map(|w| (w.row, w)).collect();
    let (mut set, mut gone) = (vec![], vec![]);
    for c in back {
        let now = c.over.clone().flatten();
        match had.get(&c.row) {
            // As the database has it again.
            Some(w) if !w.asked && w.was == now => gone.push((c.row, column)),
            Some(w) if !w.asked => {}
            // A new value answers the question.
            _ => set.push(Entry {
                row: c.row,
                column,
                was: c.value.clone(),
                mine: None,
                asked: false,
                why: None,
                key: None,
            }),
        }
    }
    put(e, sheet, &set)?;
    drop_all(e, &gone)
}

impl Workbook {
    /// The field with what a row is known by, of a sheet one works on.
    pub(crate) fn key_field(&self, sheet: Id) -> Option<&str> {
        self.link(sheet)?.key.as_deref()
    }

    /// The columns of such a sheet, by their fields.
    pub(crate) fn worked(&self, sheet: Id) -> HashMap<String, Id> {
        if self.key_field(sheet).is_none() {
            return HashMap::new();
        }
        let drawn = self.drawn(sheet);
        self.every_column(sheet).filter(|c| drawn.contains(&c.id)).map(|c| (c.field.clone(), c.id)).collect()
    }

    /// What a column of such a sheet is called in the database.
    pub fn called(&self, sheet: Id, column: Id) -> Option<&str> {
        self.source(sheet)?.columns.iter().find(|c| c.1 == column).map(|c| c.0.as_str())
    }

    /// Whether a field of such a sheet is one the database does not let be
    /// written: a key, or something computed there.
    pub(crate) fn is_fixed(&self, sheet: Id, field: &str) -> bool {
        let Some(link) = self.link(sheet) else { return false };
        let id = self.worked(sheet).get(field).copied();
        id.and_then(|id| self.called(sheet, id)).is_some_and(|n| link.fixed.iter().any(|f| f == n))
    }

    /// How many cells wait to be written into the database, and how many
    /// questions there are.
    pub fn waits(&mut self, sheet: Id) -> Result<(usize, usize), Fault> {
        let all = entries(self.engine_mut(), sheet)?;
        let asked = all.iter().filter(|w| w.asked).count();
        Ok((all.len() - asked, asked))
    }

    /// The cells of some rows, by row and column.
    fn cells_of(&mut self, sheet: Id, all: &[(Id, Id)]) -> Result<HashMap<(Id, Id), Option<String>>, Fault> {
        let columns: Vec<Column> = self.every_column(sheet).cloned().collect();
        let mut by: HashMap<Id, Vec<Id>> = HashMap::new();
        for (r, c) in all {
            by.entry(*c).or_default().push(*r);
        }
        let mut out = HashMap::new();
        for (c, rows) in by {
            let Some(field) = columns.iter().find(|o| o.id == c).map(|o| &o.field) else { continue };
            let read =
                step::look(self.engine_mut(), &step::table(sheet), &format!(", t.{field}::text"), &rows)?;
            out.extend(read.into_iter().map(|(r, mut v)| ((r, c), v.pop().flatten())));
        }
        Ok(out)
    }

    /// What is to be written into the database.
    pub fn waiting(&mut self, sheet: Id) -> Result<Vec<Waiting>, Fault> {
        let key = self.key_field(sheet).ok_or_else(|| Fault::new("no_link", "nobody works on it".into()))?;
        let what = format!(", t.{key}");
        let all: Vec<Entry> = entries(self.engine_mut(), sheet)?.into_iter().filter(|w| !w.asked).collect();
        let rows: Vec<Id> = all.iter().map(|w| w.row).collect::<HashSet<_>>().into_iter().collect();
        let keys = step::look(self.engine_mut(), &step::table(sheet), &what, &rows)?;
        let now = self.cells_of(sheet, &all.iter().map(|w| (w.row, w.column)).collect::<Vec<_>>())?;
        let of = |w: Entry| {
            Some(Waiting {
                key: keys.get(&w.row)?.first()?.clone()?,
                now: now.get(&(w.row, w.column))?.clone(),
                row: w.row,
                column: w.column,
                was: w.was,
            })
        };
        Ok(all.into_iter().filter_map(of).collect())
    }

    /// Keeps what became of them. What was written meanwhile waits on.
    pub fn sent(&mut self, sheet: Id, all: Vec<(Waiting, Sent)>) -> Result<(), Fault> {
        let places: Vec<(Id, Id)> = all.iter().map(|(w, _)| (w.row, w.column)).collect();
        let now = self.cells_of(sheet, &places)?;
        let kinds: HashMap<Id, (String, Kind)> =
            self.every_column(sheet).map(|c| (c.id, (c.field.clone(), c.kind))).collect();
        let (mut set, mut gone, mut write) = (vec![], vec![], HashMap::<Id, Vec<Cell>>::new());
        for (w, s) in all {
            let is = now.get(&(w.row, w.column)).cloned();
            // Written again since it was sent.
            let since = is.as_ref().is_some_and(|v| *v != w.now);
            let fitted = |v: Option<String>| v.and_then(|v| kinds.get(&w.column)?.1.check(&v).ok());
            let entry = |was, mine, asked, why, key| Entry {
                row: w.row,
                column: w.column,
                was,
                mine,
                asked,
                why,
                key,
            };
            let mut show = |v: Option<String>| {
                let c = Cell { row: w.row, value: v, over: Some(w.now.clone()) };
                write.entry(w.column).or_default().push(c);
            };
            match s {
                Sent::There(v) => {
                    let v = fitted(v);
                    if !since || is.as_ref() == Some(&v) {
                        gone.push((w.row, w.column));
                        show(v);
                    } else {
                        set.push(entry(v, None, false, None, None));
                    }
                }
                // What it held then is no longer there, so it is asked about when it is sent.
                Sent::Other(_) | Sent::Refused(_) if since => {}
                Sent::Other(v) => {
                    let v = fitted(v);
                    if v == w.now {
                        gone.push((w.row, w.column));
                    } else {
                        set.push(entry(w.was.clone(), w.now.clone(), true, None, None));
                        show(v);
                    }
                }
                Sent::Refused(why) => {
                    set.push(entry(w.was.clone(), w.now.clone(), true, Some(why), None));
                    show(w.was.clone());
                }
                Sent::Gone => {
                    let mine = is.flatten().or_else(|| w.now.clone());
                    set.push(entry(w.was.clone(), mine, true, None, Some(w.key.clone())));
                }
            }
        }
        let mut steps = vec![];
        for (c, cells) in write {
            if let Some((field, kind)) = kinds.get(&c) {
                steps.push(Step::Cells { sheet, field: field.clone(), kind: *kind, cells });
            }
        }
        self.go_from(steps, Some(sheet), |e| {
            put(e, sheet, &set)?;
            drop_all(e, &gone)
        })
        .map(drop)
    }

    /// The questions of a sheet.
    pub fn questions(&mut self, sheet: Id) -> Result<Vec<Question>, Fault> {
        let all: Vec<Entry> = entries(self.engine_mut(), sheet)?.into_iter().filter(|w| w.asked).collect();
        let now = self.cells_of(sheet, &all.iter().map(|w| (w.row, w.column)).collect::<Vec<_>>())?;
        let rows: Vec<Id> = all.iter().map(|w| w.row).collect::<HashSet<_>>().into_iter().collect();
        let mut texts: Vec<&Column> = self.columns(sheet).filter(|c| c.kind == Kind::Text).collect();
        texts.sort_by_key(|c| c.place);
        let key = self.key_field(sheet).unwrap_or("id");
        let what: String =
            texts.iter().map(|c| c.field.as_str()).chain([key]).map(|f| format!(", t.{f}::text")).collect();
        let names = step::look(self.engine_mut(), &step::table(sheet), &what, &rows)?;
        let name = |w: &Entry| {
            let is = names.get(&w.row).and_then(|r| r.iter().flatten().find(|v| !v.is_empty()));
            let key = is.or(w.key.as_ref()).cloned().unwrap_or_default();
            // A key is a list of texts.
            serde_json::from_str::<Vec<String>>(&key).map_or(key, |k| k.join(", "))
        };
        let of = |w: Entry| Question {
            name: name(&w),
            now: now.get(&(w.row, w.column)).cloned().flatten(),
            row: w.row,
            column: w.column,
            gone: w.key,
            was: w.was,
            mine: w.mine,
            why: w.why,
        };
        Ok(all.into_iter().map(of).collect())
    }

    /// Answers questions: `over` writes one's own values, as a change like any
    /// other, where the cell still holds what the question showed. The others
    /// are let go. How many were written.
    pub fn answer(
        &mut self,
        sheet: Id,
        which: &[(Id, Id, Option<String>)],
        over: bool,
    ) -> Result<usize, Fault> {
        let asked: Vec<Question> = self.questions(sheet)?;
        let mine = |r: Id, c: Id| asked.iter().find(|q| q.row == r && q.column == c);
        if !over {
            let all: Vec<(Id, Id)> =
                which.iter().filter(|(r, c, _)| mine(*r, *c).is_some()).map(|(r, c, _)| (*r, *c)).collect();
            return self.go_from(vec![], None, |e| drop_all(e, &all)).map(|_| 0);
        }
        let mut by: HashMap<Id, Vec<Cell>> = HashMap::new();
        for (r, c, shown) in which {
            let Some(q) = mine(*r, *c).filter(|q| q.gone.is_none() && q.now == *shown) else { continue };
            by.entry(*c).or_default().push(Cell {
                row: *r,
                value: q.mine.clone(),
                over: Some(shown.clone()),
            });
        }
        let n = by.values().map(Vec::len).sum();
        let columns: Vec<Column> = self.every_column(sheet).cloned().collect();
        let steps = by.into_iter().filter_map(|(id, cells)| {
            let c = columns.iter().find(|c| c.id == id)?;
            Some(Step::Cells { sheet, field: c.field.clone(), kind: c.kind, cells })
        });
        let steps = steps.collect();
        self.done("overwrite", steps)?;
        Ok(n)
    }

    /// Takes what was read from the database: all but the cells that wait. It
    /// is not undone, as that would write old values over those of others.
    pub(crate) fn renew_worked(&mut self, sheet: Id, mut drawn: Drawn, link: Link) -> Result<Renewed, Fault> {
        let waits: Vec<Entry> = entries(self.engine_mut(), sheet)?.into_iter().filter(|w| !w.asked).collect();
        let places: Vec<(Id, Id)> = waits.iter().map(|w| (w.row, w.column)).collect();
        let now = self.cells_of(sheet, &places)?;
        let names: HashMap<Id, String> = self
            .source(sheet)
            .map(|s| s.columns.iter().map(|(n, id)| (*id, n.clone())).collect())
            .unwrap_or_default();
        let order: HashMap<&str, usize> =
            drawn.columns.iter().enumerate().map(|(i, c)| (c.0.as_str(), i)).collect();
        let mut keep: HashMap<Id, Vec<(usize, Option<String>)>> = HashMap::new();
        for ((r, c), v) in &now {
            if let Some(i) = names.get(c).and_then(|n| order.get(n.as_str())) {
                keep.entry(*r).or_default().push((*i, v.clone()));
            }
        }
        let mut there = HashSet::new();
        for (key, row) in &mut drawn.rows {
            let id = crate::link::id_of(sheet, key);
            for (i, v) in keep.get(&id).into_iter().flatten() {
                row[*i].clone_from(v);
                there.insert(id);
            }
        }
        // Their rows go: what was written into them becomes a question.
        let lost: Vec<(Waiting, Sent)> = self
            .waiting(sheet)?
            .into_iter()
            .filter(|w| !there.contains(&w.row))
            .map(|w| (w, Sent::Gone))
            .collect();
        if !lost.is_empty() {
            self.sent(sheet, lost)?;
        }
        self.renew(sheet, drawn, link)
    }
}
