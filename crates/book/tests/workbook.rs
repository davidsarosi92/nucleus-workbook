// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A workbook made, changed, undone and opened again, without a window.
//! `BOOK_RUNS` and `BOOK_SEED` ask for more random ones.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Value, json};
use workbook_book::{Change, Id, Kind, Registry, Rules, Set, Workbook};

/// Numbers that are the same for the same seed (splitmix64).
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }
    fn one<T: Copy>(&mut self, of: &[T]) -> Option<T> {
        (!of.is_empty()).then(|| of[self.below(of.len())])
    }
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("workbook-book-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sheets(b: &Workbook) -> Vec<Id> {
    b.sheets().map(|s| s.id).collect()
}

fn columns(b: &Workbook, sheet: Id) -> Vec<(Id, Kind)> {
    b.columns(sheet).map(|c| (c.id, c.kind)).collect()
}

fn all(b: &mut Workbook, sheet: Id) -> Vec<(Id, Vec<Option<String>>)> {
    let (v, n) = b.view(sheet).unwrap();
    let rows = b.rows(v, 0, n).unwrap();
    b.close_view(v);
    assert_eq!(rows.len(), n);
    rows
}

/// All a user sees of it.
fn seen(b: &mut Workbook) -> Value {
    let sheets = sheets(b).into_iter().map(|s| json!(all(b, s))).collect::<Vec<_>>();
    json!([b.describe()["sheets"], sheets])
}

fn value(d: &mut Dice, kind: Kind) -> String {
    let n = d.below(1000);
    match kind {
        Kind::Free => unreachable!("no column is given it"),
        Kind::Text => ["é \"x\" \\ {}", "", "NULL", "sor\nvége", "'; DROP TABLE wb_sheet; --"]
            .get(d.below(9))
            .map_or_else(|| format!("szöveg {n}"), ToString::to_string),
        Kind::Number => format!("{}.{n}", d.below(5) as i64 - 2),
        Kind::Date => format!("2026-{:02}-{:02}", n % 12 + 1, n % 28 + 1),
        Kind::Moment => format!("2026-01-01 {:02}:{:02}", n % 24, n % 60),
        Kind::Truth => n.is_multiple_of(2).to_string(),
        Kind::Choice => ["új", "kész"][n % 2].into(),
    }
}

/// Something a user may do, now and then something that cannot be done.
fn any(d: &mut Dice, b: &mut Workbook, n: usize) -> Change {
    let s = sheets(b);
    let Some(sheet) = d.one(&s).filter(|_| d.below(12) > 0) else {
        return Change::AddSheet {
            name: format!("Lap {}", n / 2),
            before: d.one(&s).filter(|_| n.is_multiple_of(2)),
        };
    };
    let c = columns(b, sheet);
    let Some((column, kind)) = d.one(&c).filter(|_| d.below(8) > 0) else {
        let kind = Kind::ALL[d.below(6)];
        let choices = if kind == Kind::Choice { vec!["új".into(), "kész".into()] } else { vec![] };
        return Change::AddColumn {
            sheet,
            name: format!("Oszlop {}", n / 2),
            kind,
            rules: Rules { choices, required: n.is_multiple_of(5), ..Rules::default() },
            before: d.one(&c).filter(|_| n.is_multiple_of(2)).map(|c| c.0),
        };
    };
    let rows: Vec<Id> = all(b, sheet).into_iter().map(|r| r.0).collect();
    let id = |v: Option<(Id, Kind)>| v.map(|v| v.0);
    match d.below(20) {
        0 => Change::RenameSheet { sheet, name: format!("Lap {}", d.below(n)) },
        1 => Change::MoveSheet { sheet, before: d.one(&s) },
        2 => Change::DeleteSheet { sheet },
        3 => Change::RenameColumn { column, name: format!(" Oszlop {} ", d.below(n)) },
        4 => Change::MoveColumn { column, before: id(d.one(&c)) },
        5 => Change::DeleteColumn { column },
        6 => Change::SetRules {
            column,
            rules: Rules { required: n.is_multiple_of(2), min: Some("0".into()), ..Rules::default() },
        },
        7 | 8 => {
            let many = d.below(4);
            Change::DeleteRows { sheet, rows: (0..many).filter_map(|_| d.one(&rows)).collect() }
        }
        9..13 => {
            let many = if d.below(20) == 0 { 300 } else { d.below(4) + 1 };
            let rows_new = (0..many)
                .map(|_| {
                    c.iter().filter(|(c, _)| c.0[15] % 2 == 0).map(|(c, k)| (*c, value(d, *k))).collect()
                })
                .collect();
            Change::AddRows { sheet, rows: rows_new, before: d.one(&rows).filter(|_| !n.is_multiple_of(3)) }
        }
        _ => {
            let many = if d.below(10) == 0 { rows.len() } else { d.below(6) + 1 };
            let cells = (0..many)
                .filter_map(|i| {
                    let (column, kind) = if i == 0 { (column, kind) } else { d.one(&c)? };
                    let value = (d.below(5) > 0).then(|| value(d, kind));
                    Some(Set { row: d.one(&rows)?, column, value })
                })
                .collect();
            Change::SetCells { sheet, cells }
        }
    }
}

