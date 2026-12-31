// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How long the window waits for many computed rows: `cargo test --release -p
//! workbook-book --test computed_large -- --ignored --nocapture`, with `ROWS`.

use std::time::Instant;

use serde_json::json;
use workbook_book::{Change, Entry, Id, Kind, Language, Workbook};

#[test]
#[ignore = "a measurement"]
fn many_rows_are_computed_and_summed() {
    let n: usize = std::env::var("ROWS").map_or(100_000, |r| r.parse().unwrap());
    let l = Language::En;
    let how = Entry { language: l, column: "Column".into(), lenient: false };
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
    for name in ["Price", "Quantity"] {
        let (name, rules) = (name.to_string(), Default::default());
        b.change(&Change::AddColumn { sheet, name, kind: Kind::Number, rules, before: None }).unwrap();
    }
    let view = b.view(sheet).unwrap().0;
    let cells: Vec<Vec<Option<String>>> =
        (0..n).map(|i| vec![Some(format!("{}.25", i % 977)), Some((i % 50 + 1).to_string())]).collect();
    b.enter(view, 0, 0, &cells, &how).unwrap();
    let mut time = |what: &str, f: &mut dyn FnMut(&mut Workbook)| {
        let t = Instant::now();
        f(&mut b);
        println!("{n} rows, {:>7.1} ms: {what}", t.elapsed().as_secs_f64() * 1000.0);
    };
    time("a formula is given", &mut |b| {
        b.enter_formula(view, (0, 2), "=Price*Quantity", &how, Some(true), false).map(drop).unwrap()
    });
    let column: Id = {
        let mut id = None;
        time("its name", &mut |b| id = b.columns(sheet).nth(2).map(|c| c.id));
        id.unwrap()
    };
    let by = Some("sum".to_string());
    time("a sum is put below", &mut |b| {
        let c = Change::SetBelow { column, text: None, by: by.clone(), every: false, language: l };
        b.change(&c).unwrap();
    });
    time("40 rows are read", &mut |b| drop(b.rows(view, n / 2, 40).unwrap()));
    time("a cell is written", &mut |b| b.enter(view, 5, 1, &[vec![Some("7".into())]], &how).unwrap());
    time("the sum is asked (the window waits)", &mut |b| drop(b.ask_below(view).unwrap()));
    time("the sum is answered (beside it)", &mut |b| drop(b.ask_below(view).unwrap().answer().unwrap()));
    // As many cells with a formula of their own, in a column that is typed.
    let at = |bottom| workbook_book::Area { top: 0, left: 1, bottom, right: 2 };
    time("one cell gets a formula", &mut |b| {
        b.enter_formula(view, (0, 1), "=ROUND(Price/2, 0)", &how, None, false).map(drop).unwrap()
    });
    time("a cell it needs is written", &mut |b| {
        b.enter(view, 0, 0, &[vec![Some("9".into())]], &how).unwrap()
    });
    time("all of them are filled with it", &mut |b| b.fill(view, at(1), at(n), &how).unwrap());
    time("then a cell they need is written", &mut |b| {
        b.enter(view, 7, 0, &[vec![Some("3".into())]], &how).unwrap()
    });
    time("and a column is renamed", &mut |b| {
        let column = b.columns(sheet).next().unwrap().id;
        b.change(&Change::RenameColumn { column, name: "Cost".into() }).map(drop).unwrap()
    });
    time("sorted by it (beside it)", &mut |b| {
        let look = serde_json::from_value(json!({"sort": [{"column": column, "down": true}]})).unwrap();
        b.look(view, look, l).unwrap();
    });
    let left = std::collections::BTreeMap::from([("left_out".to_string(), Some("true".to_string()))]);
    let area = |top, bottom| workbook_book::Area { top, left: 0, bottom, right: 1 };
    time("1,000 cells are left out of the sum", &mut |b| {
        b.set_style(view, area(10, 1010), workbook_book::Level::Cells, &left).unwrap()
    });
    time("then a cell is written", &mut |b| b.enter(view, 5, 0, &[vec![Some("8".into())]], &how).unwrap());
    time("the sum and how many are left out", &mut |b| drop(b.ask_below(view).unwrap().answer().unwrap()));
    time("which they are, and the sum with them", &mut |b| drop(b.left_out(view, None, 2).unwrap()));
    time("a condition is set", &mut |b| {
        let style = [("fill".to_string(), "red".to_string())].into();
        let text = "=Cost>500".to_string();
        b.change(&Change::SetCondition { id: None, sheet, columns: vec![], text, style, language: l })
            .unwrap();
    });
    let ids: Vec<Id> = b.rows(view, n / 2, 40).unwrap().iter().map(|r| r.0).collect();
    let t = Instant::now();
    b.looks(view, &ids).unwrap();
    println!("{n} rows, {:>7.1} ms: the looks of 40 rows", t.elapsed().as_secs_f64() * 1000.0);
}
