// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Calculation sheets: their formulas give what those of data sheets do, and
//! name the same cells wherever these are moved.

use std::collections::BTreeMap;

use workbook_book::desk::Desk;
use workbook_book::{Area, Change, Entry, Id, Kind, Language, Rules, Set, Workbook};

use Language::{En, Hu};

struct Free {
    b: Workbook,
    sheet: Id,
    view: u64,
}

fn how(language: Language) -> Entry {
    Entry { language, column: "C".into(), lenient: false }
}

fn area(top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area { top, left, bottom, right }
}

impl Free {
    fn new() -> Self {
        let mut b = Workbook::in_memory().unwrap();
        let sheet = b.change(&Change::AddCalculation { name: "Sums".into(), before: None }).unwrap()[0];
        let view = b.view(sheet).unwrap().0;
        Self { b, sheet, view }
    }

    /// From `B3` its row and column.
    fn at(name: &str) -> (usize, usize) {
        let n = name.find(|c: char| c.is_ascii_digit()).unwrap();
        let column = name[..n].bytes().fold(0, |a, b| a * 26 + usize::from(b - b'A') + 1) - 1;
        (name[n..].parse::<usize>().unwrap() - 1, column)
    }

    fn put(&mut self, name: &str, text: &str) {
        self.try_put(name, text).unwrap_or_else(|f| panic!("{name} {text}: {f:?}"));
    }

    fn try_put(&mut self, name: &str, text: &str) -> Result<(), workbook_book::Fault> {
        let at = Self::at(name);
        if text.starts_with('=') {
            self.b.enter_formula(self.view, at, text, &how(En), None, false).map(drop)
        } else {
            let text = (!text.is_empty()).then(|| text.to_string());
            self.b.enter(self.view, at.0, at.1, &[vec![text]], &how(En))
        }
    }

    /// As it is shown, or why there is nothing.
    fn get(&mut self, name: &str) -> String {
        let (r, c) = Self::at(name);
        let rows = self.b.shown(self.view, r, 1, En, 1000, None).unwrap();
        let Some((id, row)) = rows.first() else { return String::new() };
        let why = self.b.reasons(self.view, &[*id]).unwrap();
        match why.into_iter().find(|w| w.1 == c) {
            Some(w) => format!("!{}", w.2),
            None => row.get(c).cloned().flatten().unwrap_or_default(),
        }
    }

    fn formula(&mut self, name: &str) -> String {
        let (r, c) = Self::at(name);
        let ids = self.b.ids(self.view, r, r + 1).unwrap();
        let all = self.b.own_cells(self.view, &ids).unwrap();
        all.into_iter().find(|o| o.1 == c).and_then(|o| o.2).unwrap_or_default()
    }
}

#[test]
fn free_cells_hold_anything_and_are_computed() {
    let mut f = Free::new();
    for (at, v) in [
        ("A1", "Rent"),
        ("B1", "1,200.50"),
        ("A2", "Food"),
        ("B2", "300"),
        ("C1", "2026-12-31"),
        ("C2", "'007"),
    ] {
        f.put(at, v);
    }
    f.put("B4", "=SUM(B1:B2)");
    f.put("B5", "=B4*27%");
    f.put("D1", "=C1+1");
    f.put("D2", "=C2&A1");
    f.put("D3", "=B9+1");
    f.put("D4", "=A1*2");
    f.put("D5", "=SUM(A1:B2)");
    f.put("D6", "=IF(B2>100, \"much\", \"little\")");
    f.put("D7", "=2*350");
    for (at, is) in [
        ("B1", "1200.5"),
        ("C2", "007"),
        ("B4", "1500.5"),
        ("B5", "405.135"),
        ("D1", "2027-01-01"),
        ("D2", "007Rent"),
        ("D3", "!empty"),
        ("D4", "!other_type"),
        ("D5", "1500.5"),
        ("D6", "much"),
        ("D7", "700"),
    ] {
        assert_eq!(f.get(at), is, "{at}");
    }
    f.put("B2", "10");
    assert_eq!((f.get("B4").as_str(), f.get("D6").as_str()), ("1210.5", "little"));
    assert_eq!(f.formula("B4"), "=SUM(B1:B2)");
    // In the other language, too.
    f.b.speak(Hu);
    assert_eq!(f.formula("B5"), "=B4 * 27%");
    assert_eq!(f.formula("D6"), "=HA(B2 > 100; \"much\"; \"little\")");
    f.b.speak(En);
    f.b.undo().unwrap();
    assert_eq!(f.get("B4"), "1500.5");
    // What would need itself is refused, however long the way.
    f.put("F1", "=F2+1");
    f.put("F2", "=F3+1");
    let e = f.try_put("F3", "=SUM(F1:F1)").unwrap_err();
    assert_eq!(e.code, "circle");
    assert_eq!(f.try_put("F1", "=F1").unwrap_err().code, "circle");
    assert_eq!(f.formula("F3"), "");
    // A value typed over a formula takes it away.
    f.put("B4", "1");
    assert_eq!((f.formula("B4").as_str(), f.get("B5").as_str()), ("", "0.27"));
}

