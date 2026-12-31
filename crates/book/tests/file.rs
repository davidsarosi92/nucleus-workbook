// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A workbook to one file and back; damaged files; a program killed and a
//! disk full while saving. `FILE_KILLS`, `FILE_SEED` ask for more.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use nucleus_client::{Client, Config, Value};
use nucleus_embedded::{Database, MEMORY};
use workbook_book::file::{Error, Lock, Mark, load, save};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("workbook-file-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn names(&self) -> Vec<String> {
        let all = std::fs::read_dir(&self.0).unwrap();
        let mut n: Vec<_> = all.map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        n.sort();
        n
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn session(db: &Database) -> Client {
    Client::over(Box::new(db.connect().unwrap()), Config::default()).unwrap()
}

/// Every value as it looks; NULL differs from an empty text.
fn rows(db: &Database, sql: &str) -> Vec<Vec<String>> {
    let r = session(db).rows(sql, &[]).unwrap_or_else(|e| panic!("{sql}: {e}"));
    r.into_iter()
        .map(|r| {
            r.into_iter()
                .map(|v| match v {
                    Value::Int(n) => n.to_string(),
                    other => format!("{other:?}"),
                })
                .collect()
        })
        .collect()
}

/// Two sheets, a rule between them, an index, a view.
fn workbook(rows: usize) -> Database {
    let db = Database::open(MEMORY, "").unwrap();
    let mut c = session(&db);
    for sql in [
        "CREATE TABLE customer (id bigint PRIMARY KEY, name text NOT NULL)".to_string(),
        "CREATE TABLE item (id bigint PRIMARY KEY, customer bigint REFERENCES customer (id), \
         what text, price numeric(12,2), day date)"
            .into(),
        "CREATE INDEX item_what ON item (what)".into(),
        "CREATE VIEW dear AS SELECT * FROM item WHERE price > 500".into(),
        "INSERT INTO customer VALUES (1, 'Kovács és Társa'), (2, 'Őrség Kft. 🌲'), (3, '')".into(),
        format!(
            "INSERT INTO item SELECT n, n % 3 + 1, CASE WHEN n % 7 = 0 THEN NULL ELSE 'tétel ' || n END, \
             n * 1.37, date '2026-01-01' + (n % 365)::int FROM generate_series(1, {rows}) AS g(n)"
        ),
    ] {
        c.execute(&sql, &[]).unwrap_or_else(|e| panic!("{sql}: {e}"));
    }
    db
}

const ALL: [&str; 3] = [
    "SELECT * FROM customer ORDER BY id",
    "SELECT * FROM item ORDER BY id",
    "SELECT * FROM dear ORDER BY id",
];

fn loaded(path: &Path, password: Option<&str>) -> Result<Database, Error> {
    let db = Database::open(MEMORY, "").unwrap();
    load(path, password, &db).map(|_| db)
}

#[test]
fn what_is_loaded_is_what_was_saved() {
    let dir = Folder::new("back");
    let db = workbook(5_000);
    for password in [None, Some("árvíztűrő tükörfúrógép")] {
        let file = dir.at("one");
        let lock = password.map(|p| Lock::new(p).unwrap());
        let bytes = save(&db, &file, lock.as_ref(), Mark::default()).unwrap();
        assert_eq!(bytes, std::fs::metadata(&file).unwrap().len());
        assert_eq!(dir.names(), ["one"], "nothing is left beside it");
        let again = Database::open(MEMORY, "").unwrap();
        // What it was opened with, it is saved with.
        let lock = load(&file, password, &again).unwrap();
        for sql in ALL {
            assert_eq!(rows(&again, sql), rows(&db, sql), "{sql}");
        }
        // The rules came too, and it goes on as a workbook.
        let mut c = session(&again);
        assert!(c.execute("INSERT INTO item VALUES (-1, 99, 'x', 1, NULL)", &[]).is_err());
        c.execute("INSERT INTO item VALUES (-1, 2, 'x', 1, NULL)", &[]).unwrap();
        save(&again, &file, lock.as_ref(), Mark::default()).unwrap();
        let third = loaded(&file, password).unwrap();
        assert_eq!(rows(&third, "SELECT count(*) FROM item"), [["5001"]]);
    }
}

#[test]
fn a_password_locks_all_of_it() {
    let dir = Folder::new("password");
    let db = workbook(200);
    let (open, locked) = (dir.at("open"), dir.at("locked"));
    let lock = Lock::new("right").unwrap();
    save(&db, &open, None, Mark::default()).unwrap();
    save(&db, &locked, Some(&lock), Mark::default()).unwrap();
    assert!(matches!(loaded(&locked, None), Err(Error::Locked)));
    assert!(matches!(loaded(&locked, Some("wrong")), Err(Error::WrongPassword)));
    assert!(loaded(&locked, Some("right")).is_ok());
    // Two savings with one password have nothing in common to compare.
    let first = std::fs::read(&locked).unwrap();
    save(&db, &locked, Some(&lock), Mark::default()).unwrap();
    let second = std::fs::read(&locked).unwrap();
    let same = first.iter().zip(&second).skip(57).filter(|(a, b)| a == b).count();
    assert!(same < first.len() / 50, "{same} of {}", first.len());
    // A word of a cell, which is found in the open one.
    let has = |f: &[u8]| f.windows(7).any(|w| w == "Kovács".as_bytes());
    assert!(has(&std::fs::read(&open).unwrap()));
    assert!(!has(&first));
}

/// xorshift: the same damage for the same seed.
fn dice(s: &mut u64, below: usize) -> usize {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s % below as u64) as usize
}

