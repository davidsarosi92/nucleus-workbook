// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Reads a file as an import would, and prints what it is, as JSON: one line
//! for each sheet, with all its cells if `cells` is said.
//!
//! `cargo run --release -p workbook-exchange --example read -- file.xlsx [cells]`

use std::path::Path;
use std::time::Instant;

use serde_json::json;
use workbook_book::{Fault, Workbook};
use workbook_exchange::{Import, look, tables};

fn main() -> Result<(), Fault> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("which file?")?;
    let path = Path::new(&path);
    let cells = args.next().is_some();
    let how = |names: bool| -> Import {
        // With `cells` the first row is one like any other.
        let sheets: serde_json::Map<_, _> =
            (0..if names { 0 } else { 1000 }).map(|i| (i.to_string(), json!({"names": null}))).collect();
        serde_json::from_value(json!({"language": "en", "column": "Column", "sheets": sheets}))
            .expect("it is one")
    };
    let how = how(!cells);
    let is = look(path, &how)?;
    let from = Instant::now();
    let all = tables(path, &how)?;
    eprintln!("read in {:?}", from.elapsed());
    for (s, t) in is["sheets"].as_array().into_iter().flatten().zip(&all) {
        let mut line = s.clone();
        line["cells"] = if cells { json!(t.rows) } else { json!(null) };
        line["sample"] = json!(null);
        line["styled"] =
            json!([t.columns.iter().filter(|c| !c.style.is_empty()).count(), t.cell_styles.len()]);
        println!("{line}");
    }
    let from = Instant::now();
    Workbook::in_memory()?.bring(all)?;
    eprintln!("taken in in {:?}", from.elapsed());
    Ok(())
}
