// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Formulas: read and written in a user's language, kept in none.
//!
//! nucleus computes them: our functions are added to it (`inside`), so that a
//! row that cannot be computed has a reason instead of a value and the others
//! have theirs. What a formula needs goes there as one text, a [`Program`].

pub(crate) mod check;
pub(crate) mod far;
pub mod functions;
mod help;
pub(crate) mod inside;
mod number;
mod pattern;
mod program;
pub(crate) mod run;
pub(crate) mod syntax;
mod value;
mod words;

pub use check::Place;
pub use help::help;
pub use program::{Build, Sql, needing};
pub use syntax::{Dialect, Node, read, write};
pub(crate) use value::Val;
pub use value::{Type, Why};
pub(crate) use words::code;
pub use words::{from_code, reason};

use serde_json::{Value, json};

use crate::Id;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::typed::Language;

/// In Hungarian, and in English.
#[derive(Clone, Copy, Debug)]
pub struct Say(pub &'static str, pub &'static str);

impl Say {
    /// In one of them.
    pub fn of(self, l: Language) -> &'static str {
        if l == Language::Hu { self.0 } else { self.1 }
    }
}

/// A column formulas can use.
#[derive(Clone, Debug)]
pub struct Known {
    /// Lasting.
    pub id: Id,
    /// As shown.
    pub name: String,
    /// The name of its sheet.
    pub sheet: String,
    /// It is of the formula's own sheet: it has a value in the row.
    pub near: bool,
    /// What it holds.
    pub kind: Kind,
    /// The table's column its values are in.
    pub field: String,
    /// Its own formula, as it is stored.
    pub formula: Option<String>,
    /// The table's column that tells which cells have something of their own.
    pub marks: Option<String>,
    /// Those of its cells that formulas take as empty.
    pub out: Option<std::sync::Arc<crate::leave::Out>>,
    /// Not shown any more; it can come back.
    pub deleted: bool,
}

/// A formula that can be: as it is stored, and what it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    /// In no language.
    pub stored: String,
    /// What it gives in a row, or once below the rows.
    pub gives: Type,
}

/// Reads what a user wrote for `place`; `column` is the one it will be the
/// formula of, if it is there already.
pub fn accept(
    text: &str,
    l: Language,
    place: Place,
    column: Option<Id>,
    known: &[Known],
) -> Result<Formula, Fault> {
    let n = read(text, Dialect::Of(l), known).map_err(|f| {
        // One like it that there is, likely was meant.
        let name = f.with.get("name").and_then(Value::as_str).unwrap_or_default();
        let like = match f.code {
            "no_such_function" => help::function_like(name, l).map(String::from),
            "no_such_name" => help::column_like(name, known),
            _ => None,
        };
        match like {
            Some(like) => {
                let k = known.iter().find(|k| f.code == "no_such_name" && k.name == like);
                let written = k.map_or_else(|| like.clone(), |k| name_of(k.id, l, known));
                f.with("like", like).with("instead", written)
            }
            None => f,
        }
    })?;
    if let Some(circle) = column.and_then(|c| program::circle(c, &n, known)) {
        let names: Vec<&str> =
            circle.iter().filter_map(|c| known.iter().find(|k| k.id == *c)).map(|k| &k.name[..]).collect();
        return Err(Fault::new("circle", format!("it needs itself: {}", names.join(" → ")))
            .with("columns", json!(circle))
            .with("names", names));
    }
    let gives = check::whole(&n, text, place, known)?;
    Ok(Formula { stored: write(&n, Dialect::Stored, known), gives })
}

/// A function over a column, for below it.
pub fn over(function: &str, column: Id, known: &[Known]) -> Result<Formula, Fault> {
    let f = functions::by_id(function).ok_or_else(|| Fault::new("no_function", format!("no {function}")))?;
    let n = Node::new(syntax::What::Call(f, vec![Node::new(syntax::What::Column(column))]));
    let stored = write(&n, Dialect::Stored, known);
    let gives = check::whole(&n, &stored, Place::Summary, known)?;
    Ok(Formula { stored, gives })
}

