// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What is written is read back the same, in every format.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Value, json};
use workbook_book::{Area, Change, Entry, Id, Kind, Language, Level, PROPERTIES, Rules, Workbook};
use workbook_exchange::{Export, Import, export, look, tables};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let f = std::env::temp_dir().join(format!("workbook-exchange-{}", Id::new().plain()));
        std::fs::create_dir(&f).unwrap();
        Self(f)
    }

    fn file(&self, name: &str, what: impl AsRef<[u8]>) -> PathBuf {
        std::fs::write(self.0.join(name), what).unwrap();
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn how(language: Language) -> Import {
    serde_json::from_value(json!({"language": language, "column": "Column"})).unwrap()
}

fn at(top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area { top, left, bottom, right }
}

/// A sheet with a column of every kind, and values that are easy to get wrong.
fn filled(b: &mut Workbook, name: &str) -> (Id, u64) {
    let s = b.change(&Change::AddSheet { name: name.into(), before: None }).unwrap()[0];
    let choices = Rules { choices: vec!["new".into(), "in work".into(), "done".into()], ..Rules::default() };
    for (name, kind, rules) in [
        ("Text; \"quoted\", or not", Kind::Text, Rules::default()),
        ("Szám", Kind::Number, Rules::default()),
        ("Day", Kind::Date, Rules::default()),
        ("Moment", Kind::Moment, Rules::default()),
        ("Paid", Kind::Truth, Rules::default()),
        ("State", Kind::Choice, choices),
    ] {
        b.change(&Change::AddColumn { sheet: s, name: name.into(), kind, rules, before: None }).unwrap();
    }
    let rows = [
        ["árvíztűrő 'tükör' \"fúró\"; a,b", "1234.5", "2026-12-30", "2026-12-30 14:05:09", "true", "new"],
        ["two\nlines", "-0.000001", "1900-03-01", "1999-12-31 23:59:59", "false", "in work"],
        ["007", "1000000", "2024-02-29", "2024-02-29 00:00:01", "true", "done"],
        ["=1+1", "0", "9999-12-31", "2000-01-01 12:00:00", "false", "new"],
        ["2026-12-30", "0.1", "1800-05-06", "1850-01-01 08:00:00", "true", "new"],
        [" around ", "99999.99", "2027-01-01", "2027-01-01 06:30:00", "true", "done"],
        ["_x000D_ <&> 😀", "12.125", "2027-01-02", "2027-01-02 00:00:00", "false", "done"],
    ];
    let (v, _) = b.view(s).unwrap();
    let mut cells: Vec<Vec<Option<String>>> =
        rows.iter().map(|r| r.iter().map(|v| Some(v.to_string())).collect()).collect();
    cells.insert(3, vec![None; 6]);
    cells[5][1] = None;
    b.enter(v, 0, 0, &cells, &Entry { language: Language::En, column: "C".into(), lenient: false }).unwrap();
    (s, v)
}

fn style(b: &mut Workbook, v: u64, a: Area, level: Level, what: &[(&str, &str)]) {
    let what = what.iter().map(|(k, v)| (k.to_string(), Some(v.to_string()))).collect::<BTreeMap<_, _>>();
    b.set_style(v, a, level, &what).unwrap();
}

/// All there is to see of a sheet.
fn seen(b: &mut Workbook, sheet: Id, l: Language) -> Value {
    let (v, count) = b.view(sheet).unwrap();
    let columns: Vec<Value> = b.columns(sheet).map(|c| json!([c.name, c.kind, c.rules.choices])).collect();
    let values: Vec<_> = b.rows(v, 0, count).unwrap();
    let ids: Vec<Id> = values.iter().map(|r| r.0).collect();
    let looks = b.looks(v, &ids).unwrap();
    let shown = b.shown(v, 0, count, l, usize::MAX, Some(&looks)).unwrap();
    let cells: Vec<Value> = values
        .iter()
        .zip(&shown)
        .enumerate()
        .map(|(i, ((_, r), (_, s)))| {
            let look = |j: usize| -> BTreeMap<&str, &str> {
                let style = &looks.each[looks.cells[i].as_ref().map_or(0, |l| l[j])];
                PROPERTIES
                    .iter()
                    // How a number is written shows in `shown`.
                    .filter(|p| !["decimals", "grouped", "unit", "dates"].contains(p))
                    .filter_map(|p| Some((*p, style.get(p)?)))
                    .filter(|(k, v)| !["false", "none", "middle"].contains(v) && (*k, *v) != ("size", "13"))
                    .collect()
            };
            r.iter().zip(s).enumerate().map(|(j, (v, s))| json!([v, s, look(j)])).collect()
        })
        .collect();
    let look = b.last_look(sheet);
    let at = |id: &Id| b.columns(sheet).position(|c| c.id == *id);
    let widths: Vec<_> = look.widths.iter().map(|(c, w)| (at(c), *w)).collect();
    let hidden: Vec<_> = look.hidden.iter().map(at).collect();
    json!({"columns": columns, "cells": cells, "frozen": look.frozen, "lines": look.lines.max(1),
           "widths": widths.into_iter().collect::<BTreeMap<_, _>>().into_iter().map(|(c, w)| json!([c, w])).collect::<Vec<_>>(), "hidden": hidden})
}

fn same(a: &Value, b: &Value) {
    if a == b {
        return;
    }
    let (x, y) = (serde_json::to_string_pretty(a).unwrap(), serde_json::to_string_pretty(b).unwrap());
    let first = x.lines().zip(y.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let part = |t: &str| t.lines().skip(first.saturating_sub(12)).take(20).collect::<Vec<_>>().join("\n");
    panic!("line {first}\nwas:\n{}\nis:\n{}", part(&x), part(&y));
}

#[test]
fn excel_and_every_look_come_back() {
    for l in [Language::Hu, Language::En] {
        let f = Folder::new();
        let mut b = Workbook::in_memory().unwrap();
        let (s, v) = filled(&mut b, "First: a/b");
        let (t, w) = filled(&mut b, "Second");
        let one = |r: usize, c: usize| at(r, c, r + 1, c + 1);
        // Each value of each property somewhere, at every level.
        style(&mut b, v, at(0, 0, 1, 1), Level::Book, &[("size", "14")]);
        style(&mut b, v, at(0, 0, 1, 1), Level::Sheet, &[("fill", "gray"), ("valign", "top")]);
        style(
            &mut b,
            v,
            at(0, 1, 1, 2),
            Level::Columns,
            &[("decimals", "2"), ("grouped", "true"), ("unit", "Ft")],
        );
        style(&mut b, v, at(0, 2, 1, 4), Level::Columns, &[("dates", "long"), ("color", "blue")]);
        style(&mut b, v, at(1, 0, 2, 1), Level::Rows, &[("bold", "true"), ("border_bottom", "double red")]);
        let mut r = 0;
        for (p, values) in [
            ("bold", &["true", "false"][..]),
            ("italic", &["true"]),
            ("underline", &["true"]),
            ("strike", &["true"]),
            ("wrap", &["true"]),
            ("locked", &["true"]),
            ("font", &["Georgia", "Times New Roman"]),
            ("size", &["6", "9", "11", "13", "20", "72"]),
            ("color", &["red", "green", "#123456", "#000000", "purple"]),
            ("fill", &["yellow", "#ffffff", "pink", "none", "#abcdef"]),
            ("align", &["left", "center", "right"]),
            ("valign", &["top", "middle", "bottom"]),
            ("border_top", &["thin", "medium", "thick teal", "dashed", "dotted #00ff00", "double"]),
            ("border_left", &["thin orange"]),
            ("border_right", &["none", "medium brown"]),
        ] {
            for value in values {
                style(&mut b, v, one(r % 8, r / 8), Level::Cells, &[(p, value)]);
                r += 1;
            }
        }
        for (i, n) in [
            ("0", "true", ""),
            ("15", "false", "%"),
            ("1", "true", "%"),
            ("3", "true", "€"),
            ("2", "false", "$"),
            ("0", "true", "db"),
        ]
        .iter()
        .enumerate()
        {
            style(&mut b, w, one(i, 1), Level::Cells, &[("decimals", n.0), ("grouped", n.1), ("unit", n.2)]);
        }
        style(&mut b, w, one(6, 1), Level::Cells, &[("grouped", "true")]);
        for (i, n) in ["numeric", "long", "weekday"].iter().enumerate() {
            style(&mut b, w, at(i, 2, i + 1, 4), Level::Cells, &[("dates", n)]);
        }
        style(&mut b, w, one(5, 2), Level::Cells, &[("dates", "month")]);
        style(&mut b, w, one(0, 0), Level::Cells, &[("indent", "3"), ("align", "left")]);
        let hidden = b.columns(t).nth(4).unwrap().id;
        let wide = b.columns(t).next().unwrap().id;
        let kept = json!({"frozen": 1, "lines": 3, "hidden": [hidden], "widths": {wide.to_string(): 233.0}});
        b.look(w, serde_json::from_value(kept).unwrap(), l).unwrap();
        b.keep_look(w).unwrap();

        let file = f.0.join("one.xlsx");
        let done = export(&mut b, &Export::Excel { sheets: None, language: l }, &file).unwrap();
        assert_eq!(done, json!({"rows": 16, "notes": {}}));
        let mut n = Workbook::in_memory().unwrap();
        let ids = n.bring(tables(&file, &how(l)).unwrap()).unwrap();
        assert_eq!(n.sheets().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["First a b", "Second"]);
        for (old, new) in [(s, ids[0]), (t, ids[1])] {
            let (mut was, is) = (seen(&mut b, old, l), seen(&mut n, new, l));
            // Excel's width of a column goes without saying in ours.
            let usual = |c: &Value| if c[1] == "number" { 110.0 } else { 150.0 };
            let widths: Vec<Value> = was["columns"]
                .as_array()
                .unwrap()
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let own = was["widths"].as_array().unwrap().iter().find(|w| w[0] == i);
                    json!([i, own.map_or(usual(c), |w| w[1].as_f64().unwrap())])
                })
                .collect();
            was["widths"] = json!(widths);
            // Of texts, `[""]` is how no list is told.
            same(&was, &is);
        }
        // One step to undo, and nothing is left of it.
        assert!(n.undo().unwrap());
        assert_eq!(n.sheets().count(), 0);
        n.redo().unwrap();
        assert_eq!(n.sheets().count(), 2);
    }
}

