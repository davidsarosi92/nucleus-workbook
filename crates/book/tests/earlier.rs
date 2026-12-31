// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Earlier states of a file: kept, looked at, gone back to.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use workbook_book::{Area, Change, Desk, Entry, Id, Kind, Language, Level, Paper, Rules, Workbook};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("workbook-earlier-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p.canonicalize().unwrap())
    }
    fn desk(&self) -> Desk {
        Desk::at(self.0.join("data")).unwrap()
    }
    fn file(&self) -> PathBuf {
        self.0.join("Stock.ncwb")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn how() -> Entry {
    Entry { language: Language::En, column: "Column".into(), lenient: false }
}

fn change(p: &Paper, seed: usize) {
    p.with(|b| {
        let sheet = b.sheets().next().unwrap().id;
        let v = b.view(sheet)?.0;
        let n = b.rows(v, 0, 1000)?.len();
        let row = vec![Some(format!("thing {seed}")), Some((seed * 7 % 50).to_string())];
        b.enter(v, if seed.is_multiple_of(3) { n } else { seed % (n + 1) }, 0, &[row], &how())?;
        let at = Area { top: seed % (n + 1), left: 0, bottom: seed % (n + 1) + 1, right: 2 };
        if seed % (n + 1) < n {
            b.set_style(v, at, Level::Cells, &[("bold".to_string(), Some("true".to_string()))].into())?;
        }
        b.close_view(v);
        Ok(())
    })
    .unwrap();
}

/// Everything in it: what it is made of, its rows, and how they look.
fn all(p: &Paper) -> Value {
    p.with(|b: &mut Workbook| {
        let mut d = b.describe();
        d["undo"] = Value::Null;
        d["redo"] = Value::Null;
        let sheets: Vec<Id> = b.sheets().map(|s| s.id).collect();
        for (i, s) in sheets.into_iter().enumerate() {
            let v = b.view(s)?.0;
            let rows = b.rows(v, 0, 100_000)?;
            let ids: Vec<Id> = rows.iter().map(|r| r.0).collect();
            let looks = b.looks(v, &ids)?;
            d["sheets"][i]["rows"] = json!(rows);
            d["sheets"][i]["below"] = json!(b.below(v)?);
            let of = |c: &Option<Vec<usize>>| c.iter().flatten().map(|l| json!(looks.each[*l])).collect();
            d["sheets"][i]["looks"] = json!(looks.cells.iter().map(of).collect::<Vec<Vec<Value>>>());
            b.close_view(v);
        }
        Ok(d)
    })
    .unwrap()
}

fn begin(f: &Folder) -> Paper {
    let p = f.desk().new_book().unwrap();
    p.with(|b| {
        let sheet = b.change(&Change::AddSheet { name: "Stock".into(), before: None })?[0];
        for (name, kind) in [("Name", Kind::Text), ("Count", Kind::Number)] {
            let rules = Rules::default();
            b.change(&Change::AddColumn { sheet, name: name.into(), kind, rules, before: None })?;
        }
        let v = b.view(sheet)?.0;
        b.enter_formula(v, (0, 2), "=Count*2", &how(), Some(true), false)?;
        let column = b.columns(sheet).nth(2).unwrap().id;
        let by = Some("sum".to_string());
        b.change(&Change::SetBelow { column, text: None, by, every: true, language: Language::En })?;
        Ok(())
    })
    .unwrap();
    p
}

fn days_old(path: &Path, days: u64) {
    let f = std::fs::File::options().write(true).open(path).unwrap();
    f.set_modified(SystemTime::now() - Duration::from_secs(days * 86_400)).unwrap();
}

#[test]
fn a_workbook_restored_from_a_backup_is_what_it_was() {
    let f = Folder::new("restored");
    let (desk, path) = (f.desk(), f.file());
    let p = begin(&f);
    let mut states = vec![];
    // Ten days of work: each day's last state is put aside by the next day's first saving.
    for day in (0..10).rev() {
        for i in 0..7 {
            change(&p, day * 7 + i);
            p.save(Some(&path), false).unwrap();
        }
        states.push(all(&p));
        days_old(&path, day as u64);
    }
    p.close(false).unwrap();
    let kept = desk.earlier(&path).unwrap();
    assert_eq!(kept.len(), 9, "one of each day but today");
    for (e, was) in kept.iter().zip(states.iter().rev().skip(1)) {
        let look = desk.open_earlier(&path, e.at, None, None).unwrap();
        assert_eq!(all(&look), *was);
        assert_eq!(look.describe().unwrap()["earlier"]["at"], e.at);
        assert_eq!(look.writable().unwrap_err().code, "read_only");
        assert!(look.save(None, false).is_err());
        look.close(false).unwrap();
    }
    // Back to the third; what was before that is kept too.
    let now = desk.open(&path, None).unwrap();
    assert_eq!(desk.go_back(&path, kept[2].at).unwrap_err().code, "open_elsewhere");
    now.close(false).unwrap();
    desk.go_back(&path, kept[2].at).unwrap();
    let back = desk.open(&path, None).unwrap();
    assert_eq!(all(&back), states[7 - 1]);
    change(&back, 1);
    back.save(None, false).unwrap();
    back.close(false).unwrap();
    let more = desk.earlier(&path).unwrap();
    assert!(more.len() >= 10);
    let look =
        desk.open_earlier(&path, more.iter().find(|e| !kept.contains(e)).unwrap().at, None, None).unwrap();
    assert!([&states[9], &states[6]].contains(&&all(&look)));
}

#[test]
fn a_named_one_stays_and_it_can_be_switched_off() {
    let f = Folder::new("named");
    let (desk, path) = (f.desk(), f.file());
    let p = begin(&f);
    p.save(Some(&path), false).unwrap();
    days_old(&path, 500);
    desk.keep(&path, Some(" Before the audit ")).unwrap();
    change(&p, 3);
    p.save(None, false).unwrap();
    let kept = desk.earlier(&path).unwrap();
    assert_eq!((kept.len(), kept[0].name.as_deref()), (1, Some("Before the audit")));
    desk.drop_earlier(&path, kept[0].at).unwrap();
    assert!(desk.earlier(&path).unwrap().is_empty());
    desk.set("earlier", json!(false)).unwrap();
    days_old(&path, 2);
    p.save(None, false).unwrap();
    assert!(desk.earlier(&path).unwrap().is_empty());
    // Another program's file is none of its states.
    std::fs::write(f.0.join("other.txt"), "no").unwrap();
    assert_eq!(desk.keep(&f.0.join("other.txt"), None).unwrap_err().code, "not_a_workbook");
}

/// With a password nothing of before it can be read any more.
#[test]
fn they_are_sealed_with_the_workbook() {
    let f = Folder::new("sealed");
    let (desk, path) = (f.desk(), f.file());
    let p = begin(&f);
    change(&p, 0);
    p.save(Some(&path), false).unwrap();
    days_old(&path, 3);
    let was = all(&p);
    p.save(None, false).unwrap();
    let at = desk.earlier(&path).unwrap()[0].at;
    let fails = |password: Option<&str>| desk.open_earlier(&path, at, password, None).err().map(|e| e.code);
    assert_eq!(fails(None), None);
    p.set_password(Some("one")).unwrap();
    assert_eq!(fails(None), None, "the file has none either, until it is saved");
    p.save(None, false).unwrap();
    assert_eq!((fails(None), fails(Some("no"))), (Some("locked"), Some("wrong_password")));
    assert_eq!(all(&desk.open_earlier(&path, at, Some("one"), None).unwrap()), was);
    assert_eq!(desk.earlier(&path).unwrap().iter().filter(|e| e.at == at).count(), 1, "its time stays");
    p.set_password(Some("two")).unwrap();
    p.save(None, false).unwrap();
    assert_eq!((fails(Some("one")), fails(Some("two"))), (Some("wrong_password"), None));
    p.set_password(None).unwrap();
    p.save(None, false).unwrap();
    assert_eq!(fails(None), None);
    p.close(false).unwrap();
}
