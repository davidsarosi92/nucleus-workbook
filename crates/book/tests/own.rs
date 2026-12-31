// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Formulas of single cells, and values typed over computed ones.

use serde_json::Value;
use workbook_book::{Area, Change, Entry, Fault, Id, Kind, Language, Look, Rules, Sort, Workbook};

use Language::{En, Hu};

struct Sheet {
    b: Workbook,
    sheet: Id,
    view: u64,
}

fn how() -> Entry {
    Entry { language: En, column: "Column".into(), lenient: false }
}

fn at(row: usize, column: usize) -> Area {
    Area { top: row, left: column, bottom: row + 1, right: column + 1 }
}

impl Sheet {
    /// Name, Boxes, PerBox, Pieces; three rows.
    fn new() -> Self {
        let mut b = Workbook::in_memory().unwrap();
        let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
        for (name, kind) in [
            ("Name", Kind::Text),
            ("Boxes", Kind::Number),
            ("PerBox", Kind::Number),
            ("Pieces", Kind::Number),
        ] {
            let rules = Rules::default();
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None }).unwrap();
        }
        let view = b.view(sheet).unwrap().0;
        let mut s = Self { b, sheet, view };
        for (i, r) in ["Bolt 2 10 7", "Nut 3 5 8", "Nail 4 100 9"].iter().enumerate() {
            for (j, v) in r.split(' ').enumerate() {
                s.set(i, j, v).unwrap();
            }
        }
        s
    }

    fn set(&mut self, row: usize, column: usize, v: &str) -> Result<(), Fault> {
        let v = (!v.is_empty()).then(|| v.to_string());
        self.b.enter(self.view, row, column, &[vec![v]], &how())
    }

    /// Whether it became the column's.
    fn formula(&mut self, row: usize, column: usize, text: &str, whole: Option<bool>) -> Result<bool, Fault> {
        self.b.enter_formula(self.view, (row, column), text, &how(), whole, false).map(|w| w == Some(true))
    }

    fn values(&mut self, column: usize) -> Vec<String> {
        let rows = self.b.shown(self.view, 0, 100, En, 1000, None).unwrap();
        rows.into_iter().map(|mut r| r.1.swap_remove(column).unwrap_or("-".into())).collect()
    }

    fn own(&mut self) -> Vec<(usize, usize, Option<String>)> {
        let ids: Vec<Id> = self.b.rows(self.view, 0, 100).unwrap().into_iter().map(|r| r.0).collect();
        self.b.own_cells(self.view, &ids).unwrap()
    }

    fn why(&mut self, row: usize, column: usize) -> Option<String> {
        let ids: Vec<Id> = self.b.rows(self.view, 0, 100).unwrap().into_iter().map(|r| r.0).collect();
        let all = self.b.reasons(self.view, &ids).unwrap();
        all.into_iter().find(|r| (r.0, r.1) == (row, column)).map(|r| r.3)
    }

    fn column(&self, n: usize) -> Id {
        self.b.columns(self.sheet).nth(n).unwrap().id
    }
}

#[test]
fn one_cell_has_a_formula_and_the_others_their_values() {
    let mut s = Sheet::new();
    assert!(!s.formula(1, 3, "=Boxes*PerBox", None).unwrap(), "the column has values");
    assert_eq!(s.values(3), ["7", "15", "9"]);
    assert_eq!(s.own(), [(1, 3, Some("=Boxes * PerBox".into()))]);
    // What it needs changes: so does it, in the same change.
    s.set(1, 1, "4").unwrap();
    assert_eq!(s.values(3)[1], "20");
    s.set(1, 1, "").unwrap();
    assert_eq!((&s.values(3)[1][..], s.why(1, 3).as_deref()), ("-", Some("“Boxes” is empty in this row.")));
    s.b.undo().unwrap();
    assert_eq!((&s.values(3)[1][..], s.why(1, 3)), ("20", None));
    // A number typed over it removes it, and undoing brings it back.
    s.set(1, 3, "20").unwrap();
    assert!(s.own().is_empty(), "the same number is typed, but typed it is");
    s.b.undo().unwrap();
    s.set(1, 2, "6").unwrap();
    assert_eq!(s.values(3)[1], "24");
    for _ in 0..3 {
        s.b.undo().unwrap();
    }
    assert_eq!((s.values(3), s.own()), (vec!["7".into(), "8".into(), "9".into()], vec![]));
    s.b.redo().unwrap();
    assert_eq!(s.values(3)[1], "15");
}