#[test]
fn csv_json_and_sql_come_back() {
    for l in [Language::Hu, Language::En] {
        let f = Folder::new();
        let mut b = Workbook::in_memory().unwrap();
        let (s, v) = filled(&mut b, "One");
        let was = seen(&mut b, s, l);
        for (separator, name) in [(';', "a.csv"), (',', "b.csv"), ('\t', "c.tsv")] {
            let file = f.0.join(name);
            let what = Export::Csv { view: v, all: true, separator, language: l };
            export(&mut b, &what, &file).unwrap();
            let mut n = Workbook::in_memory().unwrap();
            let id = n.bring(tables(&file, &how(l)).unwrap()).unwrap()[0];
            let mut is = seen(&mut n, id, l);
            // CSV knows no lists, and an empty row of it is a row.
            is["columns"][5] = was["columns"][5].clone();
            same(&was, &is);
        }
        let file = f.0.join("a.json");
        export(&mut b, &Export::Json { view: v, all: true }, &file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let read: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(read[0]["Szám"], json!(1234.5));
        assert_eq!(read[0]["Paid"], json!(true));
        let mut n = Workbook::in_memory().unwrap();
        let id = n.bring(tables(&file, &how(l)).unwrap()).unwrap()[0];
        let mut is = seen(&mut n, id, l);
        is["columns"][5] = was["columns"][5].clone();
        same(&was, &is);

        // The database itself reads the SQL.
        let file = f.0.join("a.sql");
        export(&mut b, &Export::Sql { view: v, all: true }, &file).unwrap();
        let mut e = workbook_book::engine::Engine::in_memory().unwrap();
        for one in std::fs::read_to_string(&file).unwrap().split(";\n").filter(|s| !s.trim().is_empty()) {
            e.rows(one, &[]).unwrap();
        }
        let all = e
            .rows("SELECT count(*)::text, sum(\"Szám\")::text, min(\"Day\")::text FROM \"One\"", &[])
            .unwrap();
        assert_eq!(all[0], [Some("8".into()), Some("1101246.614999".into()), Some("1800-05-06".into())]);
    }
}

#[test]
fn a_filtered_sheet_is_written_as_seen() {
    let f = Folder::new();
    let mut b = Workbook::in_memory().unwrap();
    let (s, v) = filled(&mut b, "One");
    let c: Vec<Id> = b.columns(s).map(|c| c.id).collect();
    let hidden: Vec<Id> =
        c.iter().enumerate().filter(|(i, _)| ![1, 5].contains(i)).map(|(_, c)| *c).collect();
    let seen = json!({"sort": [{"column": c[1], "down": true}], "hidden": hidden,
                      "filters": [{"column": c[5], "is": "one_of", "values": ["done"]}]});
    b.look(v, serde_json::from_value(seen).unwrap(), Language::En).unwrap();
    let file = f.0.join("a.csv");
    let what = |all| Export::Csv { view: v, all, separator: ',', language: Language::En };
    export(&mut b, &what(false), &file).unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "\u{feff}Szám,State\r\n1000000,done\r\n99999.99,done\r\n12.125,done\r\n"
    );
    assert_eq!(export(&mut b, &what(true), &file).unwrap()["rows"], 8);
    // What cannot be written leaves the old file, and nothing beside it.
    let bad = export(&mut b, &Export::Json { view: 99, all: false }, &file).unwrap_err();
    assert_eq!(bad.code, "no_view");
    assert_eq!(std::fs::read_dir(&f.0).unwrap().count(), 1);
}

