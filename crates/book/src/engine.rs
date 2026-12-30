// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The nucleus inside the program.

use nucleus_client::{Client, Config};
use nucleus_embedded::{Database, MEMORY};

/// A database in this process and one session of it.
pub struct Engine {
    client: Client,
    // Closed after its session.
    _db: Database,
}

impl Engine {
    /// A database that is gone with this value.
    pub fn in_memory() -> Result<Self, String> {
        let db = Database::open(MEMORY, "")?;
        let config = Config { client_name: "nucleus workbook".into(), ..Config::default() };
        let client = Client::over(Box::new(db.connect()?), config).map_err(|e| e.to_string())?;
        Ok(Self { client, _db: db })
    }

    /// Its version, as it says it itself.
    pub fn version(&self) -> &str {
        let v = self.client.server_version();
        v.strip_prefix("nucleus ").unwrap_or(v)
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
