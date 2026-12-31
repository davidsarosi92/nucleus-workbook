// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub: the nucleus that the devices of a shared workbook sync with,
//! inside the app or as a service (`PLAN.md` §4). [`Host`] is all of it: the
//! workbooks shared, who with, its port ([`Door`]) and its certificates
//! ([`Identity`]). Nothing in the program opens it yet.

mod door;
mod host;
mod identity;
mod people;

pub use door::{Door, Rooms};
pub use host::{Host, PORT};
pub use identity::{Identity, Signed};
pub use people::{Machine, Person, Role};

use workbook_book::{Part, Registry, Taken};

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

/// The hub.
pub struct Hub;

impl Part for Hub {
    fn name(&self) -> &'static str {
        "hub"
    }

    fn register(&self, _: &mut Registry) -> Result<(), Taken> {
        Ok(())
    }
}
