// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Working together: sync, presence, invitations, and what is to be
//! reviewed (`PLAN.md` §§3, 9, 10). So far the rule by which two people's
//! changes of one row meet, [`merge`], the way to a hub, [`reach`], and
//! invitations, [`link`].
//!
//! No other part depends on this one, so a program can be built without it.

pub mod link;
pub mod merge;
pub mod reach;

use workbook_book::{Part, Registry, Taken};

/// Working together.
pub struct Share;

impl Part for Share {
    fn name(&self) -> &'static str {
        "share"
    }

    fn register(&self, _: &mut Registry) -> Result<(), Taken> {
        Ok(())
    }
}
