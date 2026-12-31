// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Looks that have a name, and looks cells have when a condition holds.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Value, json};

use crate::Id;
use crate::computed::now;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::{self, Build, Place as Where, Sql, Type};
use crate::place::Place;
use crate::step::{self, Step};
use crate::style::{SWITCHES, Style, check};
use crate::typed::Language;
use crate::workbook::Workbook;

/// A look with a name: cells refer to it, and a change of it shows in all.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    /// Lasting.
    pub id: Id,
    /// As shown.
    pub name: String,
    /// What it sets.
    pub style: Style,
    /// Not offered any more; it can come back.
    pub deleted: bool,
}

/// A look of columns in the rows where a formula gives yes.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    /// Lasting.
    pub id: Id,
    /// Whose it is.
    pub sheet: Id,
    /// Among the sheet's: what an earlier one sets, a later one does not.
    pub place: Place,
    /// Where it shows; none: in the whole row.
    pub columns: Vec<Id>,
    /// As it is stored.
    pub formula: String,
    /// What it sets.
    pub style: Style,
    /// Not there any more; it can come back.
    pub deleted: bool,
}

/// A condition's columns, its look, and the rows where it holds.
pub(crate) type Held = (Vec<Id>, Style, Vec<Id>);

/// Their tables.
pub const TABLES: [&str; 2] = [
    "CREATE TABLE IF NOT EXISTS wb_named (id uuid PRIMARY KEY, name text NOT NULL, style text NOT NULL, \
     deleted boolean NOT NULL)",
    "CREATE TABLE IF NOT EXISTS wb_when (id uuid PRIMARY KEY, sheet uuid NOT NULL, place numeric NOT NULL, \
     cols text NOT NULL, formula text NOT NULL, style text NOT NULL, deleted boolean NOT NULL)",
];

/// Only looks: whether something is locked does not depend on a value.
fn looks(of: &BTreeMap<String, String>) -> Result<Style, Fault> {
    for (k, v) in of {
        check(k, v)?;
        if SWITCHES.contains(&&k[..]) || k == "named" {
            return Err(Fault::new("no_such_look", format!("`{k}` is none here")));
        }
    }
    Ok(Style::unchecked(of.clone()))
}

fn style(t: &str) -> Result<Style, Fault> {
    let of: BTreeMap<String, String> = serde_json::from_str(t).map_err(|e| e.to_string())?;
    looks(&of).map_err(|f| Fault::new("damaged", f.to_string()))
}

fn lost() -> Fault {
    Fault::new("damaged", "a look is incomplete".into())
}

/// The named looks, those deleted too, by name.
pub(crate) fn named(e: &mut Engine) -> Result<Vec<Named>, Fault> {
    let sql = "SELECT id::text, name, style, deleted::text FROM wb_named ORDER BY lower(name), id";
    let rows = e.rows(sql, &[])?;
    rows.into_iter()
        .map(|r| {
            let [Some(id), Some(name), Some(s), Some(d)] = <[_; 4]>::try_from(r).map_err(|_| lost())? else {
                return Err(lost());
            };
            Ok(Named { id: id.parse()?, name, style: style(&s)?, deleted: d == "true" })
        })
        .collect()
}

/// The conditions, those deleted too, in order.
pub(crate) fn conditions(e: &mut Engine) -> Result<Vec<Condition>, Fault> {
    let sql = "SELECT id::text, sheet::text, place::text, cols, formula, style, deleted::text FROM wb_when \
               ORDER BY place, id";
    let rows = e.rows(sql, &[])?;
    rows.into_iter()
        .map(|r| {
            let all: Option<Vec<String>> = r.into_iter().collect();
            let [id, sheet, place, columns, formula, s, d] =
                <[_; 7]>::try_from(all.ok_or_else(lost)?).map_err(|_| lost())?;
            Ok(Condition {
                id: id.parse()?,
                sheet: sheet.parse()?,
                place: Place::read(&place).ok_or_else(lost)?,
                columns: serde_json::from_str(&columns).map_err(|e| e.to_string())?,
                formula,
                style: style(&s)?,
                deleted: d == "true",
            })
        })
        .collect()
}

/// Describes a named look so; what undoes it.
pub(crate) fn go_named(e: &mut Engine, n: Named) -> Result<Named, Fault> {
    let old = named(e)?.into_iter().find(|o| o.id == n.id);
    e.rows(
        "INSERT INTO wb_named VALUES ($1::uuid, $2, $3, $4::boolean) ON CONFLICT (id) DO UPDATE \
         SET name = excluded.name, style = excluded.style, deleted = excluded.deleted",
        &[&n.id.to_string(), &n.name, &json!(n.style).to_string(), &n.deleted.to_string()],
    )?;
    Ok(old.unwrap_or(Named { deleted: true, ..n }))
}

