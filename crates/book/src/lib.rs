// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a workbook is, without a window.
//!
//! [`Workbook`] is an open one, with every [`Change`] a user can make and take
//! back. The window asks through the [`Registry`], where everything that can
//! be asked of the core is added.

mod again;
mod alphabet;
mod area;
mod base;
mod bring;
mod card;
pub mod commands;
mod compare;
pub mod computed;
pub mod desk;
mod earlier;
pub mod engine;
mod fault;
pub mod file;
pub mod formula;
mod free;
mod held;
mod id;
mod kind;
mod leave;
mod link;
mod logged;
mod look;
mod made;
mod merge;
mod only_data;
mod own;
mod page;
mod place;
mod registry;
mod relation;
mod session;
mod shared;
mod slice;
mod step;
mod style;
mod summary;
mod synced;
pub mod template;
mod typed;
mod when;
mod withheld;
mod work;
mod workbook;

pub use again::{Again, Difference, Key, Source, To};
pub use area::{Area, Entry};
pub use bring::{COLUMNS, Table, TableColumn, free_name};
pub use card::{CARDS, Card, Field};
pub use commands::{Open, arg};
pub use compare::{Back, compare, take_back};
pub use desk::{Desk, Paper};
pub use earlier::Earlier;
pub use fault::Fault;
pub use id::Id;
pub use kind::{Kind, Rules};
pub use leave::Out;
pub use link::{Drawn, Link, Renewed};
pub use look::names_likely;
pub use look::{Filter, Look, Sort, Sought, Test};
pub use page::{Align, Block, Form, Is, Page, Paper as PagePaper};
pub use place::Place;
pub use registry::{Command, Part, Registry, Taken};
pub use shared::{Over, Shared};
pub use slice::{SLICES, Slice};
pub use step::{Column, Sheet};
pub use style::{Level, Looks, PROPERTIES, Style, Target};
pub use summary::{
    Chart, ChartKind, Gathering, Group, MOST_ACROSS, MOST_GROUPS, Measure, Order, Part as DatePart, Shape,
    Summary,
};
pub use synced::{Asking, Got, Made, Unsent};
pub use typed::{Language, between, later};
pub use work::{Question, Sent, Waiting};
pub use workbook::{Change, Set, Workbook};

/// The core's own part.
pub struct Book;

impl Part for Book {
    fn name(&self) -> &'static str {
        "book"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        r.command("program.version", |_| Ok(env!("CARGO_PKG_VERSION").into()))?;
        r.command("engine.version", |_| Ok(engine::version()?.into()))?;
        commands::register(r)
    }
}
