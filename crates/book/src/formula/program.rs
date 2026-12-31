// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! From a formula to what nucleus computes.
//!
//! In each row: `wb_number(program, fields…)`, and `wb_why` with the same for
//! the reason where there is no value. Below the rows: `SUM(Price * Quantity)`
//! is the engine's own reading of the rows with `wb_sum(wb_number(…))`, and
//! what stands around it is computed once from such sums.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::check::{self, Place};
use super::functions::{Rows, by_id};
use super::syntax::{Dialect, Node, What, read, write};
use super::value::Type;
use super::{Known, damaged};
use crate::Id;
use crate::fault::Fault;
use crate::typed::Language;

/// All a formula needs besides the row.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub language: Language,
    /// The moment it is for the user: live queries refuse functions of time.
    pub now: String,
    /// The columns whose values it is given, in order.
    pub columns: Vec<Id>,
    /// Those of them after whose value comes the cell's mark, if it has one (`own`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own: Vec<Id>,
    /// Columns it reads whole, by the number of what is held of each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub far: Vec<(Id, i64)>,
    /// After each value comes the reason why there is none.
    pub reasons: bool,
    /// The formulas of the columns it needs, each after those it needs itself.
    pub before: Vec<(Id, String)>,
    /// The formula.
    pub is: String,
}

/// What gives a type's values, in nucleus.
fn function(t: Type) -> &'static str {
    match t {
        Type::Nothing | Type::Text => "wb_text",
        Type::Number => "wb_number",
        Type::Date => "wb_date",
        Type::Moment => "wb_moment",
        Type::Truth => "wb_truth",
    }
}

/// An SQL expression of a formula's value, and one of the reason why it has none.
#[derive(Clone, Debug)]
pub struct Sql {
    /// The value; empty where there is none.
    pub value: String,
    /// The reason; empty where there is a value or nothing at all.
    pub why: String,
    /// The type of the value.
    pub gives: Type,
}

impl Sql {
    /// Of a column that is written into.
    pub(crate) fn of_field(field: &str) -> Self {
        Self { value: format!("t.{field}"), why: "NULL::text".into(), gives: Type::Nothing }
    }

    /// Of a formula that cannot be computed any more.
    pub(crate) fn none(code: &str) -> Self {
        let why = super::words::code(&super::words::from_code(code));
        Self { value: "NULL::text".into(), why: format!("'{why}'::text"), gives: Type::Nothing }
    }
}

/// Whether a node takes many rows, given the place it stands in.
pub fn takes_rows(n: &Node) -> bool {
    matches!(&n.what, What::Call(f, all) if f.rows.is_some() && all.iter().any(has_rows))
}

/// Whether a column stands in it, not yet taken by a function of many rows.
pub fn has_rows(n: &Node) -> bool {
    match &n.what {
        What::Column(_) => true,
        What::Call(..) if takes_rows(n) => false,
        What::Call(_, all) => all.iter().any(has_rows),
        What::Negative(n) | What::PerCent(n) | What::Within(n) => has_rows(n),
        What::Two(_, a, b) => has_rows(a) || has_rows(b),
        _ => false,
    }
}

/// The columns a formula reads whole.
pub fn whole(n: &Node) -> Vec<Id> {
    let mut out = vec![];
    n.each(&mut |n| {
        if let What::All(id) = n.what
            && !out.contains(&id)
        {
            out.push(id);
        }
    });
    out
}

/// The columns a formula reads, in its row or whole.
pub fn reads(n: &Node) -> Vec<Id> {
    let mut out = names(n);
    out.extend(whole(n).into_iter().filter(|c| !names(n).contains(c)));
    out
}

/// The columns whose value in the row a formula names.
pub fn names(n: &Node) -> Vec<Id> {
    let mut out = vec![];
    n.each(&mut |n| {
        if let What::Column(id) = n.what
            && !out.contains(&id)
        {
            out.push(id);
        }
    });
    out
}

/// The formulas of the columns, read.
fn formulas(known: &[Known]) -> HashMap<Id, Result<Node, Fault>> {
    let of = |k: &Known| Some((k.id, read(k.formula.as_ref()?, Dialect::Stored, known)));
    known.iter().filter_map(of).collect()
}

/// The circle there would be if `column` had this formula: from it back to it.
pub fn circle(column: Id, n: &Node, known: &[Known]) -> Option<Vec<Id>> {
    let of = formulas(known);
    let mut from: HashMap<Id, Id> = HashMap::new();
    let mut left: Vec<(Id, Id)> = reads(n).into_iter().map(|c| (c, column)).collect();
    while let Some((c, by)) = left.pop() {
        if c == column {
            let mut way = vec![column, by];
            while way[way.len() - 1] != column {
                way.push(from[&way[way.len() - 1]]);
            }
            way.reverse();
            return Some(way);
        }
        if from.contains_key(&c) {
            continue;
        }
        from.insert(c, by);
        if let Some(Ok(n)) = of.get(&c) {
            left.extend(reads(n).into_iter().map(|d| (d, c)));
        }
    }
    None
}

