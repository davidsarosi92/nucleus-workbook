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

/// The value of a column in each row, by the column's place; `!` and a code where there is none.
fn seen(b: &mut Workbook, sheet: Id, column: usize) -> Vec<String> {
    let (v, n) = b.view(sheet).unwrap();
    let rows = b.rows(v, 0, n).unwrap();
    let ids: Vec<Id> = rows.iter().map(|r| r.0).collect();
    let mut all: Vec<String> = rows.into_iter().map(|r| r.1[column].clone().unwrap_or_default()).collect();
    for (i, j, code, _) in b.reasons(v, &ids).unwrap() {
        if j == column {
            all[i] = format!("!{code}");
        }
    }
    b.close_view(v);
    all
}

#[test]
fn those_of_the_program_can_be_filled_in() {
    for own in [Own::Stock, Own::Orders, Own::WorkingTime, Own::Money, Own::Tasks] {
        for l in [Language::En, Language::Hu] {
            let mut b = Workbook::in_memory().unwrap();
            put(own, l, &mut b).unwrap();
            assert_eq!(b.sheets().count(), 2);
            let mut sheets: Vec<Id> = b.sheets().map(|s| s.id).collect();
            // First what the other chooses from.
            sheets.sort_by_key(|s| b.columns(*s).any(|c| c.rules.from.is_some()));
            for s in &sheets {
                let row = |b: &Workbook, all: bool| {
                    b.columns(*s)
                        .filter(|c| c.formula.is_none() && (all || c.rules.required))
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
                        .collect()
                };
                // One with little in it, too.
                let rows = vec![row(&b, true), row(&b, false)];
                b.change(&Change::AddRows { sheet: *s, rows, before: None }).unwrap();
            }
            for s in &sheets {
                for i in 0..b.columns(*s).count() {
                    let all = seen(&mut b, *s, i);
                    assert!(!all.iter().any(|v| v.starts_with('!')), "{own:?} {l:?} column {i}: {all:?}");
                }
            }
        }
    }
}

#[test]
fn the_stock_counts_itself() {
    for (l, (into, out)) in [(Language::En, ("in", "out")), (Language::Hu, ("be", "ki"))] {
        let mut b = Workbook::in_memory().unwrap();
        put(Own::Stock, l, &mut b).unwrap();
        let sheets: Vec<Id> = b.sheets().map(|s| s.id).collect();
        let ids = |b: &Workbook, s: Id| b.columns(s).map(|c| c.id).collect::<Vec<_>>();
        let (i, m) = (ids(&b, sheets[0]), ids(&b, sheets[1]));
        let texts = |c: &[Id], v: &[(usize, &str)]| v.iter().map(|(n, v)| (c[*n], v.to_string())).collect();
        // Number, name, unit, place, at first, in stock, at least, price, value.
        let rows = vec![texts(&i, &[(0, "A1"), (1, "Bolt"), (4, "10"), (6, "8"), (7, "2.5")])];
        b.change(&Change::AddRows { sheet: sheets[0], rows, before: None }).unwrap();
        // Day, number, name, direction, amount, change.
        let rows = [(into, "5"), (out, "8")];
        let rows =
            rows.iter().map(|(d, n)| texts(&m, &[(0, "2026-12-30"), (1, "a1"), (3, d), (4, n)])).collect();
        b.change(&Change::AddRows { sheet: sheets[1], rows, before: None }).unwrap();
        assert_eq!(seen(&mut b, sheets[1], 2), ["Bolt", "Bolt"]);
        assert_eq!(seen(&mut b, sheets[0], 5), ["7"]);
        assert_eq!(seen(&mut b, sheets[0], 8), ["17.5"]);
        let unknown = vec![texts(&m, &[(0, "2026-12-30"), (1, "B2")])];
        assert!(b.change(&Change::AddRows { sheet: sheets[1], rows: unknown, before: None }).is_err());
    }
}
