// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sheets that show a part of another: what is written in one is in both.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Value, json};
use workbook_book::{
    Area, Card, Change, Entry, Fault, Field, Id, Kind, Language, Look, Rules, Shape, Workbook,
};

use Language::En;

fn how() -> Entry {
    Entry { language: En, column: "Column".into(), lenient: false }
}

fn look(v: Value) -> Look {
    serde_json::from_value(v).unwrap()
}

/// Orders: who, how much, paid or not; and a slice of those not paid, without who.
fn orders() -> (Workbook, Id, Vec<Id>, Id) {
    let mut b = Workbook::in_memory().unwrap();
    let of = b.change(&Change::AddSheet { name: "Orders".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [("Who", Kind::Text), ("Price", Kind::Number), ("Paid", Kind::Truth)] {
        let rules = Rules::default();
        c.extend(
            b.change(&Change::AddColumn { sheet: of, name: name.into(), kind, rules, before: None }).unwrap(),
        );
    }
    let row = |who: &str, price: &str, paid: &str| {
        BTreeMap::from([(c[0], who.into()), (c[1], price.into()), (c[2], paid.into())])
    };
    let rows = vec![
        row("Anna", "30", "false"),
        row("Béla", "20", "true"),
        row("Cili", "10", "false"),
        row("Dóri", "40", "false"),
    ];
    b.change(&Change::AddRows { sheet: of, rows, before: None }).unwrap();
    let open = json!({"sort": [{"column": c[1]}], "hidden": [c[0]], "frozen": 1,
        "filters": [{"column": c[2], "is": "one_of", "values": ["false"]}]});
    let add = Change::AddSlice { name: "Unpaid".into(), of, look: look(open), before: None };
    let slice = b.change(&add).unwrap()[0];
    (b, of, c, slice)
}

/// The prices a window shows.
fn prices(b: &mut Workbook, view: u64, at: usize) -> Vec<String> {
    let n = b.count(view).unwrap();
    b.rows(view, 0, n).unwrap().into_iter().map(|r| r.1[at].clone().unwrap_or_default()).collect()
}

fn names(b: &Workbook, at: usize) -> Vec<String> {
    let d = b.describe();
    d["sheets"][at]["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().into())
        .collect()
}

#[test]
fn it_shows_its_rows_and_columns_and_writes_into_the_sheet() {
    let (mut b, of, _, slice) = orders();
    assert_eq!(names(&b, 1), ["Price", "Paid"]);
    assert_eq!(b.last_look(slice), look(json!({"frozen": 1})));
    let (whole, n) = b.view(of).unwrap();
    let (view, m) = b.view(slice).unwrap();
    assert_eq!((n, m), (4, 3));
    assert_eq!(prices(&mut b, view, 0), ["10", "30", "40"]);
    b.enter(view, 0, 0, &[vec![Some("15".into())]], &how()).unwrap();
    assert_eq!(prices(&mut b, whole, 1), ["30", "20", "15", "40"]);
    // A filter of the user's own narrows it, and never widens it.
    let own = json!({"filters": [{"column": b.describe()["sheets"][1]["columns"][0]["id"], "is": "between", "min": "20"}]});
    assert_eq!(b.look(view, look(own), En).unwrap(), 2);
    assert_eq!((b.count_all(view).unwrap(), b.count_all(whole).unwrap()), (3, 4));
    assert_eq!(b.look(view, Look::default(), En).unwrap(), 3);
    // Paid now: gone when it is looked at again, and back with undo.
    b.enter(view, 0, 1, &[vec![Some("yes".into())]], &how()).unwrap();
    assert_eq!(b.look(view, Look::default(), En).unwrap(), 2);
    assert!(b.undo().unwrap());
    assert_eq!(b.look(view, Look::default(), En).unwrap(), 3);
}

#[test]
fn a_new_row_is_one_of_its_own() {
    let (mut b, of, c, slice) = orders();
    let (view, _) = b.view(slice).unwrap();
    b.enter(view, 3, 0, &[vec![Some("50".into())]], &how()).unwrap();
    b.insert_rows(view, 0, 1).unwrap();
    b.write_row(view, None, &HashMap::from([(c[1], Some("60".into()))]), &how()).unwrap();
    let rows = vec![BTreeMap::from([(c[1], "70".into())])];
    b.change(&Change::AddRows { sheet: slice, rows, before: None }).unwrap();
    assert_eq!(b.look(view, Look::default(), En).unwrap(), 7);
    assert_eq!(prices(&mut b, view, 1), ["false"; 7]);
    // What was written stays, also where it is then no row of it.
    b.write_row(view, None, &HashMap::from([(c[2], Some("yes".into()))]), &how()).unwrap();
    assert_eq!(b.look(view, Look::default(), En).unwrap(), 7);
    let whole = b.view(of).unwrap();
    assert_eq!(whole.1, 9);
    b.delete_rows(view, 0, 7).unwrap();
    assert_eq!(b.count(whole.0).unwrap(), 2);
}

#[test]
fn sums_and_summaries_are_of_its_rows() {
    let (mut b, of, c, slice) = orders();
    let (view, _) = b.view(slice).unwrap();
    let (whole, _) = b.view(of).unwrap();
    for (every, mine, all) in [(true, "80", "100"), (false, "80", "100")] {
        let below =
            Change::SetBelow { column: c[1], text: None, by: Some("sum".into()), every, language: En };
        b.change(&below).unwrap();
        let sum = |b: &mut Workbook, v, at: usize| {
            b.ask_below(v).unwrap().answer().unwrap()[at].as_ref().unwrap()["shown"].clone()
        };
        assert_eq!((sum(&mut b, view, 0), sum(&mut b, whole, 1)), (json!(mine), json!(all)));
    }
    let shape = json!({"of": slice, "ask": {"values": [{"of": {"by": "sum", "column": c[1]}}]}});
    let shape: Shape = serde_json::from_value(shape).unwrap();
    b.change(&Change::AddSummary { name: "Sum".into(), shape: shape.clone(), before: None }).unwrap();
    let total = b.summarise(shape.of, &shape.ask).unwrap().answer(10).unwrap();
    assert!(total.to_string().contains("\"80\""), "{total}");
}

#[test]
fn it_is_changed_undone_and_goes_with_its_sheet() {
    let (mut b, of, c, slice) = orders();
    b.change(&Change::SetSlice { sheet: slice, look: look(json!({"hidden": [c[2]]})) }).unwrap();
    assert_eq!(names(&b, 1), ["Who", "Price"]);
    let (view, n) = b.view(slice).unwrap();
    assert_eq!(n, 4);
    b.undo().unwrap();
    assert_eq!(names(&b, 1), ["Price", "Paid"]);
    // One of a slice is one of the sheet, with both's filters.
    let cheap = json!({"filters": [{"column": c[1], "is": "between", "max": "30"}]});
    let add = Change::AddSlice { name: "Cheap".into(), of: slice, look: look(cheap), before: None };
    let second = b.change(&add).unwrap()[0];
    assert_eq!(b.slice(second).unwrap().of, of);
    assert_eq!(b.view(second).unwrap().1, 2);
    // A form and a new column of its own are possible.
    let fields =
        vec![Field { column: c[1], heading: String::new(), label: "Sum".into(), help: String::new() }];
    b.change(&Change::SetForm { sheet: slice, form: Some(Card { fields }) }).unwrap();
    let add = Change::AddColumn {
        sheet: slice,
        name: "Note".into(),
        kind: Kind::Text,
        rules: Rules::default(),
        before: None,
    };
    b.change(&add).unwrap();
    assert_eq!((names(&b, 0).len(), names(&b, 1).len()), (4, 3));
    assert_eq!(b.describe()["sheets"][1]["form"]["fields"][0]["label"], "Sum");
    b.change(&Change::DeleteSheet { sheet: of }).unwrap();
    assert_eq!(b.sheets().count(), 0);
    assert_eq!(b.count(view).unwrap_err().code, "no_view");
    b.undo().unwrap();
    assert_eq!(b.sheets().count(), 3);
    b.change(&Change::DeleteSheet { sheet: slice }).unwrap();
    assert_eq!(b.view(of).unwrap().1, 4);
}

#[test]
fn what_cannot_be_one_is_refused() {
    let (mut b, of, c, _) = orders();
    let code = |r: Result<Vec<Id>, Fault>| r.unwrap_err().code;
    let add = |of, hidden: &[Id]| Change::AddSlice {
        name: "New".into(),
        of,
        look: Look { hidden: hidden.to_vec(), ..Look::default() },
        before: None,
    };
    assert_eq!(code(b.change(&add(of, &c))), "shows_nothing");
    assert_eq!(code(b.change(&add(Id::new(), &[]))), "no_sheet");
    assert_eq!(code(b.change(&Change::SetSlice { sheet: of, look: Look::default() })), "not_a_slice");
    let free = b.change(&Change::AddCalculation { name: "Free".into(), before: None }).unwrap()[0];
    assert_eq!(code(b.change(&add(free, &[]))), "is_free");
}

#[test]
fn a_template_has_it_without_names() {
    let (mut b, _, c, slice) = orders();
    let by = json!({"filters": [{"column": c[0], "is": "one_of", "values": ["Anna"]},
        {"column": c[2], "is": "one_of", "values": ["false"]}]});
    b.change(&Change::SetSlice { sheet: slice, look: look(by) }).unwrap();
    let t = b.without_rows().unwrap();
    assert_eq!(t.slice(slice).unwrap().look.filters.len(), 1);
    assert!(!t.describe().to_string().contains("Anna"));
}

#[test]
fn a_slice_is_kept_in_the_file() {
    use workbook_book::desk::Desk;

    let folder = std::env::temp_dir().join(format!("workbook-slice-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let desk = Desk::at(folder.join("desk")).unwrap();
    let paper = desk.new_book().unwrap();
    let file = folder.join("goods.ncwb");
    let (slice, column) = paper
        .with(|b| {
            let of = b.change(&Change::AddSheet { name: "Goods".into(), before: None })?[0];
            let (name, kind, rules) = ("Name".into(), Kind::Text, Rules::default());
            let column = b.change(&Change::AddColumn { sheet: of, name, kind, rules, before: None })?[0];
            let rows = ["Nut", "Bolt"].map(|n| BTreeMap::from([(column, n.to_string())])).to_vec();
            b.change(&Change::AddRows { sheet: of, rows, before: None })?;
            let look = look(json!({"filters": [{"column": column, "is": "containing", "text": "bo"}]}));
            let slice = b.change(&Change::AddSlice { name: "Bolts".into(), of, look, before: None })?[0];
            Ok((slice, column))
        })
        .unwrap();
    paper.save(Some(&file), false).unwrap();
    paper.close(false).unwrap();
    let again = desk.open(&file, None).unwrap();
    again
        .with(|b| {
            let (view, n) = b.view(slice)?;
            assert_eq!(n, 1);
            assert_eq!(b.columns_seen(view)?[0].id, column);
            let area = Area { top: 0, left: 0, bottom: 1, right: 1 };
            assert_eq!(b.copy(view, area, En, false)?, "Bolt");
            Ok(())
        })
        .unwrap();
    again.close(false).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
}
