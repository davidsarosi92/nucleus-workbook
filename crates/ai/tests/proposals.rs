// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What assistants propose: nothing changes until it is accepted, some of it
//! can be, and one step takes it back.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use workbook_ai::propose::Proposals;
use workbook_book::{Area, Change, Id, Kind, Language, Level, Rules, Set, Workbook};

const EN: Language = Language::En;

fn goods() -> (Workbook, Id, Vec<Id>, Vec<Id>) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [("Product", Kind::Text), ("Price", Kind::Number), ("Secret", Kind::Number)] {
        let new = Change::AddColumn { sheet, name: name.into(), kind, rules: Rules::default(), before: None };
        c.push(b.change(&new).unwrap()[0]);
    }
    let rows = [("bolt", "25"), ("nut", "12.5"), ("hinge", "180")];
    let rows = rows.iter().map(|(p, n)| {
        BTreeMap::from([(c[0], p.to_string()), (c[1], n.to_string()), (c[2], "7".to_string())])
    });
    let rows = b.change(&Change::AddRows { sheet, rows: rows.collect(), before: None }).unwrap();
    let v = b.view(sheet).unwrap().0;
    let set = BTreeMap::from([("not_for_ai".to_string(), Some("true".to_string()))]);
    b.set_style(v, Area { top: 0, left: 2, bottom: 1, right: 3 }, Level::Columns, &set).unwrap();
    b.close_view(v);
    (b, sheet, c, rows)
}

/// Every sheet's name with its columns' names and rows' texts.
fn all(b: &mut Workbook) -> Vec<Value> {
    let sheets: Vec<(Id, String)> = b.sheets().map(|s| (s.id, s.name.clone())).collect();
    let mut out = vec![];
    for (id, name) in sheets {
        let (v, count) = b.view(id).unwrap();
        let columns: Vec<String> = b.columns(id).map(|c| c.name.clone()).collect();
        let rows: Vec<Vec<Option<String>>> =
            b.shown(v, 0, count, EN, 1000, None).unwrap().into_iter().map(|r| r.1).collect();
        b.close_view(v);
        out.push(json!([name, columns, rows]));
    }
    out
}

fn ids(shown: &[Value], what: impl Fn(&Value) -> bool) -> Vec<u32> {
    shown.iter().filter(|i| what(i)).map(|i| i["id"].as_u64().unwrap() as u32).collect()
}

#[test]
fn some_of_it_is_accepted_and_one_step_takes_it_back() {
    let (mut b, ..) = goods();
    let p = Proposals::default();
    let was = all(&mut b);
    let q = json!({"note": "Names with capitals", "cells": [
        {"row": 1, "column": "Product", "value": "Bolt"},
        {"row": 2, "column": "product", "value": "Nut"},
        {"row": 3, "column": "Product", "value": "hinge"}],
        "new_columns": [{"name": "With VAT", "formula": "Price * 1.27"},
                        {"name": "Group", "kind": "choice", "rules": {"choices": ["metal", "other"]}}],
        "below": [{"column": "Price", "formula": "SUM(Price)"}],
        "new_rows": [{"Product": "Screw", "Price": 3, "Group": "metal"}], "delete_rows": [3]});
    let (n, _) = p.propose(1, &mut b, "Claude", &q).unwrap();
    // The third cell is so already.
    assert_eq!((n, p.count(1)), (7, 7));
    // A later one is of a column only proposed.
    let q = json!({"cells": [{"row": 1, "column": "Group", "value": "metal"}],
                   "formulas": [{"column": "Group", "formula": null}]});
    p.propose(1, &mut b, "Claude", &q).unwrap();
    assert_eq!(all(&mut b), was, "nothing changes by itself");

    let shown = p.show(1, &mut b, EN).unwrap();
    let vat = shown.iter().find(|i| i["value"] == "With VAT").unwrap();
    assert_eq!((&vat["formula"], &vat["gives"][0]["value"]), (&json!("=Price * 1.27"), &json!("31.75")));
    let cell = shown.iter().find(|i| i["value"] == "Bolt").unwrap();
    assert_eq!(
        (&cell["was"], &cell["row"], &cell["note"]),
        (&json!("bolt"), &json!(1), &json!("Names with capitals"))
    );

    // Without its column a cell cannot be.
    let e = p.accept(1, &mut b, &ids(&shown, |i| i["column"] == "Group" && i["what"] == "cell")).unwrap_err();
    assert_eq!(e.code, "needs_another");
    let some = ids(&shown, |i| {
        i["value"] == "Bolt" || i["value"] == "With VAT" || i["value"] == "Group" || i["what"] == "row"
    });
    assert_eq!(p.accept(1, &mut b, &some).unwrap(), json!({"made": 4, "stale": []}));
    let now = all(&mut b);
    assert_eq!(now[0][1], json!(["Product", "Price", "Secret", "With VAT", "Group"]));
    assert_eq!(now[0][2][0], json!(["Bolt", "25", "7", "31.75", null]));
    assert_eq!(now[0][2][1][0], "nut");
    assert_eq!(now[0][2][3], json!(["Screw", "3", null, "3.81", "metal"]));
    let sheet = b.sheets().next().unwrap().id;
    let (v, count) = b.view(sheet).unwrap();
    let rows = b.ids(v, 0, count).unwrap();
    let marked: Vec<(usize, usize)> = b.made(v, &rows).unwrap().iter().map(|m| (m.0, m.1)).collect();
    assert_eq!(marked, [(0, 0), (3, 0), (3, 1), (3, 4)]);

    b.undo().unwrap();
    assert_eq!(all(&mut b), was, "one step takes all of it back");
    b.redo().unwrap();
    assert_eq!(all(&mut b), now);
    // What waited goes on, of the column that is there now.
    let shown = p.show(1, &mut b, EN).unwrap();
    let group = ids(&shown, |i| i["column"] == "Group" && i["what"] == "cell");
    assert_eq!(p.accept(1, &mut b, &group).unwrap()["made"], 1);
    assert_eq!(all(&mut b)[0][2][0][4], "metal");
}

