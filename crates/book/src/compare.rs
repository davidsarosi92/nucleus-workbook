// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Two states of a workbook, or two workbooks, side by side: which rows are
//! new, gone or changed, cell by cell, and how single changes are taken back.
//! How things look, and the order of rows, are not compared.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::bring::free_name;
use crate::engine::Row;
use crate::place::Place;
use crate::step::{self, Cell, Kept, Step};
use crate::workbook::{Change, Set};
use crate::{Column, Fault, Id, Kind, Language, Workbook, own};

/// Of a row that is new or gone, so many of its values tell which one it is.
const TOLD: usize = 6;

/// What is to be as it was.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Back {
    /// A deleted sheet comes back.
    Sheet(Id),
    /// A deleted column comes back.
    Column(Id),
    /// Rows of a sheet: those deleted come back, new ones go, and cells get
    /// what was in them.
    Rows {
        /// As it is now.
        sheet: Id,
        /// The row now, the row then, and the columns now; none: all that are typed.
        #[serde(default)]
        changed: Vec<(Id, Id, Vec<Id>)>,
        /// Of now.
        #[serde(default)]
        new: Vec<Id>,
        /// Of then.
        #[serde(default)]
        gone: Vec<Id>,
    },
}

/// A sheet of both, and which of its columns are the same.
struct Pair {
    now: Id,
    then: Id,
    columns: Vec<(Column, Column)>,
    new: Vec<Column>,
    gone: Vec<Column>,
    /// Both are of the same workbook, so rows are known by their ids.
    same: bool,
}

/// By what rows are the same.
#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Id,
    /// One of the pair's columns.
    Column(usize),
    Whole,
}

struct Line {
    id: Id,
    /// Of its values and formulas.
    digest: String,
    key: Option<String>,
}

fn sheets(now: &Workbook, then: &Workbook) -> Vec<Pair> {
    let mut left: Vec<(Id, String)> = then.sheets().map(|s| (s.id, s.name.to_lowercase())).collect();
    let mut found = vec![];
    // All that are the same by their id first: a name may have gone to another.
    for by_id in [true, false] {
        for s in now.sheets() {
            let is =
                |(id, name): &(Id, String)| if by_id { *id == s.id } else { *name == s.name.to_lowercase() };
            if found.iter().any(|(n, _)| *n == s.id) {
                continue;
            }
            if let Some(at) = left.iter().position(is) {
                found.push((s.id, left.remove(at).0));
            }
        }
    }
    let order = |id: &Id| now.sheets().position(|s| s.id == *id);
    found.sort_by_key(|(n, _)| order(n));
    found.into_iter().map(|(n, t)| pair(now, then, n, t)).collect()
}

fn pair(now: &Workbook, then: &Workbook, sheet: Id, was: Id) -> Pair {
    let mut left: Vec<Column> = then.columns(was).cloned().collect();
    let here: Vec<Column> = now.columns(sheet).cloned().collect();
    let mut to: Vec<Option<Column>> = vec![None; here.len()];
    for by_id in [true, false] {
        for (c, to) in here.iter().zip(&mut to).filter(|(_, to)| to.is_none()) {
            let is = |o: &Column| {
                if by_id { o.id == c.id } else { o.name.to_lowercase() == c.name.to_lowercase() }
            };
            *to = left.iter().position(is).map(|at| left.remove(at));
        }
    }
    let (mut columns, mut new) = (vec![], vec![]);
    for (c, to) in here.into_iter().zip(to) {
        match to {
            Some(o) => columns.push((c, o)),
            None => new.push(c),
        }
    }
    Pair { now: sheet, then: was, columns, new, gone: left, same: sheet == was }
}