#[test]
fn what_is_found_can_be_chosen_otherwise() {
    let f = Folder::new();
    let file = f.file("a.csv", "Report of the year\n\nCode;Amount;Note\n007;1,5;x\n008;2;y\n;;\n");
    let mut h = how(Language::En);
    let is = look(&file, &h).unwrap();
    let s = &is["sheets"][0];
    assert_eq!((&s["names"], &s["rows"], &is["csv"]["written"]), (&json!(1), &json!(2), &json!("hu")));
    assert_eq!(s["columns"][0], json!({"at": 0, "name": "Code", "kind": "text", "fits": ["text", "number"]}));
    assert_eq!(s["columns"][1]["kind"], "number");
    h.sheets = serde_json::from_value(json!({"0": {"kinds": {"0": "number", "2": "date"}}})).unwrap();
    let t = &tables(&file, &h).unwrap()[0];
    assert_eq!(
        t.rows[0],
        [Some("7".into()), Some("1.5".into()), Some("x".into())],
        "what does not fit is not chosen"
    );
    h.sheets = serde_json::from_value(json!({"0": {"names": null}})).unwrap();
    let t = &tables(&file, &h).unwrap()[0];
    assert_eq!((t.rows.len(), &t.columns[0].name[..]), (4, "Column 1"));
    h.sheets = serde_json::from_value(json!({"0": {"leave": true}})).unwrap();
    assert!(tables(&file, &h).unwrap().is_empty());
}

