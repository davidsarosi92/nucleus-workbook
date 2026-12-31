// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How long many rows take: `cargo test --release -p workbook-book --test
//! formula_large -- --ignored --nocapture`, with `ROWS`.

use std::time::Instant;

use workbook_book::engine::Engine;
use workbook_book::formula::{Build, Known, Place, accept};
use workbook_book::{Id, Kind, Language};

#[test]
#[ignore = "a measurement"]
fn many_rows_are_computed() {
    let rows: usize = std::env::var("ROWS").map_or(100_000, |r| r.parse().unwrap());
    let mut e = Engine::in_memory().unwrap();
    e.rows("CREATE TABLE t (n int PRIMARY KEY, f0 numeric, f1 numeric, f2 text)", &[]).unwrap();
    let fill =
        "INSERT INTO t SELECT i, i * 1.27, i % 100, 'row ' || i FROM generate_series(1, $1::int) AS g(i)";
    e.rows(fill, &[&rows.to_string()]).unwrap();
    let known: Vec<Known> = [("Price", Kind::Number), ("Quantity", Kind::Number), ("Name", Kind::Text)]
        .iter()
        .enumerate()
        .map(|(i, (name, kind))| Known {
            id: Id::new(),
            name: (*name).into(),
            sheet: String::new(),
            near: true,
            kind: *kind,
            field: format!("f{i}"),
            formula: None,
            marks: None,
            out: None,
            deleted: false,
        })
        .collect();
    let l = Language::En;
    for (text, place, how) in [
        ("=Price*Quantity", Place::Row, "SELECT count({}) FROM t"),
        ("=Price*Quantity", Place::Row, "SELECT ({})::text FROM t ORDER BY n LIMIT 50"),
        ("=Price*Quantity", Place::Row, "SELECT n::text FROM t ORDER BY {} DESC LIMIT 50"),
        ("=IF(Quantity>50,ROUND(Price/Quantity,2),0)", Place::Row, "SELECT count({}) FROM t"),
        ("=UPPER(LEFT(Name,3))&Quantity", Place::Row, "SELECT count({}) FROM t"),
        ("=SUM(Price)", Place::Summary, "SELECT ({})::text FROM t"),
        ("=SUM(Price*Quantity)*27%", Place::Summary, "SELECT ({})::text FROM t"),
    ] {
        let f = accept(text, l, place, None, &known).unwrap();
        let b = Build {
            known: &known,
            language: l,
            now: "2026-12-30 14:05:00",
            table: "t",
            far: &std::collections::HashMap::new(),
        };
        let sql = how.replace("{}", &b.sql(&f.stored, place).unwrap().value);
        let t = Instant::now();
        e.rows(&sql, &[]).unwrap();
        println!("{rows} rows, {:>5} ms: {text}   {}", t.elapsed().as_millis(), &how[..how.len().min(60)]);
    }
}
