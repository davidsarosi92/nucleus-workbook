// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Why something was not done.

use serde_json::{Map, Value};

/// A code by which the window finds its words in the user's language, a text
/// for whoever builds the program, and what the words need besides.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    /// Lasting: `not_a_number`.
    pub code: &'static str,
    /// In English.
    pub text: String,
    /// The cells it is about, a limit, a name.
    pub with: Map<String, Value>,
}

impl Fault {
    /// With nothing besides.
    pub fn new(code: &'static str, text: String) -> Self {
        Self { code, text, with: Map::new() }
    }

    /// With `what` besides.
    pub fn with(mut self, what: &str, is: impl Into<Value>) -> Self {
        self.with.insert(what.into(), is.into());
        self
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Fault {}

/// One the user can do nothing about.
impl From<String> for Fault {
    fn from(text: String) -> Self {
        Self::new("failed", text)
    }
}

impl From<&str> for Fault {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}

impl From<nucleus_client::Error> for Fault {
    fn from(e: nucleus_client::Error) -> Self {
        Self::new("database", e.to_string())
    }
}

impl From<crate::file::Error> for Fault {
    fn from(e: crate::file::Error) -> Self {
        use crate::file::Error as E;
        let code = match &e {
            E::NotAWorkbook => "not_a_workbook",
            E::Newer(_) => "newer",
            E::Locked => "locked",
            E::WrongPassword => "wrong_password",
            E::Damaged(_) => "damaged",
            E::Io(e) if e.kind() == std::io::ErrorKind::NotFound => "not_found",
            E::Io(e) if e.kind() == std::io::ErrorKind::PermissionDenied => "not_allowed",
            E::Io(e) if e.kind() == std::io::ErrorKind::StorageFull => "disk_full",
            E::Io(_) => "disk",
            E::Engine(_) => "database",
        };
        Self::new(code, e.to_string())
    }
}
