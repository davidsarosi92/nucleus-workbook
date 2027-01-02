// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A file from elsewhere is only data.
//!
//! It holds everything a database can, so also functions, triggers, links to
//! other servers. Before anything in it can run, it is looked at: whatever
//! this program does not put into a workbook, it is not opened with.

use std::collections::HashSet;
use std::sync::Arc;

use nucleus_kv::Kv;
use nucleus_sql::{Output, Session, Value};

use crate::fault::Fault;

/// Lists of a database that a workbook has nothing in.
const EMPTY: [&str; 24] = [
    "event_triggers",
    "triggers",
    "routines",
    "views",
    "schedules",
    "secrets",
    "models",
    "embedding_jobs",
    "foreign_servers",
    "foreign_tables",
    "user_mappings",
    "attached",
    "streams",
    "queues",
    "policies",
    "roles",
    "role_settings",
    "tokens",
    "casts",
    "orderings",
    "domains",
    "enums",
    "composites",
    "property_graphs",
];

fn texts(s: &mut Session, sql: &str) -> Result<Vec<Vec<String>>, Fault> {
    let out = s.execute(sql).map_err(|e| Fault::new("database", format!("{sql}: {}", e.message)))?;
    let Some(Output::Rows { rows, .. }) = out.into_iter().next() else { return Ok(vec![]) };
    Ok(rows
        .into_iter()
        .map(|r| {
            r.iter()
                .map(|v| match v {
                    Value::Text(t) => t.to_string(),
                    other => format!("{other:?}"),
                })
                .collect()
        })
        .collect())
}

/// Whether `t` is a name this program gives: to its own tables, a sheet's,
/// and what belongs to a sheet's.
fn is_ours(t: &str) -> bool {
    matches!(
        t,
        "wb_meta"
            | "wb_sheet"
            | "wb_column"
            | "wb_field"
            | "wb_view"
            | "wb_style"
            | "wb_source"
            | "wb_summary"
            | "wb_page"
            | "wb_card"
            | "wb_slice"
            | "wb_formula"
            | "wb_named"
            | "wb_when"
            | "wb_waits"
            | "wb_made"
    ) || is_named(t, "s_")
}

fn is_named(t: &str, with: &str) -> bool {
    t.strip_prefix(with)
        .is_some_and(|id| id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// Whether a table is only columns and a key: no default, nothing computed,
/// no check.
fn is_plain(table: &str, definition: &str) -> bool {
    let inside = definition
        .strip_prefix(&format!("CREATE TABLE {table} ("))
        .and_then(|d| d.strip_suffix(')'))
        .unwrap_or_default();
    let word = |w: &str| !w.is_empty() && w.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'z' | b'_'));
    let is_type = |t: &str| matches!(t, "uuid" | "text" | "numeric" | "boolean" | "date" | "timestamp");
    !inside.is_empty()
        && inside.split(", ").all(|part| match part.split(' ').collect::<Vec<_>>()[..] {
            [name, of] | [name, of, "NOT", "NULL"] => word(name) && is_type(of),
            ["CONSTRAINT", name, "PRIMARY", "KEY", key] => {
                name == format!("{table}_pkey")
                    && key.strip_prefix('(').and_then(|k| k.strip_suffix(')')).is_some_and(word)
            }
            _ => false,
        })
}

/// Refuses what is in `kv` if any of it is more than a workbook's data.
pub fn check(kv: &Arc<dyn Kv>) -> Result<(), Fault> {
    let no =
        |what: String| Err(Fault::new("not_only_data", format!("the file has more than data in it: {what}")));
    let mut s = Session::with_registry(Arc::clone(kv), nucleus_embedded::registry());
    for list in EMPTY {
        if !texts(&mut s, &format!("SELECT 1 FROM nc_catalog.{list} LIMIT 1"))?.is_empty() {
            return no(list.into());
        }
    }
    let mut tables = HashSet::new();
    for d in texts(&mut s, "SELECT kind, name, table_name, definition FROM nc_catalog.definitions")? {
        let [kind, name, table, definition] = &d[..] else { unreachable!("four are asked for") };
        let fine = match &kind[..] {
            "table" => {
                tables.insert(name.clone());
                is_ours(name) && is_plain(name, definition)
            }
            "index" => {
                name == "wb_style_line" && definition == "CREATE INDEX wb_style_line ON wb_style (line)"
                    || is_named(table, "s_")
                        && *name == format!("{table}_place")
                        && *definition == format!("CREATE INDEX {name} ON {table} (place, id)")
            }
            _ => false,
        };
        if !fine {
            return no(format!("{kind} {name}"));
        }
    }
    if !tables.contains("wb_meta") {
        return Err(Fault::new("not_a_workbook", "a database, but no workbook's".into()));
    }
    // A setting could change how values are read and written.
    let settings = "SELECT * FROM nc_catalog.database_settings ORDER BY 1, 2";
    let memory = nucleus_kv::Database::open_in_memory(nucleus_kv::Options::in_memory())
        .map_err(|e| Fault::new("database", e.to_string()))?;
    let mut fresh = Session::with_registry(Arc::new(memory), nucleus_embedded::registry());
    if texts(&mut s, settings)? != texts(&mut fresh, settings)? {
        return no("settings".into());
    }
    Ok(())
}