#[test]
fn a_new_sheet_is_built_and_can_be_declined_with_all_in_it() {
    let (mut b, ..) = goods();
    let p = Proposals::default();
    let q = json!({"new_sheet": "Orders", "new_columns": [
        {"name": "Day", "kind": "date"}, {"name": "Pieces", "kind": "number", "rules": {"min": "1"}},
        {"name": "Double", "formula": "Pieces * 2"}],
        "new_rows": [{"Day": "2026-12-31", "Pieces": 4}, {"Pieces": "5"}]});
    p.propose(1, &mut b, "Claude", &q).unwrap();
    p.propose(
        1,
        &mut b,
        "Claude",
        &json!({"sheet": "Orders", "below": [{"column": "Pieces", "formula": "SUM(Pieces)"}]}),
    )
    .unwrap();
    let shown = p.show(1, &mut b, EN).unwrap();
    p.decline(1, &ids(&shown, |i| i["what"] == "sheet"));
    assert_eq!((p.count(1), &p.status(1)["declined"]), (0, &json!(7)));

    let was = all(&mut b);
    p.propose(1, &mut b, "Claude", &q).unwrap();
    let shown = p.show(1, &mut b, EN).unwrap();
    p.accept(1, &mut b, &ids(&shown, |_| true)).unwrap();
    let now = all(&mut b);
    assert_eq!(now[1][0], "Orders");
    assert_eq!(now[1][2][0][2], "8");
    b.undo().unwrap();
    assert_eq!(all(&mut b), was);
}

#[test]
fn what_cannot_be_is_told_and_nothing_of_it_waits() {
    let (mut b, ..) = goods();
    let p = Proposals::default();
    for (q, says) in [
        (
            json!({"cells": [{"row": 1, "column": "Price", "value": "26"}, {"row": 1, "column": "Price", "value": "many"}]}),
            "many in \"Price\"",
        ),
        (json!({"cells": [{"row": 9, "column": "Price", "value": 1}]}), "no row 9"),
        (json!({"cells": [{"row": 1, "column": "Secret", "value": 1}]}), "keeps the column"),
        (json!({"new_columns": [{"name": "Told", "formula": "Secret * 2"}]}), "keeps the column"),
        (json!({"rename_columns": [{"column": "Secret", "to": "Open"}]}), "keeps the column"),
        (json!({"new_columns": [{"name": "price", "kind": "text"}]}), "already"),
        (json!({"formulas": [{"column": "Price", "formula": "Price * 2"}]}), "needs itself"),
        (json!({"delete_sheet": "Goods"}), "unknown field"),
        (json!({"sheet": "Else", "delete_rows": [1]}), "no sheet"),
        (json!({}), "Nothing would change"),
    ] {
        let Err(e) = p.propose(1, &mut b, "Claude", &q) else { panic!("{q} was let") };
        assert!(e.text.contains(says), "{q}: {}", e.text);
        assert_eq!(p.count(1), 0, "{q}");
    }
}

#[test]
fn what_the_user_changed_meanwhile_is_left_alone() {
    let (mut b, sheet, c, rows) = goods();
    let p = Proposals::default();
    let q = json!({"cells": [{"row": 1, "column": "Price", "value": 26}, {"row": 2, "column": "Price", "value": 13}]});
    p.propose(1, &mut b, "Claude", &q).unwrap();
    let mine = Set { row: rows[0], column: c[1], value: Some("99".into()) };
    b.change(&Change::SetCells { sheet, cells: vec![mine] }).unwrap();
    let shown = p.show(1, &mut b, EN).unwrap();
    assert_eq!((&shown[0]["gone"], &shown[1]["gone"]), (&json!(true), &json!(false)));
    let r = p.accept(1, &mut b, &ids(&shown, |_| true)).unwrap();
    assert_eq!(r, json!({"made": 1, "stale": [1]}));
    let now = all(&mut b);
    assert_eq!((&now[0][2][0][1], &now[0][2][1][1]), (&json!("99"), &json!("13")));
}
