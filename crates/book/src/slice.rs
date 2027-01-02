// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sheets that are a part of another: some of its rows and columns, in an
//! order of their own. They keep what is asked and no rows, so a window over
//! one is a window over the other, and what is written there is written in it.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::engine::Engine;
use crate::kind::Kind;
use crate::look::{Filter, Look, Test};
use crate::place::Place;
use crate::step::{Saved, Sheet, Step};
use crate::{Column, Fault, Id, Workbook};

/// Made with the first one, for the reasons of [`crate::CARDS`].
pub const SLICES: &str = "CREATE TABLE IF NOT EXISTS wb_slice (sheet uuid PRIMARY KEY, slice text NOT NULL)";

/// A part of a sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice {
    /// Whose: never a slice itself.
    pub of: Id,
    /// Only its filters, its order and the columns left out count.
    pub look: Look,
}

/// Those of all sheets.
pub(crate) fn slices(e: &mut Engine) -> Result<HashMap<Id, Slice>, Fault> {
    if e.rows("SELECT name FROM nc_catalog.tables WHERE name = 'wb_slice'", &[])?.is_empty() {
        return Ok(HashMap::new());
    }
    e.rows("SELECT sheet::text, slice FROM wb_slice", &[])?
        .into_iter()
        .map(|mut r| {
            let slice = r.pop().flatten().ok_or("a part of a sheet")?;
            let sheet = r.pop().flatten().ok_or("its sheet")?;
            Ok((sheet.parse()?, serde_json::from_str(&slice).map_err(|e| e.to_string())?))
        })
        .collect()
}

/// Puts one in its place; the one that was there.
pub(crate) fn go(e: &mut Engine, sheet: Id, slice: Option<&Slice>) -> Result<Option<Slice>, Fault> {
    e.rows(SLICES, &[])?;
    let old = slices(e)?.remove(&sheet);
    let id = sheet.to_string();
    match slice {
        Some(s) => e.rows(
            "INSERT INTO wb_slice VALUES ($1::uuid, $2) ON CONFLICT (sheet) DO UPDATE SET slice = excluded.slice",
            &[&id, &serde_json::to_string(s).map_err(|e| e.to_string())?],
        )?,
        None => e.rows("DELETE FROM wb_slice WHERE sheet = $1::uuid", &[&id])?,
    };
    Ok(old)
}

impl Slice {
    /// How its sheet is looked at where a user looks at the slice so.
    pub(crate) fn under(&self, own: &Look) -> Look {
        let mut look = own.clone();
        look.filters.splice(0..0, self.look.filters.iter().cloned());
        if look.sort.is_empty() {
            look.sort.clone_from(&self.look.sort);
        }
        look.hidden.extend(self.look.hidden.iter().copied());
        look
    }
}

impl Workbook {
    /// What a sheet is a part of, and which.
    pub fn slice(&self, sheet: Id) -> Option<&Slice> {
        self.slices().get(&sheet)
    }

    /// The sheet that has the rows of this one: itself, or what it is a part of.
    pub fn whole(&self, sheet: Id) -> Id {
        self.slice(sheet).map_or(sheet, |s| s.of)
    }

    /// The columns a sheet shows, in order; of a slice, those of its sheet
    /// that it does not leave out.
    pub fn columns_shown(&self, sheet: Id) -> impl Iterator<Item = &Column> {
        let slice = self.slice(sheet);
        let of = slice.map_or(sheet, |s| s.of);
        self.columns(of).filter(move |c| slice.is_none_or(|s| !s.look.hidden.contains(&c.id)))
    }

    /// One made of how a sheet, or a slice of one, is looked at.
    fn sliced(&self, of: Id, look: &Look) -> Result<Slice, Fault> {
        self.sheet(of)?;
        self.not_free(of)?;
        if self.shape(of).is_some() {
            return Err(Fault::new("is_a_summary", "it has no rows of its own".into()));
        }
        // A slice of a slice is one of its sheet.
        let look = self.slice(of).map_or_else(|| look.clone(), |s| s.under(look));
        let of = self.whole(of);
        let there = |id: Id| self.columns(of).any(|c| c.id == id);
        let mut look = Look { frozen: 0, lines: 0, widths: Default::default(), ..look };
        look.filters.retain(|f| there(f.column));
        look.sort.retain(|s| there(s.column));
        look.hidden.retain(|c| there(*c));
        look.hidden.sort_unstable();
        look.hidden.dedup();
        if self.columns(of).all(|c| look.hidden.contains(&c.id)) {
            return Err(Fault::new("shows_nothing", "it shows no column".into()));
        }
        Ok(Slice { of, look })
    }

    /// A new sheet of what is seen in another.
    pub(crate) fn plan_slice(
        &self,
        name: String,
        of: Id,
        look: &Look,
        before: Option<Id>,
    ) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let slice = self.sliced(of, look)?;
        let id = Id::new();
        let mut steps = vec![Step::Table(id), Step::Slice { sheet: id, slice: Some(slice) }];
        steps.extend(self.put_sheet(Sheet { id, name, place: Place::ZERO, deleted: false }, before)?);
        // What is not of the rows is the user's from then on, to change freely.
        let look = Look { sort: vec![], filters: vec![], hidden: vec![], ..look.clone() };
        steps.push(Step::View(Saved { id, sheet: id, name: String::new(), look, deleted: false }));
        Ok((steps, vec![id]))
    }

    /// A slice is of other rows, in another order, or has other columns.
    pub(crate) fn plan_resliced(&self, sheet: Id, look: &Look) -> Result<Vec<Step>, Fault> {
        self.sheet(sheet)?;
        let old = self.slice(sheet).ok_or_else(|| Fault::new("not_a_slice", "it has its own rows".into()))?;
        let new = self.sliced(old.of, look)?;
        Ok(if *old == new { vec![] } else { vec![Step::Slice { sheet, slice: Some(new) }] })
    }

    /// What a new row has to hold to be seen in a slice, where that is one
    /// value: in the unpaid orders, that it is not paid.
    pub(crate) fn given_by(&self, tab: Id) -> Vec<(&Column, &str)> {
        let Some(s) = self.slice(tab) else { return vec![] };
        let mut given = vec![];
        for f in &s.look.filters {
            let column = self.columns(s.of).find(|c| c.id == f.column && c.formula.is_none());
            if let (Some(c), Test::OneOf { values }) = (column, &f.test)
                && let [Some(v)] = &values[..]
            {
                given.push((c, &v[..]));
            }
        }
        given
    }

    /// The same without what would tell of the rows: for a template. A text
    /// may be somebody's name.
    pub(crate) fn slice_without_texts(&self, sheet: Id) -> Option<Slice> {
        let mut s = self.slice(sheet)?.clone();
        let text = |id: Id| self.columns(s.of).any(|c| c.id == id && c.kind == Kind::Text);
        let kept = |f: &Filter| matches!(f.test, Test::Empty | Test::NotEmpty) || !text(f.column);
        s.look.filters = s.look.filters.iter().filter(|f| kept(f)).cloned().collect();
        Some(s)
    }
}
