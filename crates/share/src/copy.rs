// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What of a workbook is shared: at the hub, [`make_ready`]; on a device,
//! [`take`], which gives it a copy of its own that sync keeps up to date.

use nucleus_client::{Client, Value, sync};
use workbook_book::{Fault, Kind};

use crate::guard::{self, LOG};
use crate::merge::{LOST, WHO, by_cell, make_lost, make_who};

/// What each device has for itself: how many changes it made, which of them
/// wait to be sent to a data source, and what an assistant wrote.
const OWN: [&str; 3] = ["wb_meta", "wb_waits", "wb_made"];
/// Who the workbook is shared with: the hub's business alone.
const HUBS: [&str; 6] = ["wb_user", "wb_device", "wb_invite", STATE, "wb_ready", LOG];
/// The hub's: which state of it this is. A backup put in its place is another.
const STATE: &str = "wb_state";
/// The roles that may change a workbook, and those that may only read it.
pub const WRITERS: [&str; 2] = ["wb_owner", "wb_editor"];
/// See [`WRITERS`]. The first of them adds rows.
pub const READERS: [&str; 2] = ["wb_contributor", "wb_reader"];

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
/// meets by the cells in sheets, and elsewhere the later change stays; then
/// come the rights. Stopped midway, it is run again; no device is let in before it is done.
pub fn make_ready(admin: &mut Client) -> Result<(), Fault> {
    run(admin, &make_lost())?;
    run(admin, &make_who())?;
    run(admin, workbook_book::CARDS)?;
    run(admin, workbook_book::SLICES)?;
    guard::make().iter().try_for_each(|sql| run(admin, sql))?;
    run(admin, "CREATE TABLE IF NOT EXISTS wb_ready (name text PRIMARY KEY)")?;
    for t in tables(admin)? {
        ready(admin, &t)?;
    }
    another_state(admin)
}

fn ready(admin: &mut Client, t: &str) -> Result<(), Fault> {
    if is_sheet(t) {
        by_cell(t).iter().try_for_each(|sql| run(admin, sql))?;
    } else if t != LOST && t != WHO {
        run(admin, &format!("ALTER TABLE {t} SET (sync_conflict = 'last_writer_wins')"))?;
    }
    guard::over(t, is_sheet(t)).iter().try_for_each(|sql| run(admin, sql))?;
    let writers = match t {
        WHO => "SELECT",
        // The hub writes there; its author takes it away once it is answered.
        LOST => "SELECT, DELETE",
        _ => "SELECT, INSERT, UPDATE, DELETE",
    };
    let adds = if is_sheet(t) { "SELECT, INSERT" } else { "SELECT" };
    let all = WRITERS.map(|r| (r, writers));
    for (role, may) in all.into_iter().chain([(READERS[0], adds), (READERS[1], "SELECT")]) {
        run(admin, &format!("GRANT {may} ON {t} TO {role}"))?;
    }
    run(admin, &format!("INSERT INTO wb_ready VALUES ('{t}') ON CONFLICT (name) DO NOTHING"))
}

/// Says that what the hub has is not what it had: the devices ask for all of
/// it anew, and do not count from what they last heard.
pub fn another_state(admin: &mut Client) -> Result<(), Fault> {
    run(admin, &format!("CREATE TABLE IF NOT EXISTS {STATE} (id uuid PRIMARY KEY)"))?;
    run(admin, "BEGIN")?;
    let done = run(admin, &format!("DELETE FROM {STATE}"))
        .and_then(|()| run(admin, &format!("INSERT INTO {STATE} VALUES (uuidv7())")));
    run(admin, if done.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
    done?;
    let mut all = WRITERS.iter().chain(&READERS);
    all.try_for_each(|r| run(admin, &format!("GRANT SELECT ON {STATE} TO {r}")))
}

/// Which state of the hub `c` is a session of.
pub fn state(c: &mut Client) -> Result<String, nucleus_client::Error> {
    match c.rows(&format!("SELECT id::text FROM {STATE}"), &[])?.pop().and_then(|mut r| r.pop()) {
        Some(Value::Text(s)) => Ok(s),
        _ => Err(nucleus_client::Error::Protocol("the hub does not say in what state it is".into())),
    }
}

/// Makes the sheets' tables and columns that a device has and the hub does not
/// yet, by `made`, as [`workbook_book::Made`] says them. What is there stays as
/// it is, so it can be asked again; none is ever taken away.
pub fn make(admin: &mut Client, made: &serde_json::Value) -> Result<(), Fault> {
    let no = || Fault::new("hub", "that is no sheet's table".into());
    for t in made.as_array().ok_or_else(no)? {
        let table = t["table"].as_str().filter(|t| is_sheet(t)).ok_or_else(no)?;
        let mut there: Vec<String> = vec![];
        let sql = "SELECT name FROM nc_catalog.columns WHERE table_name = $1";
        for r in admin.rows(sql, &[Value::Text(table.into())]).map_err(fault)? {
            there.extend(r.into_iter().filter_map(|v| if let Value::Text(n) = v { Some(n) } else { None }));
        }
        if there.is_empty() {
            run(admin, &format!("CREATE TABLE {table} (id uuid PRIMARY KEY, place numeric NOT NULL)"))?;
        }
        for f in t["fields"].as_array().ok_or_else(no)? {
            let name =
                f[0].as_str().filter(|n| n.strip_prefix("c_").is_some_and(|i| is_sheet(&format!("s_{i}"))));
            let kind = f[1].as_str().and_then(Kind::named);
            let (name, kind) = name.zip(kind).ok_or_else(no)?;
            if !there.iter().any(|n| n == name) {
                run(admin, &format!("ALTER TABLE {table} ADD COLUMN {name} {}", kind.sql()))?;
            }
        }
        let is = admin.rows("SELECT name FROM wb_ready WHERE name = $1", &[Value::Text(table.into())]);
        if is.map_err(fault)?.is_empty() {
            ready(admin, table)?;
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
