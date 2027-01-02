// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The form a sheet's rows are filled in by, as its user arranged it: which
//! columns, in what order, under what words. And what its computed fields
//! would give, before anything is written.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::computed::now;
use crate::engine::Engine;
use crate::formula::{self, Build, Place, Sql};
use crate::step::{self, Step};
use crate::style::Style;
use crate::{Fault, Id, Language, Workbook, own};

/// Made with the first form: a workbook without one opens in programs of before
/// there were any. One that is shared has it from the start, as sync keeps the
/// tables there are then.
pub const CARDS: &str = "CREATE TABLE IF NOT EXISTS wb_card (sheet uuid PRIMARY KEY, card text NOT NULL)";

/// Characters of a name or a heading.
const NAME: usize = 100;
/// Of what helps to fill a field in.
const HELP: usize = 500;

/// A field of a form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// Whose value it is.
    pub column: Id,
    /// Stands above it, where a part of the form begins.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub heading: String,
    /// Instead of the column's name.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Below the field.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub help: String,
}

/// A form: its fields from top to bottom. A column that is not among them is
/// not in the form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    /// In order.
    pub fields: Vec<Field>,
}

/// Those of all sheets.
pub(crate) fn cards(e: &mut Engine) -> Result<HashMap<Id, Card>, Fault> {
    if e.rows("SELECT name FROM nc_catalog.tables WHERE name = 'wb_card'", &[])?.is_empty() {
        return Ok(HashMap::new());
    }
    e.rows("SELECT sheet::text, card FROM wb_card", &[])?
        .into_iter()
        .map(|mut r| {
            let card = r.pop().flatten().ok_or("a form")?;
            let sheet = r.pop().flatten().ok_or("a form's sheet")?;
            Ok((sheet.parse()?, serde_json::from_str(&card).map_err(|e| e.to_string())?))
        })
        .collect()
}

/// Puts one in its place; the one that was there.
pub(crate) fn go(e: &mut Engine, sheet: Id, card: Option<&Card>) -> Result<Option<Card>, Fault> {
    e.rows(CARDS, &[])?;
    let old = cards(e)?.remove(&sheet);
    let id = sheet.to_string();
    match card {
        Some(c) => e.rows(
            "INSERT INTO wb_card VALUES ($1::uuid, $2) ON CONFLICT (sheet) DO UPDATE SET card = excluded.card",
            &[&id, &serde_json::to_string(c).map_err(|e| e.to_string())?],
        )?,
        None => e.rows("DELETE FROM wb_card WHERE sheet = $1::uuid", &[&id])?,
    };
    Ok(old)
}

impl Workbook {
    /// The form of a sheet, without the columns that are gone.
    pub fn card(&self, sheet: Id) -> Option<Card> {
        let mut card = self.cards().get(&sheet)?.clone();
        let there: HashSet<Id> = self.columns_shown(sheet).map(|c| c.id).collect();
        card.fields.retain(|f| there.contains(&f.column));
        (!card.fields.is_empty()).then_some(card)
    }

    /// A form, or without one all columns as they stand.
    pub(crate) fn plan_card(&self, sheet: Id, card: Option<&Card>) -> Result<Vec<Step>, Fault> {
        self.sheet(sheet)?;
        if self.shape(sheet).is_some() {
            return Err(Fault::new("is_a_summary", "it has no rows of its own".into()));
        }
        let card = card.cloned().map(|mut card| {
            for f in &mut card.fields {
                for t in [&mut f.heading, &mut f.label, &mut f.help] {
                    *t = t.trim().to_string();
                }
            }
            card
        });
        let mut seen = HashSet::new();
        for f in card.iter().flat_map(|c| &c.fields) {
            if !self.columns_shown(sheet).any(|c| c.id == f.column) || !seen.insert(f.column) {
                return Err(Fault::new("no_column", format!("no column {}, or twice", f.column)));
            }
            for (t, limit) in [(&f.heading, NAME), (&f.label, NAME), (&f.help, HELP)] {
                if t.chars().count() > limit {
                    return Err(Fault::new("long_name", "too long a text".into()).with("limit", limit));
                }
            }
        }
        let card = card.filter(|c| !c.fields.is_empty());
        let same = self.cards().get(&sheet) == card.as_ref();
        Ok(if same { vec![] } else { vec![Step::Card { sheet, card }] })
    }

