// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Cells with a formula of their own, and those of a computed column that
//! have a value of their own.
//!
//! A column that has such cells has a second field beside its values', the
//! marks: `reason\nformula` in each such cell, both empty for a value typed
//! over a computed one. The formula's result is the cell's ordinary value,
//! and is computed again in the same change as anything it needs.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::json;

use crate::Id;
use crate::area::Entry;
use crate::computed::now;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::{self, Build, Known, Place, Sql, Type};
use crate::free;
use crate::held::Around;
use crate::kind::Kind;
use crate::leave::Outs;
use crate::place;
use crate::step::{self, Cell, Column, Kept, Step};
use crate::typed::Language;
use crate::workbook::Workbook;

/// The mark of a value typed over a computed one.
pub(crate) const TYPED: &str = "\n";

/// Why a formula has no value, if so, and it as it is stored; empty: none.
pub(crate) fn parts(mark: &str) -> (&str, &str) {
    mark.split_once('\n').unwrap_or(("", ""))
}

pub(crate) fn mark(why: &str, formula: &str) -> String {
    format!("{why}\n{formula}")
}

/// How a column with marks is read, given how it would be without.
pub(crate) fn source(of: Sql, computed: bool, field: &str, marks: &str) -> Sql {
    let why = format!("nullif(split_part(t.{marks}, chr(10), 1), '')");
    if computed {
        Sql {
            value: format!("CASE WHEN t.{marks} IS NULL THEN {} ELSE t.{field} END", of.value),
            why: format!("CASE WHEN t.{marks} IS NULL THEN {} ELSE {why} END", of.why),
            ..of
        }
    } else {
        Sql { why, ..of }
    }
}

/// The rows that steps change, by sheet; none named: all of them.
pub(crate) type Touched = HashMap<Id, Option<HashSet<Id>>>;

pub(crate) fn touched(steps: &[Step], columns: &[Column]) -> Touched {
    let mut out = Touched::new();
    for s in steps {
        let (sheet, rows): (Id, Vec<Id>) = match s {
            Step::Cells { sheet, cells, .. } => (*sheet, cells.iter().map(|c| c.row).collect()),
            Step::Insert { sheet, rows, .. } => (*sheet, rows.iter().map(|r| r.id).collect()),
            // Another name or place, or what stands below, computes nothing anew.
            Step::Column(c)
                if c.kind != Kind::Free
                    && columns.iter().any(|o| {
                        *c == Column {
                            name: c.name.clone(),
                            place: c.place,
                            below: c.below.clone(),
                            ..o.clone()
                        }
                    }) =>
            {
                continue;
            }
            Step::Column(c) => {
                out.insert(c.sheet, None);
                continue;
            }
            _ => continue,
        };
        if let Some(all) = out.entry(sheet).or_insert_with(|| Some(HashSet::new())) {
            all.extend(rows);
        }
    }
    out
}

/// In what order a row's own formulas are computed: each after those it needs.
struct Levels<'a> {
    known: &'a [Known],
    /// What the formulas of columns name, and so far those of cells.
    columns: HashMap<Id, Vec<Id>>,
    cells: HashMap<String, Vec<Id>>,
    /// Of rows whose cells have the same formulas.
    done: HashMap<Vec<Option<String>>, Vec<usize>>,
}