#[test]
fn formulas_go_on_naming_the_same_cells() {
    let mut f = Free::new();
    for i in 1..=5 {
        f.put(&format!("A{i}"), &i.to_string());
    }
    f.put("C1", "=SUM(A1:A5)");
    f.put("C2", "=$A$2*10");
    f.put("C7", "=A5");
    // A row between them, and one before.
    f.b.insert_rows(f.view, 2, 1).unwrap();
    assert_eq!(f.formula("C1"), "=SUM(A1:A6)");
    f.put("A3", "100");
    assert_eq!(f.get("C1"), "115");
    f.b.insert_rows(f.view, 0, 1).unwrap();
    assert_eq!((f.formula("C2").as_str(), f.formula("C3").as_str()), ("=SUM(A2:A7)", "=$A$3 * 10"));
    // The ends of a range go: it ends at the next. One cell alone is gone.
    f.b.delete_rows(f.view, 6, 7).unwrap();
    assert_eq!((f.formula("C2").as_str(), f.get("C2").as_str()), ("=SUM(A2:A6)", "110"));
    assert_eq!(f.get("C8"), "!no_cell");
    f.b.undo().unwrap();
    assert_eq!((f.formula("C2").as_str(), f.get("C2").as_str()), ("=SUM(A2:A7)", "115"));
    assert_eq!((f.formula("C9").as_str(), f.get("C9").as_str()), ("=A7", "5"));
    // A column before them.
    let a = f.b.columns_seen(f.view).unwrap()[0].id;
    let z = f.b.columns_seen(f.view).unwrap()[25].id;
    f.b.change(&Change::MoveColumn { column: z, before: Some(a) }).unwrap();
    assert_eq!((f.formula("D2").as_str(), f.get("D2").as_str()), ("=SUM(B2:B7)", "115"));
}

#[test]
fn repeated_and_filled_formulas_name_their_neighbours() {
    let mut f = Free::new();
    f.b.paste(f.view, area(0, 0, 1, 1), "1\t2\n3\t4\n5\t6", &how(En)).unwrap();
    f.put("C1", "=A1*B1+$A$1");
    f.b.fill(f.view, area(0, 2, 1, 3), area(0, 2, 3, 3), &how(En)).unwrap();
    assert_eq!([f.get("C1"), f.get("C2"), f.get("C3")], ["3", "13", "31"]);
    assert_eq!(f.formula("C3"), "=A3 * B3 + $A$1");
    f.b.repeat(f.view, area(0, 0, 3, 3), area(4, 3, 5, 4)).unwrap();
    assert_eq!((f.formula("F7").as_str(), f.get("F7").as_str()), ("=D7 * E7 + $A$1", "31"));
    // Numbers in even steps go on, downwards and to the right.
    f.b.fill(f.view, area(0, 0, 3, 1), area(0, 0, 5, 1), &how(En)).unwrap();
    f.b.fill(f.view, area(1, 0, 2, 2), area(1, 0, 2, 2), &how(En)).unwrap();
    assert_eq!([f.get("A4"), f.get("A5")], ["7", "9"]);
    // Above the first row there is nothing to name.
    f.b.repeat(f.view, area(1, 2, 2, 3), area(0, 8, 1, 9)).unwrap();
    assert_eq!(f.formula("I1"), "=G1 * H1 + $A$1");
    f.b.repeat(f.view, area(1, 2, 2, 3), area(0, 1, 1, 2)).unwrap();
    assert_eq!(f.get("B1"), "!no_cell");
}

