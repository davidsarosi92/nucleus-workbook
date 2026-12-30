// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How long changes and windows take in a large sheet:
//! `cargo run --release -p workbook-book --example book -- <rows>`

use std::collections::BTreeMap;
use std::time::Instant;

use workbook_book::{Change, Id, Kind, Rules, Set, Workbook};

fn main() {
    let rows: usize = std::env::args().nth(1).and_then(|r| r.parse().ok()).expect("how many rows");
    let dir = std::env::temp_dir().join(format!("workbook-example-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut b = Workbook::open(&dir).unwrap();
    let time = |b: &mut Workbook, what: &str, f: &mut dyn FnMut(&mut Workbook)| {
        let t = Instant::now();
        f(b);
        println!("{what:<44} {:>9.2} ms", t.elapsed().as_secs_f64() * 1e3);
    };
    let sheet = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let columns: Vec<Id> = (0..10)
        .map(|i| {
            let kind = if i % 2 == 0 { Kind::Text } else { Kind::Number };
            let c = Change::AddColumn {
                sheet,
                name: format!("{i}"),
                kind,
                rules: Rules::default(),
                before: None,
            };
            b.change(&c).unwrap()[0]
        })
        .collect();
    let part = 100_000.min(rows);
    time(&mut b, &format!("{rows} rows of ten columns, {part} at once"), &mut |b| {
        for n in 0..rows / part {
            let of = |i: usize| -> BTreeMap<Id, String> {
                columns.iter().map(|c| (*c, (n * part + i).to_string())).collect()
            };
            b.change(&Change::AddRows { sheet, rows: (0..part).map(of).collect(), before: None }).unwrap();
        }
    });
    let mut view = 0;
    time(&mut b, "a window opened", &mut |b| view = b.view(sheet).unwrap().0);
    let mut seen = vec![];
    time(&mut b, "50 rows from the middle", &mut |b| seen = b.rows(view, rows / 2, 50).unwrap());
    time(&mut b, "50 rows from the end", &mut |b| drop(b.rows(view, rows - 50, 50).unwrap()));
    let set = |row: Id| Set { row, column: columns[0], value: Some("új".into()) };
    time(&mut b, "a cell written", &mut |b| {
        b.change(&Change::SetCells { sheet, cells: vec![set(seen[0].0)] }).unwrap();
    });
    time(&mut b, "undone", &mut |b| assert!(b.undo().unwrap()));
    time(&mut b, "a row into the middle", &mut |b| {
        b.change(&Change::AddRows { sheet, rows: vec![BTreeMap::new()], before: Some(seen[3].0) }).unwrap();
    });
    time(&mut b, "a row at the end", &mut |b| {
        b.change(&Change::AddRows { sheet, rows: vec![BTreeMap::new()], before: None }).unwrap();
    });
    time(&mut b, "a column added", &mut |b| {
        let c = Change::AddColumn {
            sheet,
            name: "x".into(),
            kind: Kind::Date,
            rules: Rules::default(),
            before: None,
        };
        b.change(&c).unwrap();
    });
    let some: Vec<Id> = b.rows(view, 1000, part / 2).unwrap().into_iter().map(|r| r.0).collect();
    time(&mut b, &format!("{} cells written at once", some.len()), &mut |b| {
        b.change(&Change::SetCells { sheet, cells: some.iter().map(|r| set(*r)).collect() }).unwrap();
    });
    time(&mut b, "undone", &mut |b| assert!(b.undo().unwrap()));
    time(&mut b, &format!("{} rows deleted at once", some.len()), &mut |b| {
        b.change(&Change::DeleteRows { sheet, rows: some.clone() }).unwrap();
    });
    time(&mut b, "undone", &mut |b| assert!(b.undo().unwrap()));
    drop(b);
    let mut again = None;
    let t = Instant::now();
    again.replace(Workbook::open(&dir).unwrap());
    println!("{:<44} {:>9.2} ms", "opened again", t.elapsed().as_secs_f64() * 1e3);
    drop(again);
    std::fs::remove_dir_all(&dir).unwrap();
}
