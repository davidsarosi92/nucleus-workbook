// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Pages filled by rows.

use std::collections::BTreeMap;

use serde_json::json;
use workbook_book::{Change, Form, Id, Kind, Language, Rules, Workbook};

fn form(lines: &[&str]) -> Form {
    let blocks: Vec<_> = lines.iter().map(|t| json!({"text": t})).collect();
    serde_json::from_value(json!({"across": 3, "down": 8, "margin_x": 0, "margin_y": 0, "blocks": blocks}))
        .unwrap()
}

fn people() -> (Workbook, Id, Vec<Id>) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "People".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [("Name", Kind::Text), ("Street 2", Kind::Text), ("Owes", Kind::Number)] {
        let rules = Rules::default();
        c.extend(
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap(),
        );
    }
    let rows =
        (0..100).map(|i| BTreeMap::from([(c[0], format!("P{i}")), (c[2], format!("{i}.5"))])).collect();
    b.change(&Change::AddRows { sheet, rows, before: None }).unwrap();
    (b, sheet, c)
}

#[test]
fn each_row_fills_one() {
    let (mut b, sheet, c) = people();
    let set = |id, name: &str, form| Change::SetPage { id, sheet, name: name.into(), form };
    let lines = ["{name}", "{Street 2}", "Owes: {Owes}", "Phone {Street 2}", "", "{{{Name}}}"];
    let id = b.change(&set(None, "Labels", form(&lines))).unwrap()[0];
    let page = b.describe()["sheets"][0]["pages"][0].clone();
    assert_eq!((&page["name"], &page["form"]["blocks"][0]["text"]), (&json!("Labels"), &json!("{Name}")));
    let shown: Form = serde_json::from_value(page["form"].clone()).unwrap();
    // A column with another name stays the same column; one that is hidden is there too.
    b.change(&Change::RenameColumn { column: c[2], name: "Debt".into() }).unwrap();
    assert_eq!(b.describe()["sheets"][0]["pages"][0]["form"]["blocks"][2]["text"], "Owes: {Debt}");
    let form2: Form = serde_json::from_value(b.describe()["sheets"][0]["pages"][0]["form"].clone()).unwrap();
    let v = b.view(sheet).unwrap().0;
    b.look(v, serde_json::from_value(json!({"hidden": [c[2]]})).unwrap(), Language::Hu).unwrap();
    let all = b.fill_page(v, &form2, 0, 1000, Language::Hu).unwrap();
    assert_eq!(all.len(), 100);
    let line = |t: &str| Some(t.to_string());
    assert_eq!(all[7], [line("P7"), None, line("Owes: 7,5"), line("Phone "), line(""), line("{P7}")]);
    // What is wrong is said.
    let wrong = |b: &mut Workbook, c: Change| b.change(&c).unwrap_err().code;
    assert_eq!(wrong(&mut b, set(None, "Other", form(&["{Nobody}"]))), "no_such_name");
    assert_eq!(wrong(&mut b, set(None, "labels", form(&["x"]))), "name_taken");
    assert_eq!(wrong(&mut b, set(Some(id), "Labels", shown)), "no_such_name", "`Owes` is another name now");
    b.change(&Change::DeletePage { id }).unwrap();
    assert!(b.describe()["sheets"][0]["pages"].as_array().unwrap().is_empty());
    b.undo().unwrap();
    assert_eq!(b.pages_of(sheet).count(), 1);
}
