// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Merged cells of calculation sheets, and frames around cells.
//!
//! The upper left cell of merged ones has the lasting ids of the last row and
//! column, so they stay together wherever rows and columns are put in. If its
//! corner is no longer the first, by a column that was moved, they are seen
//! one by one again: nothing is ever lost behind another.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::Id;
use crate::area::Area;
use crate::fault::Fault;
use crate::free::{Lines, within};
use crate::step::Step;
use crate::style::{Style, Target};
use crate::workbook::Workbook;

/// The property that holds the other corner.
pub(crate) const MERGED: &str = "merged";

/// `row.column`, as it is stored.
pub(crate) fn corner(v: &str) -> Option<(Id, Id)> {
    let (r, c) = v.split_once('.')?;
    let id = |t: &str| t.parse::<Id>().ok().filter(|i| i.plain() == t);
    Some((id(r)?, id(c)?))
}

fn stored(row: Id, column: Id) -> String {
    format!("{}.{}", row.plain(), column.plain())
}

fn meet(a: Area, b: Area) -> bool {
    a.top < b.bottom && b.top < a.bottom && a.left < b.right && b.left < a.right
}

impl Workbook {
    /// The merged cells of a sheet, each with the style of its first cell.
    fn all_merged(&mut self, sheet: Id) -> Result<Vec<(Target, Style)>, Fault> {
        self.styles_where("WHERE merged IS NOT NULL AND sheet = $1::uuid", &[&sheet.to_string()])
    }

    /// Where the merged cells of a view are.
    pub fn merged(&mut self, view: u64) -> Result<Vec<Area>, Fault> {
        let sheet = self.seen(view)?;
        if !self.is_free(sheet) {
            return Ok(vec![]);
        }
        let all = self.all_merged(sheet)?;
        if all.is_empty() {
            return Ok(vec![]);
        }
        let lines = self.lines(sheet)?;
        let mut out: Vec<Area> = all.iter().filter_map(|(t, s)| lines.area(*t, s)).collect();
        out.sort_by_key(|a| (a.top, a.left));
        // Columns that were moved can bring two over each other.
        let mut kept: Vec<Area> = vec![];
        for a in out {
            if !kept.iter().any(|k| meet(*k, a)) {
                kept.push(a);
            }
        }
        Ok(kept)
    }

