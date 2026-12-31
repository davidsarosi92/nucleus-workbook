// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Whole tables taken in at once, as an import gives them: sheets, with their
//! columns, rows and looks, in one change that can be taken back.

use std::collections::{BTreeMap, HashSet};

use crate::Id;
use crate::again::{Again, Difference, Source};
use crate::engine::Row;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::look::Look;
use crate::place::Place;
use crate::step::{Column, Kept, Saved, Sheet, Step};
use crate::style::{Style, Target};
use crate::workbook::{Workbook, Wrong};

/// Columns a sheet may have.
pub const COLUMNS: usize = 500;

/// A sheet to be.
#[derive(Clone, Debug, Default)]
pub struct Table {
    /// As wanted; a number comes after it if there is one of that name.
    pub name: String,
    /// In order.
    pub columns: Vec<TableColumn>,
    /// Each as long as `columns`, in the form the database has them.
    pub rows: Vec<Row>,
    /// Of the whole sheet.
    pub style: Style,
    /// Of rows, by their numbers.
    pub row_styles: Vec<(usize, Style)>,
    /// Of cells, by row and column.
    pub cell_styles: Vec<(usize, usize, Style)>,
    /// So many columns stay in view.
    pub frozen: usize,
    /// How high its rows are, in lines.
    pub lines: usize,
    /// The file it is from, and its name there: to be remembered.
    pub from: Option<(String, String)>,
    /// Rows that were there more than once were taken once.
    pub no_doubles: bool,
}

/// A column of it.
#[derive(Clone, Debug)]
pub struct TableColumn {
    /// As wanted.
    pub name: String,
    /// What the file knows it by.
    pub from: String,
    /// What it holds.
    pub kind: Kind,
    /// What may be in it.
    pub rules: Rules,
    /// How its cells look.
    pub style: Style,
    /// In the window's units.
    pub width: Option<f64>,
    /// Not seen at first.
    pub hidden: bool,
}

/// `name` as one can be: without breaks, not too long, and unlike `others`.
pub fn free_name(name: &str, other: &str, others: &mut Vec<String>) -> String {
    let base: String = name
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let base: String = base.chars().take(90).collect();
    let base = if base.is_empty() { other.to_string() } else { base };
    let mut name = base.clone();
    for n in 2.. {
        if !others.contains(&name.to_lowercase()) {
            break;
        }
        name = format!("{base} {n}");
    }
    others.push(name.to_lowercase());
    name
}

impl Workbook {
    /// Makes a sheet of each table, after the last; their ids.
    pub fn bring(&mut self, tables: Vec<Table>) -> Result<Vec<Id>, Fault> {
        Ok(self.bring_all(tables, vec![])?.0)
    }

    /// The same with others that go into sheets that are there: all of it is
    /// one change. The ids of the new sheets, and what differed in the others.
    pub fn bring_all(
        &mut self,
        new: Vec<Table>,
        again: Vec<(Id, Again)>,
    ) -> Result<(Vec<Id>, Vec<Difference>), Fault> {
        let (mut steps, ids) = self.new_sheets(new)?;
        let (mut into, mut all) = (HashSet::new(), vec![]);
        for (sheet, a) in again {
            if !into.insert(sheet) {
                return Err(Fault::new("same_sheet", "two of the file's sheets go into one".into()));
            }
            let (more, d) = self.steps_again(sheet, a)?;
            steps.extend(more);
            all.push(d);
        }
        self.done("import", steps)?;
        Ok((ids, all))
    }

