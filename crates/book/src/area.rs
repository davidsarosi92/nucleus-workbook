// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What is done to a rectangle of a window: typing and pasting into it,
//! emptying, filling and copying it. Rows and columns are numbered as they
//! are seen; what is beyond the last ones is made.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Id;
use crate::bring::COLUMNS;
use crate::computed::computed;
use crate::engine::Row;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::look;
use crate::own::TYPED;
use crate::place::Place;
use crate::step::{self, Cell, Column, Kept, Step};
use crate::style::Looks;
use crate::typed::{self, Language};
use crate::workbook::{Workbook, Wrong};

/// Rows `top` to `bottom` and columns `left` to `right`, the ends not in it.
#[allow(missing_docs)] // Said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
}

/// How values are taken in.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The language they are written in.
    pub language: Language,
    /// What a new column is called; a number comes after it.
    pub column: String,
    /// What does not fit is left out, instead of refusing all.
    #[serde(default)]
    pub lenient: bool,
}

/// What stands in the place of a value that is hidden.
pub const HIDDEN: &str = "•••";

/// Rows and columns beyond the last that may be skipped.
pub(crate) const GAP: usize = 1000;

impl Workbook {
    /// Writes `cells` with the first at `top`, `left`. Rows and columns that
    /// are not there yet are made; what a column holds is guessed from the
    /// first values in it.
    pub fn enter(
        &mut self,
        view: u64,
        top: usize,
        left: usize,
        cells: &[Vec<Option<String>>],
        how: &Entry,
    ) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        if self.is_free(sheet) {
            return self.type_free("set_cells", sheet, (top, left), cells, how);
        }
        let steps = self.entered(view, top, left, cells, how, true)?;
        self.done("set_cells", steps)
    }

    /// Writes some cells of one row by their columns, in one change; without a
    /// row a new one, after the others. All that is wrong is told at once, by
    /// column.
    pub fn write_row(
        &mut self,
        view: u64,
        row: Option<usize>,
        cells: &HashMap<Id, Option<String>>,
        how: &Entry,
    ) -> Result<(), Fault> {
        let (_, _, columns) = self.those(view, Area { top: 0, left: 0, bottom: 0, right: usize::MAX })?;
        let mut wrong = serde_json::Map::new();
        for c in &columns {
            let given = cells.get(&c.id);
            // Of a row that is there only what is given is looked at.
            if given.is_none() && row.is_some() || !Self::is_typed(c) && given.is_none_or(Option::is_none) {
                continue;
            }
            let typed = given.and_then(Option::as_deref);
            let read = typed.map(|t| how.language.read(c.kind, t)).transpose();
            if let Err(f) = read.and_then(|v| c.rules.check(c.kind, v.as_deref())) {
                wrong.insert(c.id.to_string(), json!({"code": f.code, "text": f.text, "with": f.with}));
            }
        }
        if !wrong.is_empty() {
            return Err(Fault::new("wrong_fields", "some fields are wrong".into()).with("fields", wrong));
        }
        let steps = if let Some(row) = row {
            if row >= self.count(view)? {
                return Err(Fault::new("no_row", format!("no row {row}")));
            }
            let mut steps = vec![];
            for (j, c) in columns.iter().enumerate() {
                if let Some(v) = cells.get(&c.id) {
                    steps.extend(self.entered(view, row, j, &[vec![v.clone()]], how, true)?);
                }
            }
            steps
        } else {
            let all = columns.iter().map(|c| cells.get(&c.id).cloned().flatten()).collect();
            let end = self.count(view)?;
            self.entered(view, end, 0, &[all], how, true)?
        };
        self.done("set_cells", steps)
    }

    /// Pasting and filling pass over a computed column; what is typed (`over`)
    /// is that cell's own.
    fn entered(
        &mut self,
        view: u64,
        top: usize,
        left: usize,
        cells: &[Vec<Option<String>>],
        how: &Entry,
        over: bool,
    ) -> Result<Vec<Step>, Fault> {
        let sheet = self.seen(view)?;
        let wide = cells.iter().map(Vec::len).max().unwrap_or(0);
        // Nothing makes no rows and columns.
        if cells.iter().flatten().all(Option::is_none) && top >= self.count(view)? {
            return Ok(vec![]);
        }
        let (mut steps, mut columns) = self.columns_to(view, left, wide, cells, how)?;
        for (j, c) in columns.iter_mut().enumerate() {
            let some = |r: &Vec<Option<String>>| r.get(j).is_some_and(Option::is_some);
            if over && !Self::is_typed(c) && c.marks.is_none() && cells.iter().any(some) {
                let (first, with, _) = Self::marked(c);
                steps.extend(first);
                *c = with;
            }
        }
        let mut wrong = Wrong::default();
        let mut values: Vec<Vec<Result<Option<String>, ()>>> = Vec::with_capacity(cells.len());
        for (i, r) in cells.iter().enumerate() {
            let read = columns.iter().enumerate().map(|(j, c)| {
                if !Self::is_typed(c) && !over {
                    return Err(());
                }
                let typed = r.get(j).and_then(Option::as_deref);
                let read = typed.map(|t| how.language.read(c.kind, t)).transpose();
                read.and_then(|v| c.rules.check(c.kind, v.as_deref()))
                    .map_err(|f| wrong.add(json!(top + i), c.id, f))
            });
            values.push(read.collect());
        }
        if !how.lenient {
            wrong.none()?;
        }
        let there = self.ids(view, top, top + cells.len())?;
        let count = self.count(view)?;
        let last = self.order(sheet)?.last().map(|r| r.0);
        let new = (top + cells.len()).saturating_sub(count);
        if top > count + GAP {
            return Err(Fault::new("too_far", "too far below the last row".into()));
        }
        for (j, c) in columns.iter().enumerate() {
            let cells: Vec<Cell> = there
                .iter()
                .zip(&values)
                .filter_map(|(row, v)| Some(Cell { row: *row, value: v[j].clone().ok()?, over: None }))
                .collect();
            if let Some(m) = c.marks.as_ref().filter(|_| !Self::is_typed(c) && !cells.is_empty()) {
                // An empty one is the column's again.
                let mark = |c: &Cell| c.value.is_some().then(|| TYPED.to_string());
                let cells = cells.iter().map(|c| Cell { row: c.row, value: mark(c), over: None }).collect();
                steps.push(Step::Cells { sheet, field: m.clone(), kind: Kind::Text, cells });
            }
            if !cells.is_empty() && (Self::is_typed(c) || c.marks.is_some()) {
                steps.push(Step::Cells { sheet, field: c.field.clone(), kind: c.kind, cells });
            }
        }
        if new > 0 {
            let places = Place::between(last, None, new).ok_or("no room for rows")?;
            // Those between the last row and the first written are empty.
            let empty = new.saturating_sub(cells.len());
            let written = values.into_iter().skip(cells.len() - (new - empty));
            let rows = std::iter::repeat_with(|| vec![None; columns.len()])
                .take(empty)
                .chain(written.map(|r| r.into_iter().map(|v| v.ok().flatten()).collect::<Row>()))
                .zip(places)
                .map(|(values, place)| Kept { id: Id::new(), place, values })
                .collect();
            // A computed column's field stays empty, but for what is typed.
            let mut fields: Vec<(String, Kind)> = columns.iter().map(|c| (c.field.clone(), c.kind)).collect();
            let mut rows: Vec<Kept> = rows;
            for (j, c) in columns.iter().enumerate().filter(|(_, c)| !Self::is_typed(c)) {
                let Some(m) = &c.marks else { continue };
                fields.push((m.clone(), Kind::Text));
                for r in &mut rows {
                    r.values.push(r.values[j].is_some().then(|| TYPED.to_string()));
                }
            }
            self.give(view, &mut fields, &mut rows)?;
            steps.push(Step::Insert { sheet, fields, rows });
        }
        Ok(steps)
    }

    /// New rows of a slice hold what makes them its rows, where nothing else
    /// was written there.
    fn give(&self, view: u64, fields: &mut Vec<(String, Kind)>, rows: &mut [Kept]) -> Result<(), Fault> {
        for (c, v) in self.given_by(self.tab_of(view)?) {
            let at = fields.iter().position(|f| f.0 == c.field).unwrap_or_else(|| {
                fields.push((c.field.clone(), c.kind));
                rows.iter_mut().for_each(|r| r.values.push(None));
                fields.len() - 1
            });
            rows.iter_mut().filter(|r| r.values[at].is_none()).for_each(|r| r.values[at] = Some(v.into()));
        }
        Ok(())
    }

    /// The columns from `left`, `n` of them, and the steps that make those
    /// not there yet.
    pub(crate) fn columns_to(
        &self,
        view: u64,
        left: usize,
        n: usize,
        cells: &[Vec<Option<String>>],
        how: &Entry,
    ) -> Result<(Vec<Step>, Vec<Column>), Fault> {
        let sheet = self.seen(view)?;
        let mut names: Vec<String> = self.columns(sheet).map(|c| c.name.to_lowercase()).collect();
        let mut all = self.columns_seen(view)?;
        let had = all.len();
        let new = (left + n).saturating_sub(had);
        if new > 0 && (left > had + GAP || names.len() + new > COLUMNS) {
            return Err(Fault::new("too_many_columns", format!("a sheet has at most {COLUMNS} columns"))
                .with("limit", COLUMNS));
        }
        // After those deleted too, which keep their places.
        let last = self.every_column(sheet).map(|c| c.place).max();
        let places = Place::between(last, None, new).ok_or("no room for columns")?;
        let mut steps = vec![];
        for (i, place) in (had..).zip(places) {
            let given = i.checked_sub(left).map(|j| cells.iter().filter_map(move |r| r.get(j)?.as_deref()));
            let kind = given.map_or(Kind::Text, |v| how.language.guess(v.filter(|v| !v.trim().is_empty())));
            let name = (i + 1..)
                .map(|n| format!("{} {n}", how.column))
                .find(|n| !names.contains(&n.to_lowercase()))
                .expect("there is always another number");
            names.push(name.to_lowercase());
            let id = Id::new();
            let c = Column {
                id,
                sheet,
                name,
                place,
                deleted: false,
                kind,
                field: format!("c_{}", id.plain()),
                rules: Rules::default(),
                formula: None,
                below: None,
                marks: None,
            };
            steps.push(Step::Field { sheet, field: c.field.clone(), kind });
            steps.push(Step::Column(c.clone()));
            all.push(c);
        }
        Ok((steps, all.drain(left..left + n).collect()))
    }

    /// Writes copied cells at `at`; where they went, and whether the first row
    /// looks like names for the columns of a sheet that was empty. In a larger area they are
    /// repeated, if they fit into it a whole number of times.
    pub fn paste(&mut self, view: u64, at: Area, text: &str, how: &Entry) -> Result<(Area, bool), Fault> {
        let block = typed::from_clipboard(text);
        let sheet = self.seen(view)?;
        let names = !self.is_free(sheet)
            && at.top == 0
            && self.order(sheet)?.is_empty()
            && look::names_likely(&block, how.language);
        let (high, wide) = (block.len(), block[0].len());
        let times = |room: usize, one: usize| if room.is_multiple_of(one) { (room / one).max(1) } else { 1 };
        let down = times(at.bottom.saturating_sub(at.top), high);
        let along = times(at.right.saturating_sub(at.left), wide);
        let cells: Vec<Vec<_>> = (0..high * down)
            .map(|i| std::iter::repeat_n(&block[i % high], along).flatten().cloned().collect())
            .collect();
        if self.is_free(sheet) {
            if let Some(to) = self.paste_free(sheet, at, text)? {
                return Ok((to, false));
            }
            self.type_free("paste", sheet, (at.top, at.left), &cells, how)?;
        } else {
            let steps = self.entered(view, at.top, at.left, &cells, how, false)?;
            self.done("paste", steps)?;
        }
        Ok((Area { bottom: at.top + high * down, right: at.left + wide * along, ..at }, names))
    }

    /// Empties cells.
    pub fn empty(&mut self, view: u64, at: Area) -> Result<(), Fault> {
        let (sheet, rows, columns) = self.those(view, at)?;
        let mut wrong = Wrong::default();
        let mut steps = vec![];
        let own = |c: &Column| Self::is_typed(c) || c.marks.is_some();
        if !columns.is_empty() && !columns.iter().any(own) {
            return Err(computed().with("name", columns[0].name.as_str()));
        }
        // What is a cell's own goes, and the column's comes back.
        for c in columns.iter().filter(|c| !Self::is_typed(c)) {
            let Some(m) = c.marks.clone() else { continue };
            for (field, kind) in [(m, Kind::Text), (c.field.clone(), c.kind)] {
                let cells = rows.iter().map(|r| Cell { row: *r, value: None, over: None }).collect();
                steps.push(Step::Cells { sheet, field, kind, cells });
            }
        }
        for c in columns.iter().filter(|c| Self::is_typed(c)) {
            if let Err(f) = c.rules.check(c.kind, None) {
                wrong.add(json!(at.top), c.id, f);
            }
            let cells = rows.iter().map(|r| Cell { row: *r, value: None, over: None }).collect();
            steps.push(Step::Cells { sheet, field: c.field.clone(), kind: c.kind, cells });
        }
        wrong.none()?;
        self.done("empty", steps)
    }

    /// The rows and columns of an area, as far as they are there.
    fn those(&mut self, view: u64, at: Area) -> Result<(Id, Vec<Id>, Vec<Column>), Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?.into_iter();
        let columns = columns.skip(at.left).take(at.right.saturating_sub(at.left)).collect();
        Ok((sheet, self.ids(view, at.top, at.bottom)?, columns))
    }

    /// The values of an area, by row and column.
    fn values(&mut self, view: u64, at: Area) -> Result<(Vec<Column>, Vec<Row>), Fault> {
        let (_, _, columns) = self.those(view, at)?;
        let rows = self.rows(view, at.top, at.bottom.saturating_sub(at.top))?;
        let of = |(_, r): (Id, Row)| r.into_iter().skip(at.left).take(columns.len()).collect();
        Ok((columns.clone(), rows.into_iter().map(of).collect()))
    }

    /// Whether each cell of an area is hidden, row by row; nothing if none is.
    pub(crate) fn hidden_in(&mut self, view: u64, at: Area) -> Result<Vec<bool>, Fault> {
        let (sheet, rows, columns) = self.those(view, at)?;
        let cells: Vec<(Id, Id)> = rows.iter().flat_map(|r| columns.iter().map(|c| (*r, c.id))).collect();
        self.hidden_of(sheet, &cells)
    }

    /// Cells for the clipboard, as they are shown.
    pub fn copy(&mut self, view: u64, at: Area, language: Language, cut: bool) -> Result<String, Fault> {
        let (columns, rows) = self.values(view, at)?;
        let hidden = self.hidden_in(view, at)?;
        let shown = |(i, r): (usize, Row)| {
            let cell = |(j, (v, c)): (usize, (Option<String>, &Column))| match v {
                None => String::new(),
                Some(_) if hidden.get(i * columns.len() + j) == Some(&true) => HIDDEN.into(),
                Some(v) => language.show(c.kind, &v),
            };
            r.into_iter().zip(&columns).enumerate().map(cell).collect()
        };
        let text = typed::to_clipboard(rows.into_iter().enumerate().map(shown));
        self.copy_free(view, at, &text, cut)?;
        Ok(text)
    }

    /// Fills `to` from the cells of `from` within it: in the one direction
    /// they differ in. Numbers and days in even steps go on in them; anything
    /// else is repeated.
    pub fn fill(&mut self, view: u64, from: Area, to: Area, how: &Entry) -> Result<(), Fault> {
        let inside =
            to.top <= from.top && to.bottom >= from.bottom && to.left <= from.left && to.right >= from.right;
        let down = to.left == from.left && to.right == from.right;
        if !inside || !down && (to.top != from.top || to.bottom != from.bottom) {
            return Err("it is not filled in one direction".into());
        }
        let sheet = self.seen(view)?;
        if self.is_free(sheet) {
            return self.fill_free(sheet, from, to);
        }
        let (columns, rows) = self.values(view, from)?;
        if rows.is_empty() || columns.is_empty() {
            return Ok(());
        }
        let shown = |c: &Column, v: Option<String>| v.map(|v| how.language.show(c.kind, &v));
        let mut steps = vec![];
        // A cell's own formula is repeated, not what it gives.
        let mut own: Vec<Option<Vec<Option<String>>>> = vec![None; columns.len()];
        if down {
            let ids = self.ids(view, from.top, from.bottom)?;
            for (j, c) in columns.iter().enumerate().filter(|(_, c)| Self::is_typed(c)) {
                let Some(m) = &c.marks else { continue };
                let mut all =
                    step::look(self.engine_mut(), &step::table(c.sheet), &format!(", t.{m}"), &ids)?;
                let of: Vec<Option<String>> =
                    ids.iter().map(|id| all.remove(id).and_then(|mut r| r.pop()).flatten()).collect();
                own[j] = of.iter().any(Option::is_some).then_some(of);
            }
        }
        if down {
            // Before the cells and after them, each a block of its own.
            for (a, b) in [(to.top, from.top), (from.bottom, to.bottom)] {
                if a >= b {
                    continue;
                }
                let along: Vec<Vec<Option<String>>> = columns
                    .iter()
                    .enumerate()
                    .map(|(j, c)| {
                        let line: Vec<_> = rows.iter().map(|r| r[j].clone()).collect();
                        let s = if own[j].is_some() { Series::Again(line) } else { Series::of(c.kind, line) };
                        (a..b).map(|i| shown(c, s.at(i as i64 - from.top as i64))).collect()
                    })
                    .collect();
                let cells: Vec<Vec<_>> =
                    (0..b - a).map(|i| along.iter().map(|c| c[i].clone()).collect()).collect();
                let more = self.entered(view, a, from.left, &cells, how, false)?;
                let mut ids = self.ids(view, a, b)?;
                for s in &more {
                    if let Step::Insert { rows, .. } = s {
                        ids.extend(rows.iter().map(|r| r.id));
                    }
                }
                steps.extend(more);
                for (c, own) in columns.iter().zip(&own) {
                    let (Some(m), Some(own)) = (&c.marks, own) else { continue };
                    let at = |i: usize| (a as i64 - from.top as i64 + i as i64).rem_euclid(own.len() as i64);
                    let cells = ids.iter().enumerate().filter_map(|(i, id)| {
                        Some(Cell { row: *id, value: Some(own[at(i) as usize].clone()?), over: None })
                    });
                    let (sheet, field) = (c.sheet, m.clone());
                    steps.push(Step::Cells { sheet, field, kind: Kind::Text, cells: cells.collect() });
                }
            }
        } else {
            for (a, b) in [(to.left, from.left), (from.right, to.right)] {
                if a >= b {
                    continue;
                }
                let one = columns.iter().all(|c| c.kind == columns[0].kind);
                let n = columns.len();
                let cells: Vec<Vec<_>> = rows
                    .iter()
                    .map(|r| {
                        let s = Series::of(if one { columns[0].kind } else { Kind::Text }, r.clone());
                        (a..b)
                            .map(|j| {
                                let i = j as i64 - from.left as i64;
                                shown(&columns[i.rem_euclid(n as i64) as usize], s.at(i))
                            })
                            .collect()
                    })
                    .collect();
                steps.extend(self.entered(view, from.top, a, &cells, how, false)?);
            }
        }
        self.done("fill", steps)
    }

    /// Deletes rows `from` to `to`, the last not in it.
    pub fn delete_rows(&mut self, view: u64, from: usize, to: usize) -> Result<(), Fault> {
        let (sheet, rows, _) = self.those(view, Area { top: from, bottom: to, left: 0, right: 0 })?;
        self.done("delete_rows", vec![Step::Delete { sheet, rows }])
    }

    /// `n` empty rows before the `at`th.
    pub fn insert_rows(&mut self, view: u64, at: usize, n: usize) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        let before = self.ids(view, at, at + 1)?.pop();
        let (mut steps, places) = self.room(sheet, before, n)?;
        let mut rows: Vec<Kept> =
            places.into_iter().map(|place| Kept { id: Id::new(), place, values: vec![] }).collect();
        let mut fields = vec![];
        self.give(view, &mut fields, &mut rows)?;
        steps.push(Step::Insert { sheet, fields, rows });
        self.done("add_rows", steps)?;
        self.last_to(view, n, at);
        Ok(())
    }

    /// Rows of a window as they are shown, and which of its cells are too long
    /// to be: `limit` characters are given of those. With `looks` as those say.
    pub fn shown(
        &mut self,
        view: u64,
        from: usize,
        count: usize,
        language: Language,
        limit: usize,
        looks: Option<&Looks>,
    ) -> Result<Vec<(Id, Row)>, Fault> {
        let kinds: Vec<Kind> = self.columns_seen(view)?.iter().map(|c| c.kind).collect();
        let mut rows = self.rows(view, from, count)?;
        let all = Area { top: from, left: 0, bottom: from.saturating_add(count), right: usize::MAX };
        let hidden = self.hidden_in(view, all)?;
        for (i, (_, r)) in rows.iter_mut().enumerate() {
            for (j, (v, k)) in r.iter_mut().zip(&kinds).enumerate() {
                let Some(v) = v else { continue };
                if hidden.get(i * kinds.len() + j) == Some(&true) {
                    *v = HIDDEN.into();
                    continue;
                }
                if let Some((end, _)) = v.char_indices().nth(limit) {
                    v.truncate(end);
                    v.push('…');
                }
                let look = looks.and_then(|l| Some(&l.each[*l.cells.get(i)?.as_ref()?.get(j)?]));
                let (kind, of) = k.of(v);
                *v = match look {
                    // Truth is written as in formulas there.
                    Some(s) if (*k, kind) != (Kind::Free, Kind::Truth) => language.show_as(kind, of, s),
                    _ => language.show(*k, v),
                };
            }
        }
        Ok(rows)
    }
}

