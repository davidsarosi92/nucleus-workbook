// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Typing, pasting, filling and emptying, as the window does them.

use serde_json::json;
use workbook_book::{Area, Change, Entry, Id, Kind, Language, Rules, Workbook};

fn begin() -> (Workbook, Id, u64) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let view = b.view(sheet).unwrap().0;
    (b, sheet, view)
}

fn how() -> Entry {
    Entry { language: Language::Hu, column: "Oszlop".into(), lenient: false }
}

fn at(top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area { top, left, bottom, right }
}

/// All of it, as it is shown.
fn all(b: &mut Workbook, view: u64) -> String {
    b.copy(view, at(0, 0, 10_000, 100), Language::Hu, false).unwrap()
}

fn kinds(b: &Workbook, sheet: Id) -> Vec<(String, Kind)> {
    b.columns(sheet).map(|c| (c.name.clone(), c.kind)).collect()
}

#[test]
fn an_empty_sheet_grows_by_what_is_put_there() {
    let (mut b, sheet, v) = begin();
    let text = "csavar\t1 200,5\t2026. 12. 30.\nanya\t\t2027. 1. 2.\n";
    assert_eq!(b.paste(v, at(0, 0, 1, 1), text, &how()).unwrap(), (at(0, 0, 2, 3), false));
    let is = "csavar\t1200,5\t2026. 12. 30.\nanya\t\t2027. 01. 02.";
    assert_eq!(all(&mut b, v), is);
    let name = |n: usize| format!("Oszlop {n}");
    assert_eq!(kinds(&b, sheet), [(name(1), Kind::Text), (name(2), Kind::Number), (name(3), Kind::Date)]);
    // One cell, two rows and a column further.
    b.enter(v, 3, 4, &[vec![Some("igen".into())]], &how()).unwrap();
    assert_eq!(b.count(v).unwrap(), 4);
    assert_eq!(kinds(&b, sheet)[3..], [(name(4), Kind::Text), (name(5), Kind::Truth)]);
    assert_eq!(all(&mut b, v), format!("{}\n\t\t\t\t\n\t\t\t\tigen", is.replace('\n', "\t\t\n") + "\t\t"));
    // Each is one step back.
    assert!(b.undo().unwrap());
    assert_eq!(all(&mut b, v), is);
    assert!(b.undo().unwrap());
    assert_eq!((b.count(v).unwrap(), kinds(&b, sheet)), (0, vec![]));
    assert!(b.redo().unwrap());
    assert_eq!(all(&mut b, v), is);
    // Nothing, put beyond the end, makes nothing.
    b.enter(v, 5, 9, &[vec![None]], &how()).unwrap();
    assert_eq!((b.count(v).unwrap(), kinds(&b, sheet).len()), (2, 3));
    assert_eq!(b.enter(v, 5000, 0, &[vec![Some("x".into())]], &how()).unwrap_err().code, "too_far");
    assert_eq!(b.enter(v, 0, 900, &[vec![Some("x".into())]], &how()).unwrap_err().code, "too_many_columns");
    // A name that is there already is not given again.
    let first = b.columns(sheet).next().unwrap().id;
    b.change(&Change::RenameColumn { column: first, name: "OSZLOP 4".into() }).unwrap();
    b.enter(v, 0, 3, &[vec![Some("x".into())]], &how()).unwrap();
    assert_eq!(kinds(&b, sheet)[3].0, "Oszlop 5");
}

#[test]
fn what_does_not_fit_is_told_and_can_be_left_out() {
    let (mut b, _, v) = begin();
    b.paste(v, at(0, 0, 1, 1), "1\n2\n3", &how()).unwrap();
    let e = b.paste(v, at(1, 0, 2, 1), "20\nalma\n40\nkörte", &how()).unwrap_err();
    assert_eq!((e.code, &e.with["count"]), ("not_a_number", &2.into()));
    assert_eq!((&e.with["cells"][0]["row"], &e.with["cells"][1]["row"]), (&2.into(), &4.into()));
    assert_eq!(all(&mut b, v), "1\n2\n3", "nothing was written");
    b.paste(v, at(1, 0, 2, 1), "20\nalma\n40\nkörte", &Entry { lenient: true, ..how() }).unwrap();
    assert_eq!(all(&mut b, v), "1\n20\n3\n40\n", "what was there stays");
}

#[test]
fn a_block_is_repeated_in_a_larger_place() {
    let (mut b, _, v) = begin();
    assert_eq!(b.paste(v, at(0, 0, 4, 2), "a\nb", &how()).unwrap().0, at(0, 0, 4, 2));
    assert_eq!(all(&mut b, v), "a\ta\nb\tb\na\ta\nb\tb");
    assert_eq!(b.paste(v, at(0, 0, 3, 1), "x\ny", &how()).unwrap().0, at(0, 0, 2, 1), "3 is not twice 2");
    assert_eq!(all(&mut b, v), "x\ta\ny\tb\na\ta\nb\tb");
}

