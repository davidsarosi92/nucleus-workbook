// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Several people work in one workbook, all of it as in the program: sheets,
//! columns and rows come and go, the hub is away now and then, and somebody
//! closes the workbook. In the end everybody has the same, and every value
//! anybody wrote is in it, or was, or is asked about (`PLAN.md` 4.2).
//!
//! `SYNC_RUNS=50 cargo test -p workbook-hub --release --test live`

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use nucleus_client::{Client, Config, Value};
use nucleus_embedded::Database;
use workbook_book::{
    Area, Change, Desk, Entry, Id, Kind, Language, Level, Look, Paper, Rules, Set, Workbook,
};
use workbook_hub::{Host, Role};
use workbook_share::copied;
use workbook_share::here::Place;
use workbook_share::live::Live;
use workbook_share::reach::{Device, Way, join};

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn folder() -> Folder {
    Folder(std::env::temp_dir().join(format!("workbook-live-{}", Id::new())))
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

fn column(sheet: Id, name: &str, kind: Kind) -> Change {
    Change::AddColumn { sheet, name: name.into(), kind, rules: Rules::default(), before: None }
}

fn set(sheet: Id, row: Id, column: Id, value: &str) -> Change {
    Change::SetCells { sheet, cells: vec![Set { row, column, value: Some(value.into()) }] }
}

/// A sheet of texts with some rows: the workbook, the sheet, its columns and rows.
fn goods(rows: usize) -> (Workbook, Id, Vec<Id>, Vec<Id>) {
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let columns: Vec<Id> =
        ["A", "B", "C"].iter().map(|n| b.change(&column(sheet, n, Kind::Text)).unwrap()[0]).collect();
    let new = Change::AddRows { sheet, rows: vec![Default::default(); rows], before: None };
    let rows = b.change(&new).unwrap();
    (b, sheet, columns, rows)
}

/// Somebody at their computer.
struct Person {
    desk: Desk,
    way: Way,
    open: Option<(Arc<Paper>, Arc<Live>)>,
}

impl Person {
    fn come(host: &Host, book: Id, who: Id, at: &Path) -> Self {
        let link = host.invite(book, who, &[]).unwrap();
        let (way, name) = join(&link, &Device::new().unwrap(), "", "laptop").unwrap();
        let desk = Desk::at(at).unwrap();
        let paper = Arc::new(copied(&desk, way.clone(), name).unwrap());
        let live = Live::start(&paper, way.clone(), false).unwrap();
        Self { desk, way, open: Some((paper, live)) }
    }

    fn with<T>(&self, f: impl FnOnce(&mut Workbook) -> Result<T, workbook_book::Fault>) -> T {
        self.open.as_ref().unwrap().0.with(f).unwrap()
    }

    fn live(&self) -> &Live {
        &self.open.as_ref().unwrap().1
    }

    /// Closes it, and opens it again.
    fn again(&mut self) {
        let (paper, live) = self.open.take().unwrap();
        live.stop();
        paper.close(false).unwrap();
        let id = paper.id();
        drop(paper);
        let start = Instant::now();
        // A round that is just being made still has it.
        let paper = loop {
            match self.desk.open_shared(id) {
                Ok(p) => break Arc::new(p),
                Err(e) => assert!(e.code == "open_elsewhere" && start.elapsed().as_secs() < 5, "{e}"),
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let live = Live::start(&paper, self.way.clone(), false).unwrap();
        self.open = Some((paper, live));
    }

    /// All that is shared, as text.
    fn all(&self) -> BTreeMap<String, Vec<String>> {
        self.with(|b| Ok(dump(&mut client(b.engine().database()))))
    }
}

fn client(db: &Database) -> Client {
    Client::over(Box::new(db.connect().unwrap()), Config::default()).unwrap()
}

fn texts(c: &mut Client, sql: &str) -> Vec<Vec<Option<String>>> {
    let rows = c.rows(sql, &[]).unwrap_or_else(|e| panic!("{sql}: {e}"));
    let text = |v| match v {
        Value::Null => None,
        Value::Text(s) | Value::Json(s) => Some(s),
        other => panic!("{sql}: {other:?}"),
    };
    rows.into_iter().map(|r| r.into_iter().map(text).collect()).collect()
}

fn dump(c: &mut Client) -> BTreeMap<String, Vec<String>> {
    let mut tables = workbook_share::copy::tables(c).unwrap();
    // A sheet the hub refused leaves its empty table where it was made.
    let sheets: Vec<String> = texts(c, "SELECT 's_' || replace(id::text, '-', '') FROM wb_sheet")
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    tables.retain(|t| !t.starts_with("s_") || sheets.contains(t));
    let of = |t: String| {
        let sql = format!("SELECT to_json(t)::text FROM {t} AS t");
        let rows = texts(c, &sql).into_iter().map(|mut r| r.remove(0).unwrap());
        // Columns came in another order here and there.
        let sorted = rows.map(|r| serde_json::from_str::<BTreeMap<String, serde_json::Value>>(&r).unwrap());
        let mut rows: Vec<String> = sorted.map(|r| format!("{r:?}")).collect();
        rows.sort();
        (t, rows)
    };
    tables.into_iter().map(of).collect()
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is() {
        assert!(start.elapsed() < Duration::from_secs(60), "{what} does not come");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Nothing waits, and everybody has the same.
fn even(people: &[Person]) {
    let start = Instant::now();
    loop {
        let quiet = people.iter().all(|p| p.with(|b| b.sync_waiting()) == 0);
        let all: Vec<_> = people.iter().map(Person::all).collect();
        if quiet && all.iter().all(|a| *a == all[0]) {
            return;
        }
        if start.elapsed() > Duration::from_secs(60) {
            for p in people {
                eprintln!("{:?}", p.live().state(0, Duration::ZERO));
                let why = "SELECT table_name || ' ' || code || ' ' || message || ' ' || coalesce(after::text, '') FROM nc_sync_refused";
                eprintln!("{:#?}", p.with(|b| Ok(texts(&mut client(b.engine().database()), why))));
            }
            eprintln!("{:#?}", all[0]["wb_sheet"]);
            for (t, rows) in &all[0] {
                for (i, a) in all.iter().enumerate().skip(1) {
                    if a.get(t) != Some(rows) {
                        eprintln!("{t}: 0 has {rows:#?}\n{i} has {:#?}", a.get(t));
                    }
                }
            }
            panic!("they do not become the same");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

const LOG: [&str; 7] = [
    "CREATE TABLE log (n bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, of text, old text, new text)",
    "GRANT SELECT, INSERT ON log TO wb_owner",
    "GRANT USAGE ON SEQUENCE log_n_seq TO wb_owner",
    "GRANT USAGE ON SEQUENCE log_n_seq TO wb_editor",
    "GRANT SELECT, INSERT ON log TO wb_editor",
    "CREATE FUNCTION logged() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        INSERT INTO log (of, old, new) VALUES (TG_TABLE_NAME, CASE WHEN TG_OP <> 'INSERT' THEN to_json(OLD)::text END,
                                               to_json(NEW)::text);
        RETURN NULL; END $$",
    "CREATE TRIGGER logged_lost AFTER INSERT ON wb_lost FOR EACH ROW EXECUTE FUNCTION logged()",
];

fn one_run(seed: u64) {
    let f = folder();
    let mut dice = Dice(seed);
    let (mine, sheet, columns, _) = goods(5);
    let fields: Vec<String> = mine
        .columns(sheet)
        .map(|c| (c.id, c.field.clone()))
        .filter(|c| columns.contains(&c.0))
        .map(|c| c.1)
        .collect();
    let hub = f.0.join("hub");
    let mut host = Host::at(&hub).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    drop(host);
    let inside = hub.join("books").join(book.to_string()).join("db");
    {
        let db = Database::open(inside.to_str().unwrap(), "history=1h").unwrap();
        let mut c = client(&db);
        LOG.iter().for_each(|sql| drop(texts(&mut c, sql)));
        let t = format!("s_{}", sheet.plain());
        texts(
            &mut c,
            &format!(
                "CREATE TRIGGER logged AFTER INSERT OR UPDATE ON {t} FOR EACH ROW EXECUTE FUNCTION logged()"
            ),
        );
    }
    host = Host::at(&hub).unwrap();
    let at: SocketAddr = host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let other = host.add(book, "Béla", Role::Editor).unwrap();
    let mut people: Vec<Person> = [owner, other, other]
        .iter()
        .enumerate()
        .map(|(i, w)| Person::come(&host, book, *w, &f.0.join(format!("p{i}"))))
        .collect();
    // Looked at all along: what is seen follows what comes.
    let mut views: Vec<u64> = people.iter().map(|p| p.with(|b| Ok(b.view(sheet)?.0))).collect();
    let mut wrote: Vec<(usize, String, Option<String>)> = vec![];
    let mut open = true;
    for n in 0..120 {
        if dice.below(12) == 0 {
            if open {
                host.close()
            } else {
                host.open(at).unwrap();
            }
            open = !open;
        }
        let i = dice.below(3);
        match dice.below(40) {
            0..28 => {
                let c = dice.below(3);
                let value = format!("v{n}");
                let saw = people[i].with(|b| {
                    let order = b.ids(views[i], 0, 1000)?;
                    if order.is_empty() {
                        return Ok(None);
                    }
                    let row = order[dice.below(order.len().min(3))];
                    let at = b.find(views[i], row)?.unwrap();
                    let had = b.rows(views[i], at, 1)?[0].1[c].clone();
                    b.change(&set(sheet, row, columns[c], &value))?;
                    Ok(Some(had))
                });
                wrote.extend(saw.map(|saw| (i, value, saw)));
            }
            28..32 => {
                let value = format!("v{n}");
                let rows = vec![[(columns[0], value.clone())].into()];
                people[i].with(|b| b.change(&Change::AddRows { sheet, rows, before: None }));
                wrote.push((i, value, None));
            }
            32..34 => people[i].with(|b| {
                if let Some(row) = b.ids(views[i], 0, 1000)?.get(dice.below(4)) {
                    b.change(&Change::DeleteRows { sheet, rows: vec![*row] })?;
                }
                Ok(())
            }),
            34 | 35 => drop(people[i].with(|b| b.change(&column(sheet, &format!("N{n}"), Kind::Number)))),
            36 => people[i].with(|b| {
                let s = b.change(&Change::AddSheet { name: format!("S{n}"), before: None })?[0];
                let c = b.change(&column(s, "X", Kind::Text))?[0];
                b.change(&Change::AddRows {
                    sheet: s,
                    rows: vec![[(c, "in a new sheet".into())].into()],
                    before: None,
                })?;
                Ok(())
            }),
            37 => people[i].with(|b| {
                let s = b.sheets().last().unwrap().id;
                b.change(&Change::RenameSheet { sheet: s, name: format!("R{n}") }).map(drop)
            }),
            _ => {
                people[i].again();
                views[i] = people[i].with(|b| Ok(b.view(sheet)?.0));
            }
        }
        std::thread::sleep(Duration::from_millis([0, 0, 1, 5, 20][dice.below(5)]));
    }
    if !open {
        host.open(at).unwrap();
    }
    even(&people);
    // What is seen is what there is.
    for (p, v) in people.iter().zip(&views) {
        let (seen, is) = p.with(|b| {
            let n = b.count(*v)?;
            let seen = b.rows(*v, 0, n)?;
            let (new, n) = b.view(sheet)?;
            Ok((seen, b.rows(new, 0, n)?))
        });
        assert_eq!(seen, is, "SYNC_SEED={seed}: what is seen is not what there is");
    }
    let refused: Vec<String> = people
        .iter()
        .map(|p| {
            p.with(|b| {
                Ok(texts(
                    &mut client(b.engine().database()),
                    "SELECT code || ' ' || message || ' ' || coalesce(after::text, '') FROM nc_sync_refused",
                ))
            })
        })
        .map(|r| format!("{r:?}"))
        .collect();
    // A write is refused only for what others did to the same row or description.
    for r in &refused {
        assert!(!r.contains("42501") && !r.contains("42703"), "SYNC_SEED={seed}: {r}");
    }
    people.clear();
    drop(host);
    let db = Database::open(inside.to_str().unwrap(), "history=1h").unwrap();
    let log = texts(&mut client(&db), "SELECT of, old, new FROM log ORDER BY n");
    let read =
        |s: &Option<String>| s.as_ref().map_or(serde_json::Value::Null, |s| serde_json::from_str(s).unwrap());
    let log: Vec<_> = log.iter().map(|r| (r[0].clone().unwrap(), read(&r[1]), read(&r[2]))).collect();
    let mut counts = [0; 3];
    for (i, value, saw) in &wrote {
        let v = serde_json::json!(value);
        let taken: Vec<_> = log
            .iter()
            .filter(|l| l.0 != "wb_lost")
            .flat_map(|(_, old, new)| fields.iter().map(move |f| (&old[f], &new[f])))
            .filter(|(old, new)| **new == v && old != new)
            .collect();
        let second = log.iter().filter(|l| l.0 == "wb_lost" && l.2["mine"] == v).count();
        let no = refused[*i].contains(&format!("\\\"{value}\\\""));
        assert!(
            taken.len() + second <= 1,
            "SYNC_SEED={seed}: {value} came {} and {second} times",
            taken.len()
        );
        if let Some((old, _)) = taken.first() {
            assert_eq!(old.as_str(), saw.as_deref(), "SYNC_SEED={seed}: {value} went over what nobody saw");
        }
        assert!(taken.len() + second == 1 || no, "SYNC_SEED={seed}: {value} is lost without a word");
        counts[if second > 0 { 1 } else { usize::from(taken.is_empty()) * 2 }] += 1;
    }
    assert!(counts[0] * 4 > wrote.len(), "SYNC_SEED={seed}: hardly anything was taken: {counts:?}");
    println!("seed {seed}: {} taken, {} second, {} refused", counts[0], counts[1], counts[2]);
}

#[test]
fn in_the_end_everybody_has_the_same_and_nothing_is_lost_without_a_word() {
    let runs: u64 = std::env::var("SYNC_RUNS").map_or(4, |r| r.parse().unwrap());
    let from: u64 = std::env::var("SYNC_SEED").map_or(1, |r| r.parse().unwrap());
    (from..from + runs).for_each(one_run);
}

#[test]
fn a_change_is_soon_seen_and_a_meeting_is_asked_about() {
    let f = folder();
    let (mine, sheet, c, rows) = goods(10_000);
    let host = Host::at(f.0.join("hub")).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    let at = host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let people: Vec<Person> =
        (0..5).map(|i| Person::come(&host, book, owner, &f.0.join(format!("p{i}")))).collect();
    let views: Vec<u64> = people.iter().map(|p| p.with(|b| Ok(b.view(sheet)?.0))).collect();
    let cell = |i: usize, row: usize| {
        let p: &Person = &people[i];
        p.with(|b| Ok(b.rows(views[i], row, 1)?[0].1[0].clone()))
    };
    until("the hub", || people.iter().all(|p| p.live().state(0, Duration::ZERO).1.online));
    let mut slowest = Duration::ZERO;
    for n in 0..20 {
        std::thread::sleep(Duration::from_millis(30));
        let start = Instant::now();
        people[n % 5].with(|b| b.change(&set(sheet, rows[n], c[0], &format!("w{n}"))));
        until("a change", || (0..5).all(|i| cell(i, n) == Some(format!("w{n}"))));
        slowest = slowest.max(start.elapsed());
    }
    println!("10,000 rows, 5 devices: seen by all within {slowest:?}");
    let many = (1000..6000).map(|n| Set { row: rows[n], column: c[1], value: Some(format!("m{n}")) });
    let start = Instant::now();
    people[0].with(|b| b.change(&Change::SetCells { sheet, cells: many.collect() }));
    let last = |i: usize| people[i].with(|b| Ok(b.rows(views[i], 5999, 1)?[0].1[1].clone()));
    until("all of them", || (0..5).all(|i| last(i) == Some("m5999".into())));
    println!("5,000 cells at once: seen by all within {:?}", start.elapsed());

    // Without the hub two write into one cell, and one of them deletes what the other changes.
    host.close();
    until("being alone", || people.iter().all(|p| !p.live().state(0, Duration::ZERO).1.online));
    people[0].with(|b| b.change(&set(sheet, rows[50], c[0], "Anna's")));
    people[0].with(|b| b.change(&Change::DeleteRows { sheet, rows: vec![rows[60]] }));
    host.open(at).unwrap();
    until("the first", || cell(2, 50) == Some("Anna's".into()));
    host.close();
    until("being alone", || people.iter().all(|p| !p.live().state(0, Duration::ZERO).1.online));
    // The fifth heard of nothing of the kind if it had been away; so it writes where all of them are.
    people[3].with(|b| b.change(&set(sheet, rows[51], c[0], "third's")));
    people[4].with(|b| b.change(&set(sheet, rows[51], c[0], "fourth's")));
    people[3].with(|b| b.change(&set(sheet, rows[61], c[1], "kept?")));
    people[4].with(|b| b.change(&Change::DeleteRows { sheet, rows: vec![rows[61]] }));
    assert_eq!(people[3].with(|b| b.sync_waiting()), 2);
    host.open(at).unwrap();
    even(&people);
    let asks = |i: usize| people[i].with(|b| b.unsent());
    let all: Vec<_> = [3, 4].into_iter().flat_map(|i| asks(i).into_iter().map(move |u| (i, u))).collect();
    assert_eq!(all.len(), 2, "{all:#?}");
    let (i, q) = all.iter().find(|(_, u)| u.what == "cell").unwrap();
    let (mine, theirs) = if *i == 3 { ("third's", "fourth's") } else { ("fourth's", "third's") };
    assert_eq!((q.mine[0].1.as_deref(), q.now.as_deref()), (Some(mine), Some(theirs)));
    let (j, row) = all.iter().find(|(_, u)| u.what != "cell").unwrap();
    assert!(matches!(row.what, "gone" | "kept"));
    // Not over what was not shown; then over it, for everybody.
    let answer = |i: usize, id: &str, shown: Option<String>| {
        people[i].with(|b| b.answer_unsent(&[(id.into(), shown)], true))
    };
    assert_eq!(answer(*i, &q.id, Some("else".into())), 0);
    assert_eq!(answer(*i, &q.id, q.now.clone()), 1);
    assert_eq!(answer(*j, &row.id, None), 1);
    even(&people);
    assert!((0..5).all(|i| cell(i, 51) == Some(mine.into()) && asks(i).is_empty()));
    let there = |i: usize| people[i].with(|b| b.find(views[i], rows[61])).is_some();
    assert!((0..5).all(|i| there(i) == (row.what == "gone")));

    // The hub goes back to a day before; its devices with it, whatever they had heard.
    host.back_up(book, "2026-12-30").unwrap();
    for n in 0..5 {
        people[0].with(|b| b.change(&set(sheet, rows[70], c[0], &format!("after {n}"))));
    }
    even(&people);
    host.go_back(book, "2026-12-30").unwrap();
    until("the day before", || (0..5).all(|i| cell(i, 69).is_none()));
    people[1].with(|b| b.change(&set(sheet, rows[80], c[0], "goes on")));
    let at80 = |i: usize| {
        people[i].with(|b| {
            let at = b.find(views[i], rows[80])?.unwrap();
            Ok(b.rows(views[i], at, 1)?[0].1[0].clone())
        })
    };
    until("the next change", || (0..5).all(|i| at80(i).as_deref() == Some("goes on")));
    even(&people);

    // One who is shut out is told so, and goes on alone.
    let out = &people[2];
    host.drop_device(book, &out.way.device).unwrap();
    until("being shut out", || out.live().state(0, Duration::ZERO).1.trouble.as_deref() == Some("out"));
    // A copy only, also after it was opened again: nothing goes there any more.
    let (paper, _) = out.open.as_ref().unwrap();
    assert_eq!(paper.writable().unwrap_err().code, "not_shared_now");
    assert_eq!(out.desk.shared().unwrap()[0].1.over.as_ref().unwrap().what, "out");
    out.with(|b| b.change(&set(sheet, rows[90], c[0], "alone")));
}

/// Two people at a workbook of three rows.
fn two(f: &Folder, old: bool) -> (Host, Vec<Person>, Id, Vec<Id>) {
    let (mine, sheet, c, _) = goods(3);
    let hub = f.0.join("hub");
    let host = Host::at(&hub).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    let host = if old {
        drop(host);
        // As 0.1.1 made it.
        let db = hub.join("books").join(book.to_string()).join("db");
        let db = Database::open(db.to_str().unwrap(), "").unwrap();
        for t in ["wb_card", "wb_slice"] {
            texts(&mut client(&db), &format!("DROP TABLE {t}"));
        }
        drop(db);
        Host::at(&hub).unwrap()
    } else {
        host
    };
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let other = host.add(book, "Béla", Role::Editor).unwrap();
    let come = |(i, w): (usize, &Id)| Person::come(&host, book, *w, &f.0.join(format!("p{i}")));
    let people = [owner, other].iter().enumerate().map(come).collect();
    (host, people, sheet, c)
}

fn slice(of: Id, hidden: Id) -> Change {
    let look = Look { hidden: vec![hidden], ..Default::default() };
    Change::AddSlice { name: "Some".into(), of, look, before: None }
}

#[test]
fn a_sheet_of_some_rows_is_everybodys() {
    let f = folder();
    let (_host, people, sheet, c) = two(&f, false);
    let made = people[0].with(|b| b.change(&slice(sheet, c[1])))[0];
    until("the sheet", || people[1].with(|b| Ok(b.slice(made).is_some())));
    people[1].with(|b| {
        assert_eq!(b.columns_shown(made).map(|c| c.id).collect::<Vec<_>>(), [c[0], c[2]]);
        let (view, n) = b.view(made)?;
        assert_eq!(n, 3);
        let row = b.ids(view, 0, 1)?[0];
        b.change(&set(sheet, row, c[0], "by Béla"))
    });
    let look = Look { hidden: vec![c[2]], ..Default::default() };
    people[1].with(|b| b.change(&Change::SetSlice { sheet: made, look: look.clone() }));
    until("the other columns", || {
        people[0].with(|b| Ok(b.columns_shown(made).map(|c| c.id).eq([c[0], c[1]])))
    });
    even(&people);
}

#[test]
fn what_an_older_hub_cannot_keep_is_refused_and_not_lost() {
    let f = folder();
    let (_host, people, sheet, c) = two(&f, true);
    let paper = &people[0].open.as_ref().unwrap().0;
    let no = paper.with(|b| b.change(&slice(sheet, c[1]))).unwrap_err();
    assert_eq!(no.code, "shared_before");
    people[0].with(|b| {
        assert_eq!(b.sheets().count(), 1);
        b.change(&Change::AddSheet { name: "More".into(), before: None })
    });
    until("the next sheet", || people[1].with(|b| Ok(b.sheets().count() == 2)));
    even(&people);
}

#[test]
fn what_others_do_waits_until_the_window_asks_for_it() {
    let f = folder();
    let (mine, sheet, c, rows) = goods(3);
    let host = Host::at(f.0.join("hub")).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let mut people: Vec<Person> =
        (0..2).map(|i| Person::come(&host, book, owner, &f.0.join(format!("p{i}")))).collect();
    let (paper, live) = people[0].open.take().unwrap();
    live.stop();
    let live = Live::start(&paper, people[0].way.clone(), true).unwrap();
    people[0].open = Some((paper, live));
    let view = people[0].with(|b| Ok(b.view(sheet)?.0));
    people[1].with(|b| b.change(&Change::DeleteRows { sheet, rows: vec![rows[0]] }));
    let live = Arc::clone(&people[0].open.as_ref().unwrap().1);
    until("something", || live.state(0, Duration::ZERO).1.arrived > 0);
    std::thread::sleep(Duration::from_millis(100));
    // What is first is still what the window shows there.
    assert_eq!(people[0].with(|b| b.ids(view, 0, 9)), rows);
    people[0].with(|b| b.change(&set(sheet, rows[1], c[0], "mine")));
    let paper = Arc::clone(&people[0].open.as_ref().unwrap().0);
    until("the change", || {
        live.take(&paper).unwrap();
        paper.with(|b| b.ids(view, 0, 9)).unwrap() == rows[1..]
    });
    until("mine there", || {
        live.take(&paper).unwrap();
        people[0].all() == people[1].all() && paper.with(|b| b.sync_waiting()).unwrap() == 0
    });
}

/// All of it as in the program: a form's row, a lock, another role, who was
/// first, a pause, and the end.
#[test]
fn everybody_does_what_their_role_lets_them_until_it_is_not_shared_any_more() {
    let f = folder();
    let (mine, sheet, c, rows) = goods(3);
    let host = Host::at(f.0.join("hub")).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    let at = host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let mut ids = vec![owner];
    ids.extend(
        [("Bea", Role::Editor), ("Cili", Role::Contributor), ("Dani", Role::Reader)]
            .map(|(n, r)| host.add(book, n, r).unwrap()),
    );
    let people: Vec<Person> = ids
        .iter()
        .enumerate()
        .map(|(i, p)| Person::come(&host, book, *p, &f.0.join(format!("p{i}"))))
        .collect();
    let state = |i: usize| people[i].live().state(0, Duration::ZERO).1;
    let paper = |i: usize| Arc::clone(&people[i].open.as_ref().unwrap().0);
    let trouble = |i: usize| state(i).trouble.unwrap_or_default();
    until("the hub", || (0..4).all(|i| state(i).online));
    assert_eq!([0, 1, 2, 3].map(|i| state(i).role), ["owner", "editor", "contributor", "reader"]);
    assert_eq!([0, 1, 2, 3].map(|i| paper(i).writable().is_ok()), [true, true, false, false]);
    assert_eq!([0, 1, 2, 3].map(|i| paper(i).may_add().is_ok()), [true, true, true, false]);

    // One who adds rows adds one, by the form.
    let how = Entry { language: Language::En, column: "Column".into(), lenient: false };
    people[2].with(|b| {
        let view = b.view(sheet)?.0;
        b.write_row(view, None, &[(c[0], Some("from Cili".into()))].into(), &how)
    });
    let texts_of = |i: usize| {
        people[i].with(|b| {
            let view = b.view(sheet)?.0;
            Ok(b.rows(view, 0, 9)?.into_iter().map(|r| r.1[0].clone()).collect::<Vec<_>>())
        })
    };
    until("the row", || (0..4).all(|i| texts_of(i).last() == Some(&Some("from Cili".into()))));
    even(&people);
    assert!(people[2].with(|b| b.unsent()).is_empty());

    // A program that does not ask itself is refused by the hub, and what was there is back.
    people[3].with(|b| b.change(&set(sheet, rows[0], c[0], "Dani's")));
    even(&people);
    let asks = people[3].with(|b| b.unsent());
    assert_eq!(
        (asks.len(), asks[0].what, asks[0].mine[0].1.as_deref()),
        (1, "role", Some("Dani's")),
        "{asks:?}"
    );
    people[3].with(|b| b.answer_unsent(&[(asks[0].id.clone(), None)], false));
    // Another role holds while it is open.
    host.set_role(book, ids[3], Role::Editor).unwrap();
    until("the role", || paper(3).writable().is_ok() && state(3).role == "editor");
    people[3].with(|b| b.change(&set(sheet, rows[0], c[0], "Dani's")));
    until("the value", || texts_of(1)[0].as_deref() == Some("Dani's"));

    // Two meet in a cell: who comes second is told who was first, and when.
    host.close();
    until("being alone", || (0..4).all(|i| !state(i).online));
    people[0].with(|b| b.change(&set(sheet, rows[1], c[0], "Anna's")));
    host.open(at).unwrap();
    until("the first", || texts_of(1)[1].as_deref() == Some("Anna's"));
    // Written upon what was there before, as one that was away does.
    people[1].live().pause(&paper(1), true).unwrap();
    until("the pause", || trouble(1) == "paused");
    people[1].with(|b| b.change(&set(sheet, rows[2], c[0], "Bea's")));
    until("waiting", || state(1).waiting == 1);
    people[0].with(|b| b.change(&set(sheet, rows[2], c[0], "first")));
    until("the others", || texts_of(3)[2].as_deref() == Some("first"));
    assert_eq!(texts_of(1)[2].as_deref(), Some("Bea's"));
    // With nothing to send either, it is on again at once.
    people[3].live().pause(&paper(3), true).unwrap();
    until("the pause", || trouble(3) == "paused");
    people[0].with(|b| b.change(&set(sheet, rows[0], c[1], "77")));
    until("the change there", || state(0).waiting == 0);
    let start = Instant::now();
    people[3].live().pause(&paper(3), false).unwrap();
    until("going on", || state(3).online);
    assert!(start.elapsed() < Duration::from_secs(5));
    people[1].live().pause(&paper(1), false).unwrap();
    even(&people);
    let asks = people[1].with(|b| b.unsent());
    let by = asks[0].by.as_ref().unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    assert_eq!((asks.len(), by.0.as_deref()), (1, Some("Anna")));
    assert!((now - by.1).abs() < 60_000, "{by:?}");
    people[1].with(|b| b.answer_unsent(&[(asks[0].id.clone(), None)], false));

    // What was locked meanwhile stays, and that is told.
    people[1].live().pause(&paper(1), true).unwrap();
    until("the pause", || trouble(1) == "paused");
    people[1].with(|b| b.change(&set(sheet, rows[1], c[0], "too late")));
    people[0].with(|b| {
        let view = b.view(sheet)?.0;
        let one = Area { top: 1, left: 0, bottom: 2, right: 1 };
        b.set_style(view, one, Level::Cells, &[("locked".to_string(), Some("true".to_string()))].into())
    });
    until("the lock there", || state(0).waiting == 0 && people[0].with(|b| b.sync_waiting()) == 0);
    people[1].live().pause(&paper(1), false).unwrap();
    even(&people);
    let asks = people[1].with(|b| b.unsent());
    assert_eq!((asks.len(), asks[0].what), (1, "locked"), "{asks:?}");
    people[1].with(|b| b.answer_unsent(&[(asks[0].id.clone(), None)], false));

    // Who changed what.
    let mut ask = people[1].with(|b| b.log_of(Some(sheet), Some(rows[0]), Some(c[0])));
    ask["do"] = "log".into();
    let is = people[1].way.manage(&ask).unwrap();
    let told = people[1].with(|b| b.logged(is.as_array().unwrap()));
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((&told[0]["who"], &told[0]["did"]), (&"Dani".into(), &"cells".into()));
    assert_eq!(told[0]["cells"][0]["is"], "Dani's");

    // The end: those who are there hear of it, one who is not finds out.
    people[3].live().stop();
    host.let_go(book).unwrap();
    until("the end", || (0..3).all(|i| trouble(i) == "ended"));
    assert!((0..3).all(|i| paper(i).may_add().is_err() && !state(i).online));
    assert!(host.is_idle());
    let mut people = people;
    people[3].again();
    until("the end", || people[3].live().state(0, Duration::ZERO).1.trouble.as_deref() == Some("ended"));
}

/// Who is there and where; that it is not told who does not want it to be; and
/// that five who move all the time hold up nobody's typing.
#[test]
fn five_see_where_the_others_are_and_type_as_before() {
    let f = folder();
    let (mine, sheet, c, rows) = goods(200);
    let host = Host::at(f.0.join("hub")).unwrap();
    let (book, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    let at = host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let mut ids = vec![owner];
    ids.extend(["Bea", "Cili", "Dani", "Edit"].map(|n| host.add(book, n, Role::Editor).unwrap()));
    let people: Vec<Person> = ids
        .iter()
        .enumerate()
        .map(|(i, p)| Person::come(&host, book, *p, &f.0.join(format!("p{i}"))))
        .collect();
    let state = |i: usize| people[i].live().state(0, Duration::ZERO).1;
    let place = |n: usize, edits| Place { sheet: Some(sheet), row: Some(rows[n]), column: Some(c[0]), edits };
    let seen = |i: usize| state(i).here.into_iter().map(|o| (o.name, o.at)).collect::<Vec<_>>();
    until("the hub", || (0..5).all(|i| state(i).online));
    for (i, p) in people.iter().enumerate().take(4) {
        p.live().at(Some(place(i, i == 1)));
    }
    let names = ["Anna", "Bea", "Cili", "Dani"];
    // The fifth sees them all, and is seen by nobody, as they did not say where they are.
    let all: Vec<_> = (0..4).map(|i| (names[i].to_owned(), place(i, i == 1))).collect();
    until("the four", || seen(4) == all);
    until("the others", || (0..4).all(|i| seen(i).len() == 3));
    let colors = |i: usize| state(i).here.into_iter().map(|o| (o.name, o.color)).collect::<Vec<_>>();
    assert!(colors(0).iter().all(|c| colors(4).contains(c)), "the same for everybody");
    let start = Instant::now();
    people[0].live().at(Some(place(50, false)));
    until("the move", || seen(4)[0].1 == place(50, false));
    println!("a move is seen after {:?}", start.elapsed());

    // All move as fast as they can, while each types.
    let going = std::sync::atomic::AtomicBool::new(true);
    let mut slowest = Duration::ZERO;
    std::thread::scope(|s| {
        for p in &people {
            s.spawn(|| {
                let mut n = 0;
                while going.load(std::sync::atomic::Ordering::Relaxed) {
                    p.live().at(Some(place(n % 200, false)));
                    n += 1;
                    std::thread::sleep(Duration::from_millis(5));
                }
            });
        }
        for n in 0..50 {
            let start = Instant::now();
            people[n % 5].with(|b| b.change(&set(sheet, rows[n], c[0], &format!("w{n}"))));
            slowest = slowest.max(start.elapsed());
            std::thread::sleep(Duration::from_millis(20));
        }
        going.store(false, std::sync::atomic::Ordering::Relaxed);
    });
    println!("typing while five move: {slowest:?} at most");
    even(&people);

    // Not told any more, paused, and closed: gone at once. And without the hub nobody is seen.
    people[1].live().at(None);
    people[2].live().pause(&people[2].open.as_ref().unwrap().0, true).unwrap();
    until("the two", || seen(3).iter().map(|s| s.0.as_str()).eq(["Anna", "Edit"]));
    until("being alone", || seen(2).is_empty());
    // Who does not tell still sees: all but the one who paused, once that came there too.
    until("the one who does not tell", || seen(1).iter().map(|s| s.0.as_str()).eq(["Anna", "Dani", "Edit"]));
    host.close();
    until("nobody", || (0..5).all(|i| seen(i).is_empty()));
    people[0].with(|b| b.change(&set(sheet, rows[0], c[0], "alone")));
    host.open(at).unwrap();
    until("all again", || seen(1).len() == 3);
    even(&people[..2]);
}
