// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub and the devices are killed, again and again, in the middle of
//! whatever they do. What a user was told is written stays accounted for.

#![cfg(unix)]

mod world;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use nucleus_client::sync;
use nucleus_embedded::Database;
use world::{Dice, Done, again, change, check, make_device, make_hub, open, rows, settle};

const DEVICES: usize = 3;

/// The journal: `?` before a change, `!` once it is done, `-` if there was
/// nothing left to change.
fn journal(dir: &Path) -> (Vec<Done>, Vec<Done>, usize) {
    let text = std::fs::read_to_string(dir.join("journal")).unwrap_or_default();
    let parse = |l: &str| {
        let mut w = l[1..].split(' ').map(String::from);
        Some(match (w.next()?.as_str(), w.next()?, w.next()) {
            ("wrote", value, Some(saw)) => Done::Wrote { value, saw },
            (_, id, _) => Done::Deleted(id),
        })
    };
    let of = |mark: char| -> Vec<Done> {
        text.lines().filter(|l| l.starts_with(mark)).filter_map(parse).collect()
    };
    let sure = of('!');
    let known: std::collections::BTreeSet<_> = sure.iter().cloned().chain(of('-')).collect();
    let maybe: Vec<_> = of('?').into_iter().filter(|w| !known.contains(w)).collect();
    let n = text.lines().count();
    (sure, maybe, n)
}

/// What the killed process does; nothing when run as a test.
#[test]
fn child() {
    let Some(dir) = std::env::var_os("SYNC_CRASH_DIR") else { return };
    let dir = Path::new(&dir);
    let last = std::env::var_os("SYNC_CRASH_LAST").is_some();
    let hub = Database::open(dir.join("hub").to_str().unwrap(), "history=1h").unwrap();
    let mut h = open(&hub);
    make_hub(&mut h);
    let dbs: Vec<_> = (0..DEVICES)
        .map(|i| Database::open(dir.join(format!("d{i}")).to_str().unwrap(), "").unwrap())
        .collect();
    let mut devices: Vec<_> = dbs.iter().map(open).collect();
    for d in &mut devices {
        make_device(d);
        sync::round(d, &mut open(&hub), None).unwrap(); // the first one makes the tables
    }
    let (sure, maybe, lines) = journal(dir);
    if last {
        settle(&hub, &mut devices);
        let counts = check(&mut h, &mut devices, &sure, &maybe).unwrap();
        std::fs::write(dir.join("result"), format!("{} sure, {} not: {counts:?}", sure.len(), maybe.len()))
            .unwrap();
        return;
    }
    let mut j = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("journal")).unwrap();
    let mut number = lines;
    std::thread::scope(|s| {
        // Sync beside the typing, so that a kill finds both.
        for db in &dbs {
            let hub = &hub;
            s.spawn(move || {
                let (mut d, mut server) = (open(db), open(hub));
                loop {
                    // Met with the typing: as in the program, the round is made again.
                    if let Err(e) = sync::round(&mut d, &mut server, None) {
                        assert!(again(&e), "{e}");
                    }
                }
            });
        }
        let mut dice = Dice(lines as u64);
        loop {
            let i = dice.below(DEVICES);
            let there = rows(&mut devices[i]);
            let (sql, what) = change(&mut dice, &there, &mut || {
                number += 1;
                format!("w{lines}x{number}")
            });
            let mut say = |mark: char| {
                let lines: String = what
                    .iter()
                    .map(|w| match w {
                        Done::Wrote { value, saw } => format!("{mark}wrote {value} {saw}\n"),
                        Done::Deleted(v) => format!("{mark}deleted {v}\n"),
                    })
                    .collect();
                j.write_all(lines.as_bytes()).unwrap();
            };
            say('?');
            // The row may have gone by sync since it was seen: then nothing was written.
            match devices[i].execute(&sql, &[]) {
                Ok(r) if r.count == 1 => say('!'),
                Ok(_) => say('-'),
                Err(e) => assert!(again(&e), "{sql}: {e}"),
            }
        }
    });
}

#[test]
fn killed_at_any_moment_nothing_is_lost() {
    let kills: usize = std::env::var("SYNC_KILLS").map_or(12, |r| r.parse().unwrap());
    let dir = std::env::temp_dir().join(format!("workbook-crash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let child = |last: bool| {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "child", "--nocapture"]).env("SYNC_CRASH_DIR", &dir).stdout(Stdio::null());
        if last {
            c.env("SYNC_CRASH_LAST", "1");
        }
        c.spawn().unwrap()
    };
    let mut dice = Dice(std::process::id().into());
    for k in 0..kills {
        let size = || std::fs::metadata(dir.join("journal")).map_or(0, |m| m.len());
        let before = size();
        let mut c = child(false);
        // One in four is killed while it starts, the others while they write.
        if k % 4 == 3 {
            std::thread::sleep(Duration::from_millis(dice.below(150) as u64));
        } else {
            let start = Instant::now();
            while size() == before && c.try_wait().unwrap().is_none() {
                assert!(start.elapsed() < Duration::from_secs(60), "it writes nothing");
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(dice.below(900) as u64));
        }
        assert!(c.try_wait().unwrap().is_none(), "it ended by itself before kill {k}: see {}", dir.display());
        c.kill().unwrap();
        c.wait().unwrap();
    }
    assert!(child(true).wait().unwrap().success(), "see {}", dir.display());
    println!("{kills} kills: {}", std::fs::read_to_string(dir.join("result")).unwrap());
    std::fs::remove_dir_all(&dir).unwrap();
}
