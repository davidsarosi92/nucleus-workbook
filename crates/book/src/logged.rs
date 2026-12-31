// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub's log of a shared workbook, in the words of the workbook: it has
//! the tables' and fields' inner names, whoever looks at it knows sheets,
//! rows and columns.

use serde_json::{Value, json};

use crate::Id;
use crate::fault::Fault;
use crate::own;
use crate::step::{self, Column};
use crate::synced::{held_as, sheet_of};
use crate::workbook::Workbook;

impl Workbook {
    /// What to ask the hub's log about: a sheet, a row of it, a cell, or, without any, all.
    pub fn log_of(&self, sheet: Option<Id>, row: Option<Id>, column: Option<Id>) -> Result<Value, Fault> {
        let field = column.map(|c| self.column(c).map(|c| c.field.clone())).transpose()?;
        Ok(json!({"table": sheet.map(step::table), "row": row, "field": field}))
    }

    /// Each of the hub's `entries`, with `did`: `row_new`, `row_gone`, `cells`;
    /// `sheet_` or `column_` with `new`, `gone`, `back` or `named`; `formula`;
    /// `person`. Those that say nothing to a user are left out.
    pub fn logged(&mut self, entries: &[Value]) -> Result<Vec<Value>, Fault> {
        let mut out = vec![];
        for e in entries {
            if let Some(is) = self.one_logged(e)? {
                let mut is = is;
                (is["id"], is["at"], is["who"]) =
                    (e["id"].clone(), json!(e["at"].as_i64().unwrap_or(0) * 1000), e["who"].clone());
                out.push(is);
            }
        }
        Ok(out)
    }

    fn one_logged(&mut self, e: &Value) -> Result<Option<Value>, Fault> {
        let (of, what) = (e["of"].as_str().unwrap_or_default(), e["what"].as_str().unwrap_or_default());
        let row: Option<Id> = e["row"].as_str().and_then(|r| r.parse().ok());
        let cells = &e["cells"];
        let one = |field: &str, i: usize| cells[field][i].as_str().map(str::to_owned);
        let sheet_name =
            |b: &Self, id: Id| b.sheets_all().iter().find(|s| s.id == id).map(|s| s.name.clone());
        let named = |b: &Self, id: Option<Id>| id.and_then(|i| Some(json!([i, sheet_name(b, i)?])));
        if of == "wb_user" {
            return Ok(Some(json!({"did": "person", "name": one("name", 1), "role": cells["role"]})));
        }
        if of == "wb_sheet" || of == "wb_column" {
            let kind = if of == "wb_sheet" { "sheet" } else { "column" };
            let column = self.columns_all().iter().find(|c| Some(c.id) == row && of == "wb_column").cloned();
            let sheet = column.as_ref().map(|c| c.sheet);
            let now = match &column {
                Some(c) => Some(c.name.clone()),
                None => row.and_then(|r| sheet_name(self, r)),
            };
            let did = match (what, one("deleted", 1).as_deref()) {
                ("insert", _) => "new",
                (_, Some("true")) => "gone",
                (_, Some("false")) => "back",
                _ if cells["name"].is_array() => "named",
                _ => return Ok(None),
            };
            return Ok(Some(json!({"did": format!("{kind}_{did}"), "sheet": named(self, sheet.or(row)),
                                  "name": one("name", 1).or(now), "was": one("name", 0)})));
        }
        if of == "wb_formula" {
            let column = self.columns_all().iter().find(|c| Some(c.id) == row).cloned();
            let (Some(c), true) = (column, cells["formula"].is_array()) else { return Ok(None) };
            return Ok(Some(json!({"did": "formula", "sheet": named(self, Some(c.sheet)), "name": c.name})));
        }
        let (Some(sheet), Some(row)) = (sheet_of(of), row) else { return Ok(None) };
        let columns: Vec<Column> = self.columns_all().iter().filter(|c| c.sheet == sheet).cloned().collect();
        let mut all = vec![];
        for c in &columns {
            let own = |i| {
                let m = one(c.marks.as_ref()?, i)?;
                Some(own::parts(&m).1.to_string()).filter(|f| !f.is_empty())
            };
            if cells[&c.field].is_array() || own(0).is_some() || own(1).is_some() {
                let at = |i| held_as(c.kind, one(&c.field, i));
                all.push(json!({"column": c.id, "name": c.name, "kind": c.kind, "was": at(0), "is": at(1),
                                "own_was": own(0).is_some(), "own": own(1).is_some()}));
            }
        }
        if all.is_empty() && what == "update" {
            return Ok(None);
        }
        let there = !step::look(self.engine_mut(), of, "", &[row])?.is_empty();
        let name = if there {
            self.row_named(sheet, row)?
        } else {
            let texts = columns.iter().filter(|c| c.kind == crate::Kind::Text);
            texts.filter_map(|c| one(&c.field, 0).or_else(|| one(&c.field, 1))).next().unwrap_or_default()
        };
        let did = match what {
            "insert" => "row_new",
            "delete" => "row_gone",
            _ => "cells",
        };
        Ok(Some(json!({"did": did, "sheet": named(self, Some(sheet)), "row": row, "there": there,
                       "name": name, "cells": all})))
    }
}
