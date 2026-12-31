// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Columns that are computed, and what stands below the rows.

use std::collections::BTreeMap;

use serde_json::json;
use workbook_book::{Area, Change, Entry, Fault, Id, Kind, Language, Workbook};

use Language::{En, Hu};

struct Sheet {
    b: Workbook,
    sheet: Id,
    view: u64,
}

fn how(l: Language) -> Entry {
    Entry { language: l, column: "Column".into(), lenient: false }
}

fn code<T: std::fmt::Debug>(r: Result<T, Fault>) -> &'static str {
    r.unwrap_err().code
}

impl Sheet {
    /// Name, price and quantity, of three rows.
    fn new() -> Self {
        let mut b = Workbook::in_memory().unwrap();
        let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
        for (name, kind) in [("Name", Kind::Text), ("Price", Kind::Number), ("Quantity", Kind::Number)] {
            let rules = Default::default();
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap();
        }
        let view = b.view(sheet).unwrap().0;
        let mut s = Self { b, sheet, view };
        s.enter(0, 0, &[&["Bolt", "2.5", "10"], &["Nut", "1", ""], &["Washer", "0.5", "100"]]).unwrap();
        s
    }

    fn enter(&mut self, top: usize, left: usize, cells: &[&[&str]]) -> Result<(), Fault> {
        let cells: Vec<Vec<_>> = cells
            .iter()
            .map(|r| r.iter().map(|c| (!c.is_empty()).then(|| c.to_string())).collect())
            .collect();
        self.b.enter(self.view, top, left, &cells, &how(En))
    }

    fn formula(&mut self, row: usize, column: usize, text: &str) -> Result<(), Fault> {
        self.b.enter_formula(self.view, (row, column), text, &how(En), Some(true), false).map(drop)
    }

    fn column(&self, n: usize) -> Id {
        self.b.columns(self.sheet).nth(n).unwrap().id
    }

    /// A column's values, as they are kept.
    fn values(&mut self, n: usize) -> Vec<String> {
        let rows = self.b.rows(self.view, 0, 100).unwrap();
        rows.into_iter().map(|mut r| r.1.swap_remove(n).unwrap_or("-".into())).collect()
    }

    fn below(&mut self, n: usize, text: &str, every: bool) -> Result<String, Fault> {
        let column = self.column(n);
        self.b.change(&Change::SetBelow {
            column,
            text: Some(text.into()),
            by: None,
            every,
            language: En,
        })?;
        Ok(self.stands(n))
    }

    fn stands(&mut self, n: usize) -> String {
        let is = self.b.below(self.view).unwrap()[n].clone().unwrap();
        is["shown"].as_str().or(is["why"].as_str()).unwrap().into()
    }

    fn look(&mut self, look: serde_json::Value) -> usize {
        self.b.look(self.view, serde_json::from_value(look).unwrap(), En).unwrap()
    }
}

#[test]
fn a_formula_is_the_columns_and_holds_for_new_rows() {
    let mut s = Sheet::new();
    s.formula(1, 3, "=Price*Quantity").unwrap();
    assert_eq!(s.values(3), ["25", "-", "50"]);
    let ids = s.b.rows(s.view, 0, 3).unwrap().iter().map(|r| r.0).collect::<Vec<_>>();
    let why = s.b.reasons(s.view, &ids).unwrap();
    assert_eq!(why.len(), 1);
    assert_eq!(
        (why[0].0, why[0].1, &why[0].2[..], &why[0].3[..]),
        (1, 3, "empty", "“Quantity” is empty in this row.")
    );
    s.enter(1, 2, &[&["7"]]).unwrap();
    s.enter(3, 0, &[&["Key", "3", "3"]]).unwrap();
    assert_eq!(s.values(3), ["25", "7", "50", "9"]);
    // Another formula, by typing it into any cell of the column.
    s.formula(0, 3, "=Price+Quantity").unwrap();
    assert_eq!(s.values(3), ["12.5", "8", "100.5", "6"]);
    s.b.undo().unwrap();
    assert_eq!(s.values(3), ["25", "7", "50", "9"]);
}

#[test]
fn over_typed_values_it_is_asked_first() {
    let mut s = Sheet::new();
    let f = s.formula(0, 2, "=Price*2").unwrap_err();
    assert_eq!((f.code, f.with["count"].as_u64()), ("column_has_values", Some(2)));
    s.b.enter_formula(s.view, (0, 2), "=Price*2", &how(En), Some(true), true).unwrap();
    assert_eq!(s.values(2), ["5", "2", "1"]);
    s.b.undo().unwrap();
    assert_eq!(s.values(2), ["10", "-", "100"]);
    s.b.redo().unwrap();
    // Without its formula it keeps what it shows.
    let column = s.column(2);
    s.b.change(&Change::SetFormula { column, text: None, language: En }).unwrap();
    s.enter(0, 1, &[&["100"]]).unwrap();
    s.enter(0, 2, &[&["6"]]).unwrap();
    assert_eq!(s.values(2), ["6", "2", "1"]);
}

