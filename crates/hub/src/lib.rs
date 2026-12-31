// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub: the nucleus that the devices of a shared workbook sync with,
//! inside the app or as a service (`PLAN.md` §4). [`Host`] is all of it: the
//! workbooks shared, who with, its port ([`Door`]) and its certificates
//! ([`Identity`]). [`run`] runs it, in a window or as a service.

mod door;
mod host;
mod identity;
mod people;
pub mod run;

pub use door::{Door, Rooms};
pub use host::{Host, PORT};
pub use identity::{Identity, Signed};
pub use people::{Machine, Person, Role};

use std::path::PathBuf;

use serde_json::Value;
use workbook_book::{Fault, Part, Registry, Taken, commands};

/// Takes the device away: its sessions end, and it does not come in again.
/// Others, the same user's too, go on. `admin` is a session inside the hub.
pub fn shut_out(admin: &mut nucleus_client::Client, device: &str) -> Result<(), nucleus_client::Error> {
    let name = device.replace('"', "\"\"");
    admin.execute(&format!("ALTER ROLE \"{name}\" NOLOGIN"), &[])?;
    admin
        .rows("SELECT nc_end_session(id) FROM nc_catalog.sessions WHERE user_name = $1", &[device.into()])?;
    Ok(())
}

/// Ends every session of a device; they do not come in again by themselves
/// once the workbook is gone from the hub.
fn shut_out_all(admin: &mut nucleus_client::Client) -> Result<(), nucleus_client::Error> {
    admin.rows(
        "SELECT nc_end_session(id) FROM nc_catalog.sessions WHERE user_name IN (SELECT id FROM wb_device)",
        &[],
    )?;
    Ok(())
}

/// Where this user's hub is.
fn root() -> Result<PathBuf, Fault> {
    Ok(commands::desk()?.root().join("hub"))
}

/// The hub.
pub struct Hub;

impl Part for Hub {
    fn name(&self) -> &'static str {
        "hub"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        // What only the user of the hub's computer may ask: see `run`.
        r.command("hub.ask", |q| {
            let mut ask = q["ask"].clone();
            if !ask.is_object() {
                return Err("what is asked?".into());
            }
            // To look at whether there is a hub makes none.
            let root = root()?;
            if ask["do"] == "state" && !root.join("identity.json").exists() {
                return Ok(serde_json::json!({"open": false, "books": []}));
            }
            ask.as_object_mut().expect("it is one").remove("key");
            run::ask(&root, &ask)
        })?;
        // After an update, the hub that starts by itself becomes the new one too.
        r.command("hub.renew", |_| {
            let me = std::env::current_exe().map_err(|e| e.to_string())?;
            let from = me.parent().ok_or("the program has no folder")?;
            Ok(serde_json::json!(run::renew(&root()?, from)?))
        })?;
        // Runs it here if it is to be open and nobody runs it any more.
        r.command("hub.wake", |_| {
            let root = root()?;
            if run::wanted(&root) {
                match run::run(&root) {
                    Err(f) if f.code != "hub_in_use" => return Err(f),
                    _ => {}
                }
            }
            Ok(Value::Null)
        })
    }
}