#[test]
fn what_is_no_excel_file_is_said() {
    let f = Folder::new();
    for (name, what, code) in [
        ("a.xlsx", &b"no zip"[..], "not_excel"),
        ("b.xlsx", b"", "not_excel"),
        ("c.xls", b"old", "old_excel"),
        ("d.json", b"{\"a\": [", "not_json"),
    ] {
        assert_eq!(look(&f.file(name, what), &how(Language::En)).unwrap_err().code, code, "{name}");
    }
    assert_eq!(look(&f.0.join("none.csv"), &how(Language::En)).unwrap_err().code, "not_found");
    // Damaged anywhere it is an error or another content, but nothing worse.
    let mut b = Workbook::in_memory().unwrap();
    filled(&mut b, "One");
    let file = f.0.join("e.xlsx");
    export(&mut b, &Export::Excel { sheets: None, language: Language::En }, &file).unwrap();
    let whole = std::fs::read(&file).unwrap();
    for i in 0..300 {
        let mut bytes = whole.clone();
        let at = i * bytes.len() / 300;
        bytes[at] ^= 0x55;
        let _ = tables(&f.file("f.xlsx", &bytes), &how(Language::En));
        let _ = tables(&f.file("g.xlsx", &whole[..at]), &how(Language::En));
    }
}