impl Levels<'_> {
    /// For one row: the level of each of the columns with marks; 0 where it
    /// has no formula of its own.
    fn of(&mut self, marked: &[&Column], own: &[Option<String>]) -> Result<Vec<usize>, Fault> {
        if let Some(l) = self.done.get(own) {
            return Ok(l.clone());
        }
        for f in own.iter().flatten().filter(|f| !f.is_empty()) {
            if !self.cells.contains_key(f) {
                self.cells.insert(f.clone(), formula::needs(f));
            }
        }
        let here: HashMap<Id, &str> =
            marked.iter().zip(own).filter_map(|(c, f)| Some((c.id, f.as_deref()?))).collect();
        let mut levels: HashMap<Id, usize> = HashMap::new();
        for c in marked {
            self.level(c.id, &here, &mut levels, &mut vec![])?;
        }
        let has = |c: &Column| here.get(&c.id).is_some_and(|f| !f.is_empty());
        let out: Vec<usize> = marked.iter().map(|c| if has(c) { levels[&c.id] } else { 0 }).collect();
        self.done.insert(own.to_vec(), out.clone());
        Ok(out)
    }

    fn level(
        &self,
        c: Id,
        here: &HashMap<Id, &str>,
        levels: &mut HashMap<Id, usize>,
        way: &mut Vec<Id>,
    ) -> Result<usize, Fault> {
        if let Some(l) = levels.get(&c) {
            return Ok(*l);
        }
        let has = |c: Id| here.get(&c).is_some_and(|f| !f.is_empty());
        if let Some(at) = way.iter().position(|w| *w == c) {
            // One of columns alone was there before, and has its own reason.
            if !way[at..].iter().any(|c| has(*c)) {
                return Ok(0);
            }
            let circle: Vec<Id> = way[at..].iter().copied().chain([c]).collect();
            let name = |c: &Id| self.known.iter().find(|k| k.id == *c).map_or("", |k| &k.name);
            let names: Vec<&str> = circle.iter().map(name).collect();
            return Err(Fault::new("circle", format!("it needs itself: {}", names.join(" → ")))
                .with("columns", json!(circle))
                .with("names", names));
        }
        let needs = match here.get(&c) {
            Some(f) => self.cells.get(*f),
            None => self.columns.get(&c),
        };
        way.push(c);
        let mut l = 0;
        for d in needs.into_iter().flatten() {
            l = l.max(self.level(*d, here, levels, way)?);
        }
        way.pop();
        l += usize::from(has(c));
        levels.insert(c, l);
        Ok(l)
    }
}

