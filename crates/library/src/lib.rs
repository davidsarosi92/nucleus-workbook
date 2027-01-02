// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The library the app loads: the core with the parts of this program.

use workbook_ffi::{Registry, Taken};

fn parts() -> Result<Registry, Taken> {
    let mut r = Registry::new()?;
    r.add(&workbook_exchange::Exchange)?;
    #[cfg(all(feature = "sources", not(target_os = "wasi")))]
    r.add(&workbook_sources::Sources)?;
    #[cfg(all(feature = "ai", not(any(target_os = "wasi", target_os = "android", target_os = "ios"))))]
    r.add(&workbook_ai::Ai)?;
    #[cfg(all(feature = "share", not(target_os = "wasi")))]
    r.add(&workbook_share::Share)?;
    #[cfg(all(feature = "share", not(any(target_os = "wasi", target_os = "android", target_os = "ios"))))]
    r.add(&workbook_hub::Hub)?;
    #[cfg(all(feature = "update", not(any(target_os = "wasi", target_os = "android", target_os = "ios"))))]
    r.add(&workbook_update::Update)?;
    Ok(r)
}

workbook_ffi::library!(parts);

#[cfg(test)]
mod tests {
    #[test]
    fn parts_can_be_left_out() {
        let all = super::parts().unwrap();
        assert_eq!(all.parts().contains(&"share"), cfg!(feature = "share"));
        assert_eq!(all.parts().contains(&"ai"), cfg!(feature = "ai"));
        assert_eq!(all.parts().contains(&"sources"), cfg!(feature = "sources"));
        assert_eq!(all.parts().contains(&"update"), cfg!(feature = "update"));
    }
}
