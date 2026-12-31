// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sorting, filtering, searching, saved views, and columns that are made to
//! hold something else.

use serde_json::json;
use workbook_book::{Area, Change, Entry, Id, Kind, Language, Look, Rules, Sought, Workbook};

const HU: Language = Language::Hu;

fn how() -> Entry {
    Entry { language: HU, column: "Oszlop".into(), lenient: false }
}

fn at(top: usize, left: usize, bottom: usize, right: usize) -> Area {
    Area { top, left, bottom, right }
}

/// A sheet with `text` pasted into it, and its window.
fn with(text: &str) -> (Workbook, Id, u64) {
    let mut b = Workbook::in_memory().unwrap();
    let s = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let (v, _) = b.view(s).unwrap();
    b.paste(v, at(0, 0, 1, 1), text, &how()).unwrap();
    (b, s, v)
}

fn ids(b: &Workbook, s: Id) -> Vec<Id> {
    b.columns(s).map(|c| c.id).collect()
}

fn all(b: &mut Workbook, v: u64) -> String {
    b.copy(v, at(0, 0, 10_000, 50), HU, false).unwrap()
}

fn look(v: serde_json::Value) -> Look {
    serde_json::from_value(v).unwrap()
}

const GOODS: &str = "zár\t3\nábra\t10\ncsavar\t2\ncukor\t\nablak\t10";

#[test]
fn sorting_moves_no_row_of_the_sheet() {
    let (mut b, s, v) = with(GOODS);
    let c = ids(&b, s);
    b.look(v, look(json!({"sort": [{"column": c[0]}]})), HU).unwrap();
    assert_eq!(all(&mut b, v), "ablak\t10\nábra\t10\ncukor\t\ncsavar\t2\nzár\t3");
    // Empty cells are last either way, and equals are told apart by the next.
    b.look(v, look(json!({"sort": [{"column": c[1], "down": true}, {"column": c[0]}]})), HU).unwrap();
    assert_eq!(all(&mut b, v), "ablak\t10\nábra\t10\nzár\t3\ncsavar\t2\ncukor\t");
    let (other, _) = b.view(s).unwrap();
    assert_eq!(all(&mut b, other), GOODS);
    b.look(v, Look::default(), HU).unwrap();
    assert_eq!(all(&mut b, v), GOODS);
}

#[test]
fn rows_pass_every_filter() {
    let (mut b, s, v) = with(GOODS);
    let c = ids(&b, s);
    let mut of = |f: serde_json::Value| {
        b.look(v, look(json!({"filters": f})), HU).unwrap();
        all(&mut b, v)
    };
    assert_eq!(of(json!([{"column": c[0], "is": "containing", "text": "ABR"}])), "ábra\t10");
    assert_eq!(of(json!([{"column": c[1], "is": "between", "min": "3"}])), "zár\t3\nábra\t10\nablak\t10");
    assert_eq!(of(json!([{"column": c[1], "is": "one_of", "values": [null, "2"]}])), "csavar\t2\ncukor\t");
    assert_eq!(of(json!([{"column": c[1], "is": "empty"}])), "cukor\t");
    assert_eq!(
        of(
            json!([{"column": c[1], "is": "not_empty"}, {"column": c[0], "is": "not_containing", "text": "ab"}])
        ),
        "zár\t3\ncsavar\t2"
    );
    // What there is to choose from: by the other filters, not by its own.
    b.look(
        v,
        look(json!({"filters": [{"column": c[0], "is": "containing", "text": "r"},
                                {"column": c[1], "is": "between", "max": "2"}]})),
        HU,
    )
    .unwrap();
    let d = b.different(v, c[1], HU, 3).unwrap();
    assert_eq!(d["all"], false);
    let shown: Vec<_> = d["values"].as_array().unwrap().iter().map(|v| v["shown"].clone()).collect();
    assert_eq!(shown, [json!(null), json!("2"), json!("3")]);
}

