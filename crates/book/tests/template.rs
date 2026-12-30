// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Templates have everything of a workbook but its data.

use std::collections::BTreeMap;

use workbook_book::template::{Own, put};
use workbook_book::{
    Area, Change, Desk, Entry, Filter, Id, Kind, Language, Level, Look, Rules, Test, Workbook,
};

#[test]
fn a_template_has_all_but_the_data() {
    let root = std::env::temp_dir().join(format!("workbook-template-{}", Id::new().plain()));
    let desk = Desk::at(root.join("desk")).unwrap();
    let path = root.join("Offer.ncwt");
    let paper = desk.new_book().unwrap();
    let was = paper
        .with(|b| {
            let s = b.change(&Change::AddSheet { name: "Offers".into(), before: None })?[0];
            let rules = Rules { choices: vec!["open".into(), "won".into()], ..Rules::default() };
            let (name, before) = ("State".to_string(), None);
            let c = b.change(&Change::AddColumn { sheet: s, name, kind: Kind::Choice, rules, before })?[0];
            let (v, _) = b.view(s)?;
            let how = Entry { language: Language::En, column: "Column".into(), lenient: false };
            b.enter(v, 0, 0, &[vec![Some("open".into()), Some("SECRETWORD".into())]], &how)?;
            let at = Area { top: 0, left: 0, bottom: 1, right: 1 };
            b.set_style(v, at, Level::Columns, &BTreeMap::from([("bold".into(), Some("true".into()))]))?;
            b.set_style(v, at, Level::Cells, &BTreeMap::from([("italic".into(), Some("true".into()))]))?;
            let test = Test::Containing { text: "SECRETWORD".into() };
            let look = Look { filters: vec![Filter { column: c, test }], frozen: 1, ..Look::default() };
            b.change(&Change::SaveView { sheet: s, name: "Mine".into(), look })?;
            Ok(b.describe())
        })
        .unwrap();
    paper.save_template(&path).unwrap();
    let tells = |p: &std::path::Path| std::fs::read(p).unwrap().windows(10).any(|w| w == b"SECRETWORD");
    let whole = root.join("Offer.ncwb");
    paper.save(Some(&whole), false).unwrap();
    assert!(tells(&whole), "it would be seen");
    assert!(!tells(&path), "no value is in it");

    let new = desk.new_from(&path, None).unwrap();
    assert!(!new.unsaved().unwrap(), "nothing of the user's is in it yet");
    let file = new.describe().unwrap();
    assert!(file["path"].is_null(), "it does not become the template");
    new.with(|b| {
        let now = b.describe();
        assert_eq!(now["sheets"][0]["columns"], was["sheets"][0]["columns"]);
        assert_eq!(now["sheets"][0]["views"][0]["look"], serde_json::json!({"frozen": 1}));
        let s = b.sheets().next().unwrap().id;
        let (v, n) = b.view(s)?;
        assert_eq!(n, 0);
        let how = Entry { language: Language::En, column: "Column".into(), lenient: false };
        b.enter(v, 0, 0, &[vec![Some("won".into())]], &how)?;
        let look = b.look_of(v, 0, 0)?;
        assert_eq!(look["style"], serde_json::json!({"bold": "true"}), "the column's look, not a cell's");
        Ok(())
    })
    .unwrap();
    drop((paper, new));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn those_of_the_program_can_be_filled_in() {
    for own in [Own::Stock, Own::Orders, Own::WorkingTime] {
        for l in [Language::En, Language::Hu] {
            let mut b = Workbook::in_memory().unwrap();
            put(own, l, &mut b).unwrap();
            assert_eq!(b.sheets().count(), 2);
            let sheets: Vec<Id> = b.sheets().map(|s| s.id).collect();
            for s in sheets {
                let row = b
                    .columns(s)
                    .map(|c| {
                        let v = match c.kind {
                            Kind::Number => "8".into(),
                            Kind::Date => "2026-12-30".into(),
                            Kind::Truth => "true".into(),
                            Kind::Choice => c.rules.choices[0].clone(),
                            _ => "some".into(),
                        };
                        (c.id, v)
                    })
                    .collect();
                b.change(&Change::AddRows { sheet: s, rows: vec![row], before: None }).unwrap();
            }
        }
    }
}
