// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Forms of one's own, and what they would give before they are kept.

use std::collections::HashMap;

use serde_json::{Value, json};
use workbook_book::{Card, Change, Entry, Field, Id, Kind, Language, Rules, Workbook};

use Language::{En, Hu};

fn how() -> Entry {
    Entry { language: En, column: "Column".into(), lenient: false }
}

/// Product, Price, Quantity, and their product and its tax.
fn goods() -> (Workbook, Id, Vec<Id>, u64) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [
        ("Product", Kind::Text),
        ("Price", Kind::Number),
        ("Quantity", Kind::Number),
        ("Total", Kind::Number),
        ("Tax", Kind::Number),
    ] {
        let rules = Rules::default();
        c.extend(
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap(),
        );
    }
    for (column, text) in [(c[3], "=Price * Quantity"), (c[4], "=Total * 27%")] {
        b.change(&Change::SetFormula { column, text: Some(text.into()), language: En }).unwrap();
    }
    let view = b.view(sheet).unwrap().0;
    b.write_row(view, None, &cells(&[(c[0], "Bolt"), (c[1], "10"), (c[2], "3")]), &how()).unwrap();
    (b, sheet, c, view)
}

fn cells(all: &[(Id, &str)]) -> HashMap<Id, Option<String>> {
    all.iter().map(|(c, v)| (*c, (!v.is_empty()).then(|| (*v).to_string()))).collect()
}

fn field(column: Id, label: &str) -> Field {
    Field { column, heading: String::new(), label: label.into(), help: String::new() }
}

#[test]
fn a_form_is_kept_and_follows_its_columns() {
    let (mut b, sheet, c, _) = goods();
    let set = |fields: Vec<Field>| Change::SetForm { sheet, form: Some(Card { fields }) };
    let form = |b: &Workbook| b.describe()["sheets"][0]["form"].clone();
    assert_eq!(form(&b), Value::Null);
    b.change(&set(vec![field(c[2], " How many? "), field(c[0], "")])).unwrap();
    assert_eq!(form(&b), json!({"fields": [{"column": c[2], "label": "How many?"}, {"column": c[0]}]}));
    b.change(&Change::DeleteColumn { column: c[0] }).unwrap();
    assert_eq!(form(&b)["fields"].as_array().unwrap().len(), 1);
    b.undo().unwrap();
    assert_eq!(form(&b)["fields"].as_array().unwrap().len(), 2, "the column came back to its place");
    b.undo().unwrap();
    assert_eq!(form(&b), Value::Null);
    b.redo().unwrap();
    // A workbook made of it begins with the same form.
    assert_eq!(form(&b.without_rows().unwrap()), form(&b));
    for wrong in [vec![field(Id::new(), "")], vec![field(c[0], ""), field(c[0], "")]] {
        assert_eq!(b.change(&set(wrong)).unwrap_err().code, "no_column");
    }
    assert_eq!(b.change(&set(vec![field(c[0], &"x".repeat(101))])).unwrap_err().code, "long_name");
    b.change(&Change::SetForm { sheet, form: None }).unwrap();
    assert_eq!(form(&b), Value::Null);
}

#[test]
fn computed_fields_are_known_before_anything_is_written() {
    let (mut b, _, c, view) = goods();
    let changes = b.changes().unwrap();
    let (total, tax) = (c[3].to_string(), c[4].to_string());
    let is = b.try_row(view, Some(0), &cells(&[(c[1], "12.5")]), En).unwrap();
    assert_eq!((&is[&total]["shown"], &is[&tax]["shown"]), (&json!("37.5"), &json!("10.125")));
    let is = b.try_row(view, None, &cells(&[(c[1], "1,5"), (c[2], "2")]), Hu).unwrap();
    assert_eq!((&is[&total]["shown"], &is[&tax]["shown"]), (&json!("3"), &json!("0,81")));
    let is = b.try_row(view, None, &cells(&[(c[1], "cheap"), (c[2], "2")]), En).unwrap();
    assert_eq!(is[&total], json!({"shown": null, "why": "“Price” is empty in this row."}));
    let is = b.try_row(view, Some(0), &cells(&[(c[1], "")]), En).unwrap();
    assert_eq!(is[&total]["shown"], Value::Null, "what was emptied does not count as it was");
    assert_eq!(b.changes().unwrap(), changes);
    // What is kept is what was told.
    b.write_row(view, Some(0), &cells(&[(c[1], "12.5")]), &how()).unwrap();
    let rows = b.shown(view, 0, 1, En, 1000, None).unwrap();
    assert_eq!(rows[0].1[3].as_deref(), Some("37.5"));
}

/// A form goes with its file, and a file without one has nothing that a program
/// of before there were forms does not know.
#[test]
fn a_form_is_kept_in_the_file() {
    use workbook_book::desk::Desk;

    let folder = std::env::temp_dir().join(format!("workbook-card-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let desk = Desk::at(folder.join("desk")).unwrap();
    let paper = desk.new_book().unwrap();
    let file = folder.join("goods.ncwb");
    let tables = "SELECT name FROM nc_catalog.tables WHERE name = 'wb_card'";
    let (sheet, column) = paper
        .with(|b| {
            assert!(b.engine().beside()?.rows(tables, &[])?.is_empty());
            let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None })?[0];
            let (name, kind, rules) = ("Name".into(), Kind::Text, Rules::default());
            let column = b.change(&Change::AddColumn { sheet, name, kind, rules, before: None })?[0];
            b.change(&Change::SetForm { sheet, form: Some(Card { fields: vec![field(column, "What?")] }) })?;
            Ok((sheet, column))
        })
        .unwrap();
    paper.save(Some(&file), false).unwrap();
    paper.close(false).unwrap();
    let again = desk.open(&file, None).unwrap();
    again
        .with(|b| {
            assert_eq!(b.card(sheet).unwrap().fields, [field(column, "What?")]);
            Ok(())
        })
        .unwrap();
    again.close(false).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
}