#[test]
fn what_is_changed_in_a_look_stays_where_it_is() {
    let (mut b, s, v) = with(GOODS);
    let c = ids(&b, s);
    b.look(
        v,
        look(json!({"sort": [{"column": c[0]}], "filters": [{"column": c[1], "is": "not_empty"}]})),
        HU,
    )
    .unwrap();
    let was = "ablak\t10\nábra\t10\ncsavar\t2\nzár\t3";
    assert_eq!(all(&mut b, v), was);
    b.enter(v, 0, 0, &[vec![Some("zzz".into())]], &how()).unwrap();
    assert_eq!(all(&mut b, v), was.replace("ablak", "zzz"), "it does not run away");
    b.undo().unwrap();
    // Rows deleted come back to where they were.
    b.delete_rows(v, 1, 3).unwrap();
    assert_eq!(all(&mut b, v), "ablak\t10\nzár\t3");
    b.undo().unwrap();
    assert_eq!(all(&mut b, v), was);
    // New ones are where they were asked for, in the sheet too.
    b.insert_rows(v, 1, 1).unwrap();
    assert_eq!(all(&mut b, v), "ablak\t10\n\t\nábra\t10\ncsavar\t2\nzár\t3");
    let (other, _) = b.view(s).unwrap();
    assert_eq!(all(&mut b, other), "zár\t3\n\t\nábra\t10\ncsavar\t2\ncukor\t\nablak\t10");
    b.undo().unwrap();
    b.redo().unwrap();
    assert_eq!(all(&mut b, v), "ablak\t10\n\t\nábra\t10\ncsavar\t2\nzár\t3");
    b.undo().unwrap();
    // A paste writes only what is seen.
    b.paste(v, at(0, 1, 4, 2), "1", &how()).unwrap();
    assert_eq!(all(&mut b, other), "zár\t1\nábra\t1\ncsavar\t1\ncukor\t\nablak\t1");
    b.enter(v, 4, 0, &[vec![Some("új".into())]], &how()).unwrap();
    assert!(all(&mut b, v).ends_with("zár\t1\núj\t"));
}

#[test]
fn hidden_columns_are_passed_over() {
    let (mut b, s, v) = with("a\t1\tx\nb\t2\ty");
    let c = ids(&b, s);
    b.look(v, look(json!({"hidden": [c[1]]})), HU).unwrap();
    assert_eq!(all(&mut b, v), "a\tx\nb\ty");
    b.enter(v, 0, 1, &[vec![Some("X".into()), Some("új".into())]], &how()).unwrap();
    b.look(v, Look::default(), HU).unwrap();
    assert_eq!(all(&mut b, v), "a\t1\tX\túj\nb\t2\ty\t");
    assert_eq!(b.columns(s).last().unwrap().name, "Oszlop 4", "no name twice");
}

#[test]
fn something_is_found_and_replaced() {
    let (mut b, s, v) = with("Tükör\t12\nkör\t21\ntükörfúró\t1200,5\nlap\t5");
    let sought = |text: &str, exact, whole| Sought { text: text.into(), exact, whole };
    let mut next = |t: &Sought, from, back| b.search(v, t, from, back, HU).unwrap();
    assert_eq!(next(&sought("tukor", false, false), (0, 0), false), Some((2, 0)));
    assert_eq!(next(&sought("tukor", false, false), (2, 0), false), Some((0, 0)), "round the end");
    assert_eq!(next(&sought("kör", true, false), (0, 0), true), Some((2, 0)));
    assert_eq!(next(&sought("kor", false, true), (1, 0), false), Some((1, 0)), "back to itself");
    assert_eq!(next(&sought("00,5", false, false), (0, 0), false), Some((2, 1)), "as it is shown");
    assert_eq!(next(&sought("nincs", false, false), (0, 0), false), None);
    assert_eq!(b.replace(v, &sought("kor", false, false), "KÖR", None, HU).unwrap(), 3);
    assert_eq!(all(&mut b, v), "TüKÖR\t12\nKÖR\t21\ntüKÖRfúró\t1200,5\nlap\t5");
    assert_eq!(b.replace(v, &sought("1", false, false), "3", Some((1, 1)), HU).unwrap(), 1);
    // What would be no number is in the way of all.
    let e = b.replace(v, &sought("2", false, false), "ab", None, HU).unwrap_err();
    assert_eq!((e.code, e.with["count"].clone()), ("not_a_number", json!(3)));
    assert_eq!(all(&mut b, v), "TüKÖR\t12\nKÖR\t23\ntüKÖRfúró\t1200,5\nlap\t5");
    assert_eq!(b.columns(s).count(), 2);
}

