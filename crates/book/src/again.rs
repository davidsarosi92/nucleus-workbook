// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A table that comes again, as next month's price list does: it goes into the
//! sheet it went into before, and only what differs is written. The sheet
//! remembers which of its columns came from which of the file's.

use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::bring::{COLUMNS, Table, free_name};
use crate::engine::Row;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::link::Link;
use crate::place::Place;
use crate::step::{self, Cell, Column, Kept, Step};
use crate::style::Target;
use crate::typed::Language;
use crate::workbook::Workbook;

/// Changes, new rows and rows gone that are shown, of each.
const SHOWN: usize = 100;

/// By what a row of the file and one of the sheet are the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    /// All that comes from the file.
    Whole,
    /// A column of the sheet.
    Column(Id),
}

/// What a sheet remembers of the file it came from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Source {
    /// The file's name.
    pub file: String,
    /// The sheet's name in it.
    pub sheet: String,
    /// The file's columns, and which one of the sheet each became.
    pub columns: Vec<(String, Id)>,
    /// As it was chosen last.
    pub key: Option<Key>,
    /// Rows that are in the file more than once are taken once.
    pub no_doubles: bool,
    /// It is no file's: the sheet shows what is kept elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
}

impl Source {
    /// Whether columns of these names are the ones it knows: most of those are
    /// there, and there are not many more.
    pub fn is_like(&self, columns: &[String]) -> bool {
        let had: HashSet<&String> = self.columns.iter().map(|c| &c.0).collect();
        let both = columns.iter().filter(|c| had.contains(c)).count();
        both > 0 && both * 5 >= had.len() * 4 && both * 2 >= columns.len()
    }
}

/// Where a column of the file goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum To {
    /// Into this one.
    Column(Id),
    /// Into a new one.
    New,
    /// Nowhere: the one it was in is deleted.
    Nowhere,
}

/// A table on its way into a sheet that is there.
#[derive(Clone, Debug, Default)]
pub struct Again {
    /// Its columns' kinds are those of the sheet's where they go into one.
    pub table: Table,
    /// Cells, by row and column, that are not of the kind: nothing is written there.
    pub unfit: HashSet<(usize, usize)>,
    /// The rows' ids, if they are known by those: `key` is then of no use.
    pub ids: Option<Vec<Id>>,
    /// None: the last one, or the one that seems right.
    pub key: Option<Key>,
    /// Rows that are not in the file any more go.
    pub delete: bool,
    /// To be remembered.
    pub no_doubles: bool,
}

/// How a table differs from the sheet it goes into.
#[derive(Debug, Default)]
pub struct Difference {
    /// Where its columns go.
    pub to: Vec<To>,
    /// By what rows were taken as the same.
    pub key: Option<Key>,
    /// Those of its rows that are not in the sheet.
    pub new: Vec<usize>,
    /// Those that are, and which row each is.
    pub met: Vec<(usize, Id)>,
    /// Cells that differ: the table's row and column, and what is there now.
    pub cells: Vec<(usize, usize, Option<String>)>,
    /// The sheet's rows that are not in the table.
    pub gone: Vec<Id>,
    /// Cells that cannot be in their column.
    pub unfit: HashSet<(usize, usize)>,
    /// As the sheet's columns have them.
    rows: Vec<Row>,
    /// The sheet's rows, by id.
    there: HashMap<Id, Row>,
}

impl Workbook {
    /// What a sheet remembers of the file it came from.
    pub fn source(&self, sheet: Id) -> Option<&Source> {
        self.sources().get(&sheet)
    }

    /// The sheet a table came into before, by its columns, and by its name
    /// where more than one could be. `alone`: it is all there is in the file,
    /// so its name, which may have the month in it, says little.
    pub fn known(&self, name: &str, columns: &[String], alone: bool) -> Option<Id> {
        let all: Vec<(Id, &Source)> = self
            .sheets()
            .filter_map(|s| Some((s.id, self.source(s.id)?)))
            .filter(|(_, s)| s.link.is_none() && s.is_like(columns))
            .collect();
        match all.iter().find(|(_, s)| s.sheet == name) {
            Some((id, _)) => Some(*id),
            None if alone && all.len() == 1 => Some(all[0].0),
            None => None,
        }
    }

