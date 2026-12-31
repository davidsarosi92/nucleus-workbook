// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sheets that show what is kept somewhere else (`PLAN.md` §17): a copy, with
//! the moment it is of. What came from there is not written here; columns of
//! one's own beside it are, and stay with their rows when it is read again.
//!
//! Where it is from is for the part that reads it; here it is only kept.

use std::collections::{HashMap, HashSet};

use nucleus_crypto::sha256;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::again::{Again, Source};
use crate::bring::{Table, TableColumn};
use crate::engine::Row;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::place::Place;
use crate::step::{Column, Kept, Step};
use crate::style::Style;
use crate::workbook::Workbook;

/// Where a sheet is from.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// The place, as the part that reads it has it.
    pub from: Value,
    /// When it was read, in seconds since 1970.
    pub at: u64,
    /// It is read again after so many minutes, if at all.
    #[serde(default)]
    pub every: Option<u32>,
    /// By what the part knows that nothing changed there.
    #[serde(default)]
    pub mark: Option<String>,
    /// It is worked on: what is written into it is written there too. The
    /// field of the sheet's table that has what each row is known by there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Columns that cannot be written there, by their names there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<String>,
}

/// What was read there.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    /// The columns.
    pub columns: Vec<(String, Kind)>,
    /// The rows, each with what it is known by there: no two have the same.
    pub rows: Vec<(String, Row)>,
    /// Columns that cannot be written there: the key, what is computed.
    pub fixed: Vec<String>,
}

/// What reading again changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Renewed {
    /// Rows that came.
    pub new: usize,
    /// Rows with a value that differed.
    pub changed: usize,
    /// Rows that went.
    pub gone: usize,
    /// Values their column cannot hold, which are empty here.
    pub unfit: usize,
}

/// A row's id: the same one whenever it is read into this sheet.
pub(crate) fn id_of(sheet: Id, key: &str) -> Id {
    let hash = sha256(&[&sheet.0[..], key.as_bytes()].concat());
    let mut b: [u8; 16] = hash[..16].try_into().expect("sixteen of thirty-two");
    // A UUID of its own making, version 8.
    b[6] = 0x80 | b[6] & 0x0f;
    b[8] = 0x80 | b[8] & 0x3f;
    Id(b)
}

/// The rows in the form the database has them, by the kinds they go into.
fn fitted(rows: Vec<(String, Row)>, kinds: &[Kind]) -> (Vec<String>, Vec<Row>, usize) {
    let mut unfit = 0;
    let (mut keys, mut out) = (Vec::with_capacity(rows.len()), Vec::with_capacity(rows.len()));
    for (key, mut row) in rows {
        row.resize(kinds.len(), None);
        for (v, k) in row.iter_mut().zip(kinds) {
            if let Some(is) = v.take() {
                match k.check(&is) {
                    Ok(is) => *v = Some(is),
                    Err(_) => unfit += 1,
                }
            }
        }
        keys.push(key);
        out.push(row);
    }
    (keys, out, unfit)
}

fn table_of(name: &str, columns: Vec<(String, Kind)>, rows: Vec<Row>) -> Table {
    let columns = columns.into_iter().map(|(name, kind)| TableColumn {
        from: name.clone(),
        name,
        kind,
        rules: Rules::default(),
        style: Style::default(),
        width: None,
        hidden: false,
    });
    Table { name: name.into(), columns: columns.collect(), rows, ..Table::default() }
}

impl Workbook {
    /// Where a sheet is from, if from anywhere.
    pub fn link(&self, sheet: Id) -> Option<&Link> {
        self.source(sheet)?.link.as_ref()
    }

    /// Makes a sheet of what was read, linked to where it is.
    pub fn add_link(&mut self, name: &str, drawn: Drawn, link: Link) -> Result<(Id, Renewed), Fault> {
        self.add_drawn(name, drawn, link, false)
    }

    /// The same, to be worked on: what is written into it waits to be written
    /// there. The rows have to be known by a key.
    pub fn add_worked(&mut self, name: &str, drawn: Drawn, link: Link) -> Result<(Id, Renewed), Fault> {
        self.add_drawn(name, drawn, link, true)
    }