#[test]
fn what_names_no_column_is_only_a_value() {
    let mut s = Sheet::new();
    s.formula(0, 2, "=2*350").unwrap();
    s.enter(0, 1, &[&["1"]]).unwrap();
    assert_eq!(s.values(2), ["700", "-", "100"]);
    assert!(s.b.columns(s.sheet).all(|c| c.formula.is_none()));
    let f = s.formula(0, 2, "=1/0").unwrap_err();
    assert_eq!((f.code, f.with["why"].as_str()), ("no_value", Some("Nothing can be divided by zero.")));
    // The day it is, is another tomorrow.
    s.formula(0, 3, "=TODAY()").unwrap();
    assert_eq!(s.b.columns(s.sheet).nth(3).unwrap().kind, Kind::Date);
    assert!(s.b.columns(s.sheet).nth(3).unwrap().formula.is_some());
}

#[test]
fn only_typing_writes_into_a_computed_column() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Price*Quantity").unwrap();
    s.enter(0, 3, &[&["1"]]).unwrap();
    assert_eq!(s.values(3), ["1", "-", "50"]);
    s.b.undo().unwrap();
    assert_eq!(s.values(3), ["25", "-", "50"]);
    let (view, column) = (s.view, s.column(3));
    assert_eq!(code(s.b.set_kind(view, column, Kind::Text, En)), "computed");
    let rules = Default::default();
    assert_eq!(code(s.b.change(&Change::SetRules { column, rules })), "computed");
    let rows = vec![BTreeMap::from([(column, "1".to_string())])];
    assert_eq!(code(s.b.change(&Change::AddRows { sheet: s.sheet, rows, before: None })), "computed");
    let one = |top, left| Area { top, left, bottom: top + 1, right: left + 1 };
    assert_eq!(code(s.b.empty(view, one(0, 3))), "computed");
    // Whole rows are copied, pasted, filled and emptied; it is passed over.
    let row = Area { top: 0, left: 0, bottom: 1, right: 4 };
    let text = s.b.copy(view, row, En, false).unwrap();
    assert_eq!(text.trim_end(), "Bolt\t2.5\t10\t25");
    s.b.paste(view, Area { top: 1, bottom: 2, ..row }, &text, &how(En)).unwrap();
    s.b.paste(view, Area { top: 3, bottom: 4, ..row }, &text, &how(En)).unwrap();
    assert_eq!(s.values(3), ["25", "25", "50", "25"]);
    s.b.fill(view, row, Area { bottom: 5, ..row }, &how(En)).unwrap();
    assert_eq!(s.values(3), ["25"; 5]);
    s.b.empty(view, row).unwrap();
    assert_eq!(s.values(3), ["-", "25", "25", "25", "25"]);
}

#[test]
fn it_is_sorted_filtered_found_and_counted_by() {
    let mut s = Sheet::new();
    s.enter(1, 2, &[&["7"]]).unwrap();
    s.formula(0, 3, "=Price*Quantity").unwrap();
    let c = s.column(3);
    assert_eq!(s.look(json!({"sort": [{"column": c, "down": true}]})), 3);
    assert_eq!(s.values(0), ["Washer", "Bolt", "Nut"]);
    assert_eq!(s.look(json!({"filters": [{"column": c, "is": "between", "min": "20"}]})), 2);
    assert_eq!(s.values(3), ["25", "50"]);
    let d = s.b.different(s.view, c, En, 10).unwrap();
    assert_eq!(d["values"].as_array().unwrap().len(), 3);
    s.look(json!({}));
    let sought = serde_json::from_value(json!({"text": "50", "whole": true})).unwrap();
    assert_eq!(s.b.search(s.view, &sought, (0, 0), false, En).unwrap(), Some((2, 3)));
    assert_eq!(code(s.b.replace(s.view, &sought, "1", Some((2, 3)), En)), "computed");
    assert_eq!(s.b.replace(s.view, &sought, "1", None, En).unwrap(), 0);
}

#[test]
fn one_may_need_another_but_not_in_a_circle() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Price*Quantity").unwrap();
    let column = s.column(3);
    s.b.change(&Change::RenameColumn { column, name: "Total".into() }).unwrap();
    s.formula(0, 4, "=Total*2").unwrap();
    assert_eq!(s.values(4), ["50", "-", "100"]);
    let last = s.column(4);
    s.b.change(&Change::RenameColumn { column: last, name: "Twice".into() }).unwrap();
    assert_eq!(code(s.formula(0, 3, "=Twice+1")), "circle");
    // One that gives another kind changes that of those that need it.
    s.formula(0, 4, "=Total").unwrap();
    s.formula(0, 3, "=Name&Price").unwrap();
    assert_eq!(s.values(4), ["Bolt2.5", "Nut1", "Washer0.5"]);
    assert_eq!(s.b.columns(s.sheet).nth(4).unwrap().kind, Kind::Text);
    s.b.undo().unwrap();
    assert_eq!(s.b.columns(s.sheet).nth(4).unwrap().kind, Kind::Number);
    // Its input is gone: every row says so, and undo brings it back.
    let price = s.column(1);
    s.b.change(&Change::DeleteColumn { column: price }).unwrap();
    assert_eq!(s.values(2), ["-"; 3]);
    let ids: Vec<Id> = s.b.rows(s.view, 0, 3).unwrap().iter().map(|r| r.0).collect();
    assert!(s.b.reasons(s.view, &ids).unwrap().iter().all(|r| r.2 == "no_column"));
    s.b.undo().unwrap();
    assert_eq!(s.values(3), ["25", "-", "50"]);
}