#[test]
fn it_reads_data_sheets_and_follows_them() {
    let mut f = Free::new();
    let data = f.b.change(&Change::AddSheet { name: "Orders".into(), before: None }).unwrap()[0];
    let add = |b: &mut Workbook, name: &str, kind| {
        let rules = Rules::default();
        b.change(&Change::AddColumn { sheet: data, name: name.into(), kind, rules, before: None }).unwrap()[0]
    };
    let (who, total) = (add(&mut f.b, "Customer", Kind::Text), add(&mut f.b, "Total", Kind::Number));
    let row = |w: &str, t: &str| BTreeMap::from([(who, w.to_string()), (total, t.to_string())]);
    let rows = vec![row("Anna", "100"), row("Béla", "50"), row("Anna", "20")];
    let ids = f.b.change(&Change::AddRows { sheet: data, rows, before: None }).unwrap();
    f.put("A1", "Anna");
    f.put("B1", "=SUM(Orders[Total])*27%");
    f.put("B2", "=SUMIF(Orders[Customer], A1, Orders[Total])");
    f.put("B3", "=B2/2");
    assert_eq!([f.get("B1"), f.get("B2"), f.get("B3")], ["45.9", "120", "60"]);
    let cells = vec![Set { row: ids[0], column: total, value: Some("200".into()) }];
    f.b.change(&Change::SetCells { sheet: data, cells }).unwrap();
    assert_eq!([f.get("B1"), f.get("B2"), f.get("B3")], ["72.9", "220", "110"]);
    f.b.undo().unwrap();
    assert_eq!(f.get("B3"), "60");
    // On a data sheet cells have no names.
    let text = Some("=B3*2".to_string());
    let column = add(&mut f.b, "Twice", Kind::Number);
    let e = f.b.change(&Change::SetFormula { column, text, language: En }).unwrap_err();
    assert_eq!(e.code, "no_cells_here");
}

