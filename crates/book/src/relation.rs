// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A column whose values are those of a column in another sheet: an order's
//! good is one of the goods. What is not there is refused, and where one gets
//! another name there, it gets it here too.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::Id;
use crate::alphabet::plain;
use crate::fault::Fault;
use crate::formula::far::alike;
use crate::formula::{self, Type, Val};
use crate::kind::Rules;
use crate::step::{self, Cell, Column, Step};
use crate::typed::Language;
use crate::workbook::{Change, Workbook};

/// What steps write into a column, by row.
type Written = dyn Fn(&[Step], &Column) -> Vec<(Id, Option<String>)>;

impl Workbook {
    /// Whether a column can have its values from the one its rules name.
    pub(crate) fn check_from(&self, c: &Column, rules: &Rules) -> Result<(), Fault> {
        let Some(from) = rules.from else { return Ok(()) };
        let no = |why: &str| Err(Fault::new("rule_does_not_fit", why.into()));
        let Ok(o) = self.column(from) else { return no("no such column") };
        if Type::of(o.kind) != Type::of(c.kind) || !rules.choices.is_empty() {
            return no("its values are of another kind");
        }
        let known = self.known_columns(c.sheet);
        // Neither may it come round by way of others.
        let (mut at, mut round) = (Some(from), vec![]);
        while let Some(f) = at.filter(|f| !round.contains(f)) {
            round.push(f);
            at = self.column(f).ok().and_then(|f| f.rules.from);
        }
        if o.sheet == c.sheet || round.contains(&c.id) || formula::needing(c.id, &known).contains(&from) {
            return no("it would need itself");
        }
        Ok(())
    }

    /// The columns with their values from another, that is there.
    fn relations(&self) -> Vec<(Column, Column)> {
        let sheets: Vec<Id> = self.sheets().map(|s| s.id).collect();
        let all = sheets.iter().flat_map(|s| self.columns(*s)).filter(|c| c.formula.is_none());
        all.filter_map(|c| Some((c.clone(), self.column(c.rules.from?).ok()?.clone())))
            .filter(|(c, from)| Type::of(c.kind) == Type::of(from.kind))
            .collect()
    }

    /// The steps with those that follow from relations, if they keep them.
    pub(crate) fn related(&mut self, mut steps: Vec<Step>) -> Result<Vec<Step>, Fault> {
        let pairs = self.relations();
        if pairs.is_empty() {
            return Ok(steps);
        }
        // What is written into a column, by its field.
        let written = |steps: &[Step], c: &Column| -> Vec<(Id, Option<String>)> {
            let mut out = vec![];
            for s in steps {
                match s {
                    Step::Cells { sheet, field, cells, .. } if *sheet == c.sheet && *field == c.field => {
                        out.extend(cells.iter().map(|x| (x.row, x.value.clone())));
                    }
                    Step::Insert { sheet, fields, rows } if *sheet == c.sheet => {
                        if let Some(at) = fields.iter().position(|f| f.0 == c.field) {
                            out.extend(rows.iter().map(|r| (r.id, r.values[at].clone())));
                        }
                    }
                    _ => {}
                }
            }
            out
        };
        // The columns whose values followed last: those from them follow too.
        let mut last: Option<HashSet<Id>> = None;
        while last.as_ref().is_none_or(|l| !l.is_empty()) {
            let (first, mut now) = (last.is_none(), HashSet::new());
            for (c, from) in &pairs {
                if last.as_ref().is_some_and(|l| !l.contains(&from.id)) {
                    continue;
                }
                let cells = self.follow_from(&steps, &written, (c, from), first)?;
                if !cells.is_empty() {
                    now.insert(c.id);
                    steps.push(Step::Cells { sheet: c.sheet, field: c.field.clone(), kind: c.kind, cells });
                }
            }
            last = Some(now);
        }
        Ok(steps)
    }