    fn add_drawn(
        &mut self,
        name: &str,
        drawn: Drawn,
        mut link: Link,
        work: bool,
    ) -> Result<(Id, Renewed), Fault> {
        let kinds: Vec<Kind> = drawn.columns.iter().map(|c| c.1).collect();
        let (keys, rows, unfit) = fitted(drawn.rows, &kinds);
        let mut table = table_of(name, drawn.columns, vec![]);
        table.from = Some((String::new(), String::new()));
        let (mut steps, ids) = self.new_sheets(vec![table])?;
        let sheet = ids[0];
        let mut fields = vec![];
        let key = work.then(|| format!("c_{}", Id::new().plain()));
        link.key.clone_from(&key);
        link.fixed = drawn.fixed;
        for s in &mut steps {
            match s {
                Step::Column(c) => fields.push((c.field.clone(), c.kind)),
                Step::Source { source: Some(s), .. } => s.link = Some(link.clone()),
                _ => {}
            }
        }
        if let Some(field) = key {
            // After the sheet's table, which is made by the first of them.
            let at =
                steps.iter().rposition(|s| matches!(s, Step::Field { .. })).map_or(steps.len(), |i| i + 1);
            steps.insert(at, Step::Field { sheet, field: field.clone(), kind: Kind::Text });
            fields.push((field, Kind::Text));
        }
        let new = rows.len();
        let places = Place::between(None, None, new).ok_or("no room for rows")?;
        let mut seen = HashSet::new();
        let rows: Vec<Kept> = keys
            .iter()
            .zip(places)
            .zip(rows)
            .map(|((key, place), mut values)| {
                values.extend(work.then(|| Some(key.clone())));
                Kept { id: id_of(sheet, key), place, values }
            })
            .collect();
        if !rows.iter().all(|r| seen.insert(r.id)) {
            return Err("two rows are known by the same".into());
        }
        if !rows.is_empty() {
            steps.push(Step::Insert { sheet, fields, rows });
        }
        self.done_from("link", steps, Some(sheet))?;
        Ok((sheet, Renewed { new, unfit, ..Renewed::default() }))
    }

    /// Writes what differs from what is there now, as one change that can be
    /// taken back. If nothing does, only the moment is kept.
    pub fn renew_link(&mut self, sheet: Id, drawn: Drawn, mut link: Link) -> Result<Renewed, Fault> {
        link.fixed.clone_from(&drawn.fixed);
        link.key = self.key_field(sheet).map(Into::into);
        if link.key.is_some() {
            self.renew_worked(sheet, drawn, link)
        } else {
            self.renew(sheet, drawn, link)
        }
    }

    pub(crate) fn renew(&mut self, sheet: Id, drawn: Drawn, link: Link) -> Result<Renewed, Fault> {
        self.sheet(sheet)?;
        let source = self.source(sheet).filter(|s| s.link.is_some()).cloned();
        let source = source.ok_or_else(|| Fault::new("no_link", "it is from nowhere".into()))?;
        let mine: HashMap<Id, Kind> = self.every_column(sheet).map(|c| (c.id, c.kind)).collect();
        let columns = drawn.columns.into_iter().map(|(name, kind)| {
            let into = source.columns.iter().find(|c| c.0 == name).and_then(|c| mine.get(&c.1));
            (name, into.copied().unwrap_or(kind))
        });
        let columns: Vec<(String, Kind)> = columns.collect();
        let kinds: Vec<Kind> = columns.iter().map(|c| c.1).collect();
        let (keys, rows, unfit) = fitted(drawn.rows, &kinds);
        let ids: Vec<Id> = keys.iter().map(|k| id_of(sheet, k)).collect();
        if ids.iter().collect::<HashSet<_>>().len() < ids.len() {
            return Err("two rows are known by the same".into());
        }
        let table = table_of("", columns, rows);
        let again = Again { table, ids: Some(ids.clone()), delete: true, ..Again::default() };
        let (mut steps, d) = self.steps_again(sheet, again)?;
        let changed: HashSet<usize> = d.cells.iter().map(|c| c.0).collect();
        let renewed = Renewed { new: d.new.len(), changed: changed.len(), gone: d.gone.len(), unfit };
        // What steps_again remembers of the columns, with the new moment.
        let mut now = source;
        steps.retain(|s| match s {
            Step::Source { source: Some(s), .. } => {
                now.columns.clone_from(&s.columns);
                false
            }
            _ => true,
        });
        if let Some(field) = &link.key {
            let by: HashMap<Id, &String> = ids.iter().copied().zip(&keys).collect();
            for s in &mut steps {
                if let Step::Insert { fields, rows, .. } = s {
                    fields.push((field.clone(), Kind::Text));
                    rows.iter_mut().for_each(|r| r.values.push(by.get(&r.id).map(|k| (*k).clone())));
                }
            }
        }
        let worked = link.key.is_some();
        now.link = Some(link);
        let nothing = steps.is_empty() || worked;
        steps.push(Step::Source { sheet, source: Some(now) });
        if nothing {
            self.go_from(steps, Some(sheet), |_| Ok(()))?;
        } else {
            self.done_from("renew", steps, Some(sheet))?;
        }
        Ok(renewed)
    }