/// The same numbers in a row of a data sheet and in cells: every formula
/// gives the same, value or reason.
#[test]
fn a_formula_gives_the_same_on_both_kinds_of_sheet() {
    let mut f = Free::new();
    let data = f.b.change(&Change::AddSheet { name: "Data".into(), before: None }).unwrap()[0];
    let columns = [
        ("One", Kind::Number, "2.5"),
        ("Two", Kind::Number, "-7"),
        ("None", Kind::Number, ""),
        ("Word", Kind::Text, "Árvíz 12"),
        ("Day", Kind::Date, "2026-12-31"),
        ("Is", Kind::Truth, "true"),
    ];
    let mut ids = vec![];
    for (name, kind, _) in columns {
        let add =
            Change::AddColumn { sheet: data, name: name.into(), kind, rules: Rules::default(), before: None };
        ids.push(f.b.change(&add).unwrap()[0]);
    }
    let row = ids.iter().zip(&columns).filter(|(_, c)| !c.2.is_empty()).map(|(i, c)| (*i, c.2.to_string()));
    f.b.change(&Change::AddRows { sheet: data, rows: vec![row.collect()], before: None }).unwrap();
    for ((_, _, v), at) in columns.iter().zip(["A1", "B1", "C1", "D1", "E1", "F1"]) {
        f.put(at, v);
    }
    let numbers =
        ["One", "Two", "None", "0.1", "3", "(One+0.2)", "LEN(Word)", "DAYS(Day,DATE(2026,1,1))", "ABS(Two)"];
    let mut all = vec![];
    for a in numbers {
        for b in ["One", "Two", "None", "3", "0"] {
            for op in ["+", "-", "*", "/", "^", "=", "<", ">=", "&"] {
                all.push(format!("={a}{op}{b}"));
            }
            for g in ["ROUND", "MOD", "MAX", "SUM", "AVERAGE", "IFERROR", "POWER", "MEDIAN"] {
                all.push(format!("={g}({a},{b})"));
            }
        }
        all.push(format!("=IF({a}>2,UPPER(Word),Day&\"\")"));
        all.push(format!("=Day+{a}"));
        all.push(format!("=TEXT({a},\"0.00\")"));
    }
    for t in [
        "=Is",
        "=NOT(Is)",
        "=YEAR(Day)",
        "=WEEKDAY(Day)",
        "=LEFT(Word,3)&One",
        "=IF(Is,One,Two)",
        "=COUNT(One,Two,None)",
    ] {
        all.push(t.into());
    }
    let view = f.b.view(data).unwrap().0;
    let column =
        f.b.change(&Change::AddColumn {
            sheet: data,
            name: "Result".into(),
            kind: Kind::Text,
            rules: Rules::default(),
            before: None,
        })
        .unwrap()[0];
    let mut done = 0;
    for text in &all {
        let set = Change::SetFormula { column, text: Some(text.clone()), language: En };
        let there = match f.b.change(&set) {
            Err(e) => Err(e.code.to_string()),
            Ok(_) => {
                let rows = f.b.shown(view, 0, 1, En, 1000, None).unwrap();
                let why = f.b.reasons(view, &[rows[0].0]).unwrap();
                match why.into_iter().find(|w| w.1 == 6) {
                    Some(w) => Ok(format!("!{}", w.2)),
                    None => Ok(rows[0].1[6].clone().unwrap_or_default()),
                }
            }
        };
        let mut here = text.clone();
        for ((name, ..), at) in columns.iter().zip(["A1", "B1", "C1", "D1", "E1", "F1"]) {
            here = here.replace(name, at);
        }
        // What a data sheet refuses by its columns' kinds is a reason here.
        f.try_put("H1", &here).unwrap_or_else(|e| panic!("{here}: {e:?}"));
        let is = f.get("H1").replace("TRUE", "yes").replace("FALSE", "no");
        match there {
            Ok(v) => assert_eq!(is, v, "{text}"),
            Err(code) => assert_eq!((code.as_str(), is.as_str()), ("wrong_type", "!other_type"), "{text}"),
        }
        done += 1;
    }
    assert!(done > 700, "{done}");
}

#[test]
fn copied_cells_take_their_formulas_with_them() {
    let mut f = Free::new();
    f.put("A1", "2");
    f.put("A2", "5");
    f.put("B1", "=A1*10");
    let text = f.b.copy(f.view, area(0, 1, 1, 2), En, false).unwrap();
    assert_eq!(text, "20");
    f.b.paste(f.view, area(1, 1, 2, 2), &text, &how(En)).unwrap();
    assert_eq!((f.formula("B2").as_str(), f.get("B2").as_str()), ("=A2 * 10", "50"));
    // Cut, they go on naming the same cells.
    let text = f.b.copy(f.view, area(1, 1, 2, 2), En, true).unwrap();
    f.b.empty(f.view, area(1, 1, 2, 2)).unwrap();
    assert_eq!(f.get("B2"), "");
    f.b.paste(f.view, area(8, 3, 9, 4), &text, &how(En)).unwrap();
    assert_eq!(f.formula("D9"), "=A2 * 10");
    // Another text is pasted as it is, with formulas in it too.
    f.b.paste(f.view, area(3, 0, 4, 1), "7\t=A4+1\tx", &how(En)).unwrap();
    assert_eq!([f.get("A4"), f.get("B4"), f.get("C4")], ["7", "8", "x"]);
}