#[test]
fn whatever_is_done_can_be_undone() {
    let runs: u64 = std::env::var("BOOK_RUNS").map_or(12, |r| r.parse().unwrap());
    let first: u64 = std::env::var("BOOK_SEED").map_or(1, |r| r.parse().unwrap());
    let (mut done, mut refused) = (0, 0);
    for seed in first..first + runs {
        println!("BOOK_SEED={seed} BOOK_RUNS=1");
        let dir = Folder::new(&format!("random-{seed}"));
        let mut b = Workbook::open(&dir.0).unwrap();
        let mut d = Dice(seed);
        let mut states = vec![seen(&mut b)];
        // One window stays open on each sheet, and has to show what a new one does.
        let mut open: BTreeMap<Id, u64> = BTreeMap::new();
        for n in 1..=80 {
            let c = any(&mut d, &mut b, n);
            let before = b.undoable();
            match b.change(&c) {
                Ok(_) => {
                    done += 1;
                    let now = seen(&mut b);
                    if b.undoable() == before {
                        assert_eq!(now, *states.last().unwrap(), "nothing to undo of {c:?}");
                        continue;
                    }
                    states.push(now);
                }
                Err(e) => {
                    refused += 1;
                    assert!(!matches!(e.code, "failed" | "database"), "{c:?}: {e}");
                    assert_eq!(seen(&mut b), *states.last().unwrap(), "refused, and yet changed: {c:?}");
                }
            }
            let there = sheets(&b);
            open.retain(|s, _| there.contains(s));
            for s in there {
                let v = *open.entry(s).or_insert_with(|| b.view(s).unwrap().0);
                let n = b.count(v).unwrap();
                assert_eq!(b.rows(v, 0, n).unwrap(), all(&mut b, s), "an open window after {c:?}");
            }
        }
        let steps = states.len() - 1;
        for want in states[..steps].iter().rev() {
            assert!(b.undo().unwrap());
            assert_eq!(seen(&mut b), *want);
        }
        assert!(!b.undo().unwrap(), "nothing is left to undo");
        for want in &states[1..] {
            assert!(b.redo().unwrap());
            assert_eq!(seen(&mut b), *want);
        }
        assert!(!b.redo().unwrap());
        drop(b);
        assert_eq!(seen(&mut Workbook::open(&dir.0).unwrap()), states[steps], "opened again");
    }
    println!("{runs} runs: {done} changes, {refused} refused");
}

#[test]
fn what_does_not_fit_is_told_cell_by_cell() {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let column = |b: &mut Workbook, name: &str, kind, rules| {
        b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap()[0]
    };
    let price = column(&mut b, "Ár", Kind::Number, Rules { min: Some("0".into()), ..Rules::default() });
    let name = column(&mut b, "Név", Kind::Text, Rules { required: true, ..Rules::default() });
    let row = |p: &str| BTreeMap::from([(price, p.to_string()), (name, "x".to_string())]);
    let rows = b.change(&Change::AddRows { sheet, rows: vec![row("1.50"), row("2")], before: None }).unwrap();
    let set = |row, column, value: Option<&str>| Set { row, column, value: value.map(Into::into) };
    let e = b
        .change(&Change::SetCells {
            sheet,
            cells: vec![
                set(rows[0], price, Some("3")),
                set(rows[1], price, Some("-1")),
                set(rows[0], name, None),
                set(rows[1], price, Some("sok")),
            ],
        })
        .unwrap_err();
    assert_eq!((e.code, &e.with["count"]), ("too_small", &json!(3)));
    assert_eq!(
        e.with["cells"][0],
        json!({"row": rows[1], "column": price, "code": "too_small", "with": {"kind": "number", "limit": "0"}})
    );
    assert_eq!(all(&mut b, sheet)[0].1, [Some("1.5".to_string()), Some("x".into())], "nothing of it is done");
    let e = b.change(&Change::AddSheet { name: " LAP ".into(), before: None }).unwrap_err();
    assert_eq!(e.code, "name_taken");
}