#[test]
fn below_the_rows_stand_sums_of_those_seen_or_of_all() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Price*Quantity").unwrap();
    assert_eq!(s.below(2, "=SUM(Quantity)", false).unwrap(), "110");
    assert_eq!(s.below(1, "=SUM(Price)", true).unwrap(), "4");
    assert_eq!(s.below(0, "=COUNTA(Name)", false).unwrap(), "3");
    assert!(s.below(1, "=Price", false).is_err());
    let name = s.column(0);
    s.look(json!({"filters": [{"column": name, "is": "one_of", "values": ["Bolt"]}]}));
    assert_eq!((s.stands(0), s.stands(1), s.stands(2)), ("1".into(), "4".into(), "10".into()));
    s.look(json!({"filters": [{"column": name, "is": "one_of", "values": ["None"]}]}));
    assert_eq!((s.stands(0), s.stands(1)), ("0".into(), "4".into()));
    s.look(json!({}));
    s.enter(1, 2, &[&["1"]]).unwrap();
    assert_eq!(s.stands(2), "111");
    // By a function's id alone.
    let column = s.column(3);
    let by = Some("max".to_string());
    s.b.change(&Change::SetBelow { column, text: None, by, every: false, language: En }).unwrap();
    assert_eq!(s.stands(3), "50");
    // It is answered beside what is written meanwhile.
    let asked = s.b.ask_below(s.view).unwrap();
    s.enter(0, 2, &[&["1000"]]).unwrap();
    assert!(asked.answer().unwrap()[2].is_some());
    s.b.undo().unwrap();
    // By the language of whoever looks.
    s.b.speak(Hu);
    let d = s.b.describe();
    assert_eq!(d["sheets"][0]["columns"][2]["below"]["text"], "=SZUM(Quantity)");
    let column = s.column(2);
    s.b.change(&Change::SetBelow { column, text: None, by: None, every: false, language: Hu }).unwrap();
    assert!(s.b.below(s.view).unwrap()[2].is_none());
    s.b.undo().unwrap();
    assert_eq!(s.stands(2), "111");
}

#[test]
fn a_locked_column_gets_no_formula() {
    let mut s = Sheet::new();
    let at = Area { top: 0, left: 2, bottom: 3, right: 3 };
    let set = BTreeMap::from([("locked".to_string(), Some("true".to_string()))]);
    s.b.set_style(s.view, at, serde_json::from_value(json!("columns")).unwrap(), &set).unwrap();
    assert_eq!(code(s.b.enter_formula(s.view, (0, 2), "=Price", &how(En), Some(true), true)), "locked_cells");
}

#[test]
fn a_template_keeps_them_and_a_file_too() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Price*Quantity").unwrap();
    s.below(3, "=SUM(Price*Quantity)", false).unwrap();
    let mut new = s.b.without_rows().unwrap();
    let sheet = new.sheets().next().unwrap().id;
    let view = new.view(sheet).unwrap().0;
    let row = [Some("Bolt"), Some("2"), Some("3")].map(|v| v.map(String::from)).to_vec();
    new.enter(view, 0, 0, &[row], &how(En)).unwrap();
    assert_eq!(new.rows(view, 0, 1).unwrap()[0].1[3].as_deref(), Some("6"));
    assert_eq!(new.below(view).unwrap()[3].as_ref().unwrap()["shown"], "6");
}

#[test]
fn what_it_gives_here_is_seen_before_it_is_taken() {
    let mut s = Sheet::new();
    let mut gives = |row, text: &str| {
        let r = s.b.help(s.view, row, 3, text, text.len()).unwrap()["result"].clone();
        (r["shown"].as_str().map(String::from), r["why"].as_str().map(String::from))
    };
    assert_eq!(gives(0, "=Price*Quantity"), (Some("25".into()), None));
    assert_eq!(gives(1, "=Price*Quantity"), (None, Some("“Quantity” is empty in this row.".into())));
    assert_eq!(gives(0, "=Price*"), (None, None));
    assert_eq!(gives(9, "=2*350"), (Some("700".into()), None));
    assert_eq!(gives(9, "=Price"), (None, None));
}