/// How cells go on.
pub(crate) enum Series {
    /// The first number and the step, and the digits after the point.
    Numbers(i128, i128, u32),
    Days(String, i64),
    Again(Row),
}

impl Series {
    pub(crate) fn of(kind: Kind, cells: Row) -> Self {
        let given: HashMap<usize, &str> =
            cells.iter().enumerate().filter_map(|(i, c)| Some((i, c.as_deref()?))).collect();
        let all: Vec<&str> = (0..cells.len()).map_while(|i| given.get(&i).copied()).collect();
        let whole = all.len() == cells.len();
        let even = |v: &[i128]| v.windows(2).all(|w| w[1].checked_sub(w[0]) == v[1].checked_sub(v[0]));
        match kind {
            // One alone is repeated, as nobody can tell its step.
            Kind::Number if whole && all.len() > 1 => {
                let points =
                    all.iter().map(|v| v.split_once('.').map_or(0, |p| p.1.len())).max().unwrap_or(0);
                let of = |v: &str| {
                    let (w, p) = v.split_once('.').unwrap_or((v, ""));
                    format!("{w}{p:0<points$}").parse::<i128>().ok()
                };
                let n: Option<Vec<i128>> = all.iter().map(|v| of(v)).collect();
                if let Some(n) = n.filter(|n| even(n)) {
                    return Self::Numbers(n[0], n[1] - n[0], points as u32);
                }
            }
            Kind::Date if whole => {
                let first = all[0].to_string();
                let n: Option<Vec<i128>> =
                    all.iter().map(|d| typed::between(&first, d).map(i128::from)).collect();
                if let Some(n) = n.filter(|n| n.len() == 1 || even(n)) {
                    return Self::Days(first, n.get(1).map_or(1, |n| *n as i64));
                }
            }
            _ => {}
        }
        Self::Again(cells)
    }

    /// The one `i` after the first.
    pub(crate) fn at(&self, i: i64) -> Option<String> {
        match self {
            Self::Numbers(first, step, points) => {
                let n = step.checked_mul(i.into()).and_then(|s| s.checked_add(*first))?;
                let one = 10_i128.pow(*points);
                let sign = if n < 0 { "-" } else { "" };
                let (w, p) = (n.unsigned_abs() / one as u128, n.unsigned_abs() % one as u128);
                let v = if *points == 0 {
                    format!("{sign}{w}")
                } else {
                    format!("{sign}{w}.{p:0>width$}", width = *points as usize)
                };
                Kind::Number.check(&v).ok()
            }
            Self::Days(first, step) => typed::later(first, step.checked_mul(i)?),
            Self::Again(cells) => cells[i.rem_euclid(cells.len() as i64) as usize].clone(),
        }
    }
}