#[test]
fn filling_goes_on() {
    let (mut b, _, v) = begin();
    b.paste(v, at(0, 0, 1, 1), "1\t0,5\ta\t2026. 12. 30.\t7\n3\t0,25\tb\t2027. 1. 6.\t", &how()).unwrap();
    b.fill(v, at(0, 0, 2, 5), at(0, 0, 5, 5), &how()).unwrap();
    assert_eq!(
        all(&mut b, v),
        "1\t0,5\ta\t2026. 12. 30.\t7\n3\t0,25\tb\t2027. 01. 06.\t\n5\t0\ta\t2027. 01. 13.\t7\n\
         7\t-0,25\tb\t2027. 01. 20.\t\n9\t-0,5\ta\t2027. 01. 27.\t7"
    );
    assert!(b.undo().unwrap());
    // Upwards, and one alone.
    b.fill(v, at(1, 0, 2, 4), at(0, 0, 2, 4), &how()).unwrap();
    assert_eq!(all(&mut b, v), "3\t0,25\tb\t2027. 01. 05.\t7\n3\t0,25\tb\t2027. 01. 06.\t");
    // To the right, into columns that are made.
    let (mut b, sheet, v) = begin();
    b.paste(v, at(0, 0, 1, 1), "1\t2\n5\t5", &how()).unwrap();
    b.fill(v, at(0, 0, 2, 2), at(0, 0, 2, 4), &how()).unwrap();
    assert_eq!(all(&mut b, v), "1\t2\t3\t4\n5\t5\t5\t5");
    assert!(kinds(&b, sheet).iter().all(|k| k.1 == Kind::Number));
    assert!(b.fill(v, at(0, 0, 1, 1), at(0, 0, 2, 2), &how()).is_err(), "two directions");
}

#[test]
fn cells_are_emptied_and_rows_come_and_go() {
    let (mut b, sheet, v) = begin();
    b.paste(v, at(0, 0, 1, 1), "1\ta\n2\tb\n3\tc", &how()).unwrap();
    b.empty(v, at(1, 0, 9, 9)).unwrap();
    assert_eq!(all(&mut b, v), "1\ta\n\t\n\t");
    b.undo().unwrap();
    b.insert_rows(v, 1, 2).unwrap();
    assert_eq!(all(&mut b, v), "1\ta\n\t\n\t\n2\tb\n3\tc");
    b.delete_rows(v, 1, 4).unwrap();
    assert_eq!(all(&mut b, v), "1\ta\n3\tc");
    b.undo().unwrap();
    b.undo().unwrap();
    assert_eq!(all(&mut b, v), "1\ta\n2\tb\n3\tc");
    let column = b.columns(sheet).nth(1).unwrap().id;
    b.change(&Change::SetRules { column, rules: Rules { required: true, ..Rules::default() } }).unwrap();
    assert_eq!(b.empty(v, at(0, 0, 3, 2)).unwrap_err().code, "required");
    // A long one is cut for the window, never in the copy.
    let long = "é".repeat(5000);
    b.enter(v, 0, 1, &[vec![Some(long.clone())]], &how()).unwrap();
    let cut = b.shown(v, 0, 1, Language::Hu, 300, None).unwrap()[0].1[1].clone().unwrap();
    assert_eq!(cut.chars().count(), 301);
    assert_eq!(b.copy(v, at(0, 1, 1, 2), Language::Hu, false).unwrap(), long);
}

/// As a form does: some fields of a row, or a new one, with all that is wrong.
#[test]
fn a_row_is_written_by_its_columns() {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
    let mut add = |name: &str, kind, required| {
        let rules = Rules { required, ..Rules::default() };
        b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap()[0]
    };
    let ids =
        [add("Name", Kind::Text, true), add("Count", Kind::Number, false), add("Due", Kind::Date, false)];
    let how = Entry { language: Language::En, column: "Column".into(), lenient: false };
    let v = b.view(sheet).unwrap().0;
    b.enter_formula(v, (0, 3), "=Count*2", &how, Some(true), false).unwrap();
    let of =
        |all: &[(usize, Option<&str>)]| all.iter().map(|(i, t)| (ids[*i], t.map(String::from))).collect();
    b.write_row(v, None, &of(&[(0, Some("bolt")), (1, Some("5"))]), &how).unwrap();
    b.write_row(v, None, &of(&[(0, Some("nut")), (2, Some("2026-12-31"))]), &how).unwrap();
    let f = b.write_row(v, None, &of(&[(1, Some("few")), (2, Some("soon"))]), &how).unwrap_err();
    let codes = |f: &workbook_book::Fault, i: usize| f.with["fields"][ids[i].to_string()]["code"].clone();
    assert_eq!(
        (f.code, codes(&f, 0), codes(&f, 1)),
        ("wrong_fields", json!("required"), json!("not_a_number"))
    );
    assert_eq!(codes(&f, 2), "not_a_date");
    // Of one that is there only what is given.
    b.write_row(v, Some(0), &of(&[(1, Some("7"))]), &how).unwrap();
    b.write_row(v, Some(1), &of(&[(1, Some("2")), (2, None)]), &how).unwrap();
    let rows = b.shown(v, 0, 9, Language::En, 99, None).unwrap();
    let rows: Vec<Vec<&str>> =
        rows.iter().map(|r| r.1.iter().map(|c| c.as_deref().unwrap_or("-")).collect()).collect();
    assert_eq!(rows, [["bolt", "7", "-", "14"], ["nut", "2", "-", "4"]]);
    b.undo().unwrap();
    let rows = b.shown(v, 1, 1, Language::En, 99, None).unwrap();
    assert_eq!(rows[0].1[1..3], [None, Some("2026-12-31".into())], "one step");
    assert_eq!(b.write_row(v, Some(2), &of(&[(1, None)]), &how).unwrap_err().code, "no_row");
}
