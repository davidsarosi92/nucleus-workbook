// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! One row computed.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use super::far::{List, alike};
use super::functions::later;
use super::number::Number;
use super::syntax::{Node, Op, What};
use super::value::{DAY, LONGEST, Val, Why, is_day};
use crate::Id;
use crate::typed::Language;

/// What was computed already and is the same in other rows: by the part, and
/// by the value it depends on.
pub type Memo = RefCell<HashMap<(usize, String), Result<Val, Why>>>;

/// What is remembered at most.
const REMEMBERED: usize = 200_000;

/// What a formula knows of its row.
pub struct Cx<'a> {
    pub language: Language,
    /// The moment it is, for the user.
    pub now: i64,
    /// The columns it needs, computed ones too.
    pub values: HashMap<Id, Result<Val, Why>>,
    /// The columns it reads whole.
    pub far: &'a HashMap<Id, Arc<List>>,
    /// The cells of a calculation sheet.
    pub cells: Option<&'a dyn Fn(u32, u32) -> Result<Val, Why>>,
    pub memo: &'a Memo,
}

/// Whether a text of so many bytes can be too long.
pub fn over_long(bytes: usize) -> Result<(), Why> {
    // A character has at most four.
    if bytes > LONGEST * 4 { Err(Why::new("text_long")) } else { Ok(()) }
}

/// Without its value there is no result.
fn missing(n: &Node) -> Why {
    let mut n = n;
    while let What::Within(i) | What::Negative(i) | What::PerCent(i) = &n.what {
        n = i;
    }
    match n.what {
        What::Column(id) => Why { column: Some(id), ..Why::new("empty") },
        What::Cell(at) => Why { cell: Some((at.column, at.row)), ..Why::new("empty") },
        _ => Why::new("empty"),
    }
}

impl Cx<'_> {
    /// Computes a part once for each value it depends on.
    pub fn once(&self, n: &Node, by: Option<&Val>, f: impl FnOnce() -> Result<Val, Why>) -> Result<Val, Why> {
        let key = (std::ptr::from_ref(n) as usize, by.map(alike).unwrap_or_default());
        if let Some(v) = self.memo.borrow().get(&key) {
            return v.clone();
        }
        let v = f();
        let mut memo = self.memo.borrow_mut();
        if memo.len() >= REMEMBERED {
            memo.clear();
        }
        memo.insert(key, v.clone());
        v
    }

    fn cell(&self, column: u32, row: u32) -> Result<Val, Why> {
        self.cells.map_or(Err(Why::new("no_result")), |c| c(column, row))
    }

    /// A column read whole, or a range row by row.
    pub fn list(&self, n: &Node) -> Result<Arc<List>, Why> {
        if let What::Range(a, b) = &n.what {
            let row = |r| (a.column..=b.column).map(move |c| self.cell(c, r));
            return Ok(List::loose((a.row..=b.row).flat_map(row).collect()));
        }
        let What::All(id) = &n.what else { return Err(Why::new("no_result")) };
        self.far.get(id).cloned().ok_or(Why::new("no_column"))
    }

    /// Of a part of the formula.
    pub fn value(&self, n: &Node) -> Result<Val, Why> {
        Ok(match &n.what {
            What::Number(n) => Val::Number(*n),
            What::Text(t) => Val::Text(t.clone()),
            What::Truth(b) => Val::Truth(*b),
            What::Column(id) => return self.values.get(id).cloned().unwrap_or(Err(Why::new("no_column"))),
            What::Cell(at) if at.gone => return Err(Why::new("no_cell")),
            What::Cell(at) => return self.cell(at.column, at.row),
            What::All(_) | What::Range(..) => return Err(Why::new("no_result")),
            What::Within(n) => self.value(n)?,
            What::Negative(n) => Val::Number(self.number(n)?.minus()),
            What::PerCent(n) => Val::Number(self.number(n)?.over(Number::whole(100))?),
            What::Call(f, all) if n.still => self.once(n, None, || self.called(f, all))?,
            What::Call(f, all) => self.called(f, all)?,
            What::Two(op, a, b) => self.two(*op, a, b)?,
        })
    }

    fn called(&self, f: &super::functions::Function, all: &[Node]) -> Result<Val, Why> {
        match (f.run)(self, all)? {
            Val::Text(t) if t.chars().count() > LONGEST => Err(Why::new("text_long")),
            v => Ok(v),
        }
    }

    fn two(&self, op: Op, a: &Node, b: &Node) -> Result<Val, Why> {
        if op == Op::Join {
            let mut t = self.text(a)?;
            t.push_str(&self.text(b)?);
            if t.chars().count() > LONGEST {
                return Err(Why::new("text_long"));
            }
            return Ok(Val::Text(t));
        }
        let (x, y) = (self.value(a)?, self.value(b)?);
        if matches!(op, Op::Equal | Op::Not) {
            return Ok(Val::Truth(x.same(&y) == (op == Op::Equal)));
        }
        for (v, n) in [(&x, a), (&y, b)] {
            if v.is_empty() {
                return Err(missing(n));
            }
        }
        let order = || x.order(&y, self.language);
        Ok(match op {
            Op::Less => Val::Truth(order().is_lt()),
            Op::More => Val::Truth(order().is_gt()),
            Op::AtMost => Val::Truth(order().is_le()),
            Op::AtLeast => Val::Truth(order().is_ge()),
            _ => count(op, x, y)?,
        })
    }

    pub fn there(&self, n: &Node) -> Result<Val, Why> {
        let v = self.value(n)?;
        if v.is_empty() { Err(missing(n)) } else { Ok(v) }
    }

    /// A number that has to be there.
    pub fn number(&self, n: &Node) -> Result<Number, Why> {
        match self.there(n)? {
            Val::Number(n) => Ok(n),
            _ => Err(Why::new("no_result")),
        }
    }

    /// A day that has to be there.
    pub fn day(&self, n: &Node) -> Result<i64, Why> {
        match self.there(n)? {
            Val::Date(d) => Ok(d),
            Val::Moment(m) => Ok(m.div_euclid(DAY)),
            _ => Err(Why::new("no_result")),
        }
    }

    /// Empty is no.
    pub fn truth(&self, n: &Node) -> Result<bool, Why> {
        Ok(matches!(self.value(n)?, Val::Truth(true)))
    }

    /// Anything as a text.
    pub fn text(&self, n: &Node) -> Result<String, Why> {
        Ok(self.value(n)?.words(self.language))
    }

    /// The numbers there are.
    pub fn numbers(&self, all: &[Node]) -> Result<Vec<Number>, Why> {
        let all = self.all(all)?.into_iter();
        Ok(all.filter_map(|v| if let Val::Number(n) = v { Some(n) } else { None }).collect())
    }

    /// Each value, those of whole columns one by one; of an error, whether it
    /// is of such a column.
    pub fn every(&self, all: &[Node]) -> Vec<Result<Val, (Why, bool)>> {
        let mut out = vec![];
        for n in all {
            match self.list(n) {
                Ok(l) => out.extend(l.values.iter().cloned().map(|v| v.map_err(|w| (w, true)))),
                Err(_) => out.push(self.value(n).map_err(|w| (w, false))),
            }
        }
        out
    }

    /// The values that are not empty.
    pub fn all(&self, all: &[Node]) -> Result<Vec<Val>, Why> {
        let mut out = vec![];
        for v in self.every(all) {
            let v = match v {
                // As below the rows: one that has none as something is empty is left out.
                Err((w, true)) if w.code == "empty" => continue,
                v => v.map_err(|w| w.0)?,
            };
            if !v.is_empty() {
                out.push(v);
            }
        }
        Ok(out)
    }
}

