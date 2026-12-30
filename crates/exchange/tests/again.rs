// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A file that comes again: the same one changes nothing, another only what
//! differs, and what is the user's own stays.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use workbook_book::{Change, Id, Kind, Rules, Set, Workbook};
use workbook_exchange::{Import, compare, import, look, look_for};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let f = std::env::temp_dir().join(format!("workbook-again-{}", Id::new().plain()));
        std::fs::create_dir(&f).unwrap();
        Self(f)
    }

    fn put(&self, name: &str, text: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn how(sheets: Value) -> Import {
    serde_json::from_value(json!({"language": "en", "column": "Column", "sheets": sheets})).unwrap()
}

/// Into the sheet it went into before.
fn again(b: &mut Workbook, p: &Path, more: Value) -> Value {
    let known = look_for(p, &how(json!({})), b).unwrap()["sheets"][0]["known"].clone();
    assert!(known.is_string(), "it is known again");
    let mut into = json!({"sheet": known});
    into.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let how = how(json!({"0": {"into": into}}));
    let d = compare(b, p, &how, 0).unwrap();
    import(b, p, &how).unwrap();
    d
}

/// All rows, in order, by the names of the columns.
fn rows(b: &mut Workbook, sheet: Id) -> Vec<BTreeMap<String, String>> {
    let names: Vec<String> = b.columns(sheet).map(|c| c.name.clone()).collect();
    let (v, n) = b.view(sheet).unwrap();
    let all = b.rows(v, 0, n).unwrap();
    b.close_view(v);
    all.into_iter()
        .map(|(_, r)| names.iter().cloned().zip(r).filter_map(|(k, v)| Some((k, v?))).collect())
        .collect()
}

fn own_column(b: &mut Workbook, sheet: Id, name: &str) -> Id {
    let c = Change::AddColumn {
        sheet,
        name: name.into(),
        kind: Kind::Text,
        rules: Rules::default(),
        before: None,
    };
    b.change(&c).unwrap()[0]
}

fn set(b: &mut Workbook, sheet: Id, row: usize, column: Id, value: &str) {
    let (v, _) = b.view(sheet).unwrap();
    let row = b.rows(v, row, 1).unwrap()[0].0;
    let cells = vec![Set { row, column, value: Some(value.into()) }];
    b.change(&Change::SetCells { sheet, cells }).unwrap();
}

#[test]
fn a_price_list_comes_again() {
    let f = Folder::new();
    let first = f.put("prices-11.csv", "Code,Name,Price\nA1,Bolt,10.50\nA2,Nut,3\nA3,Washer,1\n");
    let mut b = Workbook::in_memory().unwrap();
    let s = import(&mut b, &first, &how(json!({}))).unwrap().0[0];
    let note = own_column(&mut b, s, "Note");
    set(&mut b, s, 1, note, "ask first");
    let (before, was) = (b.changes().unwrap(), rows(&mut b, s));

    // The same once more: nothing, not even something to undo.
    let d = again(&mut b, &first, json!({}));
    assert_eq!(
        (&d["same"], &d["new"], &d["changed"], &d["gone"]),
        (&json!(3), &json!(0), &json!(0), &json!(0))
    );
    let steps = b.undoable();
    again(&mut b, &first, json!({}));
    assert_eq!((b.undoable(), rows(&mut b, s)), (steps, was.clone()));
    // At most how the rows were known was remembered.
    assert!(b.changes().unwrap() <= before + 1);

    // The next month's: another order, a price changed, one new, one gone, a
    // column more, and one that is called as the user's own.
    let next = f.put(
        "prices-12.csv",
        "Name,Code,Price,Unit,Note\nNut,A2,3.20,piece,new price\nBolt,A1,10.5,piece,\nHinge,A4,250,pair,\n",
    );
    let d = again(&mut b, &next, json!({}));
    assert_eq!(
        (&d["same"], &d["new"], &d["changed"], &d["gone"]),
        (&json!(1), &json!(1), &json!(1), &json!(1))
    );
    assert_eq!(d["cells"], json!([{"row": 2, "name": "A2", "column": "Price", "was": "3", "is": "3.2"}]));
    assert_eq!(d["gone_rows"], json!([{"row": 3, "name": "A3"}]));
    let now = rows(&mut b, s);
    assert_eq!(now.len(), 4, "what is missing stays unless it is asked");
    let nut = &now[1];
    assert_eq!((&nut["Price"][..], &nut["Note"][..], &nut["Note 2"][..]), ("3.2", "ask first", "new price"));
    assert_eq!((&now[3]["Name"][..], &now[3]["Unit"][..]), ("Hinge", "pair"));
    // One step takes all of it back.
    b.undo().unwrap();
    assert_eq!(rows(&mut b, s), was);
    b.redo().unwrap();
    assert_eq!(rows(&mut b, s), now);
    // Asked, what is missing goes.
    again(&mut b, &next, json!({"delete": true}));
    assert_eq!(rows(&mut b, s).len(), 3);
}

#[test]
fn renamed_and_deleted_columns_are_remembered() {
    let f = Folder::new();
    let p = f.put("a.csv", "Code,Name,Price\nA1,Bolt,10\nA2,Nut,3\n");
    let mut b = Workbook::in_memory().unwrap();
    let s = import(&mut b, &p, &how(json!({}))).unwrap().0[0];
    let ids: Vec<Id> = b.columns(s).map(|c| c.id).collect();
    b.change(&Change::RenameColumn { column: ids[1], name: "What".into() }).unwrap();
    b.change(&Change::DeleteColumn { column: ids[2] }).unwrap();
    f.put("a.csv", "Code,Name,Price\nA1,Bolt M8,11\nA2,Nut,4\n");
    again(&mut b, &p, json!({}));
    let now = rows(&mut b, s);
    assert_eq!(now[0], BTreeMap::from([("Code".into(), "A1".into()), ("What".into(), "Bolt M8".into())]));
}

#[test]
fn a_statement_without_a_key_grows() {
    let f = Folder::new();
    // Two that are the same are two, and equal amounts are no key.
    let one =
        f.put("nov.csv", "Day,Text,Amount\n2026-11-02,Card,-5\n2026-11-02,Card,-5\n2026-11-09,Pay,900\n");
    let two =
        f.put("dec.csv", "Day,Text,Amount\n2026-11-09,Pay,900\n2026-12-01,Rent,-400\n2026-12-01,Card,-5\n");
    let mut b = Workbook::in_memory().unwrap();
    let s = import(&mut b, &one, &how(json!({}))).unwrap().0[0];
    assert_eq!(again(&mut b, &one, json!({}))["same"], 3);
    let d = again(&mut b, &two, json!({}));
    assert_eq!(
        (&d["key"], &d["new"], &d["same"], &d["changed"]),
        (&json!("whole"), &json!(2), &json!(1), &json!(0))
    );
    assert_eq!(rows(&mut b, s).len(), 5);
}

#[test]
fn what_does_not_fit_is_told_and_left() {
    let f = Folder::new();
    let p = f.put("a.csv", "Code,Price\nA1,10\nA2,3\nA3,7\n");
    let mut b = Workbook::in_memory().unwrap();
    let s = import(&mut b, &p, &how(json!({}))).unwrap().0[0];
    f.put("a.csv", "Code,Price\nA1,on request\nA2,4\nA3,7\n,99\n");
    let d = again(&mut b, &p, json!({}));
    assert_eq!((&d["unfit"], &d["changed"], &d["new"]), (&json!(1), &json!(1), &json!(1)));
    let prices: Vec<String> = rows(&mut b, s).into_iter().map(|r| r["Price"].clone()).collect();
    assert_eq!(prices, ["10", "4", "7", "99"]);
    // One without a code is there once, however often it comes.
    let d = again(&mut b, &p, json!({}));
    assert_eq!((&d["same"], &d["new"], &d["changed"]), (&json!(4), &json!(0), &json!(0)));
}

#[test]
fn what_is_out_of_the_ordinary_is_shown() {
    let f = Folder::new();
    let mut text = String::from("Code,Amount,Day,Place\n");
    for i in 0..40 {
        let amount = match i {
            7 => "n/a".into(),
            _ => (100 + i).to_string(),
        };
        let day = if i == 9 { "12/30/2026".into() } else { format!("2026-12-{:02}", i % 28 + 1) };
        let place = if i == 11 { "" } else { "here" };
        text += &format!("K{i},{amount},{day},{place}\n");
    }
    text += "K3,103,2026-12-04,here\n";
    let p = f.put("a.csv", &text);
    let checks = |h: Value| look(&p, &how(h)).unwrap()["sheets"][0].clone();
    let s = checks(json!({}));
    assert_eq!(
        s["checks"],
        json!([
            {"code": "doubles", "column": null, "count": 1, "rows": [42], "kind": null},
            {"code": "mostly", "column": 1, "count": 1, "rows": [9], "kind": "number"},
            {"code": "date_forms", "column": 2, "count": 1, "rows": [11], "kind": null},
            {"code": "empty", "column": 3, "count": 1, "rows": [13], "kind": null},
        ])
    );
    // Mended as proposed, only what was asked is changed.
    let mend = json!({"0": {"no_doubles": true, "kinds": {"1": "number"}, "loose": [1]}});
    assert_eq!(checks(mend.clone())["columns"][1]["kind"], "number");
    let mut b = Workbook::in_memory().unwrap();
    let s = import(&mut b, &p, &how(mend)).unwrap().0[0];
    let all = rows(&mut b, s);
    assert_eq!((all.len(), all[7].get("Amount"), &all[8]["Amount"][..]), (40, None, "108"));
    // The doubles are left out the next time too.
    assert_eq!(again(&mut b, &p, json!({}))["same"], 40);

    // One value gone wrong makes the names no less names.
    let rows: String = (0..20).map(|i| format!("P{i},{}\n", if i == 3 { "n/a" } else { "5" })).collect();
    let s =
        look(&f.put("d.csv", &format!("Code,Price\n{rows}")), &how(json!({}))).unwrap()["sheets"][0].clone();
    assert_eq!((&s["names"], &s["checks"][0]["code"]), (&json!(0), &json!("mostly")));

    let far = |n: i64| {
        let rows: String = (0..50).map(|i| format!("{}\n", if i == 20 { n } else { 100 + i })).collect();
        look(&f.put("b.csv", &format!("Price\n{rows}")), &how(json!({}))).unwrap()["sheets"][0]["checks"]
            .clone()
    };
    assert_eq!(far(120), json!([]));
    assert_eq!(far(12000)[0]["code"], "far");
    // A code keeps its zeros, and is no number gone wrong.
    let codes: String = (0..20).map(|i| format!("{i:03}\n")).collect();
    let p = f.put("c.csv", &format!("Code\n{codes}X1\n"));
    assert_eq!(look(&p, &how(json!({}))).unwrap()["sheets"][0]["checks"], json!([]));
}

/// Files made at random, each after another: after each the sheet has what the
/// file has, the user's own column stays with its rows, and the same file once
/// more changes nothing. `AGAIN_RUNS`, `AGAIN_SEED`.
#[test]
fn any_file_after_any_other() {
    let of = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let f = Folder::new();
    let seeds = of("AGAIN_SEED").map_or(0..of("AGAIN_RUNS").unwrap_or(25), |s| s..s + 1);
    for seed in seeds {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 20) as usize % n
        };
        let mut b = Workbook::in_memory().unwrap();
        let (mut sheet, mut own, mut notes) = (None, None, BTreeMap::<String, String>::new());
        for round in 0..4 {
            let mut keys: Vec<usize> = (0..20).filter(|_| next(3) > 0).collect();
            if keys.len() < 2 {
                keys = vec![1, 2];
            }
            for i in (1..keys.len()).rev() {
                keys.swap(i, next(i + 1));
            }
            let mut text = String::from("Key,A,B\n");
            for k in &keys {
                let a = ["", "1", "2.50", "x"][next(3)];
                text += &format!("k{k},{a},{}\n", ["", "red", "\"a, \"\"b\"\"\"", "é"][next(4)]);
            }
            let p = f.put(&format!("{seed}-{round}.csv"), &text);
            let file: BTreeMap<String, BTreeMap<String, String>> = {
                let mut c = Workbook::in_memory().unwrap();
                let s = import(&mut c, &p, &how(json!({}))).unwrap().0[0];
                rows(&mut c, s).into_iter().map(|r| (r["Key"].clone(), r)).collect()
            };
            let s = match sheet {
                None => import(&mut b, &p, &how(json!({}))).unwrap().0[0],
                Some(s) => {
                    let known = json!({"0": {"into": {"sheet": s, "delete": true,
                        "key": {"column": b.columns(s).next().unwrap().id}}}});
                    let was = rows(&mut b, s);
                    import(&mut b, &p, &how(known.clone())).unwrap();
                    let now = rows(&mut b, s);
                    let steps = b.undoable();
                    import(&mut b, &p, &how(known)).unwrap();
                    assert_eq!(b.undoable(), steps, "seed {seed}: the same changes nothing");
                    if now != was {
                        b.undo().unwrap();
                        assert_eq!(rows(&mut b, s), was, "seed {seed}: undone");
                        b.redo().unwrap();
                        assert_eq!(rows(&mut b, s), now, "seed {seed}: done again");
                    }
                    s
                }
            };
            sheet = Some(s);
            let own = *own.get_or_insert_with(|| own_column(&mut b, s, "Mine"));
            let now = rows(&mut b, s);
            notes.retain(|k, _| file.contains_key(k));
            assert_eq!(now.len(), file.len(), "seed {seed}");
            for r in &now {
                let mut r = r.clone();
                assert_eq!(r.remove("Mine").as_ref(), notes.get(&r["Key"]), "seed {seed}: own ones stay");
                assert_eq!(r, file[&r["Key"]], "seed {seed}");
            }
            let at = next(now.len());
            notes.insert(now[at]["Key"].clone(), format!("n{round}"));
            set(&mut b, s, at, own, &format!("n{round}"));
        }
    }
}