#[test]
fn it_is_the_same_out_of_a_file_and_kept_from_assistants() {
    let mut f = Free::new();
    f.put("A1", "4");
    f.put("B1", "=A1^2");
    f.put("C1", "=SUM(A1:B1)");
    f.put("D3", "title");
    f.b.merge(f.view, area(2, 3, 4, 6), false, false).unwrap();
    f.put("F1", "9");
    let set = BTreeMap::from([("not_for_ai".to_string(), Some("true".to_string()))]);
    assert!(f.b.withheld().unwrap().is_empty());
    f.b.set_style(f.view, area(0, 0, 1, 1), workbook_book::Level::Columns, &set).unwrap();
    let seen = f.b.columns_seen(f.view).unwrap();
    let kept = f.b.withheld().unwrap();
    assert!((0..3).all(|i| kept.contains(&seen[i].id)) && !kept.contains(&seen[5].id));

    // As a workbook is saved and opened: out of the database and into another.
    let folder = std::env::temp_dir().join(format!("free-{}", Id::new()));
    std::fs::create_dir(&folder).unwrap();
    let desk = Desk::at(folder.join("data")).unwrap();
    let p = desk.new_book().unwrap();
    let file = folder.join("a.ncwb");
    let sheet = p
        .with(|b| {
            let sheet = b.change(&Change::AddCalculation { name: "Sums".into(), before: None })?[0];
            let v = b.view(sheet)?.0;
            b.enter(v, 0, 0, &[vec![Some("4".into())]], &how(En))?;
            b.enter_formula(v, (0, 2), "=SUM(A1:B1)*5", &how(En), None, false)?;
            b.merge(v, area(2, 3, 4, 6), false, false)?;
            Ok(sheet)
        })
        .unwrap();
    p.save(Some(&file), false).unwrap();
    p.close(false).unwrap();
    let p = desk.open(&file, None).unwrap();
    p.with(|b| {
        let v = b.view(sheet)?.0;
        assert_eq!(b.merged(v)?, [area(2, 3, 4, 6)]);
        b.enter(v, 0, 1, &[vec![Some("6".into())]], &how(En))?;
        assert_eq!(b.shown(v, 0, 1, En, 99, None)?[0].1[2].as_deref(), Some("50"));
        Ok(())
    })
    .unwrap();
    p.close(true).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    // A template keeps the sheet, not its cells.
    let mut t = f.b.without_rows().unwrap();
    let sheet = t.sheets().next().unwrap().id;
    let view = t.view(sheet).unwrap().0;
    let mut t = Free { b: t, sheet, view };
    assert!(t.b.is_free(sheet));
    t.put("B2", "=1+1");
    t.put("C2", "=B2+1");
    assert_eq!(t.get("C2"), "3");
}

#[test]
fn merged_cells_stay_together() {
    let mut f = Free::new();
    f.put("B2", "Title");
    f.put("C2", "lost");
    let e = f.b.merge(f.view, area(1, 1, 2, 4), false, false).unwrap_err();
    assert_eq!((e.code, &e.with["count"]), ("merge_loses", &1.into()));
    f.b.merge(f.view, area(1, 1, 2, 4), false, true).unwrap();
    assert_eq!(f.b.merged(f.view).unwrap(), [area(1, 1, 2, 4)]);
    assert_eq!((f.get("B2").as_str(), f.get("C2").as_str()), ("Title", ""));
    // Rows and columns put in before or between them move or widen them.
    f.b.insert_rows(f.view, 0, 2).unwrap();
    let c = f.b.columns_seen(f.view).unwrap()[2].id;
    let add = Change::AddColumn {
        sheet: f.sheet,
        name: String::new(),
        kind: Kind::Free,
        rules: Rules::default(),
        before: Some(c),
    };
    f.b.change(&add).unwrap();
    assert_eq!(f.b.merged(f.view).unwrap(), [area(3, 1, 4, 5)]);
    // Their corners deleted, the rest stays merged.
    let seen = f.b.columns_seen(f.view).unwrap();
    for i in [1, 4] {
        f.b.change(&Change::DeleteColumn { column: seen[i].id }).unwrap();
    }
    assert_eq!(f.b.merged(f.view).unwrap(), [area(3, 1, 4, 3)]);
    f.b.undo().unwrap();
    f.b.undo().unwrap();
    assert_eq!(f.b.merged(f.view).unwrap(), [area(3, 1, 4, 5)]);
    assert_eq!(f.get("B4"), "Title");
    // Another that touches them takes them in; then all are apart.
    f.b.merge(f.view, area(3, 4, 6, 6), false, false).unwrap();
    assert_eq!(f.b.merged(f.view).unwrap(), [area(3, 1, 6, 6)]);
    f.b.merge(f.view, area(4, 2, 5, 3), true, false).unwrap();
    assert_eq!(f.b.merged(f.view).unwrap(), []);
    // A frame is around, not between.
    f.b.frame(f.view, area(0, 0, 3, 2), Some("medium")).unwrap();
    let mut side = |r, c, s: &str| f.b.look_of(f.view, r, c).unwrap()["style"][s] == "medium";
    assert!(side(0, 0, "border_top") && side(0, 0, "border_left") && side(2, 1, "border_bottom"));
    assert!(!side(0, 0, "border_bottom") && !side(1, 0, "border_right") && side(1, 1, "border_right"));
}

