// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! One row computed.

use std::collections::HashMap;

use super::functions::later;
use super::number::Number;
use super::syntax::{Node, Op, What};
use super::value::{DAY, LONGEST, Val, Why, is_day};
use crate::Id;
use crate::typed::Language;

/// What a formula knows of its row.
pub struct Cx {
    pub language: Language,
    /// The moment it is, for the user.
    pub now: i64,
    /// The columns it needs, computed ones too.
    pub values: HashMap<Id, Result<Val, Why>>,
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
        What::Column(id) => Why { code: "empty", column: Some(id) },
        _ => Why::new("empty"),
    }
}

impl Cx {
    /// Of a part of the formula.
    pub fn value(&self, n: &Node) -> Result<Val, Why> {
        Ok(match &n.what {
            What::Number(n) => Val::Number(*n),
            What::Text(t) => Val::Text(t.clone()),
            What::Truth(b) => Val::Truth(*b),
            What::Column(id) => return self.values.get(id).cloned().unwrap_or(Err(Why::new("no_column"))),
            What::Within(n) => self.value(n)?,
            What::Negative(n) => Val::Number(self.number(n)?.minus()),
            What::PerCent(n) => Val::Number(self.number(n)?.over(Number::whole(100))?),
            What::Call(f, all) => match (f.run)(self, all)? {
                Val::Text(t) if t.chars().count() > LONGEST => return Err(Why::new("text_long")),
                v => v,
            },
            What::Two(op, a, b) => self.two(*op, a, b)?,
        })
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

    fn there(&self, n: &Node) -> Result<Val, Why> {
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

    /// The values that are not empty.
    pub fn all(&self, all: &[Node]) -> Result<Vec<Val>, Why> {
        let mut out = vec![];
        for n in all {
            let v = self.value(n)?;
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
