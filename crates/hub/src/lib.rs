// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub: the nucleus that the devices of a shared workbook sync with,
//! inside the app or as a service (`PLAN.md` §4). So far its port ([`Door`])
//! and its certificates ([`Identity`]); nothing in the program opens it yet.

mod door;
mod identity;

pub use door::Door;
pub use identity::{Identity, Signed};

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