#[test]
fn what_only_data_sheets_have_is_refused() {
    let mut f = Free::new();
    let column = f.b.columns_seen(f.view).unwrap()[0].id;
    for change in [
        Change::RenameColumn { column, name: "Price".into() },
        Change::SetFormula { column, text: Some("=1".into()), language: En },
        Change::AddColumn {
            sheet: f.sheet,
            name: "Price".into(),
            kind: Kind::Number,
            rules: Rules::default(),
            before: None,
        },
    ] {
        assert_eq!(f.b.change(&change).unwrap_err().code, "is_free");
    }
    assert_eq!(f.b.set_kind(f.view, column, Kind::Number, En).unwrap_err().code, "is_free");
    let data = f.b.change(&Change::AddSheet { name: "Data".into(), before: None }).unwrap()[0];
    let free = Change::AddColumn {
        sheet: data,
        name: "x".into(),
        kind: Kind::Free,
        rules: Rules::default(),
        before: None,
    };
    assert_eq!(f.b.change(&free).unwrap_err().code, "only_free");
}

#[test]
fn a_formula_being_written_shows_what_it_would_give() {
    let mut f = Free::new();
    f.put("A1", "4");
    f.put("A2", "2026-12-31");
    let mut is = |t: &str| {
        let r = f.b.help(f.view, 4, 1, t, t.len()).unwrap();
        (r["result"]["shown"].as_str().unwrap_or("-").to_string(), r["marks"].clone())
    };
    assert_eq!(is("=A1*2").0, "8");
    assert_eq!(is("=A2+1").0, "2027-01-01");
    assert_eq!(is("=B5+1").0, "-");
    let (sum, marks) = is("=SUM($A$1:A2)+A1");
    assert_eq!(sum, "8");
    let cells: Vec<_> = marks.as_array().unwrap().iter().filter(|m| m["is"] == "cells").collect();
    assert_eq!(
        (cells.len(), &cells[0]["id"], &cells[1]["id"]),
        (2, &[0, 0, 0, 1].into(), &[0, 0, 0, 0].into())
    );
    assert_eq!((&cells[0]["at"], &cells[0]["length"]), (&5.into(), &7.into()));
}

/// `cargo test --release -p workbook-book --test free -- --ignored --nocapture`
#[test]
#[ignore = "measures"]
fn how_long_many_formulas_take() {
    let mut f = Free::new();
    f.put("A1", "1");
    f.put("B1", "=A1*2+1");
    f.put("C1", "=SUM(A1:B1)");
    f.put("A2", "=A1+1");
    let t = std::time::Instant::now();
    f.b.fill(f.view, area(1, 0, 2, 1), area(1, 0, 5000, 1), &how(En)).unwrap();
    f.b.fill(f.view, area(0, 1, 1, 3), area(0, 1, 5000, 3), &how(En)).unwrap();
    println!("15,000 formulas written: {:?}", t.elapsed());
    let t = std::time::Instant::now();
    f.put("A1", "2");
    println!("a value all of them need: {:?}", t.elapsed());
    assert_eq!(f.get("C5000"), "15004");
    let t = std::time::Instant::now();
    f.put("E1", "2");
    println!("one that nothing needs: {:?}", t.elapsed());
    let _ = f.sheet;
}