#[test]
fn a_formula_goes_where_its_column_says() {
    let mut s = Sheet::new();
    // In an empty column it is the column's, unless only the cell is meant.
    assert!(s.formula(0, 4, "=Boxes+1", None).unwrap());
    assert_eq!(s.values(4), ["3", "4", "5"]);
    s.b.undo().unwrap();
    assert_eq!(s.b.columns(s.sheet).count(), 4);
    let rules = Rules::default();
    let add =
        Change::AddColumn { sheet: s.sheet, name: "New".into(), kind: Kind::Number, rules, before: None };
    s.b.change(&add).unwrap();
    assert!(!s.formula(0, 4, "=Boxes+1", Some(false)).unwrap());
    assert_eq!(s.values(4), ["3", "-", "-"]);
    // Values go for a column's formula only when that was asked.
    assert_eq!(s.formula(0, 3, "=Boxes", Some(true)).unwrap_err().code, "column_has_values");
    // Another kind is refused, but as a text it is taken as it reads.
    assert_eq!(s.formula(0, 1, "=Name", None).unwrap_err().code, "formula_kind");
    s.formula(0, 0, "=PerBox/4", None).unwrap();
    assert_eq!(s.values(0)[0], "2.5");
    // Past the last row a new one is made.
    s.formula(4, 3, "=1+LEN(Name)", None).unwrap();
    assert_eq!(s.values(3), ["7", "8", "9", "-", "1"]);
}

#[test]
fn a_computed_cell_can_have_something_of_its_own() {
    let mut s = Sheet::new();
    s.formula(0, 4, "=Boxes*PerBox", None).unwrap();
    s.formula(0, 5, "=[Column 5]+1", None).unwrap();
    s.set(1, 4, "99").unwrap();
    assert_eq!(
        (s.values(4), s.values(5)),
        (vec!["20".into(), "99".into(), "400".into()], vec!["21".into(), "100".into(), "401".into()])
    );
    assert_eq!(s.own(), [(1, 4, None)]);
    assert!(!s.formula(2, 4, "=Pieces", Some(false)).unwrap());
    assert_eq!((&s.values(4)[2][..], &s.values(5)[2][..]), ("9", "10"));
    s.set(2, 3, "50").unwrap();
    assert_eq!((&s.values(4)[2][..], &s.values(5)[2][..]), ("50", "51"));
    // The sum below takes them as they are.
    let below = Change::SetBelow {
        column: s.column(4),
        text: None,
        by: Some("sum".into()),
        every: true,
        language: En,
    };
    s.b.change(&below).unwrap();
    assert_eq!(s.b.below(s.view).unwrap()[4].as_ref().unwrap()["shown"], "169");
    // One without a result tells why, and so does what needs it.
    s.formula(2, 4, "=Pieces/0", Some(false)).unwrap();
    assert_eq!(s.why(2, 5).as_deref(), Some("Nothing can be divided by zero."));
    // Another formula for the column leaves them.
    s.formula(0, 4, "=Boxes", None).unwrap();
    assert_eq!(s.values(4), ["2", "99", "-"]);
    // Emptied, the column's comes back.
    s.b.empty(s.view, at(1, 4)).unwrap();
    s.set(2, 4, "").unwrap();
    assert_eq!((s.values(4), s.own()), (vec!["2".into(), "3".into(), "4".into()], vec![]));
}