    /// What the computed columns seen would give in a row with these values in
    /// it, as they would look; a row is not asked for where it is a new one.
    /// Nothing is written. What cannot be read counts as empty.
    pub fn try_row(
        &mut self,
        view: u64,
        row: Option<usize>,
        cells: &HashMap<Id, Option<String>>,
        l: Language,
    ) -> Result<Value, Fault> {
        let sheet = self.sheet_of(view)?;
        self.speak(l);
        let seen = self.columns_seen(view)?;
        let computed: Vec<usize> = (0..seen.len()).filter(|i| seen[*i].formula.is_some()).collect();
        if computed.is_empty() {
            return Ok(json!({}));
        }
        let id = match row {
            Some(r) => self.ids(view, r, r + 1)?.pop(),
            None => None,
        };
        // The row as it would be.
        let (mut fields, mut with) = (vec![], vec![]);
        let all: Vec<_> = self.columns(sheet).cloned().collect();
        for c in &all {
            let (sql, given) = (c.kind.sql(), cells.get(&c.id).filter(|_| c.formula.is_none()));
            let typed = given.and_then(Option::as_deref);
            fields.push(match (typed.and_then(|t| l.read(c.kind, t).ok()), given, id) {
                (Some(v), ..) => {
                    with.push(v);
                    format!("${}::text::{sql} AS {}", with.len(), c.field)
                }
                (None, None, Some(_)) => format!("s.{}", c.field),
                _ => format!("NULL::{sql} AS {}", c.field),
            });
            if let Some(m) = &c.marks {
                let kept = given.is_none() && id.is_some();
                fields.push(if kept { format!("s.{m}") } else { format!("NULL::text AS {m}") });
            }
        }
        let from = match id {
            Some(id) => {
                with.push(id.to_string());
                format!(" FROM {} AS s WHERE s.id = ${}::text::uuid", step::table(sheet), with.len())
            }
            None => String::new(),
        };
        let stored: Vec<&str> = all.iter().filter_map(|c| c.formula.as_deref()).collect();
        self.hold(&stored)?;
        let (now, mut known) = (now(), self.known_columns(sheet));
        // What is left out of sums is looked up by the row's id, which a new
        // one does not have.
        known.iter_mut().for_each(|k| k.out = None);
        let build = Build { known: &known, language: l, now: &now, table: "t", far: self.far_numbers() };
        let what = |i: &usize| {
            let c = &seen[*i];
            let f = c.formula.as_deref().unwrap_or_default();
            let sql = build.sql(f, Place::Row).unwrap_or_else(|f| Sql::none(f.code));
            let sql = match &c.marks {
                Some(m) => own::source(sql, true, &c.field, m),
                None => sql,
            };
            format!("({})::text, {}", sql.value, sql.why)
        };
        let what: Vec<String> = computed.iter().map(what).collect();
        let sql = format!("SELECT {} FROM (SELECT {}{from}) AS t", what.join(", "), fields.join(", "));
        let with: Vec<&str> = with.iter().map(|v| &v[..]).collect();
        let r = self.engine.rows(&sql, &with)?.pop().ok_or("a row is asked for")?;
        let mut out = serde_json::Map::new();
        for (n, i) in computed.iter().enumerate() {
            let c = &seen[*i];
            let look = self.look_of(view, row.unwrap_or(usize::MAX - 1), *i)?["style"].take();
            let look: Style = serde_json::from_value(look).map_err(|e| e.to_string())?;
            let hidden = look.get("hidden").is_some_and(|h| h == "true");
            let shown = r[2 * n].as_ref().map(|v| l.show_as(c.kind, v, &look));
            let why = r[2 * n + 1].as_ref().map(|w| formula::reason(&formula::from_code(w), l, &known));
            out.insert(
                c.id.to_string(),
                if hidden { json!({"shown": "•••"}) } else { json!({"shown": shown, "why": why}) },
            );
        }
        Ok(out.into())
    }
}
