// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a formula gives, and whether its parts go together: said while it is
//! written, not in each row.

use super::functions::{Function, Gives, Takes};
use super::syntax::{Node, Op, What, fault};
use super::value::Type;
use super::{Known, program};
use crate::fault::Fault;

/// Where a formula stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In each row: a column is its value there.
    Row,
    /// Below the rows: a column is all its values.
    Summary,
}

/// The type of the whole.
pub fn whole(n: &Node, text: &str, place: Place, known: &[Known]) -> Result<Type, Fault> {
    let c = Check { text, known, cells: None };
    if place == Place::Summary {
        c.summary(n)?;
    }
    c.of(n)
}

/// What a cell of a calculation sheet holds now.
pub type Cells<'a> = &'a dyn Fn(u32, u32) -> Type;

/// The type of a formula on a calculation sheet: by what its cells hold,
/// which can be anything.
pub fn free(n: &Node, text: &str, known: &[Known], cells: Cells<'_>) -> Result<Type, Fault> {
    Check { text, known, cells: Some(cells) }.of(n)
}

struct Check<'a> {
    text: &'a str,
    known: &'a [Known],
    cells: Option<Cells<'a>>,
}

fn name(t: Type) -> &'static str {
    match t {
        Type::Nothing => "nothing",
        t => t.kind().name(),
    }
}

