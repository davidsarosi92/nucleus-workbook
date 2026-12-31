// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Passwords and keys: in the system's keychain if the user wants them kept, else only
//! here until the program ends. Never in a workbook.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use workbook_book::Fault;

/// Those of this run of the program.
#[derive(Default)]
pub struct Keys(Mutex<HashMap<String, String>>);

fn no_keychain(e: impl std::fmt::Display) -> Fault {
    Fault::new("no_keychain", e.to_string())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn entry(key: &str) -> Result<keyring::Entry, Fault> {
    keyring::Entry::new("nucleus workbook", key).map_err(no_keychain)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn read(key: &str) -> Option<String> {
    entry(key).ok()?.get_password().ok()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn write(key: &str, password: &str) -> Result<(), Fault> {
    entry(key)?.set_password(password).map_err(no_keychain)
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn read(_: &str) -> Option<String> {
    None
}

#[cfg(any(target_os = "android", target_os = "ios"))]
fn write(_: &str, _: &str) -> Result<(), Fault> {
    Err(no_keychain("none on this device yet"))
}

impl Keys {
    fn here(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The one for a place. The keychain is asked only for one it was given.
    pub fn get(&self, key: &str, kept: bool) -> Option<String> {
        if let Some(p) = self.here().get(key) {
            return Some(p.clone());
        }
        let p = kept.then(|| read(key)).flatten()?;
        self.here().insert(key.into(), p.clone());
        Some(p)
    }

    /// Remembers one that was right.
    pub fn set(&self, key: &str, password: &str, keep: bool) -> Result<(), Fault> {
        self.here().insert(key.into(), password.into());
        if keep { write(key, password) } else { Ok(()) }
    }
}