    /// Where the columns of a file go in a sheet: where they went before, and
    /// if nothing is known of that, by their names. One that is new does not
    /// go into a column of the user's own that happens to have its name.
    pub fn columns_for(&self, sheet: Id, names: &[String]) -> Vec<To> {
        let there: Vec<&Column> = self.columns(sheet).collect();
        let mut used = HashSet::new();
        let source = self.source(sheet);
        names
            .iter()
            .map(|n| {
                let id = match source {
                    Some(s) => s.columns.iter().find(|c| c.0 == *n).map(|c| c.1),
                    None => there.iter().find(|c| c.name.to_lowercase() == n.to_lowercase()).map(|c| c.id),
                };
                match id {
                    // What is computed is not written into.
                    Some(id) if there.iter().any(|c| c.id == id && c.formula.is_some()) => To::Nowhere,
                    Some(id) if !used.insert(id) => To::New,
                    Some(id) if there.iter().any(|c| c.id == id) => To::Column(id),
                    Some(_) => To::Nowhere,
                    None => To::New,
                }
            })
            .collect()
    }

    /// How a table differs from what is in `sheet`.
    pub fn differ(&mut self, sheet: Id, a: &Again) -> Result<Difference, Fault> {
        let from: Vec<String> = a.table.columns.iter().map(|c| c.from.clone()).collect();
        let mut d = Difference { to: self.columns_for(sheet, &from), ..Difference::default() };
        d.unfit.clone_from(&a.unfit);
        let mine: HashMap<Id, Column> = self.columns(sheet).map(|c| (c.id, c.clone())).collect();
        let columns: Vec<(usize, &Column)> =
            d.to.iter()
                .enumerate()
                .filter_map(|(j, t)| if let To::Column(id) = t { Some((j, mine.get(id)?)) } else { None })
                .collect();
        if columns.is_empty() {
            return Err(Fault::new("nothing_common", "the file has none of the sheet's columns".into()));
        }
        d.rows.clone_from(&a.table.rows);
        for (i, r) in d.rows.iter_mut().enumerate() {
            r.resize(from.len(), None);
            for (j, c) in &columns {
                match c.rules.check(c.kind, r[*j].as_deref()) {
                    Ok(v) => r[*j] = v,
                    // An empty cell of a new row may wait to be filled in.
                    Err(f) => {
                        r[*j] = None;
                        if f.code != "required" {
                            d.unfit.insert((i, *j));
                        }
                    }
                }
            }
        }
        // The sheet's, in order, by the same numbers.
        let ids: Vec<Id> = self.order(sheet)?.iter().map(|r| r.1).collect();
        let what: String = columns.iter().map(|(_, c)| format!(", {}::text", c.field)).collect();
        let sql = format!("SELECT id::text{what} FROM {}", step::table(sheet));
        for mut r in self.engine_mut().rows(&sql, &[])? {
            let id: Id = r.remove(0).ok_or("a row without an id")?.parse()?;
            d.there.insert(id, r);
        }
        if let Some(by) = &a.ids {
            let mut gone: HashSet<Id> = ids.iter().copied().collect();
            for (i, id) in by.iter().enumerate() {
                if !gone.remove(id) {
                    d.new.push(i);
                    continue;
                }
                d.met.push((i, *id));
                for (n, (j, _)) in columns.iter().enumerate() {
                    let was = &d.there[id][n];
                    if *was != d.rows[i][*j] {
                        d.cells.push((i, *j, was.clone()));
                    }
                }
            }
            d.gone = ids.into_iter().filter(|id| gone.contains(id)).collect();
            return Ok(d);
        }
        let empty = |r: &Row| r.iter().all(Option::is_none);
        let usable = |k: &Key| match k {
            Key::Whole => true,
            Key::Column(id) => columns.iter().any(|(_, c)| c.id == *id),
        };
        let key = a.key.filter(usable);
        let key = key.or_else(|| self.source(sheet).and_then(|s| s.key).filter(usable));
        let key = key.unwrap_or_else(|| likely_key(&columns, &d.rows, &d.there));
        d.key = Some(key);
        // By their place among the columns that meet.
        let by: Vec<usize> = match key {
            Key::Whole => (0..columns.len()).collect(),
            Key::Column(id) => columns.iter().position(|(_, c)| c.id == id).into_iter().collect(),
        };
        // A row without the value it would be known by is known by all of it.
        type Known<'a> = (bool, Vec<&'a Option<String>>);
        fn known<'a>(all: Vec<&'a Option<String>>, by: &[usize]) -> Known<'a> {
            let k: Vec<_> = by.iter().map(|n| all[*n]).collect();
            if k.iter().any(|v| v.is_some()) { (true, k) } else { (false, all) }
        }
        let mut wait: HashMap<Known<'_>, VecDeque<Id>> = HashMap::new();
        for id in &ids {
            let Some(r) = d.there.get(id).filter(|r| !empty(r)) else { continue };
            wait.entry(known(r.iter().collect(), &by)).or_default().push_back(*id);
        }
        for (i, r) in d.rows.iter().enumerate() {
            if empty(r) {
                continue;
            }
            let all = columns.iter().map(|(j, _)| &r[*j]).collect();
            // The same thing more than once: the first is the first.
            let Some(id) = wait.get_mut(&known(all, &by)).and_then(VecDeque::pop_front) else {
                d.new.push(i);
                continue;
            };
            d.met.push((i, id));
            for (n, (j, c)) in columns.iter().enumerate() {
                let was = &d.there[&id][n];
                let stays = d.unfit.contains(&(i, *j)) || c.rules.required && r[*j].is_none();
                if !stays && *was != r[*j] {
                    d.cells.push((i, *j, was.clone()));
                }
            }
        }
        let gone: HashSet<Id> = wait.into_values().flatten().collect();
        d.gone = ids.into_iter().filter(|id| gone.contains(id)).collect();
        Ok(d)
    }

    /// What writes into `sheet` what differs. Its own columns, their looks
    /// and the order of its rows stay.
    pub(crate) fn steps_again(&mut self, sheet: Id, a: Again) -> Result<(Vec<Step>, Difference), Fault> {
        let d = self.differ(sheet, &a)?;
        let Again { table, no_doubles, ids, .. } = a;
        let from: Vec<String> = table.columns.iter().map(|c| c.from.clone()).collect();
        let mut steps = vec![];
        // By the table's column, the sheet's.
        let mut into: HashMap<usize, Column> = HashMap::new();
        let mut names: Vec<String> = self.columns(sheet).map(|c| c.name.to_lowercase()).collect();
        let new = d.to.iter().filter(|t| **t == To::New).count();
        if new + names.len() > COLUMNS {
            return Err(Fault::new("too_many_columns", format!("a sheet has at most {COLUMNS} columns"))
                .with("limit", COLUMNS));
        }
        let last = self.every_column(sheet).map(|c| c.place).max();
        let mut places = Place::between(last, None, new).ok_or("no room for columns")?.into_iter();
        let mut styles = vec![];
        for (j, (c, to)) in table.columns.into_iter().zip(&d.to).enumerate() {
            let column = match to {
                To::Nowhere => continue,
                To::Column(id) => {
                    self.columns(sheet).find(|c| c.id == *id).ok_or("a column is gone")?.clone()
                }
                To::New => {
                    let id = Id::new();
                    let field = format!("c_{}", id.plain());
                    steps.push(Step::Field { sheet, field: field.clone(), kind: c.kind });
                    let column = Column {
                        id,
                        sheet,
                        name: free_name(&c.name, &(names.len() + 1).to_string(), &mut names),
                        place: places.next().ok_or("no place for a column")?,
                        deleted: false,
                        kind: c.kind,
                        field,
                        rules: c.rules.checked(c.kind)?,
                        formula: None,
                        below: None,
                        marks: None,
                    };
                    steps.push(Step::Column(column.clone()));
                    if !c.style.is_empty() {
                        styles.push((Target::Column(id), c.style));
                    }
                    column
                }
            };
            into.insert(j, column);
        }
        if !styles.is_empty() {
            steps.push(Step::Styles { sheet, styles });
        }
        let mut order: Vec<usize> = into.keys().copied().collect();
        order.sort_unstable();
        let met: HashMap<usize, Id> = d.met.iter().copied().collect();
        let mut write: HashMap<usize, Vec<Cell>> = HashMap::new();
        for (i, j, _) in &d.cells {
            write.entry(*j).or_default().push(Cell {
                row: met[i],
                value: d.rows[*i][*j].clone(),
                over: None,
            });
        }
        for j in order.iter().filter(|j| d.to[**j] == To::New) {
            let cells = d.met.iter().filter_map(|(i, row)| {
                Some(Cell { row: *row, value: Some(d.rows[*i][*j].clone()?), over: None })
            });
            write.insert(*j, cells.collect());
        }
        for j in &order {
            let Some(cells) = write.remove(j).filter(|c| !c.is_empty()) else { continue };
            steps.push(Step::Cells { sheet, field: into[j].field.clone(), kind: into[j].kind, cells });
        }
        if !d.new.is_empty() {
            let (first, places) = self.room(sheet, None, d.new.len())?;
            steps.extend(first);
            let rows = d.new.iter().zip(places).map(|(i, place)| Kept {
                id: ids.as_ref().map_or_else(Id::new, |ids| ids[*i]),
                place,
                values: order.iter().map(|j| d.rows[*i][*j].clone()).collect(),
            });
            let fields = order.iter().map(|j| (into[j].field.clone(), into[j].kind)).collect();
            steps.push(Step::Insert { sheet, fields, rows: rows.collect() });
        }
        if a.delete && !d.gone.is_empty() {
            steps.push(Step::Delete { sheet, rows: d.gone.clone() });
        }
        // Columns of the file that were there before stay known.
        let old = self.source(sheet).cloned().unwrap_or_default();
        let mut is = Source { key: d.key, no_doubles, ..old.clone() };
        if let Some((file, name)) = table.from {
            (is.file, is.sheet) = (file, name);
        }
        for j in order {
            if d.to[j] == To::New || old.columns.is_empty() {
                is.columns.push((from[j].clone(), into[&j].id));
            }
        }
        if is != old {
            steps.push(Step::Source { sheet, source: Some(is) });
        }
        Ok((steps, d))
    }

    /// A difference for the window: how many of each, and the first of them
    /// as they are shown.
    pub fn tell(&mut self, sheet: Id, d: &Difference, l: Language) -> Result<Value, Fault> {
        let at: HashMap<Id, usize> =
            self.order(sheet)?.iter().enumerate().map(|(i, r)| (r.1, i + 1)).collect();
        let columns: Vec<(usize, &Column)> =
            d.to.iter()
                .enumerate()
                .filter_map(|(j, t)| {
                    let To::Column(id) = t else { return None };
                    Some((j, self.columns(sheet).find(|c| c.id == *id)?))
                })
                .collect();
        let show = |c: &Column, v: &Option<String>| -> Option<String> {
            Some(l.show(c.kind, v.as_ref()?).chars().take(80).collect())
        };
        // A row by its key, or by its first values.
        let named = |r: &dyn Fn(usize, usize) -> Option<String>| -> String {
            if let Some(Key::Column(id)) = d.key
                && let Some(n) = columns.iter().position(|(_, c)| c.id == id)
            {
                return r(n, columns[n].0).unwrap_or_default();
            }
            let some = columns.iter().enumerate().filter_map(|(n, (j, _))| r(n, *j));
            some.take(3).collect::<Vec<_>>().join(" · ")
        };
        let of_file = |i: usize| named(&|n, j| show(columns[n].1, &d.rows[i][j]));
        let of_sheet = |id: &Id| named(&|n, _| show(columns[n].1, &d.there[id][n]));
        let met: HashMap<usize, Id> = d.met.iter().copied().collect();
        let changed: HashSet<usize> = d.cells.iter().map(|c| c.0).collect();
        let cells: Vec<Value> = d
            .cells
            .iter()
            .take(SHOWN)
            .filter_map(|(i, j, was)| {
                let c = columns.iter().find(|(k, _)| k == j)?.1;
                let row = met[i];
                Some(json!({"row": at[&row], "name": of_sheet(&row), "column": c.name,
                    "was": show(c, was), "is": show(c, &d.rows[*i][*j])}))
            })
            .collect();
        let gone: Vec<Value> =
            d.gone.iter().take(SHOWN).map(|id| json!({"row": at[id], "name": of_sheet(id)})).collect();
        Ok(json!({
            "key": d.key,
            "keys": columns.iter().map(|(_, c)| json!({"id": c.id, "name": c.name})).collect::<Vec<_>>(),
            "new": d.new.len(),
            "changed": changed.len(),
            "same": d.met.len() - changed.len(),
            "gone": d.gone.len(),
            "unfit": d.unfit.len(),
            "new_columns": d.to.iter().filter(|t| **t == To::New).count(),
            "cells": cells,
            "cells_all": d.cells.len(),
            "new_rows": d.new.iter().take(SHOWN).map(|i| of_file(*i)).collect::<Vec<_>>(),
            "gone_rows": gone,
        }))
    }
}

