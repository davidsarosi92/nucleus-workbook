// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a workbook is, without a window.
//!
//! So far: the engine beneath it, and the [`Registry`] through which
//! everything that can be asked of the core is added.

pub mod engine;
pub mod file;
mod registry;

pub use registry::{Command, Part, Registry, Taken};

/// The core's own part.
pub struct Book;

impl Part for Book {
    fn name(&self) -> &'static str {
        "book"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        r.command("engine.version", |_| engine::version().map(Into::into))
    }
}