impl Check<'_> {
    fn fault(&self, n: &Node, code: &'static str, words: String) -> Fault {
        fault(self.text, n.from, n.to, code, words)
    }

    /// Not of the type that is needed there.
    fn wrong(&self, n: &Node, is: Type, needs: &str) -> Fault {
        self.fault(n, "wrong_type", format!("a {} where a {needs} is needed", name(is)))
            .with("is", name(is))
            .with("needs", needs)
    }

    fn mixed(&self, n: &Node, a: Type, b: Type) -> Fault {
        self.fault(n, "mixed_types", format!("a {} and a {} together", name(a), name(b)))
            .with("one", name(a))
            .with("other", name(b))
    }

    fn of(&self, n: &Node) -> Result<Type, Fault> {
        Ok(match &n.what {
            What::Number(_) => Type::Number,
            What::Text(t) if t.is_empty() => Type::Nothing,
            What::Text(_) => Type::Text,
            What::Truth(_) => Type::Truth,
            What::Column(id) => {
                let k = self.known.iter().find(|k| k.id == *id && !k.deleted);
                let k = k.ok_or_else(|| self.fault(n, "no_column", "a column that is gone".into()))?;
                Type::of(k.kind)
            }
            What::Cell(at) => match self.cells {
                Some(_) if at.gone => return Err(self.fault(n, "no_cell", "a cell that is gone".into())),
                Some(cells) => cells(at.column, at.row),
                None => return Err(self.not_here(n)),
            },
            What::Range(..) => {
                if self.cells.is_none() {
                    return Err(self.not_here(n));
                }
                return Err(self.fault(n, "needs_sum", "many cells need a `SUM` or the like".into()));
            }
            What::All(_) => {
                let words = "all rows of a column need a `SUM` or the like";
                return Err(self.fault(n, "needs_sum", words.into()));
            }
            What::Within(n) => self.of(n)?,
            What::Negative(n) | What::PerCent(n) => match self.of(n)? {
                Type::Number | Type::Nothing => Type::Number,
                t => return Err(self.wrong(n, t, "number")),
            },
            What::Two(op, a, b) => self.two(n, *op, a, b)?,
            What::Call(f, all) => self.call(n, f, all)?,
        })
    }

    fn not_here(&self, n: &Node) -> Fault {
        self.fault(n, "no_cells_here", "cells have names on a calculation sheet only".into())
    }

    /// What the cells of a range hold together: of `takes` those that count.
    fn range(&self, n: &Node, takes: Takes) -> Result<Type, Fault> {
        let (Some(cells), What::Range(a, b)) = (self.cells, &n.what) else { return Err(self.not_here(n)) };
        if matches!(takes, Takes::Number | Takes::Numbers | Takes::NumberColumn) {
            return Ok(Type::Number);
        }
        let mut is = Type::Nothing;
        for row in a.row..=b.row {
            for column in a.column..=b.column {
                let t = cells(column, row);
                let counts = takes != Takes::Ordered || matches!(t, Type::Number | Type::Date | Type::Moment);
                if t == is || t == Type::Nothing || !counts {
                    continue;
                }
                if is != Type::Nothing {
                    // Of a column anything may be in it; the least of a day and a number is none.
                    return if takes == Takes::Ordered {
                        Err(self.mixed(n, is, t))
                    } else {
                        Ok(Type::Nothing)
                    };
                }
                is = t;
            }
        }
        Ok(is)
    }

    fn two(&self, n: &Node, op: Op, a: &Node, b: &Node) -> Result<Type, Fault> {
        use Type::{Date, Moment, Nothing, Number};
        let (x, y) = (self.of(a)?, self.of(b)?);
        Ok(match op {
            Op::Join => Type::Text,
            Op::Equal | Op::Not | Op::Less | Op::More | Op::AtMost | Op::AtLeast => {
                let go =
                    x == y || matches!((x, y), (Nothing, _) | (_, Nothing) | (Date, Moment) | (Moment, Date));
                if !go {
                    return Err(self.mixed(n, x, y));
                }
                Type::Truth
            }
            Op::Plus | Op::Minus => match (x, y) {
                (Number | Nothing, Number | Nothing) => Number,
                (Date | Moment, Number | Nothing) => x,
                (Number | Nothing, Date | Moment) if op == Op::Plus => y,
                (Date | Moment, Date | Moment) if op == Op::Minus => Number,
                (Date | Moment, Date | Moment) => return Err(self.mixed(n, x, y)),
                (Number | Nothing | Date | Moment, y) => return Err(self.wrong(b, y, "number")),
                (x, _) => return Err(self.wrong(a, x, "number")),
            },
            Op::Times | Op::Over | Op::Power => {
                for (n, t) in [(a, x), (b, y)] {
                    if !matches!(t, Number | Nothing) {
                        return Err(self.wrong(n, t, "number"));
                    }
                }
                Number
            }
        })
    }

    fn call(&self, n: &Node, f: &Function, all: &[Node]) -> Result<Type, Fault> {
        let mut types = vec![];
        let mut sheet: Option<&String> = None;
        for (i, a) in all.iter().enumerate() {
            let takes = f.param(i).map_or(Takes::Any, |p| p.takes);
            let t = match &a.what {
                What::All(id) if f.rows.is_some() || takes.whole_too() => {
                    let k = self.known.iter().find(|k| k.id == *id && !k.deleted);
                    let k = k.ok_or_else(|| self.fault(a, "no_column", "a column that is gone".into()))?;
                    if *sheet.get_or_insert(&k.sheet) != &k.sheet && takes.is_column() {
                        return Err(self.fault(a, "other_sheet", "they are to be of one sheet".into()));
                    }
                    Type::of(k.kind)
                }
                What::Range(..) if f.rows.is_some() || takes.whole_too() => self.range(a, takes)?,
                _ if takes.is_column() => {
                    let words = "a whole column is needed: `Orders[Total]`";
                    return Err(self.fault(a, "needs_whole", words.into()));
                }
                _ => self.of(a)?,
            };
            let (fits, needs) = match takes {
                Takes::Number | Takes::Numbers | Takes::NumberColumn => (t == Type::Number, "number"),
                Takes::Ordered => (matches!(t, Type::Number | Type::Date | Type::Moment), "number"),
                Takes::Day => (matches!(t, Type::Date | Type::Moment), "date"),
                Takes::Truth => (t == Type::Truth, "truth"),
                Takes::Text | Takes::Any | Takes::Many | Takes::Column => (true, ""),
            };
            if !fits && t != Type::Nothing {
                return Err(self.wrong(a, t, needs));
            }
            types.push(t);
        }
        match f.id {
            "xlookup" => {
                let time = |t| matches!(t, Type::Date | Type::Moment);
                let (a, b) = (types[0], types[1]);
                if a != b && a != Type::Nothing && b != Type::Nothing && !(time(a) && time(b)) {
                    return Err(self.mixed(&all[0], a, b));
                }
            }
            "sum_if" | "average_if" => {
                let last = all.len().min(3) - 1;
                let at = if last == 2 { 2 } else { 0 };
                if !matches!(types[at], Type::Number | Type::Nothing) {
                    return Err(self.wrong(&all[at], types[at], "number"));
                }
            }
            "max_ifs" | "min_ifs"
                if !matches!(types[0], Type::Number | Type::Date | Type::Moment | Type::Nothing) =>
            {
                return Err(self.wrong(&all[0], types[0], "number"));
            }
            _ => {}
        }
        match f.gives {
            Gives::One(t) => Ok(t),
            Gives::As(from, by) => {
                let mut is = Type::Nothing;
                for t in types.iter().skip(from).step_by(by) {
                    is = match (is, *t) {
                        (Type::Nothing, t) => t,
                        (is, t) if is == t || t == Type::Nothing => is,
                        (is, t) => return Err(self.mixed(n, is, t)),
                    };
                }
                Ok(is)
            }
        }
    }

    /// Below the rows each column stands in a function that takes many rows,
    /// and that in none other that would take them again.
    fn summary(&self, n: &Node) -> Result<(), Fault> {
        match &n.what {
            What::Column(_) => {
                Err(self.fault(n, "needs_sum", "a column of many rows needs a `SUM` or the like".into()))
            }
            What::Call(f, all) => {
                let mut taken = 0;
                for a in all {
                    if f.rows.is_none() || !program::has_rows(a) {
                        self.summary(a)?;
                        continue;
                    }
                    taken += 1;
                    let mut inner = false;
                    a.each(&mut |n| inner |= program::takes_rows(n));
                    if inner {
                        return Err(self.fault(a, "rows_twice", "all rows and one row in one".into()));
                    }
                }
                use super::functions::Rows;
                if taken > 0 && all.len() > 1 && matches!(f.rows, Some(Rows::Average | Rows::Median)) {
                    let f = self.fault(n, "one_column", format!("`{}` takes one column here", f.id));
                    return Err(f);
                }
                Ok(())
            }
            What::Negative(n) | What::PerCent(n) | What::Within(n) => self.summary(n),
            What::Two(_, a, b) => self.summary(a).and_then(|()| self.summary(b)),
            _ => Ok(()),
        }
    }
}
