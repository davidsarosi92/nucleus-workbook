// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Columns with a formula, and the formulas below the rows. Nothing computed
//! is kept: whatever reads a column reads it through [`Workbook::sources_of`].

use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::Id;
use crate::area::Entry;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::{self, Build, Known, Place, Sql};
use crate::kind::{Kind, Rules};
use crate::leave::Outs;
use crate::own;
use crate::step::{self, Below, Cell, Column, Step};
use crate::style::Style;
use crate::typed::{Language, later};
use crate::workbook::Workbook;
use crate::{free, held};

/// Minutes the user's clock is ahead of the world's.
pub(crate) static AHEAD: AtomicI32 = AtomicI32::new(0);

/// Sets it; the window knows it.
pub fn set_ahead(minutes: i32) {
    AHEAD.store(minutes.clamp(-1440, 1440), Ordering::Relaxed);
}

/// The moment it is for the user.
pub fn now() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let s = s + i64::from(AHEAD.load(Ordering::Relaxed)) * 60;
    let day = later("1970-01-01", s.div_euclid(86_400)).unwrap_or_else(|| "1970-01-01".into());
    let s = s.rem_euclid(86_400);
    format!("{day} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// What is refused in a computed column.
pub(crate) fn computed() -> Fault {
    Fault::new("computed", "the column is computed by a formula".into())
}

/// The columns get the kinds their formulas give, as those they need may
/// have changed.
pub(crate) fn settle(columns: &mut [Column]) {
    free::name(columns);
    // Each round settles at least those that need only settled ones.
    for _ in 0..columns.iter().filter(|c| c.formula.is_some()).count() {
        let mut change = vec![];
        for (i, c) in columns.iter().enumerate() {
            let Some(f) = &c.formula else { continue };
            let known = held::known(columns, &[], &Outs::new(), c.sheet);
            if let Ok(t) = formula::gives(f, Place::Row, &known)
                && t.kind() != c.kind
            {
                change.push((i, t.kind()));
            }
        }
        if change.is_empty() {
            return;
        }
        change.into_iter().for_each(|(i, k)| {
            columns[i].kind = k;
            // Values of their own in it are of the old kind: they do not count,
            // unless it gets that back.
            columns[i].marks = None;
        });
    }
}

impl Workbook {
    /// The columns formulas of a sheet can use, and those deleted.
    pub fn known_columns(&self, sheet: Id) -> Vec<Known> {
        held::known(self.columns_all(), self.sheets_all(), &self.outs, self.whole(sheet))
    }

    /// Whose words numbers and dates have within computed texts: see [`speak`](Self::speak).
    pub fn language(&self) -> Language {
        self.language
    }

    /// Whose words numbers and dates have within computed texts, from now on.
    pub fn speak(&mut self, l: Language) {
        self.language = l;
    }

    /// Expressions of the columns' values and of why there is none, where
    /// their sheet's table is called `t`.
    pub(crate) fn sources_of(&self, columns: &[Column]) -> Vec<Sql> {
        let sheet = columns.iter().find(|c| c.formula.is_some()).map(|c| c.sheet);
        let known = sheet.map(|s| self.known_columns(s)).unwrap_or_default();
        let now = now();
        let build =
            Build { known: &known, language: self.language, now: &now, table: "t", far: &self.held.numbers };
        let of = |c: &Column| {
            let sql = match &c.formula {
                None => Sql::of_field(&c.field),
                Some(f) => build.sql(f, Place::Row).unwrap_or_else(|f| Sql::none(f.code)),
            };
            match &c.marks {
                Some(m) => own::source(sql, c.formula.is_some(), &c.field, m),
                None => sql,
            }
        };
        columns.iter().map(of).collect()
    }

    /// The same as what is asked for after the id.
    pub(crate) fn texts_of(&self, columns: &[Column]) -> String {
        self.sources_of(columns).iter().map(|s| format!(", ({})::text", s.value)).collect()
    }

    /// Why computed cells of these rows have no value: the row's and the
    /// column's number, a code, and that in words.
    pub fn reasons(&mut self, view: u64, ids: &[Id]) -> Result<Vec<(usize, usize, String, String)>, Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?;
        let some: Vec<usize> = (0..columns.len())
            .filter(|i| columns[*i].formula.is_some() || columns[*i].marks.is_some())
            .collect();
        if some.is_empty() || ids.is_empty() {
            return Ok(vec![]);
        }
        let of: Vec<Column> = some.iter().map(|i| columns[*i].clone()).collect();
        let what: String = self.sources_of(&of).iter().map(|s| format!(", {}", s.why)).collect();
        let mut rows = step::look(&mut self.engine, &step::table(sheet), &what, ids)?;
        let known = self.known_columns(sheet);
        let mut out = vec![];
        for (i, id) in ids.iter().enumerate() {
            for (n, why) in rows.remove(id).unwrap_or_default().into_iter().enumerate() {
                let Some(why) = why else { continue };
                let w = formula::from_code(&why);
                out.push((i, some[n], w.code.into(), formula::reason(&w, self.language, &known)));
            }
        }
        Ok(out)
    }

    /// Asks what stands below each column seen; [`Asked::answer`] can be
    /// waited for without the workbook.
    pub fn ask_below(&mut self, view: u64) -> Result<Asked, Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?;
        let known = self.known_columns(sheet);
        let (now, numbers) = (now(), self.held.numbers.clone());
        let build = Build { known: &known, language: self.language, now: &now, table: "t", far: &numbers };
        // Every row of a slice is not every row of its sheet.
        let slice = self.slice(self.tab_of(view)?).map(|s| s.look.clone());
        let narrow = slice.is_some() || !self.how_seen(view)?.filters.is_empty();
        let (mut every, mut seen) = (vec![], vec![]);
        for (i, c) in columns.iter().enumerate() {
            let Some(b) = &c.below else { continue };
            let sql = build.sql(&b.formula, Place::Summary).unwrap_or_else(|f| Sql::none(f.code));
            let kind = sql.gives.kind();
            // It looks as the column does, where it is of the same kind.
            let look: Style = if kind == c.kind {
                serde_json::from_value(self.look_of(view, usize::MAX - 1, i)?["style"].take())
                    .map_err(|e| e.to_string())?
            } else {
                Style::default()
            };
            let text = formula::show(&b.formula, self.language, &known).unwrap_or_default();
            let one = Sum { at: i, sql, kind, look, text, every: b.every, left: 0 };
            if narrow && !b.every {
                seen.push((one, b.formula.clone()))
            } else {
                every.push((one, b.formula.clone()))
            }
        }
        let ids = if seen.is_empty() { vec![] } else { self.ids(view, 0, usize::MAX)? };
        let whole = match slice.filter(|_| !every.is_empty()) {
            Some(look) => self.chosen(sheet, &look, self.language)?,
            None => None,
        };
        let mut count = |all: Vec<(Sum, String)>, rows: Option<&[Id]>| {
            let of = |(s, f): (Sum, String)| Ok(Sum { left: self.count_left(sheet, &f, rows)?, ..s });
            all.into_iter().map(of).collect::<Result<Vec<Sum>, Fault>>()
        };
        let (every, seen) = (count(every, whole.as_deref())?, count(seen, Some(&ids))?);
        let engine = if every.is_empty() && seen.is_empty() { None } else { Some(self.engine.beside()?) };
        Ok(Asked {
            engine,
            table: step::table(sheet),
            wide: columns.len(),
            parts: [(every, whole), (seen, Some(ids))],
            language: self.language,
            known,
        })
    }

    /// What stands below each column seen: a value as it is shown, or why
    /// there is none, and the formula.
    pub fn below(&mut self, view: u64) -> Result<Vec<Option<Value>>, Fault> {
        self.ask_below(view)?.answer()
    }

    /// The steps that give a column a formula. What was in it stays in its
    /// field, for taking it back.
    pub(crate) fn plan_formula(&self, c: Column, text: &str, l: Language) -> Result<Vec<Step>, Fault> {
        let known = self.known_columns(c.sheet);
        let f = formula::accept(text, l, Place::Row, Some(c.id), &known)?;
        if c.formula.as_ref() == Some(&f.stored) {
            return Ok(vec![]);
        }
        let kind = f.gives.kind();
        if c.formula.is_some() && c.kind == kind {
            // What cells have of their own stays.
            return Ok(vec![Step::Column(Column { formula: Some(f.stored), ..c })]);
        }
        let field = format!("c_{}", Id::new().plain());
        Ok(vec![
            Step::Field { sheet: c.sheet, field: field.clone(), kind },
            Step::Column(Column {
                kind,
                field,
                formula: Some(f.stored),
                rules: Rules::default(),
                marks: None,
                ..c
            }),
        ])
    }

    /// The steps that make a computed column an ordinary one: it keeps the
    /// values it shows now.
    pub(crate) fn plan_values(&mut self, c: Column) -> Result<Vec<Step>, Fault> {
        if c.formula.is_none() {
            return Ok(vec![]);
        }
        let what = self.texts_of(std::slice::from_ref(&c));
        let rows =
            self.engine.rows(&format!("SELECT t.id::text{what} FROM {} AS t", step::table(c.sheet)), &[])?;
        let mut cells = vec![];
        for r in rows {
            if let [Some(id), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? {
                cells.push(Cell { row: id.parse()?, value: Some(v), over: None });
            }
        }
        let (sheet, kind) = (c.sheet, c.kind);
        let field = format!("c_{}", Id::new().plain());
        Ok(vec![
            Step::Field { sheet, field: field.clone(), kind },
            Step::Cells { sheet, field: field.clone(), kind, cells },
            Step::Column(Column { field, formula: None, marks: None, ..c }),
        ])
    }

    /// Help for a formula being written into a cell, and what it would give
    /// there: a value as it is `shown`, or `why` there is none.
    pub fn help(
        &mut self,
        view: u64,
        row: usize,
        column: usize,
        text: &str,
        caret: usize,
    ) -> Result<Value, Fault> {
        let sheet = self.seen(view)?;
        let l = self.language;
        let known = self.known_columns(sheet);
        if self.is_free(sheet) {
            let mut out = formula::help(text, caret, l, None, &known, true);
            out["result"] = match self.try_free(sheet, (row, column), text)? {
                None => Value::Null,
                Some(Ok((kind, v))) => json!({"shown": match kind {
                    Kind::Truth => formula::truth_word(l, v == "true").to_string(),
                    _ => l.show(kind, &v),
                }, "why": null}),
                Some(Err(w)) => json!({"shown": null, "why": formula::reason(&w, l, &known)}),
            };
            return Ok(out);
        }
        let column = self.columns_seen(view)?.get(column).map(|c| c.id);
        let mut out = formula::help(text, caret, l, column, &known, false);
        out["result"] = Value::Null;
        // One not finished gives nothing yet, and is not wrong for that.
        let Ok(f) = formula::accept(text, l, Place::Row, column, &known) else { return Ok(out) };
        self.hold(&[&f.stored])?;
        let now = now();
        let sql = Build { known: &known, language: l, now: &now, table: "t", far: &self.held.numbers }
            .sql(&f.stored, Place::Row)?;
        let what = format!("({})::text, {}", sql.value, sql.why);
        let r = match self.ids(view, row, row + 1)?.pop() {
            Some(id) => {
                let from = format!("{} AS t WHERE t.id = $1::uuid", step::table(sheet));
                self.engine.rows(&format!("SELECT {what} FROM {from}"), &[&id.to_string()])?
            }
            None if formula::is_constant(&f.stored) => self.engine.rows(&format!("SELECT {what}"), &[])?,
            None => return Ok(out),
        };
        let r = r.into_iter().next().ok_or("a row is asked for")?;
        out["result"] = json!({
            "shown": r[0].as_ref().map(|v| l.show(f.gives.kind(), v)),
            "why": r[1].as_ref().map(|w| formula::reason(&formula::from_code(w), l, &known)),
        });
        Ok(out)
    }

    /// How many cells of a column hold a value of their own.
    fn filled(&mut self, c: &Column) -> Result<usize, Fault> {
        let sql = format!("SELECT count({}) FROM {}", c.field, step::table(c.sheet));
        let r = self.engine.rows(&sql, &[])?;
        Ok(r.first().and_then(|r| r[0].as_ref()?.parse().ok()).unwrap_or(0))
    }

    /// A formula typed into a cell. What names no column is only computed,
    /// and its value written. Else it is the column's: a new one's, that of
    /// one that is empty or computed; in any other only that cell's. `whole`
    /// says which it is to be, and `over` that values go for it. Whether it is
    /// the column's now; none: only a value was written.
    pub fn enter_formula(
        &mut self,
        view: u64,
        (row, column): (usize, usize),
        text: &str,
        how: &Entry,
        whole: Option<bool>,
        over: bool,
    ) -> Result<Option<bool>, Fault> {
        let sheet = self.seen(view)?;
        let l = how.language;
        if self.is_free(sheet) {
            return self.enter_free(sheet, (row, column), text, l).map(|()| Some(false));
        }
        let there = self.columns_seen(view)?.get(column).cloned();
        let known = self.known_columns(sheet);
        let is_computed = there.as_ref().is_some_and(|c| c.formula.is_some());
        let count = match &there {
            Some(c) if !is_computed => self.filled(c)?,
            _ => 0,
        };
        let whole = whole.unwrap_or(count == 0);
        let column_id = there.as_ref().filter(|_| whole).map(|c| c.id);
        let f = formula::accept(text, l, Place::Row, column_id, &known)?;
        if !is_computed && formula::is_constant(&f.stored) {
            let now = now();
            let sql = Build { known: &known, language: l, now: &now, table: "t", far: &self.held.numbers }
                .sql(&f.stored, Place::Row)?;
            let r = self.engine.rows(&format!("SELECT ({})::text, {}", sql.value, sql.why), &[])?;
            let r = r.into_iter().next().ok_or("a value has a row")?;
            if let Some(w) = &r[1] {
                let w = formula::from_code(w);
                return Err(Fault::new("no_value", format!("no value: {}", w.code))
                    .with("why", formula::reason(&w, l, &known)));
            }
            let shown = r[0].as_ref().map(|v| l.show(f.gives.kind(), v));
            return self.enter(view, row, column, &[vec![shown]], how).map(|()| None);
        }
        let steps = match there {
            Some(c) if !whole => self.plan_own(view, row, &c, text, how)?,
            Some(c) => {
                if count > 0 && !over {
                    return Err(Fault::new("column_has_values", format!("{count} cells hold values"))
                        .with("count", count)
                        .with("name", c.name));
                }
                self.plan_formula(c, text, l)?
            }
            None => {
                let (mut steps, mut new) = self.columns_to(view, column, 1, &[], how)?;
                let c = new.pop().ok_or("a new column")?;
                // It is made as one of texts; it is another kind.
                steps.truncate(steps.len() - 2);
                let kind = f.gives.kind();
                steps.push(Step::Field { sheet, field: c.field.clone(), kind });
                let c = Column { kind, formula: whole.then_some(f.stored), ..c };
                steps.push(Step::Column(c.clone()));
                if !whole {
                    steps.extend(self.plan_own(view, row, &c, text, how)?);
                }
                steps
            }
        };
        self.done("set_formula", steps).map(|()| Some(whole))
    }

    /// How a column's formula and the one below it are described.
    pub(crate) fn describe_formulas(&self, c: &Column, known: &[Known]) -> (Value, Value) {
        if c.formula.is_none() && c.below.is_none() {
            return (Value::Null, Value::Null);
        }
        let show = |f: &str| formula::show(f, self.language, known).unwrap_or_default();
        (
            json!(c.formula.as_deref().map(show)),
            json!(c.below.as_ref().map(|b| json!({"text": show(&b.formula), "every": b.every}))),
        )
    }

    /// A formula below a column, or a function over it by its id, or nothing.
    pub(crate) fn plan_below(
        &self,
        c: Column,
        text: Option<&str>,
        by: Option<&str>,
        every: bool,
        l: Language,
    ) -> Result<Vec<Step>, Fault> {
        let known = self.known_columns(c.sheet);
        let formula = match (text, by) {
            (Some(t), _) => Some(formula::accept(t, l, Place::Summary, None, &known)?),
            (None, Some(f)) => Some(formula::over(f, c.id, &known)?),
            (None, None) => None,
        };
        let below = formula.map(|f| Below { formula: f.stored, every });
        Ok(if below == c.below { vec![] } else { vec![Step::Column(Column { below, ..c })] })
    }

    /// Whether a column of a window is one that is written into.
    pub(crate) fn is_typed(c: &Column) -> bool {
        c.formula.is_none()
    }
}