#[test]
fn a_circle_within_a_row_is_refused() {
    let mut s = Sheet::new();
    s.formula(0, 1, "=PerBox", None).unwrap();
    let f = s.formula(0, 2, "=Boxes", None).unwrap_err();
    assert_eq!((f.code, f.with["names"].as_array().unwrap().len()), ("circle", 3));
    assert_eq!(s.formula(0, 2, "=PerBox+1", None).unwrap_err().code, "circle");
    // In another row it is none.
    s.formula(1, 2, "=Boxes", None).unwrap();
    // Through a column's formula too.
    s.formula(0, 4, "=Pieces*2", None).unwrap();
    assert_eq!(s.formula(2, 3, "=[Column 5]", None).unwrap_err().code, "circle");
    assert_eq!(
        (s.values(1), s.values(2)),
        (vec!["10".into(), "3".into(), "4".into()], vec!["10".into(), "3".into(), "100".into()])
    );
}

#[test]
fn filling_repeats_the_formula_and_replacing_passes_over_it() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Boxes*PerBox", None).unwrap();
    s.b.fill(s.view, at(0, 3), Area { bottom: 5, ..at(0, 3) }, &how()).unwrap();
    assert_eq!(s.values(3), ["20", "15", "400", "-", "-"]);
    assert_eq!(s.own().len(), 5);
    s.set(4, 1, "3").unwrap();
    s.set(4, 2, "3").unwrap();
    assert_eq!(s.values(3)[4], "9");
    let sought = serde_json::from_value(serde_json::json!({"text": "5"})).unwrap();
    s.b.replace(s.view, &sought, "6", None, En).unwrap();
    assert_eq!((s.values(2)[1].as_str(), s.values(3)[1].as_str()), ("6", "18"));
    // Deleted rows come back with their formulas.
    s.b.delete_rows(s.view, 0, 2).unwrap();
    s.b.undo().unwrap();
    s.set(0, 1, "1").unwrap();
    assert_eq!((s.values(3)[0].as_str(), s.own().len()), ("10", 5));
}

#[test]
fn a_result_that_does_not_fit_is_none() {
    let mut s = Sheet::new();
    s.formula(0, 3, "=Boxes", None).unwrap();
    let rules = Rules { max: Some("5".into()), ..Rules::default() };
    s.b.change(&Change::SetRules { column: s.column(3), rules }).unwrap();
    s.set(0, 1, "6").unwrap();
    assert_eq!(
        (s.values(3)[0].as_str(), s.why(0, 3).as_deref()),
        ("-", Some("The result breaks the column's rules."))
    );
    s.set(0, 1, "4").unwrap();
    assert_eq!(s.values(3)[0], "4");
    // A column it needs goes, and comes back.
    s.b.change(&Change::DeleteColumn { column: s.column(1) }).unwrap();
    assert_eq!(s.why(0, 2).as_deref(), Some("A column it needs is gone."));
    s.b.undo().unwrap();
    assert_eq!(s.values(3)[0], "4");
}

#[test]
fn numbers_in_texts_follow_the_language() {
    let mut s = Sheet::new();
    s.formula(0, 0, "=PerBox/4&\" kg\"", None).unwrap();
    s.b.refresh().unwrap();
    assert_eq!(s.values(0)[0], "2.5 kg");
    s.b.speak(Hu);
    s.b.refresh().unwrap();
    assert_eq!(s.values(0)[0], "2,5 kg");
    // It is no change of the user's, and undoing goes through it.
    s.b.undo().unwrap();
    assert_eq!((s.values(0)[0].as_str(), s.own().len()), ("Bolt", 0));
    s.b.redo().unwrap();
    assert_eq!(s.values(0)[0], "2,5 kg");
}