#[test]
fn a_summary_is_written_as_its_numbers() {
    let f = Folder::new();
    let mut b = Workbook::in_memory().unwrap();
    let (s, v) = filled(&mut b, "One");
    let c: Vec<Id> = b.columns(s).map(|c| c.id).collect();
    let mut shape = b.likely(s, &[c[5], c[1]], vec![]).unwrap();
    shape.ask.across = Some(serde_json::from_value(json!({"column": c[4]})).unwrap());
    let sum = b.change(&Change::AddSummary { name: "Sums".into(), shape, before: None }).unwrap()[0];
    let file = f.0.join("sums.xlsx");
    let what = Export::Excel { sheets: Some(vec![sum]), language: Language::En };
    export(&mut b, &what, &file).unwrap();
    let mut n = Workbook::in_memory().unwrap();
    let id = n.bring(tables(&file, &how(Language::En)).unwrap()).unwrap()[0];
    let names: Vec<String> = n.columns(id).map(|c| c.name.clone()).collect();
    assert_eq!((&names[0][..], names.len()), ("State", 5));
    let (w, count) = n.view(id).unwrap();
    let total: f64 =
        b.rows(v, 0, 100).unwrap().iter().filter_map(|(_, r)| r[1].as_ref()?.parse::<f64>().ok()).sum();
    let last = n.rows(w, count - 1, 1).unwrap().remove(0).1;
    assert_eq!(last[0].as_deref(), Some("Total"));
    let is: f64 = last[4].as_ref().unwrap().parse().unwrap();
    assert!((is - total).abs() < 1e-6, "{is} is not {total}");
    // One whose sheet is gone stops nothing.
    b.change(&Change::DeleteSheet { sheet: s }).unwrap();
    export(&mut b, &Export::Excel { sheets: None, language: Language::En }, &file).unwrap();
}

/// Cells of a calculation sheet are where they were, each as what it is.
#[test]
fn a_calculation_sheet_goes_out_with_its_merged_cells() {
    let f = Folder::new();
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddCalculation { name: "Sums".into(), before: None }).unwrap()[0];
    let v = b.view(sheet).unwrap().0;
    let e = Entry { language: Language::En, column: "C".into(), lenient: false };
    b.paste(v, at(0, 0, 1, 1), "Title\t\n1.5\t2026-12-31\nTRUE\t'007", &e).unwrap();
    b.enter_formula(v, (3, 0), "=A2*2", &e, None, false).unwrap();
    b.merge(v, at(0, 0, 1, 2), false, false).unwrap();
    style(&mut b, v, at(0, 0, 1, 1), Level::Cells, &[("bold", "true")]);
    let read = |to: &Export, name: &str, b: &mut Workbook| {
        let file = f.0.join(name);
        export(b, to, &file).unwrap();
        std::fs::read(&file).unwrap()
    };
    let csv = Export::Csv { view: v, all: true, separator: ',', language: Language::En };
    let csv = String::from_utf8(read(&csv, "a.csv", &mut b)).unwrap();
    let rows: Vec<&str> = csv.lines().map(|l| l.trim_end_matches(',')).collect();
    assert_eq!(rows, ["\u{feff}Title", "1.5,2026-12-31", "TRUE,007", "3"]);
    let all = read(&Export::Json { view: v, all: true }, "a.json", &mut b);
    let all: Value = serde_json::from_slice(&all).unwrap();
    assert_eq!([&all[1]["A"], &all[2]["A"], &all[2]["B"]], [&json!(1.5), &json!(true), &json!("007")]);
    read(&Export::Excel { sheets: None, language: Language::En }, "a.xlsx", &mut b);
    let mut n = Workbook::in_memory().unwrap();
    // What it left out of merged cells is told, so they were there.
    let given = tables(&f.0.join("a.xlsx"), &how(Language::En)).unwrap();
    let new = n.bring(given).unwrap()[0];
    let (v, count) = n.view(new).unwrap();
    let shown = n.shown(v, 0, count, Language::En, 99, None).unwrap();
    let text = format!("{:?} {shown:?}", n.columns(new).map(|c| &c.name).collect::<Vec<_>>());
    for part in ["Title", "1.5", "2026-12-31", "007", "\"3\""] {
        assert!(text.contains(part), "{part}: {text}");
    }
}
