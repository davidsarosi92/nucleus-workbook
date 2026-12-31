// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What of a workbook is shared: at the hub, [`make_ready`]; on a device,
//! [`take`], which gives it a copy of its own that sync keeps up to date.

use nucleus_client::{Client, Value, sync};
use workbook_book::Fault;

use crate::merge::{LOST, by_cell, make_lost};

/// What each device has for itself: how many changes it made, which of them
/// wait to be sent to a data source, and what an assistant wrote.
const OWN: [&str; 3] = ["wb_meta", "wb_waits", "wb_made"];
/// Who the workbook is shared with: the hub's business alone.
const HUBS: [&str; 3] = ["wb_user", "wb_device", "wb_invite"];

fn fault(e: nucleus_client::Error) -> Fault {
    Fault::new("sync", e.to_string())
}

fn run(c: &mut Client, sql: &str) -> Result<(), Fault> {
    c.rows(sql, &[]).map(drop).map_err(fault)
}

/// Whether `name` is the table of a sheet.
fn is_sheet(name: &str) -> bool {
    name.strip_prefix("s_").is_some_and(|id| id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The shared tables of the workbook `c` is a session of.
pub fn tables(c: &mut Client) -> Result<Vec<String>, Fault> {
    let all = c.rows("SELECT name FROM nc_catalog.tables ORDER BY name", &[]).map_err(fault)?;
    let names = all.into_iter().filter_map(|r| match r.into_iter().next() {
        Some(Value::Text(n)) => Some(n),
        _ => None,
    });
    let not = |n: &String| OWN.contains(&&n[..]) || HUBS.contains(&&n[..]);
    Ok(names.filter(|n| (is_sheet(n) || n.starts_with("wb_")) && !not(n)).collect())
}

/// Makes a workbook at the hub ready for devices: what two of them changed
/// meets by the cells in sheets, and elsewhere the later change stays; the
/// roles in `writers` may change all of it, those in `readers` may read.
/// Stopped midway, it is run again; no device is let in before it is done.
pub fn make_ready(admin: &mut Client, writers: &[&str], readers: &[&str]) -> Result<(), Fault> {
    run(admin, &make_lost())?;
    for t in tables(admin)? {
        if is_sheet(&t) {
            by_cell(&t).iter().try_for_each(|sql| run(admin, sql))?;
        } else if t != LOST {
            run(admin, &format!("ALTER TABLE {t} SET (sync_conflict = 'last_writer_wins')"))?;
        }
        for (roles, may) in [(writers, "SELECT, INSERT, UPDATE, DELETE"), (readers, "SELECT")] {
            for role in roles {
                run(admin, &format!("GRANT {may} ON {t} TO {role}"))?;
            }
        }
    }
    Ok(())
}

/// Copies the workbook of `hub` into `device`, a new and empty one. Broken
/// off, it is called again and goes on.
pub fn take(device: &mut Client, hub: &mut Client) -> Result<(), Fault> {
    let all = tables(hub)?;
    for t in &all {
        run(device, &format!("SYNC SHAPE {t} AS SELECT * FROM {t}"))?;
    }
    sync::round(device, hub, None).map_err(fault)?;
    // The table came with its columns and key; its order is ours to keep quick.
    for t in all.iter().filter(|t| is_sheet(t)) {
        run(device, &format!("CREATE INDEX IF NOT EXISTS {t}_place ON {t} (place, id)"))?;
    }
    Ok(())
}