/// What a stored formula gives, by the columns as they are now.
pub fn gives(stored: &str, place: Place, known: &[Known]) -> Result<Type, Fault> {
    check::whole(&read(stored, Dialect::Stored, known).map_err(damaged)?, stored, place, known)
}

/// A column's name, as it is written in a formula.
pub fn name_of(column: Id, l: Language, known: &[Known]) -> String {
    write(&Node::new(syntax::What::Column(column)), Dialect::Of(l), known)
}

/// The columns a stored formula reads, in its row or whole.
pub fn columns_in(stored: &str) -> Vec<Id> {
    read(stored, Dialect::Stored, &[]).map(|n| program::reads(&n)).unwrap_or_default()
}

/// Whether a stored formula gives the same in every row and at any time.
pub fn is_constant(stored: &str) -> bool {
    let Ok(n) = read(stored, Dialect::Stored, &[]) else { return false };
    let mut is = program::reads(&n).is_empty();
    n.each(&mut |n| {
        if let syntax::What::Call(f, _) = &n.what {
            is &= !matches!(f.id, "today" | "now");
        }
    });
    is
}

/// The columns whose value in the row a stored formula needs.
pub(crate) fn needs(stored: &str) -> Vec<Id> {
    read(stored, Dialect::Stored, &[]).map(|n| program::names(&n)).unwrap_or_default()
}

/// The columns a stored formula reads whole.
pub(crate) fn whole_in(stored: &str) -> Vec<Id> {
    read(stored, Dialect::Stored, &[]).map(|n| program::whole(&n)).unwrap_or_default()
}

/// Whether the hour matters to a stored formula, not only the day.
pub(crate) fn tells_time(stored: &str) -> bool {
    let Ok(n) = read(stored, Dialect::Stored, &[]) else { return false };
    let mut is = false;
    n.each(&mut |n| is |= matches!(&n.what, syntax::What::Call(f, _) if f.id == "now"));
    is
}

/// A stored formula, as a user reads it.
pub fn show(stored: &str, l: Language, known: &[Known]) -> Result<String, Fault> {
    let n = read(stored, Dialect::Stored, known).map_err(damaged)?;
    Ok(format!("={}", write(&n, Dialect::Of(l), known)))
}

/// `TRUE`, as it is written in a formula.
pub(crate) fn truth_word(l: Language, is: bool) -> &'static str {
    value::truth(l, is)
}

/// Only a workbook that was tampered with has such a formula.
fn damaged(f: Fault) -> Fault {
    Fault::new("damaged", format!("a stored formula: {}", f.text))
}

/// The register, for the library, the completion and the help.
pub fn describe(l: Language) -> Value {
    let all = functions::FUNCTIONS.iter().map(|f| {
        let known = functions::example_columns(l);
        let example = read(f.example.0, Dialect::Stored, &known).map(|n| write(&n, Dialect::Of(l), &known));
        let params = f.params.iter().map(
            |p| json!({"name": p.name.of(l), "takes": words::takes(p.takes).of(l), "optional": p.optional}),
        );
        json!({
            "id": f.id,
            "name": f.name.of(l),
            "english": f.name.of(Language::En),
            "plain": crate::alphabet::plain(f.name.of(l)),
            "result": match f.gives {
                functions::Gives::One(t) => l.show(t.kind(), f.example.1),
                functions::Gives::As(..) if Kind::Number.check(f.example.1).is_ok() => l.show(Kind::Number, f.example.1),
                functions::Gives::As(..) => f.example.1.into(),
            },
            "category": f.category.name(),
            "text": f.text.of(l),
            "params": params.collect::<Vec<_>>(),
            "repeat": f.repeat,
            "rows": f.rows.is_some(),
            "example": example.map(|e| format!("={e}")).unwrap_or_default(),
        })
    });
    all.collect()
}