/// A sheet's rows in their order, by what is compared.
fn lines(
    b: &mut Workbook,
    sheet: Id,
    columns: &[Column],
    formulas: &[bool],
    by: By,
) -> Result<Vec<Line>, Fault> {
    let values = b.sources_of(columns);
    let mut parts = vec![];
    for ((v, c), own) in values.iter().zip(columns).zip(formulas) {
        let v = &v.value;
        parts.push(format!("coalesce(length(({v})::text)::text || ':' || ({v})::text, '-')"));
        if let (true, Some(m)) = (own, &c.marks) {
            // The cell's own formula; why it has no value is not a change.
            parts.push(format!("coalesce(split_part(t.{m}, chr(10), 2), '')"));
        } else {
            parts.push("''".into());
        }
    }
    let all = if parts.is_empty() { "''".into() } else { parts.join(" || '|' || ") };
    let key = match by {
        By::Column(at) => format!("({})::text", values[at].value),
        _ => "NULL::text".into(),
    };
    let sql = format!(
        "SELECT t.id::text, md5({all}), {key} FROM {} AS t ORDER BY t.place, t.id",
        step::table(sheet)
    );
    b.engine_mut()
        .rows(&sql, &[])?
        .into_iter()
        .map(|r| {
            let [id, digest, key] = <[_; 3]>::try_from(r).map_err(|_| "three are asked for")?;
            let id = id.ok_or("a row without an id")?.parse()?;
            Ok(Line { id, digest: digest.unwrap_or_default(), key })
        })
        .collect()
}

impl Pair {
    /// Whether single cells' formulas can be compared: they name columns by id.
    fn formulas(&self) -> Vec<bool> {
        self.columns.iter().map(|(a, b)| a.id == b.id).collect()
    }

    fn both(&self, now: &mut Workbook, then: &mut Workbook, by: By) -> Result<(Vec<Line>, Vec<Line>), Fault> {
        let own = self.formulas();
        let (a, b): (Vec<Column>, Vec<Column>) = self.columns.iter().cloned().unzip();
        Ok((lines(now, self.now, &a, &own, by)?, lines(then, self.then, &b, &own, by)?))
    }

    /// The first column that has another value in each row, in both.
    fn by(&self, now: &mut Workbook, then: &mut Workbook) -> Result<By, Fault> {
        if self.same {
            return Ok(By::Id);
        }
        let alone = |b: &mut Workbook, sheet, c: &Column| -> Result<bool, Fault> {
            let v = &b.sources_of(std::slice::from_ref(c))[0].value;
            let sql = format!(
                "SELECT (count(DISTINCT {v}) = count(*) AND count(*) > 0)::text FROM {} AS t",
                step::table(sheet)
            );
            Ok(b.engine_mut().rows(&sql, &[])?.first().and_then(|r| r[0].as_deref()) == Some("true"))
        };
        for (i, (a, b)) in self.columns.iter().enumerate() {
            if a.kind == b.kind
                && a.kind != Kind::Truth
                && alone(now, self.now, a)?
                && alone(then, self.then, b)?
            {
                return Ok(By::Column(i));
            }
        }
        Ok(By::Whole)
    }

    /// Which row of now is which of then, by their places in the lists.
    fn met(&self, by: By, a: &[Line], b: &[Line]) -> Vec<Option<usize>> {
        let mut there: HashMap<String, Vec<usize>> = HashMap::new();
        let of = |l: &Line| match by {
            By::Id => l.id.to_string(),
            By::Column(_) => l.key.clone().unwrap_or_default(),
            By::Whole => l.digest.clone(),
        };
        for (i, l) in b.iter().enumerate().rev() {
            there.entry(of(l)).or_default().push(i);
        }
        a.iter().map(|l| there.get_mut(&of(l)).and_then(Vec::pop)).collect()
    }
}

/// Values of some rows, and the formulas single cells have.
fn values(
    b: &mut Workbook,
    sheet: Id,
    columns: &[Column],
    ids: &[Id],
) -> Result<HashMap<Id, (Row, Row)>, Fault> {
    let mut what = b.texts_of(columns);
    for c in columns {
        what += &match &c.marks {
            Some(m) => format!(", nullif(split_part(t.{m}, chr(10), 2), '')"),
            None => ", NULL::text".into(),
        };
    }
    let all = step::look(b.engine_mut(), &step::table(sheet), &what, ids)?;
    Ok(all
        .into_iter()
        .map(|(id, mut r)| {
            let own = r.split_off(columns.len());
            (id, (r, own))
        })
        .collect())
}

