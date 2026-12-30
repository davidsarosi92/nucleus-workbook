// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! 0.5's measurements (`PLAN.md` §12), thrown away when sharing is built.
//!
//! ```sh
//! cargo run --release -p workbook-hub --example measure -- sync <rows> <devices> <auto|whole>
//! cargo run --release -p workbook-hub --example measure -- history <rows> <changes>
//! ```
//!
//! `sync`: a hub behind its door and devices reaching it over TLS on this
//! machine, all on the disk. Each device has two sessions, as §5.4 says. A
//! change is timed from before it is typed until it is in the other's sheet.
//!
//! `history`: what each change leaves in the hub's folder.

#[path = "../tests/net/mod.rs"]
mod net;
#[path = "../../share/tests/world/mod.rs"]
mod world;

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nucleus_client::{Client, sync};
use nucleus_embedded::Database;
use workbook_hub::Identity;
use world::{again, make_device, make_hub, open, run};

/// A folder for the while, removed at the end.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("workbook-measure-{}", std::process::id()));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn database(&self, name: &str, options: &str) -> Database {
        Database::open(self.0.join(name).to_str().unwrap(), options).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn size(p: &Path) -> u64 {
    let Ok(all) = std::fs::read_dir(p) else { return std::fs::metadata(p).map_or(0, |m| m.len()) };
    all.flatten().map(|f| size(&f.path())).sum()
}

