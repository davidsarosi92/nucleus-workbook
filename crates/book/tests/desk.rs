// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Opening, saving, closing; two at the same file; a file from elsewhere; and
//! being killed at any moment. `DESK_KILLS` and `DESK_SEED` ask for more.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{RwLock, RwLockReadGuard};
use std::time::Duration;

use nucleus_client::{Client, Config};
use nucleus_embedded::{Database, MEMORY};
use workbook_book::file::{self, Mark};
use workbook_book::{Area, Change, Desk, Entry, Fault, Id, Kind, Language, Paper, Rules, Set, Workbook};

/// A program being started holds for a moment what this one has open, locks
/// too, on Linux at least: nothing is started while others open and close.
static STARTING: RwLock<()> = RwLock::new(());

type Quiet = RwLockReadGuard<'static, ()>;

fn quiet() -> Quiet {
    STARTING.read().unwrap_or_else(|e| e.into_inner())
}

/// The second: held by a test that starts no program itself.
struct Folder(PathBuf, #[allow(dead_code)] Option<Quiet>);

impl Folder {
    fn new(name: &str) -> Self {
        let q = quiet();
        Self::with(name, Some(q))
    }
    fn with(name: &str, quiet: Option<Quiet>) -> Self {
        let p = std::env::temp_dir().join(format!("workbook-desk-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        // As the program names files: without what Windows puts before a whole path.
        let p = p.canonicalize().unwrap();
        let short = p.to_str().and_then(|p| p.strip_prefix(r"\\?\")).map(PathBuf::from);
        Self(short.unwrap_or(p), quiet)
    }
    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn desk(&self) -> Desk {
        Desk::at(self.at("data")).unwrap()
    }
    /// The working copies there are.
    fn copies(&self) -> usize {
        std::fs::read_dir(self.at("data/open")).unwrap().count()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dice(s: &mut u64, below: usize) -> usize {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s % below as u64) as usize
}

fn code<T>(r: Result<T, Fault>) -> &'static str {
    r.err().map_or("done", |e| e.code)
}

/// A sheet with one column of numbers.
fn begin(p: &Paper) {
    p.with(|b| {
        let sheet = b.change(&Change::AddSheet { name: "Lap".into(), before: None })?[0];
        let c = Change::AddColumn {
            sheet,
            name: "n".into(),
            kind: Kind::Number,
            rules: Rules::default(),
            before: None,
        };
        b.change(&c).map(drop)
    })
    .unwrap();
}

fn first(p: &Paper) -> (Id, Id) {
    p.with(|b| {
        let sheet = b.sheets().next().unwrap().id;
        Ok((sheet, b.columns(sheet).next().unwrap().id))
    })
    .unwrap()
}

fn add(p: &Paper, n: u64) {
    let (sheet, column) = first(p);
    let rows = vec![BTreeMap::from([(column, n.to_string())])];
    p.with(|b| b.change(&Change::AddRows { sheet, rows, before: None })).unwrap();
}

fn numbers(p: &Paper) -> Vec<u64> {
    let (sheet, _) = first(p);
    let rows = p
        .with(|b| {
            let (view, count) = b.view(sheet)?;
            b.rows(view, 0, count)
        })
        .unwrap();
    rows.into_iter().map(|(_, r)| r[0].as_ref().unwrap().parse().unwrap()).collect()
}

#[test]
fn a_workbook_goes_through_its_life() {
    let d = Folder::new("life");
    let desk = d.desk();
    let file = d.at("one.ncwb");
    let p = desk.new_book().unwrap();
    assert!(!p.unsaved().unwrap(), "nothing is in it");
    begin(&p);
    add(&p, 1);
    assert!(p.unsaved().unwrap());
    assert_eq!(code(p.save(None, false)), "no_path");
    assert_eq!(code(p.close(false)), "unsaved");
    p.save(Some(&file), false).unwrap();
    assert!(!p.unsaved().unwrap());
    add(&p, 2);
    p.save(None, false).unwrap();
    p.close(false).unwrap();
    assert_eq!(code(p.with(|b| b.undo())), "no_book");
    drop(p);
    assert_eq!(d.copies(), 0);
    assert_eq!(desk.recent(), std::slice::from_ref(&file));

    let p = desk.open(&file, None).unwrap();
    assert_eq!(numbers(&p), [1, 2]);
    // What is thrown away is not there any more.
    add(&p, 3);
    p.close(true).unwrap();
    drop(p);
    let p = desk.open(&file, None).unwrap();
    assert_eq!(numbers(&p), [1, 2]);
    assert_eq!(p.describe().unwrap()["recovered"], false);
    // Under another name it goes on there.
    let other = d.at("two.ncwb");
    add(&p, 4);
    p.save(Some(&other), false).unwrap();
    add(&p, 5);
    p.save(None, false).unwrap();
    drop(p);
    assert_eq!(numbers(&desk.open(&file, None).unwrap()), [1, 2]);
    assert_eq!(numbers(&desk.open(&other, None).unwrap()), [1, 2, 4, 5]);
    assert_eq!(code(desk.open(&d.at("none.ncwb"), None)), "not_found");
    std::fs::write(d.at("text"), "text").unwrap();
    assert_eq!(code(desk.open(&d.at("text"), None)), "not_a_workbook");
}

#[test]
fn the_second_at_a_file_only_looks() {
    let d = Folder::new("second");
    let desk = d.desk();
    let file = d.at("one.ncwb");
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    p.save(Some(&file), false).unwrap();
    add(&p, 2);
    // By another way to the same file, too.
    std::fs::create_dir(d.at("x")).unwrap();
    let second = desk.open(&d.at("x/../one.ncwb"), None).unwrap();
    assert_eq!(numbers(&second), [1], "what is in the file");
    assert_eq!(code(second.writable()), "read_only");
    assert_eq!(code(second.save(None, true)), "read_only");
    assert_eq!(code(second.save(Some(&file), true)), "read_only");
    assert!(desk.left().unwrap().is_empty());
    // As a file of its own it can be worked on.
    second.save(Some(&d.at("two.ncwb")), false).unwrap();
    second.writable().unwrap();
    assert_eq!(code(second.save(Some(&file), true)), "open_elsewhere");
    p.save(None, false).unwrap();
}

#[test]
fn a_file_changed_by_another_is_not_written_over() {
    let d = Folder::new("outside");
    let desk = d.desk();
    // Another computer, with the same folder.
    let far = Desk::at(d.at("far")).unwrap();
    let file = d.at("one.ncwb");
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    p.save(Some(&file), false).unwrap();
    let old = std::fs::read(&file).unwrap();
    let q = far.open(&file, None).unwrap();
    add(&q, 10);
    q.save(None, false).unwrap();
    add(&p, 2);
    assert_eq!(code(p.save(None, false)), "changed_outside");
    assert_eq!(numbers(&d.desk().open(&file, None).unwrap()), [1, 10], "it is as it was");
    p.save(Some(&d.at("mine.ncwb")), false).unwrap();
    p.save(None, false).unwrap();
    // An older state of our own put back is a change too.
    let mine = d.at("mine.ncwb");
    std::fs::write(&mine, old).unwrap();
    add(&p, 3);
    assert_eq!(code(p.save(None, false)), "changed_outside");
    p.save(None, true).unwrap();
    p.save(None, false).unwrap();
    // One that is gone is written again.
    std::fs::remove_file(&mine).unwrap();
    p.save(None, false).unwrap();
    drop(p);
    assert_eq!(numbers(&desk.open(&mine, None).unwrap()), [1, 2, 3]);
}

#[test]
fn a_password_is_asked_for_everywhere() {
    let d = Folder::new("password");
    let desk = d.desk();
    let file = d.at("one.ncwb");
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    p.set_password(Some("titok")).unwrap();
    p.save(Some(&file), false).unwrap();
    assert_eq!(code(desk.open(&file, None)), "locked", "the second at it too");
    add(&p, 2);
    drop(p); // Not closed: as if killed.
    assert_eq!(code(desk.open(&file, None)), "locked", "what was left");
    assert_eq!(code(desk.open(&file, Some("nem"))), "wrong_password");
    let p = desk.open(&file, Some("titok")).unwrap();
    assert_eq!(numbers(&p), [1, 2]);
    p.save(None, false).unwrap();
    p.set_password(None).unwrap();
    assert!(p.unsaved().unwrap());
    p.save(None, false).unwrap();
    p.close(false).unwrap();
    drop(p);
    assert_eq!(numbers(&desk.open(&file, None).unwrap()), [1, 2]);
}

/// Whether any file under `at` has `word` in it.
fn on_disk(at: &Path, word: &str) -> bool {
    std::fs::read_dir(at).unwrap().any(|e| {
        let p = e.unwrap().path();
        if p.is_dir() {
            return on_disk(&p, word);
        }
        let all = std::fs::read(&p).unwrap_or_default();
        all.windows(word.len()).any(|w| w == word.as_bytes())
    })
}

/// A word that is in the workbook as a sheet's name.
fn hide(p: &Paper, word: &str) {
    p.with(|b| b.change(&Change::AddSheet { name: word.into(), before: None })).unwrap();
}

fn undo(p: &Paper) {
    p.with(Workbook::undo).unwrap();
}

#[test]
fn with_a_password_the_working_copy_is_encrypted_too() {
    let d = Folder::new("encrypted");
    let desk = d.desk();
    let (file, open) = (d.at("one.ncwb"), d.at("data/open"));
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    hide(&p, "Fizetesek");
    assert!(on_disk(&open, "Fizetesek"), "or this test finds nothing");
    p.set_password(Some("titok")).unwrap();
    assert!(!on_disk(&open, "Fizetesek"));
    // What was done before can be undone still, and done again.
    undo(&p);
    undo(&p);
    assert_eq!(numbers(&p), [0u64; 0]);
    add(&p, 1);
    hide(&p, "Jutalmak");
    p.save(Some(&file), false).unwrap();
    add(&p, 2);
    p.set_password(Some("masik")).unwrap();
    add(&p, 3);
    assert!(!on_disk(&d.0, "Jutalmak"), "nor in the file");
    drop(p); // As if killed: told of, though nobody can look into it.
    let left = desk.left().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(code(desk.recover(left[0].id, None)), "locked");
    assert_eq!(code(desk.recover(left[0].id, Some("titok"))), "wrong_password");
    let p = desk.recover(left[0].id, Some("masik")).unwrap();
    assert_eq!(numbers(&p), [1, 2, 3]);
    p.save(None, false).unwrap();
    drop(p);
    // Its file has all of it: gone on with from there.
    let left = desk.left().unwrap();
    let p = desk.recover(left[0].id, Some("masik")).unwrap();
    assert_eq!(numbers(&p), [1, 2, 3]);
    assert!(!on_disk(&d.0, "Jutalmak"), "one opened from a file is encrypted from the first");
    // Without the password again.
    p.set_password(None).unwrap();
    add(&p, 4);
    drop(p);
    let p = desk.recover(desk.left().unwrap()[0].id, None).unwrap();
    assert_eq!(numbers(&p), [1, 2, 3, 4]);
    p.set_password(Some("titok")).unwrap();
    p.save(None, false).unwrap();
    p.close(false).unwrap();
    drop(p);
    assert_eq!(numbers(&desk.open(&file, Some("titok")).unwrap()), [1, 2, 3, 4]);
}

#[test]
fn killed_before_it_was_encrypted_it_is_later() {
    let d = Folder::new("half");
    let desk = d.desk();
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    hide(&p, "Fizetesek");
    let about = |d: &Folder| {
        let copy = std::fs::read_dir(d.at("data/open")).unwrap().next().unwrap().unwrap().path();
        copy.join("about.json")
    };
    // What is on the disk then: what tells of the password, and the database as it was.
    let other = Folder(d.at("other"), None);
    std::fs::create_dir_all(&other.0).unwrap();
    let q = other.desk().new_book().unwrap();
    q.set_password(Some("titok")).unwrap();
    let locked = std::fs::read(about(&other)).unwrap();
    drop(p);
    std::fs::write(about(&d), locked).unwrap();
    let p = desk.recover(desk.left().unwrap()[0].id, Some("titok")).unwrap();
    assert_eq!(numbers(&p), [1]);
    assert!(!on_disk(&d.at("data/open"), "Fizetesek"));
}

/// The program that is killed while it encrypts.
#[test]
fn child_that_encrypts() {
    let Some(dir) = std::env::var_os("DESK_ENCRYPT_DIR") else { return };
    let p = Desk::at(Path::new(&dir).join("data")).unwrap().new_book().unwrap();
    begin(&p);
    (1..=300).for_each(|n| add(&p, n));
    println!("begun");
    p.set_password(Some("titok")).unwrap();
    println!("done");
    std::thread::sleep(Duration::from_secs(60));
}

#[test]
fn killed_while_it_is_encrypted_nothing_is_lost() {
    let kills: u64 = std::env::var("DESK_KILLS").map_or(6, |k| k.parse().unwrap());
    let d = Folder::with("encrypting", None);
    let mut s = std::env::var("DESK_SEED").map_or(1, |k| k.parse().unwrap());
    let (mut before, mut between, mut after) = (0, 0, 0);
    // How long it takes from `begun` to `done`, here and now.
    let mut takes = 0;
    for k in 0..=kills {
        let starting = STARTING.write().unwrap_or_else(|e| e.into_inner());
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child_that_encrypts", "--nocapture"])
            .env("DESK_ENCRYPT_DIR", &d.0)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        drop(starting);
        let mut out = BufReader::new(c.stdout.take().unwrap()).lines();
        assert!(out.any(|l| l.unwrap().contains("begun")), "kill {k}: it ended");
        let t = std::time::Instant::now();
        if k == 0 {
            assert!(out.any(|l| l.unwrap().contains("done")));
            takes = t.elapsed().as_micros() as usize;
        } else {
            // Most of it is the password's hashing; the rest is at the end.
            std::thread::sleep(Duration::from_micros((takes / 2 + dice(&mut s, takes * 6 / 10)) as u64));
        }
        c.kill().unwrap();
        c.wait().unwrap();
        let _quiet = quiet();
        let copy = std::fs::read_dir(d.at("data/open")).unwrap().next().unwrap().unwrap().path();
        let about = std::fs::read_to_string(copy.join("about.json")).unwrap();
        let told = !about.contains(r#""sealed":null"#);
        let is = nucleus_kv::is_encrypted(copy.join("db")).unwrap().unwrap();
        assert!(told || !is, "kill {k}: encrypted, and its key is nowhere");
        *(if is {
            &mut after
        } else if told {
            &mut between
        } else {
            &mut before
        }) += 1;
        let id = d.desk().left().unwrap()[0].id;
        let p = d.desk().recover(id, Some("titok")).unwrap_or_else(|e| panic!("kill {k}: {e}"));
        assert!(numbers(&p).into_iter().eq(1..=300), "kill {k}");
        p.close(true).unwrap();
    }
    println!("{before} before, {between} between, {after} after; {takes} \u{b5}s");
}

/// `cargo test --release -p workbook-book --test desk -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn how_long_encrypting_takes() {
    let d = Folder::new("large");
    let desk = d.desk();
    let p = desk.new_book().unwrap();
    begin(&p);
    let text: String = (0..1_000_000).map(|i| format!("{i}\n")).collect();
    let how = Entry { language: Language::En, column: "Column".into(), lenient: false };
    p.with(|b| {
        let s = b.sheets().next().unwrap().id;
        let v = b.view(s)?.0;
        b.paste(v, Area { top: 0, left: 0, bottom: 1, right: 1 }, &text, &how)
    })
    .unwrap();
    let time = |what: &str, f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        println!("{what} {:?}", t.elapsed());
    };
    let (plain, locked) = (d.at("plain.ncwb"), d.at("locked.ncwb"));
    time("save", &mut || p.save(Some(&plain), false).unwrap());
    time("password", &mut || p.set_password(Some("titok")).unwrap());
    time("save, encrypted", &mut || p.save(Some(&locked), false).unwrap());
    time("open", &mut || drop(desk.open(&plain, None).unwrap()));
    time("open, encrypted", &mut || drop(desk.new_from(&locked, Some("titok")).unwrap()));
}

#[test]
fn what_was_left_is_told_and_can_be_thrown_away() {
    let d = Folder::new("left");
    let desk = d.desk();
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 7);
    assert!(desk.left().unwrap().is_empty(), "somebody works in it");
    drop(p);
    let nothing = desk.new_book().unwrap();
    drop(nothing);
    let left = desk.left().unwrap();
    assert_eq!(left.len(), 1, "an empty one is not worth telling: {left:?}");
    assert!(left[0].path.is_none() && left[0].at > 1_700_000_000);
    let p = desk.recover(left[0].id, None).unwrap();
    assert_eq!(numbers(&p), [7]);
    assert_eq!(p.describe().unwrap()["recovered"], true);
    drop(p);
    desk.forget(left[0].id).unwrap();
    assert_eq!(code(desk.recover(left[0].id, None)), "not_left");
    assert_eq!(d.copies(), 0);

    // One that cannot be opened is put aside, and the file is opened.
    let file = d.at("one.ncwb");
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    p.save(Some(&file), false).unwrap();
    add(&p, 2);
    drop(p);
    let copy = std::fs::read_dir(d.at("data/open")).unwrap().next().unwrap().unwrap().path();
    std::fs::remove_dir_all(copy.join("db")).unwrap();
    std::fs::write(copy.join("db"), "no folder").unwrap();
    let p = desk.open(&file, None).unwrap();
    assert_eq!(numbers(&p), [1]);
    assert_eq!(std::fs::read_dir(d.at("data/damaged")).unwrap().count(), 1);
}

/// Whatever else a database can hold, a file with it is not opened.
#[test]
fn a_file_from_elsewhere_is_only_data() {
    let d = Folder::new("only-data");
    let desk = d.desk();
    let good = d.at("good.ncwb");
    let p = desk.new_book().unwrap();
    begin(&p);
    add(&p, 1);
    p.save(Some(&good), false).unwrap();
    p.close(false).unwrap();
    drop(p);
    let table = {
        let q = desk.open(&good, None).unwrap();
        let table = q.with(|b| Ok(b.sheets().next().unwrap().table())).unwrap();
        q.close(false).unwrap();
        table
    };
    let function = "CREATE FUNCTION f() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RETURN NEW; END $$";
    let event = "CREATE FUNCTION f() RETURNS event_trigger LANGUAGE plpgsql AS $$ BEGIN END $$";
    let on = |sql: &str| sql.replace("TABLE_", &table);
    let bad: Vec<Vec<String>> = vec![
        vec![function.into()],
        vec![
            function.into(),
            on("CREATE TRIGGER t BEFORE INSERT ON TABLE_ FOR EACH ROW EXECUTE FUNCTION f()"),
        ],
        vec![event.into(), "CREATE EVENT TRIGGER e ON ddl_command_end EXECUTE FUNCTION f()".into()],
        vec![on("CREATE VIEW v AS SELECT * FROM TABLE_")],
        vec![on("CREATE SCHEDULE s EVERY '1 hour' AS DELETE FROM TABLE_")],
        vec!["CREATE SECRET s FROM ENV 'HOME'".into()],
        vec!["CREATE ROLE r".into()],
        vec!["CREATE SCHEMA s".into()],
        vec!["CREATE SEQUENCE s".into()],
        vec!["CREATE TYPE e AS ENUM ('a')".into()],
        vec!["CREATE TABLE other (id uuid PRIMARY KEY)".into()],
        vec![on("ALTER TABLE TABLE_ ADD COLUMN c_1 text DEFAULT upper('x')")],
        vec![on("ALTER TABLE TABLE_ ADD COLUMN c_1 text GENERATED ALWAYS AS (upper('x')) STORED")],
        vec![on("ALTER TABLE TABLE_ ADD CONSTRAINT c CHECK (place > 0)")],
        vec![on("CREATE INDEX i ON TABLE_ (place)")],
        vec![on("ALTER TABLE TABLE_ ENABLE ROW LEVEL SECURITY")],
        vec![on("CREATE POLICY p ON TABLE_ USING (true)")],
        vec!["ALTER DATABASE nucleus SET sync_changes = 'whole'".into()],
        vec!["ALTER TYPE text ADD ORDERING ci BY lower(value)".into()],
    ];
    for sql in bad {
        let db = Database::open(MEMORY, "").unwrap();
        file::load(&good, None, &db).unwrap();
        let mut c = Client::over(Box::new(db.connect().unwrap()), Config::default()).unwrap();
        for s in &sql {
            c.rows(s, &[]).unwrap_or_else(|e| panic!("{s}: {e}"));
        }
        let at = d.at("bad.ncwb");
        file::save(&db, &at, None, Mark::default()).unwrap();
        assert_eq!(code(desk.open(&at, None)), "not_only_data", "{sql:?}");
    }
    let db = Database::open(MEMORY, "").unwrap();
    file::save(&db, &d.at("empty.ncwb"), None, Mark::default()).unwrap();
    assert_eq!(code(desk.open(&d.at("empty.ncwb"), None)), "not_a_workbook");
    assert_eq!(d.copies(), 0);
}

/// The program that is killed: adds a row with the next number, says so,
/// and saves now and then, from another thread, as the window does.
#[test]
fn child() {
    let Some(dir) = std::env::var_os("DESK_KILL_DIR") else { return };
    let dir = Path::new(&dir);
    let mut s: u64 = std::env::var("DESK_KILL_SEED").unwrap().parse().unwrap();
    let mut say = std::fs::OpenOptions::new().append(true).create(true).open(dir.join("told")).unwrap();
    let desk = Desk::at(dir.join("data")).unwrap();
    let p = desk.open(&dir.join("one.ncwb"), None).unwrap();
    let mut n = numbers(&p).last().copied().unwrap_or(0);
    println!("begun");
    std::thread::scope(|t| {
        let mut saver = None::<std::thread::ScopedJoinHandle<()>>;
        loop {
            n += 1;
            add(&p, n);
            say.write_all(format!("{n}\n").as_bytes()).unwrap();
            if dice(&mut s, 12) == 0 && saver.as_ref().is_none_or(|s| s.is_finished()) {
                saver = Some(t.spawn(|| p.save(None, false).unwrap()));
            }
        }
    });
}

fn killed(kills: u64, seed: u64) -> (u64, u64) {
    let d = Folder::with(&format!("killed-{seed}"), None);
    let begins = quiet();
    let file = d.at("one.ncwb");
    let p = d.desk().new_book().unwrap();
    begin(&p);
    p.save(Some(&file), false).unwrap();
    p.close(false).unwrap();
    drop(p);
    drop(begins);
    let mut s = seed;
    let (mut recovered, mut last) = (0, 0);
    for k in 0..kills {
        let starting = STARTING.write().unwrap_or_else(|e| e.into_inner());
        let mut c = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child", "--nocapture"])
            .env("DESK_KILL_DIR", &d.0)
            .env("DESK_KILL_SEED", (seed + k).to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        drop(starting);
        // While opening as well, one time in eight.
        if dice(&mut s, 8) != 0 {
            let out = BufReader::new(c.stdout.take().unwrap());
            assert!(out.lines().any(|l| l.unwrap().contains("begun")), "seed {seed}, kill {k}: it ended");
        }
        std::thread::sleep(Duration::from_micros(dice(&mut s, 60_000) as u64));
        assert!(c.try_wait().unwrap().is_none(), "seed {seed}, kill {k}: it ended by itself");
        c.kill().unwrap();
        c.wait().unwrap();
        let _quiet = quiet();
        // The file is whole: it is loaded beside the working copy.
        let far = Desk::at(d.at("far")).unwrap();
        let q = far.open(&file, None).unwrap_or_else(|e| panic!("seed {seed}, kill {k}: {e}"));
        let in_file = numbers(&q);
        assert!(in_file.iter().copied().eq(1..=in_file.len() as u64), "seed {seed}, kill {k}");
        q.close(true).unwrap();
        // And nothing that was told is lost.
        let told = std::fs::read_to_string(d.at("told")).unwrap_or_default();
        let told: u64 = told.lines().last().map_or(0, |l| l.parse().unwrap());
        let p = d.desk().open(&file, None).unwrap_or_else(|e| panic!("seed {seed}, kill {k}: {e}"));
        let is = numbers(&p);
        assert!(is.iter().copied().eq(1..=is.len() as u64), "seed {seed}, kill {k}: {is:?}");
        assert!(is.len() as u64 >= told, "seed {seed}, kill {k}: {told} told, {} there", is.len());
        recovered += u64::from(p.describe().unwrap()["recovered"] == true);
        last = is.len() as u64;
        // Closed now and then, so that the next begins from the file.
        if dice(&mut s, 4) == 0 {
            p.save(None, false).unwrap();
            p.close(false).unwrap();
        }
    }
    (recovered, last)
}

#[test]
fn killed_at_any_moment_nothing_typed_is_lost() {
    let get = |n: &str, or: u64| std::env::var(n).map_or(or, |k| k.parse().unwrap());
    let (kills, seed) = (get("DESK_KILLS", 16), get("DESK_SEED", 1));
    let all: Vec<_> = std::thread::scope(|t| {
        let each: Vec<_> =
            (0..4).map(|i| t.spawn(move || killed(kills.div_ceil(4), seed * 1000 + i))).collect();
        each.into_iter().map(|e| e.join().unwrap()).collect()
    });
    println!("{} kills, {} recovered", kills.div_ceil(4) * 4, all.iter().map(|a| a.0).sum::<u64>());
    assert!(all.iter().any(|a| a.0 > 0) && all.iter().all(|a| a.1 > 0));
}

/// Cells written as they are read, through what the window uses.
#[test]
fn a_saved_cell_is_the_same_cell() {
    let d = Folder::new("cell");
    let p = d.desk().new_book().unwrap();
    begin(&p);
    add(&p, 1);
    let (sheet, column) = first(&p);
    let row = p
        .with(|b| {
            let v = b.view(sheet)?.0;
            Ok(b.rows(v, 0, 1)?[0].0)
        })
        .unwrap();
    let cells = vec![Set { row, column, value: Some("42".into()) }];
    p.with(|b| b.change(&Change::SetCells { sheet, cells })).unwrap();
    p.save(Some(&d.at("one.ncwb")), false).unwrap();
    p.close(false).unwrap();
    drop(p);
    let p = d.desk().open(&d.at("one.ncwb"), None).unwrap();
    assert_eq!((first(&p), numbers(&p)), ((sheet, column), vec![42]), "ids last too");
}
