// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a proposal of an assistant needs (`PLAN.md` §16): what cells hold now,
//! what a formula would give, and which values one filled in.
//!
//! A value counts as an assistant's as long as it is the one that was filled
//! in: what the user writes over it is the user's, and undoing needs nothing.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::computed::now;
use crate::engine::{Engine, Row};
use crate::fault::Fault;
use crate::formula::{self, Build, Place};
use crate::step::{self, MANY};
use crate::{Area, Column, Id, Kind, Language, Workbook};

/// `value` is what was filled in, and `who` did it.
pub(crate) const TABLE: &str = "CREATE TABLE IF NOT EXISTS wb_made (at text PRIMARY KEY, value text NOT NULL, \
     who text NOT NULL)";

fn at(row: Id, column: Id) -> String {
    format!("{}{}", row.plain(), column.plain())
}

fn list(all: &[String]) -> String {
    format!("{{{}}}", all.join(","))
}

/// Whether a workbook has any.
pub(crate) fn any(e: &mut Engine) -> Result<bool, Fault> {
    Ok(!e.rows("SELECT at FROM wb_made LIMIT 1", &[])?.is_empty())
}

impl Workbook {
    /// What these rows hold in some columns, not computed ones; a row that is
    /// not there is left out.
    pub fn held_by(&mut self, sheet: Id, rows: &[Id], columns: &[Id]) -> Result<HashMap<Id, Row>, Fault> {
        let all: Vec<&Column> =
            columns.iter().filter_map(|c| self.columns(sheet).find(|o| o.id == *c)).collect();
        if all.len() != columns.len() {
            return Err(Fault::new("no_such_column", "a column that is not there".into()));
        }
        let what: String = all.iter().map(|c| format!(", t.{}::text", c.field)).collect();
        let mut out = HashMap::new();
        for part in rows.chunks(MANY) {
            out.extend(step::look(self.engine_mut(), &step::table(sheet), &what, part)?);
        }
        Ok(out)
    }

    /// What a stored formula would give in a row: a value, or why there is none.
    pub fn would_give(
        &mut self,
        sheet: Id,
        row: Id,
        stored: &str,
        l: Language,
    ) -> Result<(Option<String>, Option<String>), Fault> {
        let known = self.known_columns(sheet);
        self.hold(&[stored])?;
        let now = now();
        let sql = Build { known: &known, language: l, now: &now, table: "t", far: &self.held.numbers }
            .sql(stored, Place::Row)?;
        let sql = format!(
            "SELECT ({})::text, {} FROM {} AS t WHERE t.id = $1::uuid",
            sql.value,
            sql.why,
            step::table(sheet)
        );
        let r = self.engine_mut().rows(&sql, &[&row.to_string()])?.pop();
        let mut r = r.ok_or_else(|| Fault::new("no_row", "the row is not there".into()))?.into_iter();
        let (value, why) = (r.next().flatten(), r.next().flatten());
        Ok((value, why.map(|w| formula::reason(&formula::from_code(&w), l, &known))))
    }

    /// Notes that `who` filled these cells in with these values.
    pub fn note_made(&mut self, who: &str, cells: &[(Id, Id, String)]) -> Result<(), Fault> {
        if cells.is_empty() {
            return Ok(());
        }
        self.has_made = true;
        let e = self.engine_mut();
        e.together(|e| {
            for part in cells.chunks(MANY) {
                let part: Vec<Value> = part.iter().map(|(r, c, v)| json!([at(*r, *c), v])).collect();
                e.rows(
                    "INSERT INTO wb_made (at, value, who) SELECT x->>0, x->>1, $2 \
                     FROM json_array_elements($1::json) AS x \
                     ON CONFLICT (at) DO UPDATE SET value = excluded.value, who = excluded.who",
                    &[&Value::from(part).to_string(), who],
                )?;
            }
            Ok(())
        })
    }

    /// The user looked these cells over: their values count as the user's.
    pub fn looked_over(&mut self, view: u64, at: &Area) -> Result<(), Fault> {
        if !self.has_made {
            return Ok(());
        }
        let columns = self.columns_seen(view)?;
        let columns = columns.get(at.left..at.right.min(columns.len())).unwrap_or_default().to_vec();
        for from in (at.top..at.bottom).step_by(MANY) {
            let ids = self.ids(view, from, at.bottom.min(from + MANY))?;
            if ids.is_empty() {
                break;
            }
            let keys: Vec<String> =
                ids.iter().flat_map(|r| columns.iter().map(|c| self::at(*r, c.id))).collect();
            self.engine_mut().rows("DELETE FROM wb_made WHERE at = ANY($1::text[])", &[&list(&keys)])?;
        }
        Ok(())
    }

    /// Which cells of these rows still hold what an assistant filled in: the
    /// row's and the column's number, and who.
    pub fn made(&mut self, view: u64, ids: &[Id]) -> Result<Vec<(usize, usize, String)>, Fault> {
        if !self.has_made || ids.is_empty() {
            return Ok(vec![]);
        }
        let sheet = self.sheet_of(view)?;
        let columns: Vec<(usize, Column)> = self
            .columns_seen(view)?
            .into_iter()
            .enumerate()
            .filter(|(_, c)| c.formula.is_none() && c.kind != Kind::Free)
            .collect();
        let keys: Vec<String> = ids.iter().flat_map(|r| columns.iter().map(|(_, c)| at(*r, c.id))).collect();
        let sql =
            "SELECT m.at, m.value, m.who FROM unnest($1::text[]) AS v(at) JOIN wb_made AS m ON m.at = v.at";
        let mut noted: HashMap<String, (String, String)> = HashMap::new();
        for r in self.engine_mut().rows(sql, &[&list(&keys)])? {
            if let [Some(at), Some(value), Some(who)] =
                <[_; 3]>::try_from(r).map_err(|_| "three are asked for")?
            {
                noted.insert(at, (value, who));
            }
        }
        if noted.is_empty() {
            return Ok(vec![]);
        }
        let of: Vec<Id> = columns.iter().map(|(_, c)| c.id).collect();
        let held = self.held_by(sheet, ids, &of)?;
        let mut out = vec![];
        for (i, id) in ids.iter().enumerate() {
            let Some(row) = held.get(id) else { continue };
            for ((j, c), is) in columns.iter().zip(row) {
                if let Some((value, who)) = noted.get(&at(*id, c.id))
                    && is.as_deref().and_then(|v| c.kind.check(v).ok()).as_ref() == Some(value)
                {
                    out.push((i, *j, who.clone()));
                }
            }
        }
        Ok(out)
    }
}
