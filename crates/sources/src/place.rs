// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Where a sheet can be from.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use workbook_book::Id;

/// How a database's server is spoken to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tls {
    /// Encrypted, and the server proves who it is; to this very computer
    /// encrypted only if it offers that.
    #[default]
    Verify,
    /// Encrypted, for whoever answers.
    Unverified,
    /// As it is.
    Off,
}

/// A database.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    /// Its name or address.
    pub host: String,
    /// Its port.
    pub port: u16,
    /// The database there.
    pub database: String,
    /// Who logs in.
    pub user: String,
    /// How.
    #[serde(default)]
    pub tls: Tls,
    /// The table's schema.
    #[serde(default)]
    pub schema: String,
    /// The table, or a view.
    #[serde(default)]
    pub table: String,
}

/// Where a sheet is from. Never with a password in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum From {
    /// A sheet of another workbook's file.
    Book {
        /// The file.
        path: PathBuf,
        /// The sheet.
        sheet: Id,
    },
    /// A table of PostgreSQL.
    Postgres(Server),
    /// A table of nucleus.
    Nucleus(Server),
}

impl From {
    /// What the user agrees to when they connect, and what a password is
    /// for: all but which table. Another host, name or a weaker connection is
    /// another one.
    pub fn key(&self) -> String {
        let of = |kind: &str, s: &Server| {
            let tls = match s.tls {
                Tls::Verify => "verify",
                Tls::Unverified => "unverified",
                Tls::Off => "off",
            };
            // Quoted, so that no name can pass for another place.
            format!("{kind} {:?} {} {:?} {:?} {tls}", s.host, s.port, s.database, s.user)
        };
        match self {
            Self::Book { path, .. } => format!("book {}", path.display()),
            Self::Postgres(s) => of("postgres", s),
            Self::Nucleus(s) => of("nucleus", s),
        }
    }
}
