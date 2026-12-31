// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How cells look at every level, and what is locked.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use workbook_book::{Area, Change, Desk, Entry, Fault, Id, Kind, Language, Level, Sought, Workbook};

const EN: Language = Language::En;
/// From the widest to the narrowest.
const LEVELS: [Level; 5] = [Level::Book, Level::Sheet, Level::Columns, Level::Rows, Level::Cells];

fn at(top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area { top, left, bottom, right }
}

fn how() -> Entry {
    Entry { language: EN, column: "Column".into(), lenient: false }
}

fn begin() -> (Workbook, Id, u64) {
    let mut b = Workbook::in_memory().unwrap();
    let s = b.change(&Change::AddSheet { name: "S".into(), before: None }).unwrap()[0];
    let (v, _) = b.view(s).unwrap();
    b.paste(v, at(0, 0, 1, 1), "a\t1\tx\nb\t2\ty\nc\t3\tz", &how()).unwrap();
    (b, s, v)
}

fn set(b: &mut Workbook, v: u64, a: Area, l: Level, what: Value) -> Result<(), Fault> {
    let what: BTreeMap<String, Option<String>> = serde_json::from_value(what).unwrap();
    b.set_style(v, a, l, &what)
}

/// A cell's look, both as one is asked for and as the rows are.
fn of(b: &mut Workbook, v: u64, r: usize, c: usize) -> Value {
    let one = b.look_of(v, r, c).unwrap()["style"].clone();
    let ids: Vec<Id> = b.rows(v, 0, 100).unwrap().iter().map(|r| r.0).collect();
    let all = b.looks(v, &ids).unwrap();
    let i = all.cells[r].as_ref().map_or(0, |l| l[c]);
    assert_eq!(json!(all.each[i]), one, "{r} {c}");
    one
}

#[test]
fn the_narrower_level_wins_property_by_property() {
    let here = at(1, 1, 2, 2);
    for (i, wide) in LEVELS.iter().enumerate() {
        for narrow in &LEVELS[i + 1..] {
            // In either order.
            for first in [true, false] {
                let (mut b, _, v) = begin();
                let made = b.undoable();
                let mut two = [
                    (*wide, json!({"color": "blue", "size": "20"})),
                    (*narrow, json!({"bold": "true", "size": "12"})),
                ];
                if !first {
                    two.reverse();
                }
                for (l, what) in two {
                    set(&mut b, v, here, l, what).unwrap();
                }
                assert_eq!(
                    of(&mut b, v, 1, 1),
                    json!({"color": "blue", "bold": "true", "size": "12"}),
                    "{wide:?} {narrow:?}"
                );
                // Off is a setting too, and its own taken away, the wider one shows.
                set(&mut b, v, here, *wide, json!({"italic": "true"})).unwrap();
                set(&mut b, v, here, *narrow, json!({"italic": "false", "size": null})).unwrap();
                assert_eq!(
                    of(&mut b, v, 1, 1),
                    json!({"color": "blue", "bold": "true", "size": "20", "italic": "false"})
                );
                b.clear_style(v, here, *narrow).unwrap();
                assert_eq!(
                    of(&mut b, v, 1, 1),
                    json!({"color": "blue", "size": "20", "italic": "true"}),
                    "{wide:?} {narrow:?}"
                );
                // Back to where nothing was set, and on again.
                while b.undoable() > made {
                    b.undo().unwrap();
                }
                assert_eq!(of(&mut b, v, 1, 1), json!({}));
                while b.redo().unwrap() {}
                assert_eq!(of(&mut b, v, 1, 1), json!({"color": "blue", "size": "20", "italic": "true"}));
            }
        }
    }
}

#[test]
fn a_look_reaches_as_far_as_it_is_set() {
    let (mut b, _, v) = begin();
    set(&mut b, v, at(1, 1, 2, 2), Level::Rows, json!({"fill": "red"})).unwrap();
    set(&mut b, v, at(1, 1, 2, 2), Level::Columns, json!({"bold": "true"})).unwrap();
    let mut all = |r, c| of(&mut b, v, r, c);
    assert_eq!(
        [all(0, 0), all(0, 1), all(1, 0), all(1, 1)],
        [json!({}), json!({"bold": "true"}), json!({"fill": "red"}), json!({"fill": "red", "bold": "true"})]
    );
    let from = b.look_of(v, 1, 1).unwrap()["from"].clone();
    assert_eq!(from, json!({"fill": "row", "bold": "column"}));
    // A row takes its look along, and a new one has its column's.
    b.insert_rows(v, 0, 1).unwrap();
    assert_eq!(of(&mut b, v, 2, 0), json!({"fill": "red"}));
    assert_eq!(of(&mut b, v, 0, 1), json!({"bold": "true"}));
    // Of a column, its cells' looks are cleared too.
    set(&mut b, v, at(3, 1, 4, 2), Level::Cells, json!({"italic": "true"})).unwrap();
    b.clear_style(v, at(0, 1, 1, 2), Level::Columns).unwrap();
    assert_eq!(of(&mut b, v, 3, 1), json!({}));
    // Another sheet is another matter.
    let s = b.change(&Change::AddSheet { name: "T".into(), before: None }).unwrap()[0];
    let (w, _) = b.view(s).unwrap();
    b.paste(w, at(0, 0, 1, 1), "q", &how()).unwrap();
    set(&mut b, v, at(0, 0, 1, 1), Level::Sheet, json!({"size": "9"})).unwrap();
    assert_eq!(of(&mut b, w, 0, 0), json!({}));
    set(&mut b, v, at(0, 0, 1, 1), Level::Book, json!({"font": "Georgia"})).unwrap();
    assert_eq!(of(&mut b, w, 0, 0), json!({"font": "Georgia"}));
}