    /// Checks what is written into `c` against `from`, and the cells of `c`
    /// that get another name with it.
    fn follow_from(
        &mut self,
        steps: &[Step],
        written: &Written,
        (c, from): (&Column, &Column),
        check: bool,
    ) -> Result<Vec<Cell>, Fault> {
        let renamed = written(steps, from);
        let new: Vec<(Id, String)> =
            written(steps, c).into_iter().filter_map(|(row, v)| Some((row, v?))).collect();
        if renamed.is_empty() && new.is_empty() {
            return Ok(vec![]);
        }
        let list = self.held.list(from.id);
        let key = |v: &str| Val::of(from.kind, v).map(|v| alike(&v)).unwrap_or_default();
        let also: HashSet<String> = renamed.iter().filter_map(|(_, v)| Some(key(v.as_ref()?))).collect();
        let there = |v: &str| {
            let is =
                Val::of(from.kind, v).is_some_and(|v| list.as_ref().is_some_and(|l| !l.rows(&v).is_empty()));
            is || also.contains(&key(v))
        };
        let not: Vec<&String> = new.iter().map(|n| &n.1).filter(|v| !there(v)).collect();
        if let Some(first) = not.first().filter(|_| check) {
            let sheet = self.sheet(from.sheet)?.name.clone();
            return Err(Fault::new("not_there", format!("`{first}` is not in {sheet}[{}]", from.name))
                .with("value", first.as_str())
                .with("sheet", sheet)
                .with("name", from.name.as_str())
                .with("count", not.len()));
        }
        // Another name for the same row: it is followed where it was the only one.
        let rows: Vec<Id> = renamed.iter().map(|r| r.0).collect();
        let was = step::look(
            &mut self.engine,
            &step::table(from.sheet),
            &format!(", t.{}::text", from.field),
            &rows,
        )?;
        let mut names: HashMap<String, String> = HashMap::new();
        for (row, new) in renamed {
            let old = was.get(&row).and_then(|r| r[0].clone());
            let (Some(old), Some(new)) = (old, new) else { continue };
            let only = Val::of(from.kind, &old)
                .is_some_and(|v| list.as_ref().is_some_and(|l| l.rows(&v).len() == 1));
            if only && old != new && !also.contains(&key(&old)) {
                names.insert(old, new);
            }
        }
        if names.is_empty() {
            return Ok(vec![]);
        }
        let set: HashSet<Id> = new.iter().map(|n| n.0).collect();
        let sql = format!(
            "SELECT id::text, {f}::text FROM {} WHERE {f} IS NOT NULL",
            step::table(c.sheet),
            f = c.field
        );
        let by: HashMap<String, &String> = names.iter().map(|(o, n)| (key(o), n)).collect();
        let mut cells = vec![];
        for r in self.engine.rows(&sql, &[])? {
            let [Some(row), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? else {
                continue;
            };
            let row: Id = row.parse()?;
            if let Some(n) = by.get(&key(&v)).filter(|_| !set.contains(&row)) {
                cells.push(Cell { row, value: Some((*n).clone()), over: None });
            }
        }
        Ok(cells)
    }

    /// What can be chosen in a column with its values from another: those
    /// that have `sought` in them, each once, and whether that is all.
    pub fn choices_from(&mut self, column: Id, sought: &str, limit: usize) -> Result<Value, Fault> {
        let from =
            self.column(column)?.rules.from.ok_or_else(|| Fault::new("no_column", "from none".into()))?;
        let from = self.column(from)?.clone();
        let l = self.language();
        let (sought, mut seen, mut out, mut all) = (plain(sought), HashSet::new(), vec![], true);
        let list = self.held.list(from.id);
        for v in list.iter().flat_map(|l| l.values.iter().flatten()).filter(|v| !v.is_empty()) {
            let shown = v.words(l);
            if !plain(&shown).contains(&sought) || !seen.insert(alike(v)) {
                continue;
            }
            if out.len() == limit {
                all = false;
                break;
            }
            out.push(shown);
        }
        Ok(json!({"values": out, "all": all}))
    }

    /// The other columns of the sheet a column has its values from.
    pub fn beside_from(&self, column: Id) -> Result<Vec<&Column>, Fault> {
        let Some(from) = self.column(column)?.rules.from else { return Ok(vec![]) };
        let Ok(from) = self.column(from) else { return Ok(vec![]) };
        let id = from.id;
        Ok(self.columns(from.sheet).filter(|c| c.id != id).collect())
    }

    /// A new column after `column`, with what `other` holds in the row of the
    /// sheet its value is from: a formula like any other.
    pub fn bring_over(&mut self, column: Id, other: Id, l: Language) -> Result<Id, Fault> {
        let c = self.column(column)?.clone();
        let there = self.beside_from(column)?.into_iter().any(|o| o.id == other);
        let from = c.rules.from.filter(|_| there);
        let from = from.ok_or_else(|| Fault::new("no_column", "no such column there".into()))?;
        let known = self.known_columns(c.sheet);
        let stored = format!("xlookup({{{}}},{{{}}}[],{{{}}}[])", c.id.plain(), from.plain(), other.plain());
        let text = formula::show(&stored, l, &known)?;
        let base = self.column(other)?.name.clone();
        let taken: Vec<String> = self.columns(c.sheet).map(|c| c.name.to_lowercase()).collect();
        let name = (1..)
            .map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") })
            .find(|n| !taken.contains(&n.to_lowercase()))
            .unwrap_or(base);
        let all: Vec<Id> = self.columns(c.sheet).map(|c| c.id).collect();
        let before = all.iter().position(|i| *i == column).and_then(|i| all.get(i + 1)).copied();
        let f = formula::accept(&text, l, formula::Place::Row, None, &known)?;
        let (steps, new) = self.plan(&Change::AddColumn {
            sheet: c.sheet,
            name,
            kind: f.gives.kind(),
            rules: Rules::default(),
            before,
        })?;
        let new = new[0];
        let with = |s| match s {
            Step::Column(n) if n.id == new => Step::Column(Column { formula: Some(f.stored.clone()), ..n }),
            s => s,
        };
        let steps = steps.into_iter().map(with).collect();
        self.done("bring_over", steps)?;
        Ok(new)
    }
}