    pub(crate) fn new_sheets(&self, tables: Vec<Table>) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let mut names: Vec<String> = self.sheets().map(|s| s.name.to_lowercase()).collect();
        let last = self.every_sheet().map(|s| s.place).max();
        let places = Place::between(last, None, tables.len()).ok_or("no room for sheets")?;
        let (mut steps, mut ids) = (vec![], vec![]);
        for (t, place) in tables.into_iter().zip(places) {
            if t.columns.len() > COLUMNS {
                return Err(Fault::new("too_many_columns", format!("a sheet has at most {COLUMNS} columns"))
                    .with("limit", COLUMNS));
            }
            let sheet = Id::new();
            ids.push(sheet);
            let name = free_name(&t.name, "1", &mut names);
            steps.push(Step::Table(sheet));
            steps.push(Step::Sheet(Sheet { id: sheet, name, place, deleted: false }));
            let mut styles = vec![(Target::Sheet(sheet), t.style)];
            let (mut taken, mut look) =
                (vec![], Look { frozen: t.frozen, lines: t.lines, ..Look::default() });
            let mut columns = vec![];
            let mut source = t.from.map(|(file, name)| Source {
                file,
                sheet: name,
                no_doubles: t.no_doubles,
                ..Source::default()
            });
            let places = Place::between(None, None, t.columns.len()).ok_or("no room for columns")?;
            for (c, place) in t.columns.into_iter().zip(places) {
                let id = Id::new();
                let field = format!("c_{}", id.plain());
                steps.push(Step::Field { sheet, field: field.clone(), kind: c.kind });
                styles.push((Target::Column(id), c.style));
                if let Some(w) = c.width.filter(|w| w.is_finite()) {
                    look.widths.insert(id, w.clamp(24.0, 1200.0));
                }
                if c.hidden {
                    look.hidden.push(id);
                }
                let name = free_name(&c.name, &(columns.len() + 1).to_string(), &mut taken);
                let rules = c.rules.checked(c.kind)?;
                if let Some(s) = &mut source {
                    s.columns.push((c.from, id));
                }
                columns.push(Column {
                    id,
                    sheet,
                    name,
                    place,
                    deleted: false,
                    kind: c.kind,
                    field,
                    rules,
                    formula: None,
                    below: None,
                    marks: None,
                });
            }
            // One that hides all shows nothing to begin with.
            if look.hidden.len() == columns.len() {
                look.hidden.clear();
            }
            steps.extend(columns.iter().cloned().map(Step::Column));
            let places = Place::between(None, None, t.rows.len()).ok_or("no room for rows")?;
            let mut wrong = Wrong::default();
            let mut rows = Vec::with_capacity(t.rows.len());
            for (i, (mut values, place)) in t.rows.into_iter().zip(places).enumerate() {
                values.resize(columns.len(), None);
                for (v, c) in values.iter_mut().zip(&columns) {
                    if let Some(is) = v.take() {
                        match c.kind.check(&is).and_then(|is| c.rules.check(c.kind, Some(&is))) {
                            Ok(is) => *v = is,
                            Err(f) => wrong.add(i.into(), c.id, f),
                        }
                    }
                }
                rows.push(Kept { id: Id::new(), place, values });
            }
            wrong.none()?;
            let of = |i: usize| rows.get(i).map(|r| r.id);
            styles.extend(t.row_styles.into_iter().filter_map(|(r, s)| Some((Target::Row(of(r)?), s))));
            styles.extend(
                t.cell_styles
                    .into_iter()
                    .filter_map(|(r, c, s)| Some((Target::Cell(of(r)?, columns.get(c)?.id), s))),
            );
            styles.retain(|(_, s)| !s.is_empty());
            let fields = columns.iter().map(|c| (c.field.clone(), c.kind)).collect();
            if !rows.is_empty() {
                steps.push(Step::Insert { sheet, fields, rows });
            }
            steps.push(Step::Styles { sheet, styles });
            if source.is_some() {
                steps.push(Step::Source { sheet, source });
            }
            if look != Look::default() {
                // Without a name: how it was last looked at.
                steps.push(Step::View(Saved { id: sheet, sheet, name: String::new(), look, deleted: false }));
            }
        }
        Ok((steps, ids))
    }
}

impl Style {
    /// Of properties and their values, if each can be.
    pub fn of(all: impl IntoIterator<Item = (String, String)>) -> Result<Self, Fault> {
        let all: BTreeMap<String, String> = all.into_iter().collect();
        all.iter().try_for_each(|(k, v)| crate::style::check(k, v))?;
        Ok(Self::unchecked(all))
    }
}
