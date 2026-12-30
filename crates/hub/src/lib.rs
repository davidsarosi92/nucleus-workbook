// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub: the nucleus that the devices of a shared workbook sync with,
//! inside the app or as a service (`PLAN.md` §4). Nothing is here yet but
//! its place.

use workbook_book::{Part, Registry, Taken};

/// The hub.
pub struct Hub;

impl Part for Hub {
    fn name(&self) -> &'static str {
        "hub"
    }

    fn register(&self, _: &mut Registry) -> Result<(), Taken> {
        Ok(())
    }
}