/// Describes a condition so; what undoes it.
pub(crate) fn go_condition(e: &mut Engine, c: Condition) -> Result<Condition, Fault> {
    let old = conditions(e)?.into_iter().find(|o| o.id == c.id);
    e.rows(
        "INSERT INTO wb_when VALUES ($1::uuid, $2::uuid, $3::numeric, $4, $5, $6, $7::boolean) \
         ON CONFLICT (id) DO UPDATE SET place = excluded.place, cols = excluded.cols, \
         formula = excluded.formula, style = excluded.style, deleted = excluded.deleted",
        &[
            &c.id.to_string(),
            &c.sheet.to_string(),
            &c.place.to_string(),
            &json!(c.columns).to_string(),
            &c.formula,
            &json!(c.style).to_string(),
            &c.deleted.to_string(),
        ],
    )?;
    Ok(old.unwrap_or(Condition { deleted: true, ..c }))
}

/// The most conditions a sheet has.
const MOST: usize = 100;

impl Workbook {
    /// The conditions of a sheet, in order.
    pub(crate) fn conditions_of(&self, sheet: Id) -> impl Iterator<Item = &Condition> {
        self.conditions.iter().filter(move |c| c.sheet == sheet && !c.deleted)
    }

    /// The steps that keep a named look, new or not.
    pub(crate) fn plan_named(
        &self,
        id: Option<Id>,
        name: &str,
        style: &BTreeMap<String, String>,
    ) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let there = self.named.iter().filter(|n| !n.deleted && Some(n.id) != id);
        let name = crate::workbook::named(name, there.map(|n| n.name.as_str()))?;
        if let Some(id) = id {
            self.named_look(id)?;
        }
        let id = id.unwrap_or_else(Id::new);
        Ok((vec![Step::Named(Named { id, name, style: looks(style)?, deleted: false })], vec![id]))
    }

    /// One that is there.
    pub(crate) fn named_look(&self, id: Id) -> Result<&Named, Fault> {
        let n = self.named.iter().find(|n| n.id == id && !n.deleted);
        n.ok_or_else(|| Fault::new("no_named_look", format!("no look {id}")))
    }

    /// The steps that keep a condition, new or not.
    pub(crate) fn plan_condition(
        &self,
        id: Option<Id>,
        sheet: Id,
        columns: &[Id],
        text: &str,
        style: &BTreeMap<String, String>,
        l: Language,
    ) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let known = self.known_columns(sheet);
        let f = formula::accept(text, l, Where::Row, None, &known)?;
        if f.gives != Type::Truth {
            return Err(Fault::new("no_condition", "it does not give yes or no".into()));
        }
        if let Some(c) = columns.iter().find(|c| !self.columns(sheet).any(|o| o.id == **c)) {
            return Err(Fault::new("no_column", format!("no column {c} in this sheet")));
        }
        let had = self.conditions_of(sheet).find(|c| Some(c.id) == id);
        if id.is_some() && had.is_none() {
            return Err(Fault::new("no_such_condition", "no such condition".into()));
        }
        let place = if let Some(h) = had {
            h.place
        } else {
            if self.conditions_of(sheet).count() >= MOST {
                return Err(Fault::new("too_many_conditions", format!("at most {MOST}")).with("limit", MOST));
            }
            let last = self.conditions.iter().filter(|c| c.sheet == sheet).map(|c| c.place).max();
            Place::between(last, None, 1).ok_or("no room for a condition")?[0]
        };
        let c = Condition {
            id: id.unwrap_or_else(Id::new),
            sheet,
            place,
            columns: columns.to_vec(),
            formula: f.stored,
            style: looks(style)?,
            deleted: false,
        };
        let id = c.id;
        Ok((vec![Step::Condition(c)], vec![id]))
    }

    /// How conditions are described.
    pub(crate) fn describe_conditions(&self, sheet: Id) -> Vec<Value> {
        let known = self.known_columns(sheet);
        let of = |c: &Condition| {
            json!({
                "id": c.id,
                "columns": c.columns,
                "text": formula::show(&c.formula, self.language, &known).unwrap_or_default(),
                "style": c.style,
            })
        };
        self.conditions_of(sheet).map(of).collect()
    }

    /// For each condition of the sheet that has any: its columns, its look,
    /// and in which of these rows it holds.
    pub(crate) fn holding_in(&mut self, sheet: Id, rows: &[Id]) -> Result<Vec<Held>, Fault> {
        let all: Vec<Condition> = self.conditions_of(sheet).cloned().collect();
        if all.is_empty() || rows.is_empty() {
            return Ok(vec![]);
        }
        let known = self.known_columns(sheet);
        let now = now();
        let build =
            Build { known: &known, language: self.language, now: &now, table: "t", far: &self.held.numbers };
        let of =
            |c: &Condition| build.sql(&c.formula, Where::Row).unwrap_or_else(|f| Sql::none(f.code)).value;
        let what: String = all.iter().map(|c| format!(", ({})::text", of(c))).collect();
        let is: HashMap<Id, Vec<Option<String>>> =
            step::look(&mut self.engine, &step::table(sheet), &what, rows)?;
        let holds = |i: usize| {
            let yes = rows.iter().filter(|r| is.get(r).is_some_and(|v| v[i].as_deref() == Some("true")));
            yes.copied().collect()
        };
        Ok(all.into_iter().enumerate().map(|(i, c)| (c.columns, c.style, holds(i))).collect())
    }
}