#[test]
fn what_is_locked_stays_as_it_is() {
    let code = |r: Result<(), Fault>| r.unwrap_err().code;
    let one = |t: &str| vec![vec![Some(t.to_string())]];
    for level in LEVELS {
        let (mut b, s, v) = begin();
        let c: Vec<Id> = b.columns(s).map(|c| c.id).collect();
        set(&mut b, v, at(1, 1, 2, 2), level, json!({"locked": "true"})).unwrap();
        let was = b.copy(v, at(0, 0, 9, 9), EN, false).unwrap();
        let sought = Sought { text: "2".into(), exact: false, whole: false };
        assert_eq!(code(b.enter(v, 1, 1, &one("9"), &how())), "locked_cells", "{level:?}");
        assert_eq!(code(b.paste(v, at(0, 0, 1, 1), "a\t9\nb\t9", &how()).map(drop)), "locked_cells");
        assert_eq!(code(b.empty(v, at(0, 0, 3, 3))), "locked_cells");
        assert_eq!(code(b.fill(v, at(0, 1, 1, 2), at(0, 1, 3, 2), &how())), "locked_cells");
        assert_eq!(code(b.replace(v, &sought, "7", None, EN).map(drop)), "locked_cells");
        assert_eq!(code(b.set_kind(v, c[1], Kind::Text, EN)), "locked_cells");
        assert_eq!(code(b.delete_rows(v, 1, 2)), "locked_cells");
        assert_eq!(code(b.change(&Change::DeleteColumn { column: c[1] }).map(drop)), "locked_cells");
        assert_eq!(code(b.change(&Change::DeleteSheet { sheet: s }).map(drop)), "locked_cells");
        assert_eq!(b.copy(v, at(0, 0, 9, 9), EN, false).unwrap(), was, "{level:?}");
        // Clearing the looks is no way out of it.
        b.clear_style(v, at(0, 0, 3, 3), Level::Sheet).unwrap();
        assert_eq!(code(b.enter(v, 1, 1, &one("9"), &how())), "locked_cells");
        // Unlocked at the cell, it is written, whatever is above.
        set(&mut b, v, at(1, 1, 2, 2), Level::Cells, json!({"locked": "false"})).unwrap();
        b.enter(v, 1, 1, &one("9"), &how()).unwrap();
        b.undo().unwrap();
        b.undo().unwrap();
        // What was done before it was locked can be taken back.
        while b.undo().unwrap() {}
        assert_eq!(b.sheets().count(), 0);
    }
}

#[test]
fn looks_are_kept_in_the_file() {
    let folder = std::env::temp_dir().join(format!("workbook-style-{}", Id::new().plain()));
    let file = folder.join("one.ncwb");
    let desk = Desk::at(folder.join("data")).unwrap();
    let p = desk.new_book().unwrap();
    let s = p.with(|b| b.change(&Change::AddSheet { name: "S".into(), before: None })).unwrap()[0];
    p.with(|b| {
        let (v, _) = b.view(s)?;
        b.paste(v, at(0, 0, 1, 1), "1234.5", &how())?;
        set(b, v, at(0, 0, 1, 1), Level::Columns, json!({"decimals": "2", "grouped": "true"}))?;
        set(b, v, at(0, 0, 1, 1), Level::Cells, json!({"unit": "$", "border_top": "thin red"}))
    })
    .unwrap();
    p.save(Some(&file), false).unwrap();
    p.close(false).unwrap();
    drop(p);
    let p = desk.open(&file, None).unwrap();
    p.with(|b| {
        let (v, _) = b.view(s)?;
        let ids = [b.rows(v, 0, 1)?[0].0];
        let looks = b.looks(v, &ids)?;
        assert_eq!(b.shown(v, 0, 1, EN, 99, Some(&looks))?[0].1[0].as_deref(), Some("$1,234.50"));
        assert_eq!(b.copy(v, at(0, 0, 1, 1), EN, false)?, "1234.5", "what is copied is the value");
        Ok(())
    })
    .unwrap();
    p.close(true).unwrap();
    drop(p);
    std::fs::remove_dir_all(&folder).unwrap();
}

/// `cargo test --release -p workbook-book --test style -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn how_long_many_looks_take() {
    let (mut b, _, v) = begin();
    let n = 1_000_000;
    b.fill(v, at(0, 0, 3, 3), at(0, 0, n, 3), &how()).unwrap();
    let time = |what: &str, t: std::time::Instant| println!("{what} {:?}", t.elapsed());
    let t = std::time::Instant::now();
    set(&mut b, v, at(0, 0, 50_000, 2), Level::Cells, json!({"bold": "true", "fill": "red"})).unwrap();
    time("100,000 cells formatted", t);
    let t = std::time::Instant::now();
    set(&mut b, v, at(0, 0, n, 1), Level::Columns, json!({"italic": "true"})).unwrap();
    time("a column of a million", t);
    let t = std::time::Instant::now();
    for i in 0..100 {
        let from = i * 400;
        let ids: Vec<Id> = b.rows(v, from, 50).unwrap().iter().map(|r| r.0).collect();
        b.looks(v, &ids).unwrap();
    }
    time("a hundred screens of 50 rows with looks", t);
    let t = std::time::Instant::now();
    b.enter(v, 5, 0, &[vec![Some("q".into())]], &how()).unwrap();
    time("a cell", t);
    set(&mut b, v, at(0, 0, 50_000, 2), Level::Cells, json!({"locked": "true"})).unwrap();
    let t = std::time::Instant::now();
    b.enter(v, 60_000, 0, &[vec![Some("q".into())]], &how()).unwrap();
    time("a cell while 100,000 are locked", t);
    let t = std::time::Instant::now();
    b.undo().unwrap();
    b.undo().unwrap();
    time("undone", t);
}