/// Rows put again and again into the same gap, which runs out of room.
#[test]
fn there_is_always_room_between_two_rows() {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let add = |b: &mut Workbook, n: usize, before| {
        b.change(&Change::AddRows { sheet, rows: vec![BTreeMap::new(); n], before }).unwrap()
    };
    let mut want = add(&mut b, 250, None);
    let (v, _) = b.view(sheet).unwrap();
    for i in 0..300 {
        // Above the one just put there, in the middle.
        let at = 120 + i % 3;
        let new = add(&mut b, 1 + i % 2, Some(want[at]));
        want.splice(at..at, new);
    }
    let ids = |r: Vec<(Id, Vec<Option<String>>)>| r.into_iter().map(|r| r.0).collect::<Vec<_>>();
    assert_eq!(ids(all(&mut b, sheet)), want);
    assert_eq!(ids(b.rows(v, 0, 10_000).unwrap()), want, "the open window too");
    while b.undo().unwrap() {}
    assert_eq!(sheets(&b), []);
}

/// As the window asks it: in JSON.
#[test]
fn it_is_asked_in_json() {
    // In a program of its own: the user's data is found by an environment.
    if std::env::var_os("NUCLEUS_WORKBOOK_DATA").is_none() {
        let dir = Folder::new("json");
        let me = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "it_is_asked_in_json", "--nocapture"])
            .env("NUCLEUS_WORKBOOK_DATA", dir.0.join("data"))
            .status();
        assert!(me.unwrap().success());
        return;
    }
    let r = Registry::new().unwrap();
    let ask = |q: Value| r.answer(&q).unwrap_or_else(|e| panic!("{q}: {e}"));
    let book = ask(json!({"do": "book.new"}));
    let change = |c: Value| ask(json!({"do": "book.change", "book": book, "change": c}))["new"].clone();
    let sheet = change(json!({"what": "add_sheet", "name": "Rendelések"}))[0].clone();
    let item =
        change(json!({"what": "add_column", "sheet": sheet, "name": "Tétel", "kind": "text"}))[0].clone();
    let item = item.as_str().unwrap();
    let rows = change(json!({"what": "add_rows", "sheet": sheet, "rows": [{item: "csavar"}, {}]}));
    let view = ask(json!({"do": "view.open", "book": book, "sheet": sheet}));
    assert_eq!(view["count"], 2);
    change(
        json!({"what": "set_cells", "sheet": sheet, "cells": [{"row": rows[1], "column": item, "value": "anya"}]}),
    );
    let seen = || ask(json!({"do": "view.rows", "book": book, "view": view["view"], "from": 0, "count": 50}));
    assert_eq!(seen(), json!({"all": 2, "count": 2, "rows": [[rows[0], "csavar"], [rows[1], "anya"]]}));
    assert_eq!(ask(json!({"do": "book.describe", "book": book}))["undo"], "set_cells");
    assert_eq!(ask(json!({"do": "book.undo", "book": book})), true);
    assert_eq!(seen()["rows"][1], json!([rows[1], null]));
    assert_eq!(r.answer(&json!({"do": "book.close", "book": book})).unwrap_err().code, "unsaved");
    ask(json!({"do": "book.close", "book": book, "lose": true}));
    let new = ask(json!({"do": "book.new", "sheet": "Lap 1"}));
    let d = ask(json!({"do": "book.describe", "book": new}));
    assert_eq!((&d["sheets"][0]["name"], &d["undo"]), (&json!("Lap 1"), &Value::Null));
    assert_eq!(d["file"]["unsaved"], false, "{d}");
    ask(json!({"do": "book.close", "book": new}));
    ask(json!({"do": "desk.set", "name": "a", "value": 1}));
    assert_eq!(ask(json!({"do": "desk.settings"})), json!({"a": 1}));
    ask(json!({"do": "desk.set", "name": "a", "value": null}));
    assert_eq!(ask(json!({"do": "desk.settings"})), json!({}));
    let e = r.answer(&json!({"do": "book.undo", "book": book})).unwrap_err();
    assert_eq!(e.code, "no_book");
}

#[test]
fn one_of_a_newer_program_is_left_alone() {
    let dir = Folder::new("newer");
    drop(Workbook::open(&dir.0).unwrap());
    let set = |v: &str| {
        let mut e = workbook_book::engine::Engine::open(&dir.0, None).unwrap();
        e.rows("UPDATE wb_meta SET value = $1 WHERE key = 'format'", &[v]).unwrap();
    };
    set("999");
    assert_eq!(Workbook::open(&dir.0).err().unwrap().code, "newer");
    set("1");
    assert!(Workbook::open(&dir.0).is_ok());
}