/// Computes the formulas of cells in the rows touched; the steps that undo it.
pub(crate) fn compute(
    e: &mut Engine,
    around: Around<'_>,
    touched: &Touched,
    far: &HashMap<Id, i64>,
) -> Result<Vec<Step>, Fault> {
    let (columns, language) = (around.columns, around.language);
    let mut back = vec![];
    for (sheet, rows) in touched {
        let of = |c: &&Column| c.sheet == *sheet && !c.deleted && c.marks.is_some();
        let marked: Vec<&Column> = columns.iter().filter(of).collect();
        if marked.iter().any(|c| c.kind == Kind::Free) {
            back.extend(free::compute(e, around, *sheet, far)?);
            continue;
        }
        if marked.is_empty() || rows.as_ref().is_some_and(HashSet::is_empty) {
            continue;
        }
        let known = around.known(*sheet);
        let table = step::table(*sheet);
        let fields: Vec<&str> = marked.iter().filter_map(|c| c.marks.as_deref()).collect();
        let what: String = fields.iter().map(|m| format!(", t.{m}")).collect();
        // Of a few rows theirs; else all that have one are read at once.
        let there: Vec<(Id, Vec<Option<String>>)> = match rows {
            Some(r) if r.len() <= step::KEYS => {
                let ids: Vec<Id> = r.iter().copied().collect();
                step::look(e, &table, &what, &ids)?.into_iter().collect()
            }
            _ => {
                let any: Vec<String> = fields.iter().map(|m| format!("t.{m} IS NOT NULL")).collect();
                let sql = format!("SELECT t.id::text{what} FROM {table} AS t WHERE {}", any.join(" OR "));
                let mut all = vec![];
                for mut r in e.rows(&sql, &[])? {
                    let id: Id = r.remove(0).ok_or("a row without an id")?.parse()?;
                    if rows.as_ref().is_none_or(|rows| rows.contains(&id)) {
                        all.push((id, r));
                    }
                }
                all
            }
        };
        let of = |k: &Known| Some((k.id, formula::needs(k.formula.as_ref()?)));
        let mut levels = Levels {
            known: &known,
            columns: known.iter().filter_map(of).collect(),
            cells: HashMap::new(),
            done: HashMap::new(),
        };
        // By level, column and formula, the rows: one statement for each.
        let mut todo: BTreeMap<(usize, usize, String), Vec<Id>> = BTreeMap::new();
        for (id, marks) in there {
            let own: Vec<Option<String>> =
                marks.into_iter().map(|m| m.map(|m| parts(&m).1.to_string())).collect();
            if own.iter().flatten().all(String::is_empty) {
                continue;
            }
            let of = levels.of(&marked, &own)?;
            for (i, (l, f)) in of.into_iter().zip(own).enumerate() {
                if let Some(f) = f.filter(|_| l > 0) {
                    todo.entry((l, i, f)).or_default().push(id);
                }
            }
        }
        let now = now();
        let build = Build { known: &known, language, now: &now, table: "t", far };
        for ((_, i, f), rows) in todo {
            let c = marked[i];
            let sql = build.sql(&f, Place::Row).unwrap_or_else(|f| Sql::none(f.code));
            let what = format!(", ({})::text, {}, t.{}::text, t.{}", sql.value, sql.why, c.field, fields[i]);
            let (mut values, mut marks) = (vec![], vec![]);
            for (row, r) in step::look(e, &table, &what, &rows)? {
                let [value, why, was, had] = <[_; 4]>::try_from(r).map_err(|_| "four are asked for")?;
                let (value, why) = match value {
                    None => (None, why.unwrap_or_default()),
                    Some(v) => match fitting(c, sql.gives, v, language) {
                        Ok(v) => (Some(v), String::new()),
                        Err(code) => (None, code.into()),
                    },
                };
                if value != was {
                    values.push(Cell { row, value, over: None });
                }
                let is = mark(&why, &f);
                if had.as_ref() != Some(&is) {
                    marks.push(Cell { row, value: Some(is), over: None });
                }
            }
            for (field, kind, cells) in [(&c.field[..], c.kind, values), (fields[i], Kind::Text, marks)] {
                if !cells.is_empty() {
                    let step = Step::Cells { sheet: *sheet, field: field.into(), kind, cells };
                    back.extend(step.go(e)?);
                }
            }
        }
    }
    Ok(back)
}

/// A formula's value as the column holds it, or why it cannot.
fn fitting(c: &Column, gives: Type, v: String, l: Language) -> Result<String, &'static str> {
    let v = if c.kind == gives.kind() {
        v
    } else if matches!(c.kind, Kind::Text | Kind::Choice) {
        l.show(gives.kind(), &v)
    } else {
        return Err("other_kind");
    };
    if c.formula.is_some() {
        return Ok(v);
    }
    c.rules.check(c.kind, Some(&v)).ok().flatten().ok_or("unfit")
}

impl Known {
    /// What formulas know of a column.
    pub(crate) fn of(c: &Column, outs: &Outs, sheet: &str, near: bool) -> Self {
        Self {
            id: c.id,
            name: c.name.clone(),
            sheet: sheet.into(),
            near,
            kind: c.kind,
            field: c.field.clone(),
            formula: c.formula.clone(),
            marks: c.marks.clone(),
            out: outs.get(&c.id).cloned(),
            deleted: c.deleted,
        }
    }
}

