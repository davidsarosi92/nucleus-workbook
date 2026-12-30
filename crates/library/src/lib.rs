// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The library the app loads: the core with the parts of this program.

use workbook_ffi::{Registry, Taken};

fn parts() -> Result<Registry, Taken> {
    let mut r = Registry::new()?;
    r.add(&workbook_exchange::Exchange)?;
    #[cfg(feature = "share")]
    {
        r.add(&workbook_share::Share)?;
        r.add(&workbook_hub::Hub)?;
    }
    Ok(r)
}

workbook_ffi::library!(parts);

#[cfg(test)]
mod tests {
    #[test]
    fn working_together_can_be_left_out() {
        let there = super::parts().unwrap().parts().contains(&"share");
        assert_eq!(there, cfg!(feature = "share"));
    }
}