/// The values, if each is there once.
fn once<'a>(mut all: impl Iterator<Item = &'a String>) -> Option<HashSet<&'a String>> {
    let mut seen = HashSet::new();
    all.all(|v| seen.insert(v)).then_some(seen)
}

/// The column whose values, in most rows, are each there once, in the file and in the sheet,
/// and mostly the same ones; if there is none, all of a row together.
fn likely_key(columns: &[(usize, &Column)], new: &[Row], there: &HashMap<Id, Row>) -> Key {
    let mut best = (0, Key::Whole);
    for (n, (j, c)) in columns.iter().enumerate() {
        if !matches!(c.kind, Kind::Text | Kind::Number) {
            continue;
        }
        let rows = new.iter().filter(|r| r.iter().any(Option::is_some)).count();
        let Some(file) = once(new.iter().filter_map(|r| r[*j].as_ref())).filter(|f| f.len() * 2 > rows)
        else {
            continue;
        };
        let Some(sheet) = once(there.values().filter_map(|r| r[n].as_ref())) else { continue };
        let both = file.iter().filter(|v| sheet.contains(*v)).count();
        // Amounts can happen to differ too: a key is there again.
        if both * 2 >= file.len().min(sheet.len()) && both > best.0 {
            best = (both, Key::Column(c.id));
        }
    }
    best.1
}
