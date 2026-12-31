// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Several changes as one step, and the marks of what an assistant filled in.

use std::collections::BTreeMap;

use workbook_book::{Area, Change, Fault, Id, Kind, Language, Rules, Set, Workbook};

fn goods(b: &mut Workbook) -> (Id, Id, Vec<Id>) {
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let price = Change::AddColumn {
        sheet,
        name: "Price".into(),
        kind: Kind::Number,
        rules: Rules::default(),
        before: None,
    };
    let price = b.change(&price).unwrap()[0];
    let rows = (1..=3).map(|n| BTreeMap::from([(price, n.to_string())])).collect();
    let rows = b.change(&Change::AddRows { sheet, rows, before: None }).unwrap();
    (sheet, price, rows)
}

fn set(sheet: Id, row: Id, column: Id, value: &str) -> Change {
    Change::SetCells { sheet, cells: vec![Set { row, column, value: Some(value.into()) }] }
}

fn prices(b: &mut Workbook, sheet: Id, price: Id, rows: &[Id]) -> Vec<Option<String>> {
    let held = b.held_by(sheet, rows, &[price]).unwrap();
    rows.iter().map(|r| held[r][0].clone()).collect()
}

fn all(v: &[&str]) -> Vec<Option<String>> {
    v.iter().map(|v| Some(v.to_string())).collect()
}

#[test]
fn several_changes_are_undone_and_redone_as_one() {
    let mut b = Workbook::in_memory().unwrap();
    let (sheet, price, rows) = goods(&mut b);
    b.as_one("proposal", |b| {
        b.change(&set(sheet, rows[0], price, "10"))?;
        // The same cell twice: undoing has to go backwards.
        b.change(&set(sheet, rows[0], price, "11"))?;
        b.change(&set(sheet, rows[2], price, "30"))
    })
    .unwrap();
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["11", "2", "30"]));
    assert_eq!(b.describe()["undo"], "proposal");
    b.undo().unwrap();
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["1", "2", "3"]));
    b.redo().unwrap();
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["11", "2", "30"]));
}

#[test]
fn after_an_error_none_of_them_is_made() {
    let mut b = Workbook::in_memory().unwrap();
    let (sheet, price, rows) = goods(&mut b);
    let was = b.describe()["undo"].clone();
    let e: Result<(), Fault> = b.as_one("proposal", |b| {
        b.change(&set(sheet, rows[0], price, "10"))?;
        b.change(&set(sheet, rows[1], price, "not a number")).map(drop)
    });
    assert!(e.is_err());
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["1", "2", "3"]));
    assert_eq!(b.describe()["undo"], was);
    // And the next change is a step of its own again.
    b.change(&set(sheet, rows[0], price, "5")).unwrap();
    b.undo().unwrap();
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["1", "2", "3"]));
}

#[test]
fn a_value_is_marked_as_long_as_it_is_the_one_filled_in() {
    let mut b = Workbook::in_memory().unwrap();
    let (sheet, price, rows) = goods(&mut b);
    let view = b.view(sheet).unwrap().0;
    assert_eq!(b.made(view, &rows).unwrap(), vec![]);
    b.change(&set(sheet, rows[1], price, "20")).unwrap();
    b.note_made("Claude", &[(rows[1], price, "20".into())]).unwrap();
    assert_eq!(b.made(view, &rows).unwrap(), vec![(1, 0, "Claude".to_string())]);
    b.change(&set(sheet, rows[1], price, "21")).unwrap();
    assert_eq!(b.made(view, &rows).unwrap(), vec![]);
    b.undo().unwrap();
    assert_eq!(b.made(view, &rows).unwrap().len(), 1);
    b.undo().unwrap();
    assert_eq!(b.made(view, &rows).unwrap(), vec![]);
    b.redo().unwrap();
    assert_eq!(b.made(view, &rows).unwrap().len(), 1);
    b.looked_over(view, &Area { top: 0, left: 0, bottom: 9, right: 1 }).unwrap();
    assert_eq!(b.made(view, &rows).unwrap(), vec![]);
}

#[test]
fn what_a_formula_would_give_changes_nothing() {
    let mut b = Workbook::in_memory().unwrap();
    let (sheet, price, rows) = goods(&mut b);
    let known = b.known_columns(sheet);
    let place = workbook_book::formula::Place::Row;
    let f = workbook_book::formula::accept("=Price * 2", Language::En, place, None, &known).unwrap();
    let (value, why) = b.would_give(sheet, rows[2], &f.stored, Language::En).unwrap();
    assert_eq!((value.as_deref(), why), (Some("6"), None));
    assert_eq!(prices(&mut b, sheet, price, &rows), all(&["1", "2", "3"]));
}
