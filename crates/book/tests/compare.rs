// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Two states side by side differ exactly where something was changed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::{Value, json};
use workbook_book::desk::{Desk, Paper};
use workbook_book::{Back, Change, Entry, Id, Kind, Language, Rules, Set, Workbook, compare, take_back};

const EN: Language = Language::En;

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let f = std::env::temp_dir().join(format!("workbook-compare-{}", Id::new().plain()));
        std::fs::create_dir(&f).unwrap();
        Self(f)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Dice(u64);

impl Dice {
    fn of(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

/// Goods with a price, a number of pieces and what they come to.
fn goods(b: &mut Workbook, n: usize) -> (Id, Vec<Id>) {
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [("Name", Kind::Text), ("Price", Kind::Number), ("Pieces", Kind::Number)] {
        let rules = Rules::default();
        c.extend(
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap(),
        );
    }
    let rows = (0..n)
        .map(|i| {
            let mut r = BTreeMap::from([(c[0], format!("Thing {i}")), (c[1], format!("{}", i * 7 % 100))]);
            if i % 5 > 0 {
                r.insert(c[2], format!("{}", i % 9));
            }
            r
        })
        .collect();
    b.change(&Change::AddRows { sheet, rows, before: None }).unwrap();
    let how = Entry { language: EN, column: "C".into(), lenient: false };
    let v = b.view(sheet).unwrap().0;
    b.enter_formula(v, (0, 3), "=Price*Pieces", &how, Some(true), false).unwrap();
    b.close_view(v);
    (sheet, b.columns(sheet).map(|c| c.id).collect())
}

/// A workbook and another as it is now.
fn two(d: &Folder, desk: &Desk, n: usize) -> (Paper, Paper, Id, Vec<Id>) {
    let mut is = None;
    let now = desk
        .new_with(|b| {
            is = Some(goods(b, n));
            Ok(())
        })
        .unwrap();
    let at = d.0.join("now.ncwb");
    now.save(Some(&at), false).unwrap();
    std::fs::copy(&at, d.0.join("then.ncwb")).unwrap();
    let then = desk.open(&d.0.join("then.ncwb"), None).unwrap();
    let (sheet, c) = is.unwrap();
    (now, then, sheet, c)
}

fn told(now: &Paper, then: &Paper) -> Value {
    now.with(|a| then.with(|b| compare(a, b, EN, 10_000))).unwrap()
}

fn all(b: &mut Workbook, sheet: Id) -> BTreeMap<Id, Vec<Option<String>>> {
    let (v, n) = b.view(sheet).unwrap();
    let rows = b.rows(v, 0, n).unwrap();
    b.close_view(v);
    rows.into_iter().collect()
}

#[test]
fn they_differ_exactly_where_they_were_changed() {
    let d = Folder::new();
    let desk = Desk::at(d.0.join("data")).unwrap();
    let (now, then, sheet, c) = two(&d, &desk, 400);
    assert_eq!(told(&now, &then)[0]["state"], "same");
    let was = then.with(|b| Ok(all(b, sheet))).unwrap();
    let mut dice = Dice(3);
    for round in 0..25 {
        now.with(|b| {
            let ids: Vec<Id> = all(b, sheet).into_keys().collect();
            match dice.of(4) {
                0 => {
                    let rows = vec![BTreeMap::from([(c[0], format!("New {round}"))]); dice.of(3) + 1];
                    b.change(&Change::AddRows { sheet, rows, before: Some(ids[dice.of(ids.len())]) })?;
                }
                1 => {
                    let rows = vec![ids[dice.of(ids.len())]];
                    b.change(&Change::DeleteRows { sheet, rows })?;
                }
                _ => {
                    let value = (dice.of(4) > 0).then(|| dice.of(100).to_string());
                    let cells = (0..=dice.of(6))
                        .map(|_| Set {
                            row: ids[dice.of(ids.len())],
                            column: c[1 + dice.of(2)],
                            value: value.clone(),
                        })
                        .collect();
                    b.change(&Change::SetCells { sheet, cells })?;
                }
            }
            Ok(())
        })
        .unwrap();
        let t = told(&now, &then);
        let is = now.with(|b| Ok(all(b, sheet))).unwrap();
        // Worked out here: which rows, and which cells of them.
        let mut wanted = BTreeSet::new();
        for (id, r) in &is {
            match was.get(id) {
                None => drop(wanted.insert(format!("new {id}"))),
                Some(w) => {
                    let cells = (0..4).filter(|j| r[*j] != w[*j]).map(|j| format!("{id} {}", c[j]));
                    wanted.extend(cells);
                }
            }
        }
        wanted.extend(was.keys().filter(|id| !is.contains_key(id)).map(|id| format!("gone {id}")));
        let mut found = BTreeSet::new();
        for r in t[0]["of"]["rows"].as_array().unwrap() {
            let text = |v: &Value| v.as_str().unwrap().to_string();
            match &r["state"] {
                s if s == "new" => drop(found.insert(format!("new {}", text(&r["now"])))),
                s if s == "gone" => drop(found.insert(format!("gone {}", text(&r["then"])))),
                _ => found.extend(
                    r["cells"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| format!("{} {}", text(&r["now"]), text(&x["column"]))),
                ),
            }
        }
        assert_eq!(found, wanted, "round {round}");
    }
    // All of it taken back, in one change, and nothing differs any more.
    let of = told(&now, &then)[0]["of"].clone();
    let rows = |state: &str, key: &str| -> Vec<Value> {
        let all = of["rows"].as_array().unwrap().iter().filter(|r| r["state"] == state);
        all.map(|r| if key.is_empty() { json!([r["now"], r["then"], []]) } else { r[key].clone() }).collect()
    };
    let back = json!({"rows": {"sheet": sheet, "changed": rows("changed", ""), "new": rows("new", "now"), "gone": rows("gone", "then")}});
    let back: Back = serde_json::from_value(back).unwrap();
    now.with(|a| then.with(|b| take_back(a, b, &back))).unwrap();
    assert_eq!(told(&now, &then)[0]["state"], "same");
    assert_eq!(now.with(|b| Ok(all(b, sheet))).unwrap(), was);
    now.with(|b| b.undo()).unwrap();
    assert_eq!(told(&now, &then)[0]["of"], of);
}

#[test]
fn columns_sheets_and_formulas_too() {
    let d = Folder::new();
    let desk = Desk::at(d.0.join("data")).unwrap();
    let (now, then, sheet, c) = two(&d, &desk, 20);
    let how = Entry { language: EN, column: "C".into(), lenient: false };
    now.with(|b| {
        b.change(&Change::RenameColumn { column: c[1], name: "Cost".into() })?;
        // Only a name: what is computed from it is as it was.
        Ok(())
    })
    .unwrap();
    let t = told(&now, &then);
    assert_eq!((&t[0]["of"]["changed"], &t[0]["of"]["columns"][0]["was"]), (&json!(0), &json!("Price")));
    assert_eq!(t[0]["of"]["columns"].as_array().unwrap().len(), 1);
    now.with(|b| {
        b.change(&Change::DeleteColumn { column: c[0] })?;
        let v = b.view(sheet)?.0;
        // One cell's own formula, with what was there as its value.
        b.enter_formula(v, (1, 1), "=Cost*2", &how, Some(false), true)?;
        b.close_view(v);
        b.change(&Change::AddSheet { name: "Other".into(), before: None }).map(drop)
    })
    .unwrap();
    let t = told(&now, &then);
    assert_eq!((&t[0]["state"], &t[0]["name"]), (&json!("new"), &json!("Other")));
    let of = &t[1]["of"];
    assert_eq!(of["changed"], 1, "{of}");
    let cell = &of["rows"][0]["cells"][0];
    assert_eq!(
        (&cell["name"], &cell["formula"], &cell["had"]),
        (&json!("Pieces"), &json!("=Cost * 2"), &json!(null))
    );
    // The other way round: the formula comes back with its value, and the column.
    then.with(|a| {
        now.with(|b| {
            let row = of["rows"][0].clone();
            let what = json!({"rows": {"sheet": sheet, "changed": [[row["then"], row["now"], [c[2]]]]}});
            take_back(a, b, &serde_json::from_value(what).unwrap())
        })
    })
    .unwrap();
    assert_eq!(told(&now, &then)[1]["of"]["changed"], 0);
    now.with(|a| then.with(|b| take_back(a, b, &Back::Column(c[0])))).unwrap();
    assert!(
        told(&now, &then)[1]["of"]["columns"].as_array().unwrap().iter().all(|c| c["state"] == "changed")
    );
    now.with(|a| {
        a.change(&Change::DeleteSheet { sheet })?;
        then.with(|b| take_back(a, b, &Back::Sheet(sheet)))
    })
    .unwrap();
    assert_eq!(told(&now, &then).as_array().unwrap().len(), 2);
}

#[test]
fn files_of_different_making_meet_by_name() {
    let mut a = Workbook::in_memory().unwrap();
    let mut b = Workbook::in_memory().unwrap();
    let (s, c) = goods(&mut a, 30);
    goods(&mut b, 30);
    let t = compare(&mut a, &mut b, EN, 100).unwrap();
    assert_eq!((&t[0]["state"], &t[0]["of"]["key"]), (&json!("same"), &json!("Name")), "{t}");
    let ids: Vec<Id> = {
        let (v, n) = a.view(s).unwrap();
        a.ids(v, 0, n).unwrap()
    };
    let cell = Set { row: ids[4], column: c[1], value: Some("5000".into()) };
    a.change(&Change::SetCells { sheet: s, cells: vec![cell] }).unwrap();
    a.change(&Change::DeleteRows { sheet: s, rows: vec![ids[9]] }).unwrap();
    let t = compare(&mut a, &mut b, EN, 100).unwrap();
    let of = &t[0]["of"];
    assert_eq!(
        (&of["changed"], &of["gone"], &of["new"], &of["same"]),
        (&json!(1), &json!(1), &json!(0), &json!(28))
    );
    let gone = of["rows"].as_array().unwrap().iter().find(|r| r["state"] == "gone").unwrap();
    assert_eq!(gone["told"][0]["shown"], "Thing 9");
    let what = json!({"rows": {"sheet": s, "gone": [gone["then"]]}});
    take_back(&mut a, &mut b, &serde_json::from_value(what).unwrap()).unwrap();
    assert_eq!(compare(&mut a, &mut b, EN, 100).unwrap()[0]["of"]["gone"], 0);
}

/// `cargo test --release --test compare -- --ignored --nocapture`
#[test]
#[ignore = "measures"]
fn how_long_many_rows_take() {
    let d = Folder::new();
    let desk = Desk::at(d.0.join("data")).unwrap();
    let (now, then, sheet, c) = two(&d, &desk, 200_000);
    now.with(|b| {
        let ids: Vec<Id> = all(b, sheet).into_keys().step_by(100).collect();
        let cells = ids.iter().map(|r| Set { row: *r, column: c[1], value: Some("1".into()) }).collect();
        b.change(&Change::SetCells { sheet, cells }).map(drop)
    })
    .unwrap();
    let from = std::time::Instant::now();
    let t = told(&now, &then);
    println!("{} of 200,000 rows changed: {:?}", t[0]["of"]["changed"], from.elapsed());
}