fn mb(p: &Path) -> f64 {
    size(p) as f64 / 1e6
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn told(what: &str, mut all: Vec<Duration>) {
    all.sort();
    let at = |p: usize| ms(all[(all.len() * p / 100).min(all.len() - 1)]);
    println!(
        "  {what}: {:.1} ms in the middle, {:.1} ms 95 of 100, {:.1} ms at most ({} times)",
        at(50),
        at(95),
        at(100),
        all.len()
    );
}

/// Rows as a sheet has them, made before the log's trigger could see them.
fn fill(h: &mut Client, rows: usize) {
    run(h, "ALTER TABLE s DISABLE TRIGGER logged");
    run(
        h,
        &format!(
            "INSERT INTO s SELECT uuidv7(), 'Vevő ' || n % 500, 'Cikk ' || n % 2000, (n * 7 % 1000)::text, \
             'megjegyzés ' || n FROM generate_series(1, {rows}) AS g(n)"
        ),
    );
    run(h, "ALTER TABLE s ENABLE TRIGGER logged");
}

/// A round, made again where it met another; how often it was.
fn round(d: &mut Client, s: &mut Client, wait: Option<u32>) -> usize {
    let mut met = 0;
    while let Err(e) = sync::round(d, s, wait) {
        assert!(again(&e), "{e}");
        met += 1;
    }
    met
}

fn measure_sync(rows: usize, devices: usize, how: &str) {
    println!("{rows} rows, {devices} devices, {how}");
    let dir = Folder::new();
    let db = dir.database("hub", "history=1h");
    let mut admin = open(&db);
    make_hub(&mut admin);
    fill(&mut admin, rows);
    run(&mut admin, &format!("ALTER DATABASE nucleus SET sync_changes = '{how}'"));
    for sql in [
        "CREATE ROLE editors",
        "GRANT SELECT, INSERT, UPDATE, DELETE ON s, wb_lost, log TO editors",
        "GRANT USAGE ON SEQUENCE log_n_seq TO editors",
    ] {
        run(&mut admin, sql);
    }
    let mut hub = net::Hub { db, admin, identity: Identity::new().unwrap() };
    let door = hub.door();
    // Each writes a cell of a row of its own, spread over the sheet.
    let ids: Vec<String> = (0..devices)
        .map(|i| {
            run(
                &mut hub.admin,
                &format!("SELECT id::text FROM s ORDER BY id LIMIT 1 OFFSET {}", i * rows / devices),
            )
            .remove(0)
            .remove(0)
        })
        .collect();
    let ways: Vec<_> = (0..devices).map(|i| hub.invite(&format!("device_{i}"), door.at())).collect();
    let connect = |i: usize| ways[i].connect(Duration::from_secs(40)).unwrap();
    let dbs: Vec<_> = (0..devices).map(|i| dir.database(&format!("d{i}"), "")).collect();

    let first = |i: usize| {
        let mut d = open(&dbs[i]);
        let mut s = connect(i);
        make_device(&mut d);
        let t = Instant::now();
        round(&mut d, &mut s, None);
        let took = t.elapsed();
        assert_eq!(run(&mut d, "SELECT count(*) FROM s"), [[rows.to_string()]]);
        took
    };
    println!("  first copy, alone: {:.0} ms, {:.1} MB on the device", ms(first(0)), mb(&dir.0.join("d0")));
    let t = Instant::now();
    std::thread::scope(|s| (1..devices).for_each(|i| drop(s.spawn(move || first(i)))));
    println!("  first copy, the other {} at once: {:.0} ms", devices - 1, ms(t.elapsed()));

    let begin = Instant::now();
    let stop = AtomicBool::new(false);
    let seen = Mutex::new(Vec::<(usize, u128, Duration)>::new());
    let own = Mutex::new(Vec::new());
    let met = Mutex::new(0);
    let list = ids.iter().map(|i| format!("'{i}'")).collect::<Vec<_>>().join(", ");
    let ready = std::sync::Barrier::new(devices + 1);
    std::thread::scope(|scope| {
        for i in 0..devices {
            let (stop, seen, met, ready, list, dbs, connect) =
                (&stop, &seen, &met, &ready, &list, &dbs, &connect);
            scope.spawn(move || {
                let (mut d, mut s) = (open(&dbs[i]), connect(i));
                *met.lock().unwrap() += round(&mut d, &mut s, None);
                ready.wait();
                let mut last = vec![String::new(); devices];
                while !stop.load(Ordering::Relaxed) {
                    let n = round(&mut d, &mut s, Some(30_000));
                    let now =
                        run(&mut d, &format!("SELECT id::text, a FROM s WHERE id IN ({list}) ORDER BY id"));
                    let at = begin.elapsed();
                    *met.lock().unwrap() += n;
                    for (from, r) in now.iter().enumerate() {
                        // Typed at, in nanoseconds since the beginning.
                        if from != i
                            && r[1] != last[from]
                            && let Ok(typed) = r[1].parse::<u128>()
                        {
                            seen.lock().unwrap().push((
                                from,
                                typed,
                                at - Duration::from_nanos(u64::try_from(typed).unwrap()),
                            ));
                        }
                        last[from].clone_from(&r[1]);
                    }
                }
            });
        }
        let mut writers: Vec<_> = (0..devices).map(|i| (open(&dbs[i]), connect(i))).collect();
        for (d, s) in &mut writers {
            round(d, s, None);
        }
        ready.wait();
        std::thread::sleep(Duration::from_millis(300));
        let write = |i: usize, (d, s): &mut (Client, Client)| {
            let typed = begin.elapsed();
            loop {
                let sql = format!("UPDATE s SET a = '{}' WHERE id = '{}'", typed.as_nanos(), ids[i]);
                match d.execute(&sql, &[]) {
                    Ok(_) => break,
                    Err(e) => assert!(again(&e), "{e}"),
                }
            }
            let n = round(d, s, None);
            own.lock().unwrap().push(begin.elapsed() - typed);
            *met.lock().unwrap() += n;
        };

        // One types, and all wait for it.
        for n in 0..60 {
            write(n % devices, &mut writers[n % devices]);
            let from = Instant::now();
            while seen.lock().unwrap().len() < (n + 1) * (devices - 1) {
                assert!(from.elapsed() < Duration::from_secs(20), "change {n} does not come");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        told("one types, sent to the hub in", std::mem::take(&mut own.lock().unwrap()));
        told("one types, the others see it in", seen.lock().unwrap().drain(..).map(|s| s.2).collect());

        // Everybody types, five cells a second each, quicker than people do.
        *met.lock().unwrap() = 0;
        std::thread::scope(|s| {
            for (i, w) in writers.iter_mut().enumerate() {
                let write = &write;
                s.spawn(move || {
                    let from = Instant::now();
                    for n in 0..40 {
                        let at = Duration::from_millis(200 * n + 200 * i as u64 / devices as u64);
                        std::thread::sleep(at.saturating_sub(from.elapsed()));
                        write(i, w);
                    }
                });
            }
        });
        std::thread::sleep(Duration::from_millis(500));
        told("all type, sent to the hub in", std::mem::take(&mut own.lock().unwrap()));
        let all = std::mem::take(&mut *seen.lock().unwrap());
        // The last of each has to have come to everyone.
        for i in 0..devices {
            let last = all.iter().filter(|s| s.0 == i).map(|s| s.1).max().unwrap();
            let by = all.iter().filter(|s| s.0 == i && s.1 == last).count();
            assert_eq!(by, devices - 1, "device {i}'s last change");
        }
        told("all type, the others see it in", all.into_iter().map(|s| s.2).collect());
        println!("  rounds made again: {}", met.lock().unwrap());
        stop.store(true, Ordering::Relaxed);
        run(&mut hub.admin, "INSERT INTO s (id, a) VALUES (uuidv7(), 'end')"); // wakes them
    });
    door.close();
}

fn measure_history(rows: usize, changes: usize) {
    for (name, options, logged) in [
        ("no history, no log", "", false),
        ("a history of 30 days", "history=30d", false),
        ("history and change log", "history=30d", true),
    ] {
        let dir = Folder::new();
        let at = dir.0.join("hub");
        let db = dir.database("hub", options);
        let mut h = open(&db);
        make_hub(&mut h);
        fill(&mut h, rows);
        if !logged {
            run(&mut h, "ALTER TABLE s DISABLE TRIGGER logged");
        }
        let ids = run(&mut h, "SELECT id::text FROM s");
        db.kv().unwrap().checkpoint().unwrap();
        let before = mb(&at);
        let t = Instant::now();
        for n in 0..changes {
            // Each its own commit, as people make them.
            let sql = format!("UPDATE s SET c = '{n}' WHERE id = '{}'", ids[n * 7919 % ids.len()][0]);
            h.execute(&sql, &[]).unwrap();
        }
        let took = t.elapsed();
        drop(h);
        db.close().unwrap();
        let after = mb(&at);
        println!(
            "{name:<24} {before:>7.1} MB, after {changes} changes {after:>7.1} MB: {:>5.0} bytes a change; {:.2} ms each",
            (after - before) * 1e6 / changes as f64,
            ms(took) / changes as f64
        );
    }
}

fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let n = |s: &str| s.parse().expect("a number");
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["sync", rows, devices, how] => measure_sync(n(rows), n(devices), how),
        ["history", rows, changes] => measure_history(n(rows), n(changes)),
        _ => eprintln!("sync <rows> <devices> <auto|whole>  |  history <rows> <changes>"),
    }
}
