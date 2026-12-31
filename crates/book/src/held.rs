// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The columns that formulas read whole, held in memory, and what is computed
//! again when one of them changes: in its own sheet and in every other.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::json;

use crate::Id;
use crate::computed::now;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::far::List;
use crate::formula::{self, Build, Known, Place, Sql, Val};
use crate::kind::Kind;
use crate::leave::Outs;
use crate::own::{self, Touched};
use crate::step::{self, Column, Sheet, Step};
use crate::typed::Language;
use crate::when::Condition;
use crate::workbook::Workbook;

/// What there is to compute from.
#[derive(Clone, Copy)]
pub(crate) struct Around<'a> {
    pub columns: &'a [Column],
    pub sheets: &'a [Sheet],
    pub conditions: &'a [Condition],
    pub outs: &'a Outs,
    pub language: Language,
}

impl Around<'_> {
    /// What formulas of a sheet can use: its columns, and whole ones of all.
    pub(crate) fn known(&self, sheet: Id) -> Vec<Known> {
        known(self.columns, self.sheets, self.outs, sheet)
    }
}

pub(crate) fn known(columns: &[Column], sheets: &[Sheet], outs: &Outs, sheet: Id) -> Vec<Known> {
    let of: HashMap<Id, &Sheet> = sheets.iter().map(|s| (s.id, s)).collect();
    let mut all: Vec<Known> = columns
        .iter()
        // Those of a calculation sheet have no kind, and are read by none.
        .filter(|c| c.kind != Kind::Free)
        .map(|c| {
            let s = of.get(&c.sheet);
            let mut k = Known::of(c, outs, s.map_or("", |s| &s.name), c.sheet == sheet);
            k.deleted |= c.sheet != sheet && !sheets.is_empty() && s.is_none_or(|s| s.deleted);
            k
        })
        .collect();
    // Its own first: a name is looked for in order.
    all.sort_by_key(|k| !k.near);
    all
}

#[derive(Clone, Default)]
pub(crate) struct Held {
    lists: HashMap<Id, Arc<List>>,
    /// The same by their numbers, as programs name them.
    pub numbers: HashMap<Id, i64>,
    /// Of columns with cells that have a formula of their own, those of these
    /// formulas that read whole columns.
    own: HashMap<Id, Vec<String>>,
}

/// The columns whose values steps change.
pub(crate) fn changed(steps: &[Step], columns: &[Column]) -> HashSet<Id> {
    let mut out = HashSet::new();
    for s in steps {
        let (sheet, field) = match s {
            Step::Cells { sheet, field, .. } => (*sheet, Some(field)),
            Step::Insert { sheet, .. } | Step::Delete { sheet, .. } | Step::Places { sheet, .. } => {
                (*sheet, None)
            }
            _ => continue,
        };
        let is = |c: &&Column| {
            c.sheet == sheet && field.is_none_or(|f| c.field == *f || c.marks.as_ref() == Some(f))
        };
        out.extend(columns.iter().filter(is).map(|c| c.id));
    }
    out
}

impl Held {
    /// Reads anew which whole columns single cells' formulas read.
    fn read_own(&mut self, e: &mut Engine, columns: &[Column]) -> Result<(), Fault> {
        self.own.clear();
        for c in columns.iter().filter(|c| !c.deleted) {
            let Some(m) = &c.marks else { continue };
            let sql =
                format!("SELECT DISTINCT {m} FROM {} WHERE strpos({m}, '[]') > 0", step::table(c.sheet));
            let mut all: Vec<String> =
                e.rows(&sql, &[])?.into_iter().flatten().flatten().map(|m| own::parts(&m).1.into()).collect();
            all.sort();
            all.dedup();
            if !all.is_empty() {
                self.own.insert(c.id, all);
            }
        }
        Ok(())
    }

    /// What is held of a column.
    pub(crate) fn list(&self, column: Id) -> Option<Arc<List>> {
        self.lists.get(&column).cloned()
    }

    /// The columns read whole by anything there is.
    fn used(&self, a: Around<'_>) -> HashSet<Id> {
        let of_columns = a.columns.iter().filter(|c| !c.deleted).flat_map(|c| {
            c.formula.as_ref().into_iter().chain(c.below.as_ref().map(|b| &b.formula)).map(|f| &f[..])
        });
        let of_conditions = a.conditions.iter().filter(|c| !c.deleted).map(|c| &c.formula[..]);
        let of_cells = self.own.values().flatten().map(|f| &f[..]);
        let of_rules =
            a.columns.iter().filter(|c| !c.deleted && c.formula.is_none()).filter_map(|c| c.rules.from);
        of_columns
            .chain(of_conditions)
            .chain(of_cells)
            .filter(|f| f.contains("[]"))
            .flat_map(formula::whole_in)
            .chain(of_rules)
            .collect()
    }