/// The columns whose formulas need `column`, near or far.
pub fn needing(column: Id, known: &[Known]) -> Vec<Id> {
    let of = formulas(known);
    let mut out = vec![column];
    let mut at = 0;
    while at < out.len() {
        let is = out[at];
        for k in known {
            let needs = matches!(of.get(&k.id), Some(Ok(n)) if reads(n).contains(&is));
            if needs && !out.contains(&k.id) {
                out.push(k.id);
            }
        }
        at += 1;
    }
    out.remove(0);
    out
}

/// Builds statements for formulas of one sheet.
pub struct Build<'a> {
    /// The columns of the sheet.
    pub known: &'a [Known],
    /// What is held of columns that are read whole, by a number.
    pub far: &'a HashMap<Id, i64>,
    /// Whose words numbers and dates have within texts.
    pub language: Language,
    /// `2026-12-30 14:05:00`.
    pub now: &'a str,
    /// What the sheet's table is called in the statement.
    pub table: &'a str,
}

impl Build<'_> {
    /// A stored formula, for each row or for all.
    pub fn sql(&self, stored: &str, place: Place) -> Result<Sql, Fault> {
        let n = read(stored, Dialect::Stored, self.known).map_err(damaged)?;
        let gives = check::whole(&n, stored, place, self.known)?;
        match place {
            Place::Row => self.row(&n, gives),
            Place::Summary => self.summary(&n, gives),
        }
    }

    /// What a stored formula that is true or not is in each row.
    pub fn truth(&self, stored: &str) -> Result<String, Fault> {
        let sql = self.sql(stored, Place::Row)?;
        if sql.gives != Type::Truth {
            return Err(Fault::new("not_true_or_false", "it is to be true or not".into()));
        }
        Ok(sql.value)
    }

    fn row(&self, n: &Node, gives: Type) -> Result<Sql, Fault> {
        let of = formulas(self.known);
        // Depth first: a column's formula after those it needs. 1: begun, 2: done.
        let mut state: HashMap<Id, u8> = HashMap::new();
        let (mut columns, mut before, mut own) = (vec![], vec![], vec![]);
        let mut left: Vec<Id> = names(n).into_iter().rev().collect();
        while let Some(&c) = left.last() {
            let begun = state.get(&c).copied().unwrap_or(0);
            let known = self.known.iter().find(|k| k.id == c && !k.deleted);
            let known = known.ok_or_else(|| Fault::new("no_column", "a column that is gone".into()))?;
            let formula = match of.get(&c) {
                Some(f) if begun < 2 => Some(f.as_ref().map_err(|f| damaged(f.clone()))?),
                _ => None,
            };
            if begun == 0 && formula.is_some() {
                state.insert(c, 1);
                for d in formula.map(names).unwrap_or_default().into_iter().rev() {
                    match state.get(&d) {
                        // Two people can have made one, each a half of it.
                        Some(1) => {
                            return Err(Fault::new("circle", "columns need one another".into())
                                .with("columns", serde_json::json!([c, d])));
                        }
                        Some(_) => (),
                        None => left.push(d),
                    }
                }
                continue;
            }
            left.pop();
            if begun < 2 {
                state.insert(c, 2);
                let t = self.table;
                let mut field = format!("{t}.{}", known.field);
                let mut mark = known.marks.as_ref().map(|m| format!("{t}.{m}"));
                if let Some(out) = known.out.as_ref().map(|o| o.sql(t)) {
                    field = format!("CASE WHEN {out} THEN NULL ELSE {field} END");
                    if formula.is_some() || mark.is_some() {
                        // As if nothing had been typed over it.
                        let or = mark.unwrap_or_else(|| "NULL::text".into());
                        mark = Some(format!("CASE WHEN {out} THEN chr(10) ELSE {or} END"));
                    }
                }
                if mark.is_some() {
                    own.push(c);
                }
                if formula.is_none() || mark.is_some() {
                    let mark = mark.map(|m| format!(", {m}")).unwrap_or_default();
                    columns.push((c, format!("{field}{mark}")));
                }
                if let Some(f) = formula {
                    before.push((c, write(f, Dialect::Stored, self.known)));
                }
            }
        }
        let (ids, fields): (Vec<_>, Vec<_>) = columns.into_iter().unzip();
        self.call((ids, own), before, false, n, gives, &fields)
    }

    fn call(
        &self,
        (columns, own): (Vec<Id>, Vec<Id>),
        before: Vec<(Id, String)>,
        reasons: bool,
        n: &Node,
        gives: Type,
        fields: &[String],
    ) -> Result<Sql, Fault> {
        let mut far: Vec<Id> = whole(n);
        far.extend(before.iter().flat_map(|b| super::whole_in(&b.1)));
        far.sort();
        far.dedup();
        let of = |c: Id| {
            let gone = || Fault::new("no_column", "a column that is gone".into());
            self.far.get(&c).map(|n| (c, *n)).ok_or_else(gone)
        };
        let far = far.into_iter().map(of).collect::<Result<Vec<_>, _>>()?;
        let is = write(n, Dialect::Stored, self.known);
        let p =
            Program { language: self.language, now: self.now.into(), columns, own, far, reasons, before, is };
        let p = serde_json::to_string(&p).unwrap_or_default().replace('\'', "''");
        let with: String = fields.iter().map(|f| format!(", {f}")).collect();
        let gives_by = function(gives);
        Ok(Sql { value: format!("{gives_by}('{p}'{with})"), why: format!("wb_why('{p}'{with})"), gives })
    }

    fn summary(&self, n: &Node, gives: Type) -> Result<Sql, Fault> {
        let mut taken = vec![];
        let n = self.taken(n, &mut taken)?;
        let ids = (0..taken.len()).map(slot).collect();
        let fields: Vec<String> = taken.into_iter().flat_map(|t: [String; 2]| t).collect();
        self.call((ids, vec![]), vec![], true, &n, gives, &fields)
    }

    /// The formula with a name in the place of each sum over the rows.
    fn taken(&self, n: &Node, out: &mut Vec<[String; 2]>) -> Result<Node, Fault> {
        let mut next = |sql: [String; 2]| {
            out.push(sql);
            Node::new(What::Column(slot(out.len() - 1)))
        };
        Ok(Node::new(match &n.what {
            What::Call(f, all) if takes_rows(n) => {
                let rows = f.rows.unwrap_or(Rows::CountAll);
                let mut args = vec![];
                for a in all {
                    if !has_rows(a) {
                        let one = Node::new(What::Call(f, vec![a.clone()]));
                        args.push(if matches!(rows, Rows::Count | Rows::CountAll) { one } else { a.clone() });
                        continue;
                    }
                    let text = write(a, Dialect::Stored, self.known);
                    let gives = check::whole(a, &text, Place::Row, self.known)?;
                    let is = self.row(a, gives)?;
                    let v = &is.value;
                    // A row without a value because something is empty in it is
                    // left out, as an empty one is.
                    let why = format!("min({})", is.why.replacen("wb_why(", "wb_fault(", 1));
                    // Every row had its value, and still there is none of all.
                    let or = |f: &str| {
                        format!(
                            "coalesce({why}, CASE WHEN {f}({v}) IS NOT NULL THEN NULL \
                             WHEN count({v}) = 0 THEN 'no_values' ELSE 'too_large' END)"
                        )
                    };
                    let none = "NULL::text".to_string();
                    let text = matches!(gives, Type::Text | Type::Truth | Type::Nothing);
                    args.push(next(match rows {
                        Rows::Sum => [format!("wb_sum({v})"), or("wb_sum")],
                        Rows::Average => [format!("wb_mean({v})"), or("wb_mean")],
                        Rows::Median => [format!("wb_median({v})"), or("wb_median")],
                        Rows::Min => [format!("min({v})"), why],
                        Rows::Max => [format!("max({v})"), why],
                        // None of them is a number.
                        Rows::Count if text => ["0::numeric".into(), none],
                        Rows::Count => [format!("count({v})"), none],
                        Rows::CountAll => [format!("count({v})"), why],
                    }));
                }
                match rows {
                    Rows::Average | Rows::Median => return Ok(args.remove(0)),
                    Rows::Count | Rows::CountAll => What::Call(by_id("sum").ok_or("no `sum`")?, args),
                    _ => What::Call(f, args),
                }
            }
            What::Call(f, all) => {
                What::Call(f, all.iter().map(|a| self.taken(a, out)).collect::<Result<_, _>>()?)
            }
            What::Negative(n) => What::Negative(Box::new(self.taken(n, out)?)),
            What::PerCent(n) => What::PerCent(Box::new(self.taken(n, out)?)),
            What::Within(n) => What::Within(Box::new(self.taken(n, out)?)),
            What::Two(op, a, b) => {
                let a = self.taken(a, out)?;
                What::Two(*op, Box::new(a), Box::new(self.taken(b, out)?))
            }
            other => other.clone(),
        }))
    }
}

/// The name of a sum over the rows: no column's, those are of version 7.
fn slot(n: usize) -> Id {
    Id((n as u128 + 1).to_be_bytes())
}
