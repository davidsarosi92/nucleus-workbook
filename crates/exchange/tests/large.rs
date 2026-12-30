// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How long many rows take:
//! `cargo test --release -p workbook-exchange --test large -- --ignored --nocapture`

use std::time::Instant;

use serde_json::json;
use workbook_book::{Id, Kind, Language, Rules, Style, Table, TableColumn, Workbook};
use workbook_exchange::{Export, Import, compare, export, import, look_for, tables};

#[test]
#[ignore = "a measurement"]
fn how_long_many_rows_take() {
    let n: usize = std::env::var("ROWS").ok().and_then(|n| n.parse().ok()).unwrap_or(500_000);
    let column = |name: &str, kind, style: &[(&str, &str)]| TableColumn {
        name: name.into(),
        from: name.into(),
        kind,
        rules: Rules::default(),
        style: Style::of(style.iter().map(|(k, v)| (k.to_string(), v.to_string()))).unwrap(),
        width: None,
        hidden: false,
    };
    let columns = vec![
        column("Product", Kind::Text, &[]),
        column("Amount", Kind::Number, &[("decimals", "2"), ("grouped", "true"), ("unit", "Ft")]),
        column("Day", Kind::Date, &[("dates", "long")]),
        column("Paid", Kind::Truth, &[]),
    ];
    let row = |i: usize| {
        let day = format!("2026-{:02}-{:02}", i % 12 + 1, i % 28 + 1);
        let all =
            [format!("Product {}", i % 5000), format!("{}.5", i * 7), day, i.is_multiple_of(2).to_string()];
        all.into_iter().map(Some).collect()
    };
    let t = Table { name: "Many".into(), columns, rows: (0..n).map(row).collect(), ..Table::default() };
    let mut b = Workbook::in_memory().unwrap();
    let s = b.bring(vec![t]).unwrap()[0];
    let (v, _) = b.view(s).unwrap();
    let folder = std::env::temp_dir().join(format!("workbook-large-{}", Id::new().plain()));
    std::fs::create_dir(&folder).unwrap();
    let language = Language::En;
    for (name, what) in [
        ("a.xlsx", Export::Excel { sheets: None, language }),
        ("a.csv", Export::Csv { view: v, all: true, separator: ',', language }),
        ("a.json", Export::Json { view: v, all: true }),
        ("a.sql", Export::Sql { view: v, all: true }),
    ] {
        let file = folder.join(name);
        let from = Instant::now();
        export(&mut b, &what, &file).unwrap();
        let written = from.elapsed();
        if name == "a.sql" {
            println!("{name}: written in {written:?}");
            continue;
        }
        let from = Instant::now();
        let how: Import = serde_json::from_value(json!({"language": "en", "column": "Column"})).unwrap();
        let t = tables(&file, &how).unwrap();
        let read = from.elapsed();
        assert_eq!(t[0].rows.len(), n);
        let from = Instant::now();
        Workbook::in_memory().unwrap().bring(t).unwrap();
        println!(
            "{name}: {n} rows written in {written:?}, read in {read:?}, taken in in {:?}",
            from.elapsed()
        );
    }
    // The same again into the sheet it came into.
    let mut b = Workbook::in_memory().unwrap();
    let how = |sheets| -> Import {
        serde_json::from_value(json!({"language": "en", "column": "Column", "sheets": sheets})).unwrap()
    };
    let file = folder.join("a.csv");
    let s = import(&mut b, &file, &how(json!({}))).unwrap().0[0];
    let from = Instant::now();
    look_for(&file, &how(json!({})), &b).unwrap();
    let looked = from.elapsed();
    let into = how(json!({"0": {"into": {"sheet": s}}}));
    let from = Instant::now();
    assert_eq!(compare(&mut b, &file, &into, 0).unwrap()["same"], n);
    println!("looked at with its checks in {looked:?}, compared in {:?}", from.elapsed());
    std::fs::remove_dir_all(&folder).unwrap();
}