/// How `now` differs from `then`: for each sheet of either its `state` (`new`,
/// `gone`, `changed` or `same`), what became of its columns, how many rows are
/// `new`, `gone`, `changed` and the `same`, and the first `limit` of those
/// that differ.
pub fn compare(now: &mut Workbook, then: &mut Workbook, l: Language, limit: usize) -> Result<Value, Fault> {
    for b in [&mut *now, &mut *then] {
        b.speak(l);
        b.refresh()?;
    }
    let pairs = sheets(now, then);
    // As users wrote them.
    let written = |b: &Workbook| -> HashMap<String, Value> {
        let d = b.describe();
        let all = d["sheets"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|s| s["columns"].as_array().into_iter().flatten());
        all.map(|c| (c["id"].as_str().unwrap_or_default().to_string(), c["formula"].clone())).collect()
    };
    let (is, was) = (written(now), written(then));
    let mut out = vec![];
    for s in now.sheets() {
        if !pairs.iter().any(|p| p.now == s.id) {
            out.push(json!({"state": "new", "name": s.name, "now": s.id}));
        }
    }
    for s in then.sheets() {
        if !pairs.iter().any(|p| p.then == s.id) {
            let back = now.every_sheet().any(|o| o.id == s.id && o.deleted);
            out.push(json!({"state": "gone", "name": s.name, "then": s.id, "back": back}));
        }
    }
    for p in &pairs {
        let name = |b: &Workbook, id| b.sheets().find(|s| s.id == id).map(|s| s.name.clone());
        let (name, old) = (name(now, p.now), name(then, p.then));
        let one = differences(p, now, then, (&is, &was), l, limit)?;
        let renamed = name != old;
        let of = (now.shape(p.now), then.shape(p.then));
        let asked = of.0 != of.1 || now.slice(p.now) != then.slice(p.then);
        let same = !renamed && !asked && one["differs"] == false;
        out.push(
            json!({"state": if same { "same" } else { "changed" }, "name": name, "now": p.now, "then": p.then,
                        "was": renamed.then_some(old), "summary": asked, "of": one}),
        );
    }
    Ok(json!(out))
}

type Written<'a> = (&'a HashMap<String, Value>, &'a HashMap<String, Value>);

