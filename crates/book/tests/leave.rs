// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The switches of cells, looks with names, and looks by condition.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use workbook_book::{Area, Change, Entry, Fault, Id, Kind, Language, Level, Rules, Workbook};

const EN: Language = Language::En;

fn at(row: usize, column: usize) -> Area {
    Area { top: row, left: column, bottom: row + 1, right: column + 1 }
}

fn how() -> Entry {
    Entry { language: EN, column: "Column".into(), lenient: false }
}

struct Sheet {
    b: Workbook,
    sheet: Id,
    v: u64,
}

impl Sheet {
    /// Name, A, B and `=A*B`, with the sum of that below.
    fn new(rows: usize) -> Self {
        let mut b = Workbook::in_memory().unwrap();
        let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
        for (name, kind) in [("Name", Kind::Text), ("A", Kind::Number), ("B", Kind::Number)] {
            let rules = Rules::default();
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap();
        }
        let v = b.view(sheet).unwrap().0;
        let cells: Vec<Vec<Option<String>>> = (0..rows)
            .map(|i| vec![Some(format!("r{i}")), Some((i + 1).to_string()), Some((10 * (i + 1)).to_string())])
            .collect();
        b.enter(v, 0, 0, &cells, &how()).unwrap();
        b.enter_formula(v, (0, 3), "=A*B", &how(), None, false).unwrap();
        let mut s = Self { b, sheet, v };
        s.below(3, "=SUM([Column 4])");
        s
    }

    fn column(&self, n: usize) -> Id {
        self.b.columns(self.sheet).nth(n).unwrap().id
    }

    fn below(&mut self, n: usize, text: &str) {
        let c = Change::SetBelow {
            column: self.column(n),
            text: Some(text.into()),
            by: None,
            every: true,
            language: EN,
        };
        self.b.change(&c).unwrap();
    }

    fn set(&mut self, a: Area, l: Level, what: Value) -> Result<(), Fault> {
        let what: BTreeMap<String, Option<String>> = serde_json::from_value(what).unwrap();
        self.b.set_style(self.v, a, l, &what)
    }

    fn sum(&mut self, n: usize) -> Value {
        self.b.below(self.v).unwrap()[n].clone().unwrap()
    }

    fn values(&mut self, n: usize) -> Vec<String> {
        let rows = self.b.shown(self.v, 0, 100, EN, 1000, None).unwrap();
        rows.into_iter().map(|mut r| r.1.swap_remove(n).unwrap_or("-".into())).collect()
    }

    fn look(&mut self, r: usize, c: usize) -> Value {
        let one = self.b.look_of(self.v, r, c).unwrap()["style"].clone();
        let ids: Vec<Id> = self.b.rows(self.v, 0, 100).unwrap().iter().map(|r| r.0).collect();
        let all = self.b.looks(self.v, &ids).unwrap();
        assert_eq!(json!(all.each[all.cells[r].as_ref().map_or(0, |l| l[c])]), one, "{r} {c}");
        one
    }
}

#[test]
fn what_is_left_out_is_taken_as_empty_and_told() {
    let mut s = Sheet::new(3);
    assert_eq!((s.sum(3)["shown"].clone(), s.sum(3)["left"].clone()), (json!("140"), json!(0)));
    s.set(at(1, 3), Level::Cells, json!({"left_out": "true"})).unwrap();
    assert_eq!(s.values(3), ["10", "40", "90"], "it is seen as before");
    assert_eq!((s.sum(3)["shown"].clone(), s.sum(3)["left"].clone()), (json!("100"), json!(1)));
    let l = s.b.left_out(s.v, None, 3).unwrap();
    assert_eq!((l["count"].clone(), l["with"]["shown"].clone()), (json!(1), json!("140")));
    let one = &l["some"][0];
    assert_eq!(
        json!([one["row"], one["of"], one["column"], one["value"], one["near"]]),
        json!([1, "r1", "Column 4", "40", true])
    );
    // Far: through the column's formula.
    s.set(at(2, 1), Level::Cells, json!({"left_out": "true"})).unwrap();
    assert_eq!(s.values(3), ["10", "40", "-"]);
    let l = s.b.left_out(s.v, None, 3).unwrap();
    assert_eq!(
        (l["count"].clone(), l["some"][1]["near"].clone(), l["with"]["shown"].clone()),
        (json!(2), json!(false), json!("140"))
    );
    // The computed cell tells it too.
    let l = s.b.left_out(s.v, Some(2), 3).unwrap();
    assert_eq!((l["count"].clone(), l["with"]["shown"].clone()), (json!(1), json!("90")));
    let ids: Vec<Id> = s.b.rows(s.v, 0, 3).unwrap().iter().map(|r| r.0).collect();
    assert_eq!(s.b.leaving(s.v, &ids).unwrap(), [(2, 3)]);
    // Hidden, neither its value is told nor what it could be worked out from.
    s.set(at(2, 1), Level::Cells, json!({"hidden": "true"})).unwrap();
    let l = s.b.left_out(s.v, None, 3).unwrap();
    assert_eq!((l["some"][1]["value"].clone(), l["with"].clone()), (Value::Null, Value::Null));
    assert_eq!(s.values(1), ["1", "2", "•••"]);
    assert_eq!(s.b.copy(s.v, at(2, 1), EN, false).unwrap().trim_end(), "•••");
    for _ in 0..3 {
        s.b.undo().unwrap();
    }
    assert_eq!(s.sum(3)["shown"], "140");
}