fn count(op: Op, x: Val, y: Val) -> Result<Val, Why> {
    let days = |micros: i64| Number::whole(micros).over(Number::whole(DAY)).map(Val::Number);
    let moment = |at: i64, by: Number| {
        // Whole seconds, as a column holds them.
        let s = by.times(Number::whole(86_400))?.round(0, super::number::Round::Near)?.trunc();
        let m = s.checked_mul(1_000_000).and_then(|s| at.checked_add(s));
        m.filter(|m| is_day(m.div_euclid(DAY))).map(Val::Moment).ok_or(Why::new("no_date"))
    };
    match (op, x, y) {
        (_, Val::Number(a), Val::Number(b)) => match op {
            Op::Plus => a.plus(b),
            Op::Minus => a.plus(b.minus()),
            Op::Times => a.times(b),
            Op::Over => a.over(b),
            Op::Power => a.power(b),
            _ => Err(Why::new("no_result")),
        }
        .map(Val::Number),
        (Op::Plus, Val::Date(d), Val::Number(n)) | (Op::Plus, Val::Number(n), Val::Date(d)) => later(d, n),
        (Op::Minus, Val::Date(d), Val::Number(n)) => later(d, n.minus()),
        (Op::Plus, Val::Moment(m), Val::Number(n)) | (Op::Plus, Val::Number(n), Val::Moment(m)) => {
            moment(m, n)
        }
        (Op::Minus, Val::Moment(m), Val::Number(n)) => moment(m, n.minus()),
        (Op::Minus, Val::Date(a), Val::Date(b)) => Ok(Val::Number(Number::whole(a - b))),
        (Op::Minus, Val::Moment(a), Val::Moment(b)) => days(a - b),
        (Op::Minus, Val::Moment(a), Val::Date(b)) => days(a - b * DAY),
        (Op::Minus, Val::Date(a), Val::Moment(b)) => days(a * DAY - b),
        _ => Err(Why::new("no_result")),
    }
}