impl Workbook {
    /// What is typed takes a cell's own formula away: after each step that
    /// writes values, one that empties the marks beside them.
    pub(crate) fn unmarked(&self, steps: Vec<Step>) -> Vec<Step> {
        let mut out = Vec::with_capacity(steps.len());
        for s in steps {
            let marks = match &s {
                Step::Cells { sheet, field, cells, .. } => {
                    let mut all = self.every_column(*sheet);
                    all.find(|c| c.field == *field && c.formula.is_none()).and_then(|c| {
                        let cells = cells.iter().map(|c| Cell { row: c.row, value: None, over: None });
                        let (sheet, field, cells) = (*sheet, c.marks.clone()?, cells.collect());
                        Some(Step::Cells { sheet, field, kind: Kind::Text, cells })
                    })
                }
                _ => None,
            };
            out.push(s);
            out.extend(marks);
        }
        out
    }

    /// A column with a field for marks, and the steps that give it one.
    pub(crate) fn marked(c: &Column) -> (Vec<Step>, Column, String) {
        if let Some(m) = &c.marks {
            return (vec![], c.clone(), m.clone());
        }
        let (sheet, new) = (c.sheet, || format!("c_{}", Id::new().plain()));
        let marks = new();
        let mut steps = vec![Step::Field { sheet, field: marks.clone(), kind: Kind::Text }];
        let mut c = Column { marks: Some(marks.clone()), ..c.clone() };
        if c.formula.is_some() {
            // Its own may be of a kind it no longer gives.
            c.field = new();
            steps.push(Step::Field { sheet, field: c.field.clone(), kind: c.kind });
        }
        steps.push(Step::Column(c.clone()));
        (steps, c, marks)
    }

    /// The steps that give one cell a formula; past the last row a new one is made.
    pub(crate) fn plan_own(
        &mut self,
        view: u64,
        row: usize,
        c: &Column,
        text: &str,
        how: &Entry,
    ) -> Result<Vec<Step>, Fault> {
        let sheet = c.sheet;
        let known = self.known_columns(sheet);
        let f = formula::accept(text, how.language, Place::Row, None, &known)?;
        let circle: Vec<Id> = formula::needing(c.id, &known).into_iter().chain([c.id]).collect();
        if let Some(w) = formula::whole_in(&f.stored).into_iter().find(|w| circle.contains(w)) {
            let name = |c: &Id| known.iter().find(|k| k.id == *c).map_or("", |k| &k.name[..]);
            let names = if w == c.id { vec![name(&w); 2] } else { vec![name(&c.id), name(&w), name(&c.id)] };
            return Err(Fault::new("circle", format!("it needs itself: {}", names.join(" → ")))
                .with("columns", json!([c.id, w]))
                .with("names", names));
        }
        let kind = f.gives.kind();
        let nothing = matches!(f.gives, Type::Nothing);
        if !nothing && c.kind != kind && !matches!(c.kind, Kind::Text | Kind::Choice) {
            return Err(Fault::new("formula_kind", format!("it gives {}", kind.name()))
                .with("name", c.name.as_str())
                .with("kind", c.kind.name())
                .with("gives", kind.name()));
        }
        let (mut steps, _, marks) = Self::marked(c);
        let value = Some(mark("", &f.stored));
        if let Some(id) = self.ids(view, row, row + 1)?.pop() {
            let cells = vec![Cell { row: id, value, over: None }];
            steps.push(Step::Cells { sheet, field: marks, kind: Kind::Text, cells });
            return Ok(steps);
        }
        let new = row + 1 - self.count(view)?;
        if new > crate::area::GAP {
            return Err(Fault::new("too_far", "too far below the last row".into()));
        }
        let last = self.order(sheet)?.last().map(|r| r.0);
        let places = place::Place::between(last, None, new).ok_or("no room for rows")?;
        let mut rows: Vec<Kept> =
            places.into_iter().map(|place| Kept { id: Id::new(), place, values: vec![None] }).collect();
        rows.iter_mut().rev().take(1).for_each(|r| r.values = vec![value.clone()]);
        steps.push(Step::Insert { sheet, fields: vec![(marks, Kind::Text)], rows });
        Ok(steps)
    }