    /// How often it is read again.
    pub fn set_link_every(&mut self, sheet: Id, every: Option<u32>) -> Result<(), Fault> {
        let mut s = self.source(sheet).cloned().unwrap_or_default();
        let link = s.link.as_mut().ok_or_else(|| Fault::new("no_link", "it is from nowhere".into()))?;
        link.every = every.map(|e| e.clamp(1, 10_080));
        self.go(vec![Step::Source { sheet, source: Some(s) }]).map(drop)
    }

    /// Lets the link go: from here on it is a sheet like any other.
    pub fn unlink(&mut self, sheet: Id) -> Result<(), Fault> {
        if self.link(sheet).is_none() {
            return Err(Fault::new("no_link", "it is from nowhere".into()));
        }
        let source: Option<Source> = None;
        self.done("unlink", vec![Step::Source { sheet, source }])
    }

    /// The columns of a sheet that came with its link.
    pub(crate) fn drawn(&self, sheet: Id) -> HashSet<Id> {
        let from = self.source(sheet).filter(|s| s.link.is_some());
        from.iter().flat_map(|s| s.columns.iter().map(|c| c.1)).collect()
    }

    /// Refuses to write what is from elsewhere.
    pub(crate) fn check_drawn(&self, steps: &[Step]) -> Result<(), Fault> {
        let no = || Err(Fault::new("from_source", "it is from a data source, and only read".into()));
        let lines = || Err(Fault::new("its_rows", "rows are added and deleted in the database only".into()));
        for s in steps {
            match s {
                Step::Insert { sheet, .. } | Step::Delete { sheet, .. } if self.link(*sheet).is_some() => {
                    return if self.key_field(*sheet).is_some() { lines() } else { no() };
                }
                Step::Cells { sheet, field, .. } => {
                    let drawn = self.drawn(*sheet);
                    let is = |c: &&Column| c.field == *field || c.marks.as_ref() == Some(field);
                    if self.is_fixed(*sheet, field) {
                        return Err(Fault::new("its_key", "the database does not let it be written".into()));
                    }
                    if !drawn.is_empty()
                        && self.key_field(*sheet).is_none()
                        && self.every_column(*sheet).filter(is).any(|c| drawn.contains(&c.id))
                    {
                        return no();
                    }
                }
                // It can have another name and place, and go.
                Step::Column(c) if self.drawn(c.sheet).contains(&c.id) => {
                    let same = |o: &Column| {
                        (o.kind, &o.field, &o.rules, &o.formula, &o.marks)
                            == (c.kind, &c.field, &c.rules, &c.formula, &c.marks)
                    };
                    if !self.every_column(c.sheet).any(|o| o.id == c.id && same(o)) {
                        return no();
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// For the window.
    pub(crate) fn describe_link(&self, sheet: Id) -> Value {
        self.link(sheet).map_or(
            Value::Null,
            |l| json!({"from": l.from, "at": l.at, "every": l.every, "work": l.key.is_some()}),
        )
    }
}