/// A formula below a column, as it is asked.
struct Sum {
    at: usize,
    sql: Sql,
    kind: Kind,
    look: Style,
    text: String,
    every: bool,
    /// Cells it takes as empty.
    left: usize,
}

/// What stands below the columns, asked but not yet answered. It has a
/// session of its own, so that the workbook can be written into meanwhile.
pub struct Asked {
    engine: Option<Engine>,
    table: String,
    wide: usize,
    /// Of every row; and of some.
    parts: [(Vec<Sum>, Option<Vec<Id>>); 2],
    language: Language,
    known: Vec<Known>,
}

impl Asked {
    /// By column; nothing where nothing is asked.
    pub fn answer(self) -> Result<Vec<Option<Value>>, Fault> {
        let mut out = vec![None; self.wide];
        let Some(mut engine) = self.engine else { return Ok(out) };
        let table = self.table;
        for (sums, ids) in self.parts {
            if sums.is_empty() {
                continue;
            }
            // An aggregate makes it one row, also where there are only constants.
            let what: String =
                sums.iter().map(|s| format!(", ({})::text, {}", s.sql.value, s.sql.why)).collect();
            let row = if let Some(ids) = ids {
                let from = if ids.len() <= step::KEYS {
                    format!("{table} AS t WHERE t.id = ANY($1::uuid[])")
                } else {
                    format!("unnest($1::uuid[]) AS v(id) JOIN {table} AS t ON t.id = v.id")
                };
                engine.rows(&format!("SELECT count(*){what} FROM {from}"), &[&step::list(ids)])?
            } else {
                engine.rows(&format!("SELECT count(*){what} FROM {table} AS t"), &[])?
            };
            let mut row = row.into_iter().next().ok_or("a sum has a row")?.into_iter().skip(1);
            for s in sums {
                let (value, why) = (row.next().flatten(), row.next().flatten());
                let why = why.map(|w| formula::from_code(&w));
                out[s.at] = Some(json!({
                    "shown": value.map(|v| self.language.show_as(s.kind, &v, &s.look)),
                    "why": why.map(|w| formula::reason(&w, self.language, &self.known)),
                    "text": s.text,
                    "every": s.every,
                    "left": s.left,
                }));
            }
        }
        Ok(out)
    }
}