fn differences(
    p: &Pair,
    now: &mut Workbook,
    then: &mut Workbook,
    (is, was): Written,
    l: Language,
    limit: usize,
) -> Result<Value, Fault> {
    let by = p.by(now, then)?;
    let (a, b) = p.both(now, then, by)?;
    let met = p.met(by, &a, &b);
    let taken: HashSet<usize> = met.iter().copied().flatten().collect();
    let new = met.iter().filter(|m| m.is_none()).count();
    let changed: Vec<(usize, usize)> = met
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.map(|m| (i, m)))
        .filter(|(i, m)| a[*i].digest != b[*m].digest)
        .collect();
    let gone: Vec<usize> = (0..b.len()).filter(|i| !taken.contains(i)).collect();
    // Where they stand now, and those gone where they stood.
    let differ: HashMap<usize, usize> = changed.iter().copied().collect();
    let mut list: Vec<(Option<usize>, Option<usize>)> = vec![];
    let mut lost = gone.iter().copied().peekable();
    for (i, m) in met.iter().enumerate() {
        if list.len() >= limit {
            break;
        }
        while let Some(g) = lost.next_if(|g| m.is_some_and(|m| *g < m)) {
            list.push((None, Some(g)));
        }
        if m.is_none() || differ.contains_key(&i) {
            list.push((Some(i), *m));
        }
    }
    list.extend(lost.map(|g| (None, Some(g))));
    list.truncate(limit);
    let (here, there): (Vec<Column>, Vec<Column>) = p.columns.iter().cloned().unzip();
    // Of those new or gone also what the other does not have.
    let all_here: Vec<Column> = here.iter().chain(&p.new).cloned().collect();
    let all_there: Vec<Column> = there.iter().chain(&p.gone).cloned().collect();
    let of_now =
        values(now, p.now, &all_here, &list.iter().filter_map(|x| Some(a[x.0?].id)).collect::<Vec<_>>())?;
    let of_then =
        values(then, p.then, &all_there, &list.iter().filter_map(|x| Some(b[x.1?].id)).collect::<Vec<_>>())?;
    let own = p.formulas();
    let show = |c: &Column, v: &Option<String>| v.as_deref().map(|v| l.show(c.kind, v));
    let told = |columns: &[Column], r: Option<&(Row, Row)>| -> Vec<Value> {
        let r = r.into_iter().flat_map(|r| columns.iter().zip(&r.0));
        r.filter(|(_, v)| v.is_some())
            .take(TOLD)
            .map(|(c, v)| json!({"name": c.name, "shown": show(c, v)}))
            .collect()
    };
    let known = now.known_columns(p.now);
    let rows: Vec<Value> = list
        .iter()
        .map(|(i, m)| match (i, m) {
            (Some(i), Some(m)) => {
                let (x, y) = (&of_now[&a[*i].id], &of_then[&b[*m].id]);
                let mut cells = vec![];
                for (j, (c, o)) in p.columns.iter().enumerate() {
                    let formula = own[j] && x.1[j] != y.1[j];
                    if x.0[j] == y.0[j] && !formula {
                        continue;
                    }
                    let mut cell = json!({"column": c.id, "name": c.name, "is": show(c, &x.0[j]), "was": show(o, &y.0[j]),
                                          "computed": c.formula.is_some()});
                    if formula {
                        let text = |f: &Option<String>| {
                            f.as_deref().map(|f| crate::formula::show(f, l, &known).unwrap_or_default())
                        };
                        (cell["formula"], cell["had"]) = (json!(text(&x.1[j])), json!(text(&y.1[j])));
                    }
                    cells.push(cell);
                }
                json!({"state": "changed", "now": a[*i].id, "then": b[*m].id, "line": i + 1,
                       "told": told(&here, Some(x)), "cells": cells})
            }
            (Some(i), None) => {
                json!({"state": "new", "now": a[*i].id, "line": i + 1, "told": told(&all_here, of_now.get(&a[*i].id))})
            }
            (_, m) => {
                let g = m.unwrap_or_default();
                json!({"state": "gone", "then": b[g].id, "line": g + 1, "told": told(&all_there, of_then.get(&b[g].id))})
            }
        })
        .collect();
    let mut columns = vec![];
    for c in &p.new {
        columns.push(json!({"state": "new", "name": c.name}));
    }
    for c in &p.gone {
        let back = now.every_column(p.now).any(|o| o.id == c.id && o.deleted);
        columns.push(json!({"state": "gone", "name": c.name, "then": c.id, "back": back}));
    }
    for (c, o) in &p.columns {
        let (f, g) = (is.get(&c.id.to_string()), was.get(&o.id.to_string()));
        // Between two workbooks the texts tell; within one a renamed column is no change.
        let formula = if c.id == o.id { c.formula != o.formula } else { f != g };
        if c.name != o.name || c.kind != o.kind || formula {
            columns.push(json!({
                "state": "changed", "name": c.name, "was": (c.name != o.name).then_some(&o.name),
                "kind": (c.kind != o.kind).then_some((o.kind, c.kind)),
                "formula": formula.then_some((g, f)),
            }));
        }
    }
    let key = match by {
        By::Column(i) => Some(&p.columns[i].0.name),
        _ => None,
    };
    let same = a.len() - new - changed.len();
    Ok(json!({
        "differs": !(columns.is_empty() && new + changed.len() + gone.len() == 0),
        "columns": columns, "new": new, "gone": gone.len(), "changed": changed.len(), "same": same, "rows": rows,
        "by": match by { By::Id => "id", By::Column(_) => "column", By::Whole => "whole" }, "key": key,
    }))
}

/// Makes something in `now` as it was `then`, as one change.
pub fn take_back(now: &mut Workbook, then: &mut Workbook, what: &Back) -> Result<(), Fault> {
    let gone = || Fault::new("cannot_come_back", "it is not in this workbook any more".into());
    let steps = match what {
        Back::Sheet(id) => {
            let s = now.every_sheet().find(|s| s.id == *id && s.deleted).cloned().ok_or_else(gone)?;
            let mut names = now.sheets().map(|s| s.name.to_lowercase()).collect();
            vec![Step::Sheet(step::Sheet {
                name: free_name(&s.name, "Sheet", &mut names),
                deleted: false,
                ..s
            })]
        }
        Back::Column(id) => {
            let all: Vec<Id> = now.sheets().map(|s| s.id).collect();
            let c = all.iter().flat_map(|s| now.every_column(*s)).find(|c| c.id == *id && c.deleted);
            let c = c.cloned().ok_or_else(gone)?;
            let mut names = now.columns(c.sheet).map(|c| c.name.to_lowercase()).collect();
            vec![Step::Column(Column { name: free_name(&c.name, "Column", &mut names), deleted: false, ..c })]
        }
        Back::Rows { sheet, changed, new, gone } => rows_back(now, then, *sheet, changed, new, gone)?,
    };
    now.done("take_back", steps)
}

