// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Rows gathered into groups: every number against one computed here.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use workbook_book::{Change, Id, Kind, Language, Look, Measure, Rules, Summary, Workbook};

const EN: Language = Language::En;

struct Sale {
    city: Option<&'static str>,
    day: Option<String>,
    price: Option<i64>,
    pieces: i64,
}

/// The same each time.
struct Dice(u64);

impl Dice {
    fn of(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

fn sales(n: usize) -> Vec<Sale> {
    let mut d = Dice(7);
    (0..n)
        .map(|_| Sale {
            city: [Some("Pécs"), Some("Győr"), Some("Eger"), Some("érd"), None][d.of(5) as usize],
            day: (d.of(20) > 0)
                .then(|| format!("{}-{:02}-{:02}", 2024 + d.of(3), d.of(12) + 1, d.of(28) + 1)),
            price: (d.of(9) > 0).then(|| d.of(1000) as i64 - 200),
            pieces: d.of(20) as i64,
        })
        .collect()
}

fn book(all: &[Sale]) -> (Workbook, Id, Vec<Id>) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Sales".into(), before: None }).unwrap()[0];
    let mut ids = vec![];
    for (name, kind) in
        [("City", Kind::Text), ("Day", Kind::Date), ("Price", Kind::Number), ("Pieces", Kind::Number)]
    {
        let c = Change::AddColumn { sheet, name: name.into(), kind, rules: Rules::default(), before: None };
        ids.extend(b.change(&c).unwrap());
    }
    let rows = all.iter().map(|s| {
        let cells = [
            s.city.map(String::from),
            s.day.clone(),
            s.price.map(|p| p.to_string()),
            Some(s.pieces.to_string()),
        ];
        ids.iter().copied().zip(cells).filter_map(|(id, v)| Some((id, v?))).collect::<BTreeMap<_, _>>()
    });
    b.change(&Change::AddRows { sheet, rows: rows.collect(), before: None }).unwrap();
    (b, sheet, ids)
}

fn ask(b: &mut Workbook, sheet: Id, s: Value) -> Value {
    let s: Summary = serde_json::from_value(s).unwrap();
    b.summarise(sheet, &s).unwrap().answer(usize::MAX).unwrap()
}

fn key(v: &Value) -> Option<String> {
    v["key"].as_str().map(String::from)
}

#[test]
fn every_number_is_that_computed_directly() {
    let all = sales(3000);
    let (mut b, sheet, c) = book(&all);
    let v = ask(
        &mut b,
        sheet,
        json!({"rows": [{"column": c[0]}], "across": {"column": c[1], "by": "quarter"},
               "values": ["rows", {"of": {"by": "sum", "column": c[2]}}, {"of": {"by": "max", "column": c[2]}}]}),
    );
    let quarter = |s: &Sale| {
        s.day.as_ref().map(|d| {
            let m: u32 = d[5..7].parse().unwrap();
            format!("{}-{:02}-01", &d[..4], (m - 1) / 3 * 3 + 1)
        })
    };
    let numbers = |of: &dyn Fn(&&Sale) -> bool| -> Vec<Value> {
        let some: Vec<&Sale> = all.iter().filter(of).collect();
        let prices: Vec<i64> = some.iter().filter_map(|s| s.price).collect();
        let text = |v: Option<i64>| json!(v.map(|v| v.to_string()));
        let sum = (!prices.is_empty()).then(|| prices.iter().sum());
        vec![text(Some(some.len() as i64)), text(sum), text(prices.iter().max().copied())]
    };
    let values = |cell: &Value| -> Vec<Value> {
        cell.as_array().unwrap().iter().map(|m| m["value"].clone()).collect()
    };
    let across: Vec<_> = v["across"].as_array().unwrap().iter().map(key).collect();
    let there: BTreeSet<_> = all.iter().filter_map(quarter).collect();
    assert_eq!(across, there.into_iter().map(Some).chain([None]).collect::<Vec<_>>());
    let lines = v["lines"].as_array().unwrap();
    // By the alphabet, the empty one last.
    let cities: Vec<_> = lines.iter().map(|l| key(&l["keys"][0])).collect();
    assert_eq!(
        cities,
        ["Eger", "érd", "Győr", "Pécs"]
            .map(|c| Some(c.to_string()))
            .into_iter()
            .chain([None])
            .collect::<Vec<_>>()
    );
    let mut checked = 0;
    for l in lines.iter().map(Some).chain([None]) {
        let in_line = |s: &Sale| l.is_none_or(|l| key(&l["keys"][0]).as_deref() == s.city);
        let cells = l.map_or(&v["total"], |l| &l["cells"]).as_array().unwrap();
        assert_eq!(cells.len(), across.len() + 1);
        for (cell, a) in cells.iter().zip(across.iter().map(Some).chain([None])) {
            let wanted = numbers(&|s| in_line(s) && a.is_none_or(|a| *a == quarter(s)));
            if cell[0].is_null() {
                assert_eq!(wanted[0], "0");
                continue;
            }
            assert_eq!(values(cell), wanted);
            checked += 1;
        }
    }
    assert!(checked > 60, "{checked}");
}

#[test]
fn the_rows_of_a_group_are_found_by_its_filter() {
    let all = sales(800);
    let (mut b, sheet, c) = book(&all);
    let view = b.view(sheet).unwrap().0;
    for by in ["year", "quarter", "month", "week"] {
        let rows = json!([{"column": c[1], "by": by}]);
        let v = ask(&mut b, sheet, json!({"rows": rows, "values": ["rows"]}));
        for l in v["lines"].as_array().unwrap() {
            let look = json!({"filters": [l["keys"][0]["filter"]]});
            let n = b.look(view, serde_json::from_value::<Look>(look).unwrap(), EN).unwrap();
            assert_eq!(l["cells"][0][0]["value"], n.to_string(), "{by} {l}");
        }
        // What passes a filter only, and by a number.
        let filter = &v["lines"][0]["keys"][0]["filter"];
        let v = ask(
            &mut b,
            sheet,
            json!({"rows": [{"column": c[0]}], "values": ["rows"], "filters": [filter],
                   "order": {"value": 0, "down": true}}),
        );
        let n: Vec<i64> = v["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["cells"][0][0]["value"].as_str().unwrap().parse().unwrap())
            .collect();
        assert!(n.is_sorted_by(|a, b| a >= b), "{n:?}");
        assert_eq!(v["total"][0][0]["value"], n.iter().sum::<i64>().to_string());
    }
}

#[test]
fn formulas_groups_of_nothing_and_what_cannot_be() {
    let (mut b, sheet, c) = book(&sales(50));
    let v = ask(&mut b, sheet, json!({"values": ["rows"]}));
    assert_eq!((v["count"].as_u64(), v["total"][0][0]["value"].as_str()), (Some(0), Some("50")));
    let known = b.known_columns(sheet);
    let f = workbook_book::formula::accept(
        "SUM(Price * Pieces) / SUM(Pieces)",
        EN,
        workbook_book::formula::Place::Summary,
        None,
        &known,
    );
    let f = Measure::Formula(f.unwrap().stored);
    let v = ask(&mut b, sheet, json!({"rows": [{"column": c[0]}], "values": [f]}));
    assert_eq!(v["values"][0]["name"], "SUM(Price * Pieces) / SUM(Pieces)");
    let no = |b: &mut Workbook, s: Value| {
        b.summarise(sheet, &serde_json::from_value(s).unwrap()).err().unwrap().code
    };
    assert_eq!(no(&mut b, json!({"values": []})), "no_values_asked");
    assert_eq!(
        no(&mut b, json!({"rows": [{"column": c[0], "by": "year"}], "values": ["rows"]})),
        "not_a_date"
    );
    b.change(&Change::DeleteColumn { column: c[0] }).unwrap();
    assert_eq!(no(&mut b, json!({"rows": [{"column": c[0]}], "values": ["rows"]})), "no_column");
    let v = ask(
        &mut b,
        sheet,
        json!({"rows": [{"column": c[1]}], "across": {"column": c[2]}, "values": ["rows"]}),
    );
    assert_eq!(v["total"].as_array().unwrap().last().unwrap()[0]["value"], "50");
}

#[test]
fn a_summary_is_a_sheet_of_the_workbook() {
    let (mut b, sheet, c) = book(&sales(300));
    let view = b.view(sheet).unwrap().0;
    // By the dates over three years, and the price summed.
    let shape = b.likely(sheet, &[c[1], c[2]], vec![]).unwrap();
    assert_eq!(
        json!(shape),
        json!({"of": sheet, "ask": {"rows": [{"column": c[1], "by": "month"}], "values": [{"of": {"by": "sum", "column": c[2]}}]},
               "chart": {"kind": "lines", "value": 0}})
    );
    let names = b.likely(sheet, &[c[0]], vec![]).unwrap();
    assert_eq!((names.ask.values.clone(), names.ask.order.is_some()), (vec![Measure::Rows], true));
    let new = b.change(&Change::AddSummary { name: "By month".into(), shape, before: None }).unwrap()[0];
    let before = b.describe();
    b.change(&Change::SetSummary { sheet: new, shape: names.clone() }).unwrap();
    assert_eq!(b.shape(new), Some(&names));
    b.undo().unwrap();
    assert_eq!(b.describe()["sheets"], before["sheets"]);
    b.undo().unwrap();
    assert!(b.shape(new).is_none() && b.sheets().count() == 1);
    b.redo().unwrap();
    // One of a summary cannot be, nor one of a sheet that is gone.
    let v = b.view(new).unwrap().0;
    assert_eq!(b.likely(new, &[], vec![]).unwrap_err().code, "is_a_summary");
    b.close_view(v);
    b.close_view(view);
    b.change(&Change::DeleteSheet { sheet }).unwrap();
    let shape = b.shape(new).unwrap().clone();
    assert_eq!(b.summarise(shape.of, &shape.ask).err().unwrap().code, "no_sheet");
}

/// `cargo test --release --test summary -- --ignored --nocapture`
#[test]
#[ignore = "measures"]
fn how_long_many_rows_take() {
    let all = sales(500_000);
    let (mut b, sheet, c) = book(&all);
    for pointed in [&[c[0]][..], &[c[1], c[2]], &[c[2]]] {
        let shape = b.likely(sheet, pointed, vec![]).unwrap();
        let from = std::time::Instant::now();
        let told = b.summarise(sheet, &shape.ask).unwrap().answer(5000).unwrap();
        println!("{} groups of {} rows: {:?}", told["count"], all.len(), from.elapsed());
    }
}