#[test]
fn it_is_kept_in_the_folder() {
    let dir = std::env::temp_dir().join(format!("own-{}", Id::new()));
    let mut b = Workbook::open(&dir).unwrap();
    let sheet = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
    let view = b.view(sheet).unwrap().0;
    let mut s = Sheet { b, sheet, view };
    s.set(0, 0, "2").unwrap();
    s.set(0, 1, "3").unwrap();
    s.formula(0, 1, "=[Column 1]*2", None).unwrap();
    drop(s);
    let mut b = Workbook::open(&dir).unwrap();
    let view = b.view(sheet).unwrap().0;
    let mut s = Sheet { b, sheet, view };
    s.set(0, 0, "5").unwrap();
    assert_eq!(s.values(1), ["10"]);
    drop(s);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Whatever is done and undone, each formula's kept result is what it gives
/// when it is asked anew.
#[test]
fn random_edits_never_leave_an_old_result() {
    let mut seed = 11_u64;
    let mut next = move |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    let (mut formulas, mut refused) = (0, 0);
    for _ in 0..40 {
        let mut s = Sheet::new();
        s.formula(0, 4, "=Boxes*PerBox", None).unwrap();
        let start: Vec<_> = (0..5).map(|j| s.values(j)).collect();
        let base = s.b.undoable();
        for _ in 0..60 {
            let rows = s.b.count(s.view).unwrap().max(1);
            let (row, column) = (next(rows), 1 + next(4));
            let done = match next(12) {
                0..=3 => s.set(row, column, ["", "1", "2.5", "0", "7"][next(5)]),
                4..=7 => {
                    let text = [
                        "=Boxes+1",
                        "=PerBox*2",
                        "=Pieces/Boxes",
                        "=[Column 5]",
                        "=IFERROR(Boxes/PerBox, 3)",
                        "=SUM(Boxes, PerBox, Pieces)",
                    ][next(6)];
                    s.formula(row, column, text, Some(false)).map(drop)
                }
                8 if s.b.undoable() > base => s.b.undo().map(drop),
                8 => Ok(()),
                9 => s.b.redo().map(drop),
                10 => s.b.fill(
                    s.view,
                    at(row, column),
                    Area { bottom: row + 1 + next(3), ..at(row, column) },
                    &how(),
                ),
                _ if next(3) == 0 => s.b.delete_rows(s.view, row, row + 1),
                _ => {
                    let sort = vec![Sort { column: s.column(3), down: next(2) == 0 }];
                    s.b.look(s.view, Look { sort, ..Look::default() }, En).map(drop)
                }
            };
            match done {
                Ok(()) => {}
                Err(f) if matches!(f.code, "circle" | "computed") => refused += 1,
                Err(f) => panic!("{f:?}"),
            }
            let kept: Vec<Vec<String>> = (0..5).map(|j| s.values(j)).collect();
            for (i, j, f) in s.own() {
                let Some(f) = f else { continue };
                formulas += 1;
                // Asked for a column past the last one: a circle of columns is no matter here.
                let r = s.b.help(s.view, i, 99, &f, 0).unwrap()["result"].clone();
                assert_ne!(r, Value::Null, "{f}");
                let is = r["shown"].as_str().unwrap_or("-");
                assert_eq!(kept[j][i], is, "{f} at {i}, {j}");
                assert_eq!(s.why(i, j).as_deref(), r["why"].as_str(), "{f} at {i}, {j}");
            }
        }
        s.b.look(s.view, Look::default(), En).unwrap();
        while s.b.undoable() > base {
            s.b.undo().unwrap();
        }
        assert_eq!((0..5).map(|j| s.values(j)).collect::<Vec<_>>(), start);
    }
    assert!(formulas > 2000 && refused > 10, "{formulas} looked at, {refused} refused");
}

#[test]
fn a_template_has_the_columns_formulas_but_no_cells() {
    let mut s = Sheet::new();
    s.formula(0, 4, "=Boxes*PerBox", None).unwrap();
    s.formula(1, 3, "=Boxes", None).unwrap();
    s.set(2, 4, "5").unwrap();
    let b = s.b.without_rows().unwrap();
    let mut s = Sheet { b, ..s };
    s.view = s.b.view(s.sheet).unwrap().0;
    s.set(0, 1, "3").unwrap();
    s.set(0, 2, "4").unwrap();
    assert_eq!((s.values(4), s.own()), (vec!["12".into()], vec![]));
    s.formula(0, 3, "=Boxes", Some(false)).unwrap();
    s.set(0, 4, "1").unwrap();
    assert_eq!((s.values(3), s.values(4)), (vec!["3".into()], vec!["1".into()]));
}
