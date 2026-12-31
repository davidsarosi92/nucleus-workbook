// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What an assistant does not get: columns marked `not_for_ai`, and what can
//! be told of them from others.

use std::collections::HashSet;

use crate::formula::{self, needing};
use crate::{Column, Fault, Id, Kind, Workbook, own};

impl Workbook {
    /// The columns of every sheet that no assistant gets: those marked, those
    /// computed from them, and those with a cell of its own formula from them.
    pub fn withheld(&mut self) -> Result<HashSet<Id>, Fault> {
        let sheets: Vec<Id> = self.sheets().map(|s| s.id).collect();
        let columns: Vec<Column> = sheets.iter().flat_map(|s| self.columns(*s)).cloned().collect();
        let is = |c: &&Column| self.above(c.sheet, c.id).get("not_for_ai") == Some("true");
        let mut out: HashSet<Id> = columns.iter().filter(is).map(|c| c.id).collect();
        if out.is_empty() {
            return Ok(out);
        }
        let known = self.known_columns(sheets[0]);
        // Of the cells with a formula of their own: the column, what it reads.
        let mut read: Vec<(Id, Vec<Id>)> = vec![];
        for c in columns.iter().filter(|c| c.marks.is_some()) {
            let all: HashSet<String> = self.marks_of(c)?.into_values().collect();
            let from = all.iter().flat_map(|m| formula::columns_in(own::parts(m).1));
            let mut from: HashSet<Id> = from.collect();
            // Cells named by cells: which columns they are of is not looked at.
            if c.kind == Kind::Free && all.iter().any(|m| own::parts(m).1.contains('@')) {
                from.extend(columns.iter().filter(|o| o.sheet == c.sheet).map(|o| o.id));
            }
            read.push((c.id, from.into_iter().collect()));
        }
        loop {
            let mut more: Vec<Id> = out.iter().flat_map(|c| needing(*c, &known)).collect();
            more.extend(read.iter().filter(|(_, from)| from.iter().any(|f| out.contains(f))).map(|r| r.0));
            let before = out.len();
            out.extend(more);
            if out.len() == before {
                return Ok(out);
            }
        }
    }
}