#[test]
fn a_damaged_file_is_told_and_harms_nothing() {
    let dir = Folder::new("damaged");
    let db = workbook(300);
    let mut s: u64 = std::env::var("FILE_SEED").map_or(1, |s| s.parse().unwrap());
    let bad = dir.at("bad");
    std::fs::write(&bad, "id;name\n1;x\n").unwrap();
    assert!(matches!(loaded(&bad, None), Err(Error::NotAWorkbook)));
    std::fs::write(&bad, "").unwrap();
    assert!(matches!(loaded(&bad, None), Err(Error::NotAWorkbook)));
    let file = dir.at("whole");
    save(&db, &file, None, Mark::default()).unwrap();
    let whole = std::fs::read(&file).unwrap();
    let mut newer = whole.clone();
    newer[8] = 2;
    std::fs::write(&bad, newer).unwrap();
    assert!(matches!(loaded(&bad, None), Err(Error::Newer(2))));
    let refused = |b: &[u8], what: &str| {
        std::fs::write(&bad, b).unwrap();
        assert!(loaded(&bad, None).is_err(), "{what}");
    };
    for _ in 0..300 {
        let at = dice(&mut s, whole.len());
        refused(&whole[..at], &format!("cut at {at}"));
        let mut b = whole.clone();
        b[at] ^= 1 << dice(&mut s, 8);
        refused(&b, &format!("a bit at {at}"));
    }
    refused(&[&whole[..], b"x"].concat(), "longer");
    // The byte that says that no part follows, before the count and the hash.
    let end = whole.len() - 41;
    assert_eq!(whole[end], 0);
    for bit in 0..8 {
        let mut b = whole.clone();
        b[end] ^= 1 << bit;
        refused(&b, &format!("bit {bit} of the end"));
    }
}

/// The same with a password, where each try costs its hashing: fewer.
#[test]
fn a_damaged_file_with_a_password_is_told() {
    let dir = Folder::new("damaged-locked");
    let (file, bad) = (dir.at("whole"), dir.at("bad"));
    save(&workbook(300), &file, Some(&Lock::new("p").unwrap()), Mark::default()).unwrap();
    let whole = std::fs::read(&file).unwrap();
    let mut s = 7;
    for _ in 0..8 {
        let at = 104 + dice(&mut s, whole.len() - 104);
        let mut b = whole.clone();
        b[at] ^= 1;
        std::fs::write(&bad, b).unwrap();
        assert!(matches!(loaded(&bad, Some("p")), Err(Error::Damaged(_))), "a bit at {at}");
    }
}

/// Saving leaves nothing in the database: not a kept moment, which would
/// hold on to everything overwritten since.
#[test]
fn saving_keeps_nothing_behind() {
    let dir = Folder::new("behind");
    let db = workbook(100);
    save(&db, &dir.at("one"), None, Mark::default()).unwrap();
    // One that fails, too.
    assert!(save(&db, &dir.at("no such folder").join("one"), None, Mark::default()).is_err());
    let kv = db.kv().unwrap();
    assert_eq!(kv.branches().unwrap().len(), 1, "the main one alone");
    // Killed while saving, a program leaves one; it is cleared up.
    kv.create_branch("nc-backup-left-000001").unwrap();
    save(&db, &dir.at("one"), None, Mark::default()).unwrap();
    assert_eq!(kv.branches().unwrap().len(), 1, "the main one alone");
}