    /// Merges the cells of an area; with one cell, or `apart`, those merged
    /// there are cells of their own again. Only the first keeps its value:
    /// that others go for it has to be said by `over`.
    pub fn merge(&mut self, view: u64, at: Area, apart: bool, over: bool) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        if !self.is_free(sheet) {
            return Err(Fault::new("only_free", "only cells of a calculation sheet are merged".into()));
        }
        if at.bottom <= at.top || at.right <= at.left {
            return Err("there are no cells".into());
        }
        let (mut steps, lines, _) = self.grown(sheet, at.right, at.bottom)?;
        let mut styles: Vec<(Target, Style)> = vec![];
        let mut at = at;
        for (t, mut s) in self.all_merged(sheet)? {
            let there = lines.area(t, &s);
            if there.is_some_and(|a| !meet(a, at)) {
                continue;
            }
            // One that is touched becomes part of the new.
            if let Some(a) = there.filter(|_| !apart) {
                at = Area {
                    top: at.top.min(a.top),
                    left: at.left.min(a.left),
                    bottom: at.bottom.max(a.bottom),
                    right: at.right.max(a.right),
                };
            }
            s.drop(MERGED);
            styles.push((t, s));
        }
        if !apart && (at.bottom - at.top) * (at.right - at.left) > 1 {
            let first = Target::Cell(lines.row(at.top)?, lines.column(at.left)?);
            let value = stored(lines.row(at.bottom - 1)?, lines.column(at.right - 1)?);
            let i = match styles.iter().position(|s| s.0 == first) {
                Some(i) => i,
                None => {
                    let own = self.own(&[first])?.remove(&first).unwrap_or_default();
                    styles.push((first, own));
                    styles.len() - 1
                }
            };
            styles[i].1.put(MERGED, value);
            let (lost, clear) = self.lost_free(sheet, at)?;
            if lost > 0 && !over {
                return Err(Fault::new("merge_loses", "only the first cell keeps its value".into())
                    .with("count", lost));
            }
            steps.extend(clear);
        }
        steps.push(Step::Styles { sheet, styles });
        self.done("merge", steps)
    }

    /// A border around an area, not between its cells; none takes it away.
    pub fn frame(&mut self, view: u64, at: Area, line: Option<&str>) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        // Elsewhere a cell goes with its row, and a frame would fall apart.
        if !self.is_free(sheet) {
            return Err(Fault::new("only_free", "only cells of a calculation sheet are framed".into()));
        }
        if let Some(l) = line {
            crate::style::check("border_top", l)?;
        }
        let columns: Vec<Id> = self.columns_seen(view)?.iter().map(|c| c.id).collect();
        let right = at.right.min(columns.len());
        let (mut steps, lines, _) = self.grown(sheet, right, at.bottom)?;
        let rows: Vec<Id> = (at.top..at.bottom).map(|r| lines.row(r)).collect::<Result<_, _>>()?;
        if rows.is_empty() || right <= at.left {
            return Ok(());
        }
        let (high, wide) = (rows.len(), right - at.left);
        let mut cells: BTreeMap<(usize, usize), Vec<&str>> = BTreeMap::new();
        for j in 0..wide {
            cells.entry((0, j)).or_default().push("border_top");
            cells.entry((high - 1, j)).or_default().push("border_bottom");
        }
        for i in 0..high {
            cells.entry((i, 0)).or_default().push("border_left");
            cells.entry((i, wide - 1)).or_default().push("border_right");
        }
        if cells.len() > 200_000 {
            return Err(Fault::new("too_many_cells", "too many cells to format one by one".into())
                .with("limit", 200_000));
        }
        let targets: Vec<Target> =
            cells.keys().map(|(i, j)| Target::Cell(rows[*i], columns[at.left + j])).collect();
        let mut own = self.own(&targets)?;
        let styles = targets
            .into_iter()
            .zip(cells.into_values())
            .map(|(t, sides)| {
                let mut s = own.remove(&t).unwrap_or_default();
                for side in sides {
                    match line {
                        Some(l) => s.put(side, l.into()),
                        None => s.drop(side),
                    }
                }
                (t, s)
            })
            .collect();
        steps.push(Step::Styles { sheet, styles });
        self.done("set_style", steps)
    }

    /// What deleting lines does to merged cells: they are of those that stay.
    pub(crate) fn mend_merged(&mut self, sheet: Id, gone: &HashSet<Id>) -> Result<Option<Step>, Fault> {
        let all = self.all_merged(sheet)?;
        let lines = if all.is_empty() { return Ok(None) } else { self.lines(sheet)? };
        let mut styles: HashMap<Target, Style> = HashMap::new();
        for (t, s) in all {
            let (Target::Cell(r, c), Some((r1, c1))) = (t, s.get(MERGED).and_then(corner)) else { continue };
            if ![r, c, r1, c1].iter().any(|i| gone.contains(i)) {
                continue;
            }
            let mut without = s.clone();
            without.drop(MERGED);
            styles.insert(t, without.clone());
            let rows = within(&lines.rows, &lines.row_at, (r, r1), gone);
            let columns = within(&lines.columns, &lines.column_at, (c, c1), gone);
            if let (Some((r0, r1)), Some((c0, c1))) = (rows, columns)
                && (r0, c0) != (r1, c1)
            {
                let first = Target::Cell(r0, c0);
                let mut s =
                    if first == t { without } else { self.own(&[first])?.remove(&first).unwrap_or_default() };
                s.put(MERGED, stored(r1, c1));
                styles.insert(first, s);
            }
        }
        Ok((!styles.is_empty()).then(|| Step::Styles { sheet, styles: styles.into_iter().collect() }))
    }
}

impl Lines {
    fn row(&self, i: usize) -> Result<Id, Fault> {
        self.rows.get(i).copied().ok_or_else(|| "there is no such row".into())
    }

    fn column(&self, i: usize) -> Result<Id, Fault> {
        self.columns.get(i).copied().ok_or_else(|| "there is no such column".into())
    }

    /// Where merged cells are; none if they are apart.
    fn area(&self, first: Target, s: &Style) -> Option<Area> {
        let Target::Cell(r, c) = first else { return None };
        let (r1, c1) = corner(s.get(MERGED)?)?;
        let row = |id| self.row_at.get(&id).map(|n| *n as usize);
        let column = |id| self.column_at.get(&id).map(|n| *n as usize);
        let (top, left, bottom, right) = (row(r)?, column(c)?, row(r1)? + 1, column(c1)? + 1);
        (top < bottom && left < right).then_some(Area { top, left, bottom, right })
    }
}