    /// Holds a column, after those its own formula reads whole.
    fn load(&mut self, e: &mut Engine, a: Around<'_>, column: Id, way: &mut Vec<Id>) -> Result<(), Fault> {
        if self.lists.contains_key(&column) || way.contains(&column) {
            return Ok(());
        }
        let Some(c) = a.columns.iter().find(|c| c.id == column && !c.deleted) else { return Ok(()) };
        if !a.sheets.iter().any(|s| s.id == c.sheet && !s.deleted) {
            return Ok(());
        }
        way.push(column);
        let known = a.known(c.sheet);
        let mut near = vec![column];
        let mut at = 0;
        while at < near.len() {
            let f = known.iter().find(|k| k.id == near[at]).and_then(|k| k.formula.as_ref());
            if let Some(f) = f {
                for w in formula::whole_in(f) {
                    self.load(e, a, w, way)?;
                }
                for n in formula::needs(f) {
                    if !near.contains(&n) {
                        near.push(n);
                    }
                }
            }
            at += 1;
        }
        let now = now();
        let build = Build { known: &known, language: a.language, now: &now, table: "t", far: &self.numbers };
        // As a formula that names it would read it in each row.
        let sql =
            build.sql(&format!("{{{}}}", column.plain()), Place::Row).unwrap_or_else(|f| Sql::none(f.code));
        let from = step::table(c.sheet);
        let sql_text =
            format!("SELECT ({})::text, {} FROM {from} AS t ORDER BY t.place, t.id", sql.value, sql.why);
        let kind = sql.gives.kind();
        let of = |r: Vec<Option<String>>| match (&r[0], &r[1]) {
            (Some(v), _) => Val::of(kind, v).ok_or_else(|| formula::Why::new("no_result")),
            (None, Some(w)) => Err(formula::from_code(w)),
            _ => Ok(Val::Empty),
        };
        let list = List::new(e.rows(&sql_text, &[])?.into_iter().map(of).collect());
        self.numbers.insert(column, list.number());
        self.lists.insert(column, list);
        way.pop();
        Ok(())
    }

    /// Holds what these formulas read besides.
    pub(crate) fn hold(&mut self, e: &mut Engine, a: Around<'_>, stored: &[&str]) -> Result<(), Fault> {
        for w in stored.iter().flat_map(|f| formula::whole_in(f)) {
            self.load(e, a, w, &mut vec![])?;
        }
        Ok(())
    }

    /// After a change: of the columns `dirty`, or of anything. Computes single
    /// cells' formulas in the rows touched and wherever they read what
    /// changed; the steps that undo it.
    pub(crate) fn follow(
        &mut self,
        e: &mut Engine,
        a: Around<'_>,
        mut touched: Touched,
        mut dirty: HashSet<Id>,
        all: bool,
    ) -> Result<Vec<Step>, Fault> {
        if all {
            dirty.extend(a.columns.iter().map(|c| c.id));
        }
        if all || a.columns.iter().any(|c| c.marks.is_some() && dirty.contains(&c.id)) {
            self.read_own(e, a.columns)?;
        }
        let mut back = vec![];
        // Whole columns do not need one another in a circle, so it comes to rest.
        for _ in 0..=a.columns.len() + 1 {
            let used = self.used(a);
            if !used.is_empty() {
                let reads: Vec<(Id, Vec<Id>)> = a
                    .columns
                    .iter()
                    .filter(|c| !c.deleted)
                    .filter_map(|c| Some((c.id, formula::columns_in(c.formula.as_ref()?))))
                    .collect();
                loop {
                    let more: Vec<Id> = reads
                        .iter()
                        .filter(|(c, r)| !dirty.contains(c) && r.iter().any(|r| dirty.contains(r)))
                        .map(|r| r.0)
                        .collect();
                    if more.is_empty() {
                        break;
                    }
                    dirty.extend(more);
                }
                for (c, all) in &self.own {
                    let Some(c) = a.columns.iter().find(|o| o.id == *c) else { continue };
                    if all.iter().flat_map(|f| formula::whole_in(f)).any(|w| dirty.contains(&w)) {
                        touched.insert(c.sheet, None);
                    }
                }
            }
            self.lists.retain(|c, _| used.contains(c) && !dirty.contains(c));
            self.numbers.retain(|c, _| self.lists.contains_key(c));
            for w in used {
                self.load(e, a, w, &mut vec![])?;
            }
            let more = own::compute(e, a, &touched, &self.numbers)?;
            dirty = changed(&more, a.columns);
            back.extend(more);
            touched = Touched::new();
            if dirty.is_empty() || self.lists.is_empty() {
                return Ok(back);
            }
        }
        Err(Fault::new("circle", "whole columns need one another".into())
            .with("columns", json!([]))
            .with("names", Vec::<&str>::new()))
    }
}

impl Workbook {
    /// Holds what a workbook just opened needs.
    pub(crate) fn hold_all(&mut self) -> Result<(), Fault> {
        let mut held = Held::default();
        let (e, a, _) = self.around();
        held.follow(e, a, Touched::new(), HashSet::new(), true)?;
        self.held = held;
        Ok(())
    }

    /// Holds the whole columns that formulas not kept anywhere read.
    pub(crate) fn hold(&mut self, stored: &[&str]) -> Result<(), Fault> {
        if !stored.iter().any(|f| f.contains("[]")) {
            return Ok(());
        }
        let (e, a, held) = self.around();
        held.hold(e, a, stored)
    }
}