    /// What is of its own in cells of these rows: the row's and the column's
    /// number, and the formula, or nothing for a value typed over one.
    pub fn own_cells(&mut self, view: u64, ids: &[Id]) -> Result<Vec<(usize, usize, Option<String>)>, Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?;
        let some: Vec<(usize, &str)> =
            columns.iter().enumerate().filter_map(|(i, c)| Some((i, c.marks.as_deref()?))).collect();
        if some.is_empty() || ids.is_empty() {
            return Ok(vec![]);
        }
        let what: String = some.iter().map(|(_, m)| format!(", t.{m}")).collect();
        let mut rows = step::look(&mut self.engine, &step::table(sheet), &what, ids)?;
        let known = self.known_columns(sheet);
        let is_free = self.is_free(sheet);
        let mut out = vec![];
        for (i, id) in ids.iter().enumerate() {
            for ((j, _), m) in some.iter().zip(rows.remove(id).unwrap_or_default()) {
                let Some(m) = m else { continue };
                let f = Some(parts(&m).1).filter(|f| !f.is_empty());
                let f = match f {
                    Some(f) if is_free => self.show_free(sheet, &[f], self.language)?.pop(),
                    f => f.and_then(|f| formula::show(f, self.language, &known).ok()),
                };
                out.push((i, *j, f));
            }
        }
        Ok(out)
    }

    /// The rows of a column that have something of their own, each with its mark.
    pub(crate) fn marks_of(&mut self, c: &Column) -> Result<HashMap<Id, String>, Fault> {
        let Some(m) = &c.marks else { return Ok(HashMap::new()) };
        let sql = format!("SELECT id::text, {m} FROM {} WHERE {m} IS NOT NULL", step::table(c.sheet));
        let mut out = HashMap::new();
        for r in self.engine.rows(&sql, &[])? {
            if let [Some(id), Some(m)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? {
                out.insert(id.parse()?, m);
            }
        }
        Ok(out)
    }

    /// Computes the cells' formulas again where time has passed since, or the
    /// words of another language are to stand in their texts. It is no change
    /// of the user's: undoing the last one takes it back too.
    pub fn refresh(&mut self) -> Result<(), Fault> {
        let time = now();
        let is = (self.language, time.get(..16).unwrap_or_default().to_string());
        if self.settled.as_ref() == Some(&is) {
            return Ok(());
        }
        let had = self.settled.replace(is.clone());
        let day = |t: &str| t.get(..10).map(String::from);
        let same_day = had.is_some_and(|(l, t)| l == is.0 && day(&t) == day(&is.1));
        let mut touched = Touched::new();
        for c in self.every_marked() {
            touched.insert(c.sheet, None);
        }
        if same_day {
            // Only the clock can have changed something.
            let mut with = Touched::new();
            for sheet in touched.into_keys() {
                let columns: Vec<Column> = self.every_column(sheet).cloned().collect();
                let mut tells = columns.iter().any(|c| c.formula.as_deref().is_some_and(formula::tells_time));
                for c in columns.iter().filter(|c| c.marks.is_some()) {
                    if tells {
                        break;
                    }
                    let seen: HashSet<String> = self.marks_of(c)?.into_values().collect();
                    tells = seen.iter().any(|m| formula::tells_time(parts(m).1));
                }
                if tells {
                    with.insert(sheet, None);
                }
            }
            touched = with;
        }
        // What is held of computed columns can be of yesterday too.
        let time = |c: &Column| !c.deleted && c.formula.as_deref().is_some_and(formula::tells_time);
        let again = !same_day || self.columns_all().iter().any(time);
        if touched.is_empty() && (!again || self.held.numbers.is_empty()) {
            return Ok(());
        }
        let mut held = self.held.clone();
        let (engine, around, _) = self.around();
        let mut back = engine.together(|e| held.follow(e, around, touched, HashSet::new(), again))?;
        self.held = held;
        back.reverse();
        self.passed_over(back);
        self.ring();
        Ok(())
    }
}
