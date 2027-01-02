// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The nucleus inside the program.

use std::path::Path;
use std::sync::Arc;

use nucleus_client::{Client, Config, Value};
use nucleus_embedded::{MEMORY, PageCipher};

use crate::Id;
use crate::base::Database;
use crate::fault::Fault;
use crate::place::Place;
use crate::session::Session;

/// How a workbook's database is opened. A million rows opened from a file take
/// a third of the memory they take without (`PLAN.md`, 0.4).
#[cfg(not(any(target_os = "wasi", target_os = "android", target_os = "ios")))]
pub const OPTIONS: &str = "cache=256MB; checkpoint=64MB";

/// Where a program is given less memory, and ended if it takes more.
#[cfg(any(target_os = "wasi", target_os = "android", target_os = "ios"))]
pub const OPTIONS: &str = "cache=64MB; checkpoint=16MB";

/// What a workbook's folder is encrypted with, if its file has a password.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(pub(crate) [u8; 32]);

impl Key {
    /// A new one, of nothing but chance.
    pub fn new() -> std::io::Result<Self> {
        let mut k = [0; 32];
        getrandom::fill(&mut k).map_err(std::io::Error::other)?;
        Ok(Self(k))
    }
}

/// Never the key.
impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key")
    }
}

/// [`OPTIONS`], and `key`.
pub fn options(key: Option<&Key>) -> Result<nucleus_kv::Options, String> {
    let mut o = nucleus_embedded::options(OPTIONS, false)?;
    o.encryption_key = key.map(|k| PageCipher::new(k.0));
    Ok(o)
}

/// Encrypts the database in `folder`, which nobody has open, with `key`;
/// nothing if it is encrypted. Stopped midway, it is one or the other.
pub fn encrypt(folder: &Path, key: &Key) -> Result<(), String> {
    if nucleus_kv::is_encrypted(folder).map_err(|e| e.to_string())? == Some(false) {
        nucleus_kv::encrypt(folder, &options(None)?, &PageCipher::new(key.0)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A database in this process and one session of it.
pub struct Engine {
    client: Client,
    // Closed after its session.
    db: Arc<Database>,
}

/// A row as texts; an empty one is `None`.
pub type Row = Vec<Option<String>>;

impl Engine {
    /// A database that is gone with this value.
    pub fn in_memory() -> Result<Self, String> {
        Self::over(Database::open(MEMORY, "")?)
    }

    /// The database in `folder`, made if there is none; encrypted with `key`,
    /// if there is one.
    pub fn open(folder: &Path, key: Option<&Key>) -> Result<Self, String> {
        let name = folder.to_str().ok_or("the folder's name is no text")?;
        Self::over(Database::open_with(name, options(key)?).map_err(|e| e.to_string())?)
    }

    fn over(db: Database) -> Result<Self, String> {
        let config = Config { client_name: "nucleus workbook".into(), ..Config::default() };
        let client = Client::over(Box::new(Session::new(&db)?), config).map_err(|e| e.to_string())?;
        Ok(Self { client, db: Arc::new(db) })
    }

    /// Another session of the same database, to read beside this one.
    pub fn beside(&self) -> Result<Self, Fault> {
        let config = Config { client_name: "nucleus workbook".into(), ..Config::default() };
        let client = Client::over(Box::new(Session::new(&self.db)?), config)?;
        Ok(Self { client, db: Arc::clone(&self.db) })
    }

    /// Its version, as it says it itself.
    pub fn version(&self) -> &str {
        let v = self.client.server_version();
        v.strip_prefix("nucleus ").unwrap_or(v)
    }

    /// The database.
    pub fn database(&self) -> &Arc<Database> {
        &self.db
    }

    /// What `sql` answers. Its columns are texts, or cast to one there.
    pub fn rows(&mut self, sql: &str, with: &[&str]) -> Result<Vec<Row>, Fault> {
        let with: Vec<Value> = with.iter().map(|w| Value::Text((*w).into())).collect();
        let rows = self.client.rows(sql, &with)?;
        Ok(rows
            .into_iter()
            .map(|r| {
                r.into_iter()
                    .map(|v| match v {
                        Value::Null => None,
                        Value::Text(s) | Value::Json(s) => Some(s),
                        Value::Bool(b) => Some(b.to_string()),
                        Value::Int(n) => Some(n.to_string()),
                        other => unreachable!("`{sql}` casts {other:?} to text"),
                    })
                    .collect()
            })
            .collect())
    }

    /// Runs `sql`; what it says it did.
    pub fn tag(&mut self, sql: &str, with: &[&str]) -> Result<String, Fault> {
        let with: Vec<Value> = with.iter().map(|w| Value::Text((*w).into())).collect();
        Ok(self.client.execute(sql, &with)?.command)
    }

    /// The places and ids `sql` answers.
    pub fn order(&mut self, sql: &str) -> Result<Vec<(Place, Id)>, Fault> {
        let rows = self.client.rows(sql, &[])?;
        rows.into_iter()
            .map(|r| match r[..] {
                [Value::Numeric { mantissa, scale }, Value::Uuid(id)] => Place::of(mantissa, scale.into())
                    .map(|p| (p, Id(id)))
                    .ok_or_else(|| Fault::new("damaged", "a row's place".into())),
                _ => unreachable!("`{sql}` answers places and ids"),
            })
            .collect()
    }

    /// Runs `f` as one: all of it, or after an error none.
    pub fn together<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T, Fault>) -> Result<T, Fault> {
        self.rows("BEGIN", &[])?;
        let done = f(self).and_then(|t| self.rows("COMMIT", &[]).map(|_| t));
        if done.is_err() {
            // Already undone where the commit failed.
            let _ = self.rows("ROLLBACK", &[]);
        }
        done
    }
}

/// The version of the engine built in.
pub fn version() -> Result<String, String> {
    Ok(Engine::in_memory()?.version().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine that answers is the release `Cargo.toml` names.
    #[test]
    fn the_engine_is_the_pinned_release() {
        let manifest = include_str!("../../../Cargo.toml");
        let line = manifest.lines().find(|l| l.starts_with("nucleus-embedded")).unwrap();
        let tag = line.split("tag = \"v").nth(1).unwrap().split('"').next().unwrap();
        assert_eq!(version().unwrap(), tag);
    }
}