#[test]
fn views_are_kept_and_the_last_look_too() {
    let folder = std::env::temp_dir().join(format!("workbook-look-{}", Id::new().plain()));
    let l;
    {
        let mut b = Workbook::open(&folder).unwrap();
        let s = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
        let (v, _) = b.view(s).unwrap();
        b.paste(v, at(0, 0, 1, 1), GOODS, &how()).unwrap();
        l = look(
            json!({"sort": [{"column": ids(&b, s)[0]}], "frozen": 1, "widths": {ids(&b, s)[1].to_string(): 80.5}}),
        );
        let save = |l: &Look, name: &str| Change::SaveView { sheet: s, name: name.into(), look: l.clone() };
        let id = b.change(&save(&l, "Név szerint")).unwrap()[0];
        assert_eq!(b.change(&save(&Look::default(), "név SZERINT")).unwrap()[0], id, "the same one");
        b.undo().unwrap();
        b.look(v, l.clone(), HU).unwrap();
        let undo = b.undoable();
        b.keep_look(v).unwrap();
        let n = b.changes().unwrap();
        b.keep_look(v).unwrap();
        assert_eq!((b.undoable(), b.changes().unwrap()), (undo, n), "nothing to undo, and kept once");
    }
    let mut b = Workbook::open(&folder).unwrap();
    let s = b.sheets().next().unwrap().id;
    assert_eq!(b.last_look(s), l);
    let views = b.describe()["sheets"][0]["views"].clone();
    assert_eq!((&views[0]["name"], &views[0]["look"]), (&json!("Név szerint"), &json!(l)));
    b.change(&Change::DeleteView { view: views[0]["id"].as_str().unwrap().parse().unwrap() }).unwrap();
    assert_eq!(b.describe()["sheets"][0]["views"], json!([]));
    drop(b);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_row_becomes_the_names() {
    let (mut b, s, v) = with("Termék\tÁr\tNap\tÁr\ncsavar\t1,5\t2026.12.30.\t\nanya\t2\t2027.01.02.\tx");
    b.names_from(v, 0, HU).unwrap();
    let is: Vec<_> = b.columns(s).map(|c| (c.name.clone(), c.kind)).collect();
    let want = [("Termék", Kind::Text), ("Ár", Kind::Number), ("Nap", Kind::Date), ("Ár 2", Kind::Text)];
    assert_eq!(is, want.map(|(n, k)| (n.to_string(), k)));
    assert_eq!(all(&mut b, v), "csavar\t1,5\t2026. 12. 30.\t\nanya\t2\t2027. 01. 02.\tx");
    b.undo().unwrap();
    assert!(all(&mut b, v).starts_with("Termék\tÁr"));
}

/// Every kind into every other, with values of all sorts: it is done, and
/// nothing is lost by it, or the cells in the way are told and nothing is
/// changed. Taking it back gives what there was.
#[test]
fn every_kind_becomes_another_or_nothing_changes() {
    let some: [(Kind, &[&str]); 6] = [
        (Kind::Text, &["12", "1,5", "igen", "nem", "2026.12.30.", "2026.12.30. 14:05", "szó", " x ", "007"]),
        (Kind::Number, &["0", "1", "-12,5", "2026", "123456789012345678901234567890"]),
        (Kind::Date, &["2026.12.30.", "2024.02.29."]),
        (Kind::Moment, &["2026.12.30. 14:05", "2026.12.30. 00:00", "2027.01.02. 00:00:07"]),
        (Kind::Truth, &["igen", "nem"]),
        (Kind::Choice, &["12", "igen", "kész"]),
    ];
    let (mut did, mut did_not) = (0, 0);
    for (from, values) in some {
        for to in Kind::ALL {
            // Each value alone, then all of them.
            for these in values.iter().map(|v| vec![*v]).chain([values.to_vec()]) {
                let mut b = Workbook::in_memory().unwrap();
                let s = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
                let choices =
                    if from == Kind::Choice { these.iter().map(|v| v.to_string()).collect() } else { vec![] };
                let rules = Rules { choices, ..Rules::default() };
                let add = Change::AddColumn { sheet: s, name: "O".into(), kind: from, rules, before: None };
                let c = b.change(&add).unwrap()[0];
                let (v, _) = b.view(s).unwrap();
                let mut cells: Vec<_> = these.iter().map(|t| vec![Some(t.to_string())]).collect();
                cells.push(vec![None]);
                b.enter(v, 0, 0, &cells, &how()).unwrap();
                let (was, columns, n) =
                    (all(&mut b, v), format!("{:?}", b.describe()["sheets"]), b.changes().unwrap());
                let preview = b.preview_kind(v, c, to, HU);
                match b.set_kind(v, c, to, HU) {
                    Ok(()) => {
                        assert!(preview.is_ok());
                        did += 1;
                        assert_eq!(b.columns(s).next().unwrap().kind, to);
                        let now = b.rows(v, 0, 100).unwrap();
                        assert_eq!(now.len(), these.len() + 1);
                        assert!(
                            now[..these.len()].iter().all(|r| r.1[0].is_some()),
                            "{from:?} {to:?} {these:?}"
                        );
                        // Back to what it was, it is the same value, but for a text's own way of writing it.
                        if from != to && from != Kind::Text {
                            b.set_kind(v, c, from, HU).unwrap();
                            assert_eq!(all(&mut b, v), was, "{from:?} {to:?}");
                            b.undo().unwrap();
                        }
                        if from != to {
                            b.undo().unwrap();
                        }
                    }
                    Err(e) => {
                        assert_eq!(preview.unwrap_err().code, e.code);
                        did_not += 1;
                        assert!(e.with["count"].as_u64().unwrap() > 0);
                        assert!(e.with["cells"][0]["with"]["typed"].is_string());
                        assert_eq!(b.changes().unwrap(), n);
                    }
                }
                assert_eq!(all(&mut b, v), was, "{from:?} {to:?}");
                assert_eq!(format!("{:?}", b.describe()["sheets"]), columns);
            }
        }
    }
    assert!(did > 60 && did_not > 60, "{did} {did_not}");
}

/// `cargo test --release -p workbook-book --test look -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn how_long_a_million_rows_take() {
    let mut b = Workbook::in_memory().unwrap();
    let s = b.change(&Change::AddSheet { name: "Lap".into(), before: None }).unwrap()[0];
    let (v, _) = b.view(s).unwrap();
    let text: String = (0..1_000_000u64)
        .map(|i| {
            format!(
                "{} {}\t{}\n",
                ["Csavar", "Ékszíj", "őrlő", "zsanér"][i as usize % 4],
                i * 7919 % 1_000_003,
                i * 31 % 997
            )
        })
        .collect();
    let t = std::time::Instant::now();
    b.paste(v, at(0, 0, 1, 1), &text, &how()).unwrap();
    println!("paste {:?}", t.elapsed());
    let c = ids(&b, s);
    let mut time = |what: &str, f: &mut dyn FnMut(&mut Workbook)| {
        let t = std::time::Instant::now();
        f(&mut b);
        println!("{what} {:?}", t.elapsed());
    };
    time("sort by text", &mut |b| assert!(b.look(v, look(json!({"sort": [{"column": c[0]}]})), HU).is_ok()));
    time("sort by number", &mut |b| {
        assert!(b.look(v, look(json!({"sort": [{"column": c[1]}]})), HU).is_ok())
    });
    let f = json!({"filters": [{"column": c[0], "is": "containing", "text": "ekszij 77"}]});
    time("filter", &mut |b| assert!(b.look(v, look(f.clone()), HU).is_ok()));
    time("no look", &mut |b| assert!(b.look(v, Look::default(), HU).is_ok()));
    time("different", &mut |b| assert!(b.different(v, c[1], HU, 1000).is_ok()));
    let sought = Sought { text: "nincs ilyen".into(), exact: false, whole: false };
    time("search in vain", &mut |b| assert!(b.search(v, &sought, (0, 0), false, HU).unwrap().is_none()));
    time("number to text", &mut |b| b.set_kind(v, c[1], Kind::Text, HU).unwrap());
}