#[test]
fn a_cells_own_formula_follows() {
    let mut s = Sheet::new(3);
    s.b.enter_formula(s.v, (1, 2), "=A*100", &how(), None, false).unwrap();
    assert_eq!((s.values(2)[1].as_str(), s.sum(3)["shown"].clone()), ("200", json!("500")));
    s.set(at(1, 1), Level::Cells, json!({"left_out": "true"})).unwrap();
    assert_eq!((s.values(2)[1].as_str(), s.sum(3)["shown"].clone()), ("-", json!("100")));
    let l = s.b.left_out(s.v, None, 3).unwrap();
    assert_eq!((l["count"].clone(), l["with"]["shown"].clone()), (json!(1), json!("500")));
    assert_eq!(s.values(2)[1], "-", "it was only asked");
    s.b.undo().unwrap();
    assert_eq!(s.values(2)[1], "200");
}

/// The sums and what they would be with what is left out, by hand.
#[test]
fn the_sum_with_them_is_the_one_computed_directly() {
    let mut seed = 5_u64;
    let mut next = move |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    for _ in 0..25 {
        let mut s = Sheet::new(6);
        // By column A, B, product; as set at each level.
        let mut book = None;
        let mut sheet = None;
        let mut columns = [None; 3];
        let mut rows = [None; 6];
        let mut cells = [[None; 3]; 6];
        for _ in 0..15 {
            let (r, c, is) = (next(6), next(3), [None, Some(true), Some(false)][next(3)]);
            let level = match next(10) {
                0 => {
                    book = is;
                    Level::Book
                }
                1 => {
                    sheet = is;
                    Level::Sheet
                }
                2 => {
                    columns[c] = is;
                    Level::Columns
                }
                3 | 4 => {
                    rows[r] = is;
                    Level::Rows
                }
                _ => {
                    cells[r][c] = is;
                    Level::Cells
                }
            };
            let v = is.map(|b| b.to_string());
            s.set(at(r, c + 1), level, json!({"left_out": v})).unwrap();
            let out =
                |r: usize, c: usize| cells[r][c].or(rows[r]).or(columns[c]).or(sheet).or(book) == Some(true);
            let (mut sum, mut count) = (0, 0);
            for r in 0..6 {
                count += (0..3).filter(|c| out(r, *c)).count();
                if (0..3).all(|c| !out(r, c)) {
                    sum += (r + 1) * (r + 1) * 10;
                }
            }
            let is = s.sum(3);
            assert_eq!(is["left"], count);
            // Of nothing there is no sum but a reason, or none.
            let shown = is["shown"].as_str().unwrap_or("0");
            assert_eq!(shown, sum.to_string());
            let l = s.b.left_out(s.v, None, 3).unwrap();
            assert_eq!(l["count"], count);
            assert_eq!(l["with"]["shown"], if count == 0 { Value::Null } else { json!("910") });
        }
    }
}