#[test]
fn work_goes_on_while_it_is_saved() {
    let dir = Folder::new("meanwhile");
    let db = workbook(0);
    let mut c = session(&db);
    c.execute("CREATE TABLE a (n bigint PRIMARY KEY)", &[]).unwrap();
    c.execute("CREATE TABLE b (n bigint PRIMARY KEY)", &[]).unwrap();
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut c = session(&db);
            for n in 0.. {
                if done.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                c.execute("BEGIN", &[]).unwrap();
                c.execute(&format!("INSERT INTO a VALUES ({n})"), &[]).unwrap();
                c.execute(&format!("INSERT INTO b VALUES ({n})"), &[]).unwrap();
                c.execute("COMMIT", &[]).unwrap();
            }
        });
        let mut last = 0;
        for i in 0..15 {
            let file = dir.at("one");
            save(&db, &file, None, Mark::default()).unwrap();
            let again = loaded(&file, None).unwrap();
            let count = |t: &str| {
                let r = rows(&again, &format!("SELECT count(*) FROM {t}"));
                r[0][0].parse::<u64>().unwrap()
            };
            assert_eq!(count("a"), count("b"), "one moment of it");
            assert!(count("a") >= last, "saving {i} went back");
            last = count("a");
        }
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(last > 0);
    });
}

/// What the killed process does; nothing when run as a test.
#[test]
fn child() {
    let Some(dir) = std::env::var_os("FILE_KILL_DIR") else { return };
    let dir = Path::new(&dir);
    let db = Database::open(dir.join("work").to_str().unwrap(), "").unwrap();
    let mut c = session(&db);
    c.execute("CREATE TABLE IF NOT EXISTS s (n bigint PRIMARY KEY, t text)", &[]).unwrap();
    let mut n: u64 = rows(&db, "SELECT coalesce(max(n), 0) FROM s")[0][0].parse().unwrap();
    loop {
        n += 1;
        c.execute(&format!("INSERT INTO s VALUES ({n}, repeat(md5('{n}'), 200))"), &[]).unwrap();
        save(&db, &dir.join("one"), None, Mark::default()).unwrap();
        // Told to the user: from here on the file holds it.
        std::fs::write(dir.join("told.new"), n.to_string()).unwrap();
        std::fs::rename(dir.join("told.new"), dir.join("told")).unwrap();
    }
}

#[test]
fn killed_while_saving_the_file_is_whole() {
    let kills: u64 = std::env::var("FILE_KILLS").map_or(15, |k| k.parse().unwrap());
    let dir = Folder::new("killed");
    let mut s = 99;
    let (mut found, mut beside) = (0, 0);
    for _ in 0..kills {
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child", "--nocapture"])
            .env("FILE_KILL_DIR", &dir.0)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        // A slow computer has saved nothing yet: there would be nothing to look at.
        let begun = std::time::Instant::now();
        while !dir.at("told").exists() && begun.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(150 + dice(&mut s, 250) as u64));
        assert!(c.try_wait().unwrap().is_none(), "it ended by itself");
        c.kill().unwrap();
        c.wait().unwrap();
        for n in dir.names().iter().filter(|n| n.contains(".saving-")) {
            beside += 1;
            std::fs::remove_file(dir.at(n)).unwrap();
        }
        let Ok(told) = std::fs::read_to_string(dir.at("told")) else { continue };
        let db = loaded(&dir.at("one"), None).unwrap();
        let r = rows(&db, "SELECT count(*), max(n), min(length(t))::bigint FROM s");
        let is = |i: usize| r[0][i].parse::<u64>().unwrap_or_else(|_| panic!("{r:?}, told {told:?}"));
        assert!(is(1) >= told.parse().unwrap(), "{r:?}, told {told}");
        assert_eq!((is(0), is(2)), (is(1), 6400), "{r:?}");
        found += 1;
    }
    println!("{kills} kills, {found} files looked at, {beside} left unfinished beside");
    assert!(found > 0);
}

/// A disk that is full, or gone: `FILE_SMALL_DISK=/Volumes/…` names one of a
/// few MB with nothing on it.
#[test]
fn on_a_full_disk_the_old_file_stays() {
    let Some(disk) = std::env::var_os("FILE_SMALL_DISK") else { return };
    let file = Path::new(&disk).join("one");
    let small = workbook(100);
    save(&small, &file, None, Mark::default()).unwrap();
    let big = workbook(0);
    // Random, so that it does not compress.
    session(&big)
        .execute(
            "INSERT INTO item SELECT n, 1, md5(random()::text) || md5(random()::text) || md5(random()::text), 1, NULL \
             FROM generate_series(1, 200000) AS g(n)",
            &[],
        )
        .unwrap();
    for _ in 0..3 {
        let e = save(&big, &file, None, Mark::default()).unwrap_err();
        println!("told: {e}");
        assert_eq!(
            std::fs::read_dir(&disk)
                .unwrap()
                .flatten()
                .filter(|f| f.file_name().to_string_lossy().contains("saving"))
                .count(),
            0
        );
        let again = loaded(&file, None).unwrap();
        assert_eq!(rows(&again, ALL[1]), rows(&small, ALL[1]));
    }
    // And the work goes on.
    session(&big).execute("INSERT INTO customer VALUES (9, 'x')", &[]).unwrap();
}