fn rows_back(
    now: &mut Workbook,
    then: &mut Workbook,
    sheet: Id,
    changed: &[(Id, Id, Vec<Id>)],
    new: &[Id],
    gone: &[Id],
) -> Result<Vec<Step>, Fault> {
    let p = sheets(now, then).into_iter().find(|p| p.now == sheet);
    let p = p.ok_or_else(|| Fault::new("no_sheet", format!("no sheet {sheet}")))?;
    let there: Vec<Column> = p.columns.iter().map(|c| c.1.clone()).collect();
    let own = p.formulas();
    let ids: Vec<Id> = changed.iter().map(|c| c.1).chain(gone.iter().copied()).collect();
    let had = values(then, p.then, &there, &ids)?;
    let mut steps = vec![];
    // Single formulas come after the values, as a value takes them away.
    let mut formulas: HashMap<Id, Vec<(Id, String)>> = HashMap::new();
    let mut cells = vec![];
    for (row, was, only) in changed {
        let (values, own_formulas) = had.get(was).ok_or("a row that is not there")?;
        for (j, (c, _)) in p.columns.iter().enumerate() {
            let asked = only.contains(&c.id);
            if !asked && (!only.is_empty() || c.formula.is_some()) {
                continue;
            }
            cells.push(Set { row: *row, column: c.id, value: values[j].clone() });
            if let (true, Some(f)) = (own[j], &own_formulas[j]) {
                formulas.entry(c.id).or_default().push((*row, f.clone()));
            }
        }
    }
    if !cells.is_empty() {
        steps.extend(now.plan_cells(sheet, &cells)?);
    }
    if !gone.is_empty() {
        let places: HashMap<Id, Place> =
            then.order(p.then)?.iter().map(|(place, id)| (*id, *place)).collect();
        let live: HashSet<Id> = now.order(sheet)?.iter().map(|r| r.1).collect();
        let typed: Vec<usize> = (0..there.len()).filter(|j| p.columns[*j].0.formula.is_none()).collect();
        let mut rows = vec![];
        for id in gone {
            let (values, own_formulas) = had.get(id).ok_or("a row that is not there")?;
            // A row that is there again under this id would be written over.
            let new = if p.same && !live.contains(id) { *id } else { Id::new() };
            for j in &typed {
                if let (true, Some(f)) = (own[*j], &own_formulas[*j]) {
                    formulas.entry(p.columns[*j].0.id).or_default().push((new, f.clone()));
                }
            }
            let place = places.get(id).copied().ok_or("a row without a place")?;
            let mut all = Vec::with_capacity(typed.len());
            for j in &typed {
                let c = &p.columns[*j].0;
                all.push(c.rules.check(c.kind, values[*j].as_deref())?);
            }
            rows.push(Kept { id: new, place, values: all });
        }
        let fields = typed.iter().map(|j| (p.columns[*j].0.field.clone(), p.columns[*j].0.kind)).collect();
        steps.push(Step::Insert { sheet, fields, rows });
    }
    for (column, cells) in formulas {
        let c = p.columns.iter().find(|c| c.0.id == column).ok_or("a column that is not there")?;
        let (made, _, marks) = Workbook::marked(&c.0);
        steps.extend(made);
        let cells =
            cells.into_iter().map(|(row, f)| Cell { row, value: Some(own::mark("", &f)), over: None });
        steps.push(Step::Cells { sheet, field: marks, kind: Kind::Text, cells: cells.collect() });
    }
    if !new.is_empty() {
        steps.extend(now.plan(&Change::DeleteRows { sheet, rows: new.to_vec() })?.0);
    }
    Ok(steps)
}