#[test]
fn a_named_look_changes_everywhere() {
    let mut s = Sheet::new(3);
    let style = |v: Value| serde_json::from_value::<BTreeMap<String, String>>(v).unwrap();
    let set = |id, name: &str, v: Value| Change::SetNamed { id, name: name.into(), style: style(v) };
    let id = s.b.change(&set(None, "Total", json!({"bold": "true", "fill": "gray"}))).unwrap()[0];
    s.set(at(0, 0), Level::Rows, json!({"named": id, "fill": "red"})).unwrap();
    s.set(at(0, 1), Level::Cells, json!({"bold": "false"})).unwrap();
    assert_eq!(s.look(0, 0), json!({"named": id, "bold": "true", "fill": "red"}));
    assert_eq!(s.look(0, 1)["bold"], "false");
    s.b.change(&set(Some(id), "Total", json!({"italic": "true", "fill": "gray"}))).unwrap();
    assert_eq!(s.look(0, 0), json!({"named": id, "italic": "true", "fill": "red"}));
    // Gone, the cells have what they have themselves.
    s.b.change(&Change::DeleteNamed { id }).unwrap();
    assert_eq!(s.look(0, 0), json!({"named": id, "fill": "red"}));
    s.b.undo().unwrap();
    assert_eq!(s.look(0, 0)["italic"], "true");
    let no = |s: &mut Sheet, c: Change| s.b.change(&c).unwrap_err().code;
    assert_eq!(no(&mut s, set(None, "total", json!({}))), "name_taken");
    assert_eq!(no(&mut s, set(None, "Other", json!({"locked": "true"}))), "no_such_look");
    assert_eq!(s.set(at(0, 0), Level::Cells, json!({"named": Id::new()})).unwrap_err().code, "no_named_look");
}

#[test]
fn a_condition_lies_between_what_is_inherited_and_the_cells_own() {
    let mut s = Sheet::new(3);
    let (a, sheet) = (s.column(1), s.sheet);
    let when = |id, columns: Vec<Id>, text: &str, v: Value| Change::SetCondition {
        id,
        sheet,
        columns,
        text: text.into(),
        style: serde_json::from_value(v).unwrap(),
        language: EN,
    };
    let first = s.b.change(&when(None, vec![a], "=A>1", json!({"color": "red"}))).unwrap()[0];
    s.b.change(&when(None, vec![], "=B>=30", json!({"color": "blue", "bold": "true"}))).unwrap();
    s.set(at(0, 0), Level::Sheet, json!({"color": "gray"})).unwrap();
    let color = |s: &mut Sheet, r, c| s.look(r, c)["color"].as_str().unwrap().to_string();
    assert_eq!([color(&mut s, 0, 1), color(&mut s, 1, 1), color(&mut s, 2, 0)], ["gray", "red", "blue"]);
    // The earlier one wins where both hold, and the later adds the rest.
    assert_eq!(s.look(2, 1), json!({"color": "red", "bold": "true"}));
    assert_eq!(s.b.look_of(s.v, 2, 1).unwrap()["from"], json!({"color": "condition", "bold": "condition"}));
    s.set(at(2, 1), Level::Cells, json!({"color": "green"})).unwrap();
    assert_eq!(s.look(2, 1), json!({"color": "green", "bold": "true"}));
    // It follows the value.
    s.b.enter(s.v, 1, 1, &[vec![Some("1".into())]], &how()).unwrap();
    assert_eq!(color(&mut s, 1, 1), "gray");
    let d = s.b.describe();
    assert_eq!(d["sheets"][0]["conditions"][0]["text"], "=A > 1");
    s.b.change(&when(Some(first), vec![a], "=A<2", json!({"color": "pink"}))).unwrap();
    assert_eq!(color(&mut s, 1, 1), "pink");
    s.b.change(&Change::DeleteCondition { id: first }).unwrap();
    assert_eq!(color(&mut s, 1, 1), "gray");
    let f = s.b.change(&when(None, vec![], "=A+1", json!({}))).unwrap_err();
    assert_eq!(f.code, "no_condition");
    // A column it needs is gone: it holds nowhere.
    s.b.change(&Change::DeleteColumn { column: s.column(2) }).unwrap();
    assert_eq!(color(&mut s, 2, 0), "gray");
    // A template has them.
    let t = s.b.without_rows().unwrap();
    assert_eq!(t.describe()["sheets"][0]["conditions"].as_array().unwrap().len(), 1);
}
