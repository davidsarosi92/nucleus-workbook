// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! 0.3's trial on two machines, thrown away when sharing is built (`PLAN.md`
//! 4.1). On the one with the hub, with its address in the network:
//!
//! ```sh
//! cargo run --release -p workbook-hub --example machine -- hub trial 192.168.0.10:7474 2
//! ```
//!
//! It writes `trial/device-1.txt` and `device-2.txt`: secrets, one for each
//! device. Take one to the other machine, and on each run
//!
//! ```sh
//! cargo run --release -p workbook-hub --example machine -- device device-1.txt 500
//! ```
//!
//! Pull the cable meanwhile. At the end all three say the same sheet.

#[path = "../../share/tests/world/mod.rs"]
mod world;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::{Duration, Instant};

use nucleus_client::{Client, sync};
use nucleus_embedded::{Database, MEMORY};
use workbook_hub::{Door, Identity};
use workbook_share::reach::Way;
use world::{Dice, again, change, make_device, make_hub, open, rows, run};

fn sheet(c: &mut Client) -> String {
    let all = rows(c);
    let mut h = DefaultHasher::new();
    all.hash(&mut h);
    format!("{} rows, {:016x}", all.len(), h.finish())
}

fn secret(path: &Path, text: &str) {
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    std::io::Write::write_all(&mut o.open(path).unwrap(), text.as_bytes()).unwrap();
}

fn hub(dir: &Path, at: &str, devices: usize) {
    std::fs::create_dir(dir).expect("a new folder");
    let db = Database::open(dir.join("hub").to_str().unwrap(), "history=1h").unwrap();
    let mut h = open(&db);
    make_hub(&mut h);
    for sql in [
        "CREATE TABLE ready (device text PRIMARY KEY)",
        "CREATE ROLE editors",
        "GRANT SELECT, INSERT, UPDATE, DELETE ON s, wb_lost, log, ready TO editors",
        "GRANT USAGE ON SEQUENCE log_n_seq TO editors",
    ] {
        run(&mut h, sql);
    }
    let me = Identity::new().unwrap();
    let door = Door::open(&db, &me, at.parse().expect("address:port")).unwrap();
    for i in 1..=devices {
        let name = format!("device_{i}");
        run(&mut h, &format!("CREATE ROLE {name} LOGIN IN ROLE editors"));
        let s = me.sign(&name).unwrap();
        let print: String = me.fingerprint().iter().map(|b| format!("{b:02x}")).collect();
        secret(
            &dir.join(format!("device-{i}.txt")),
            &format!(
                "{} {} {print} {name} {devices}\n{}{}",
                door.at().ip(),
                door.at().port(),
                s.certificate,
                s.key
            ),
        );
    }
    println!("open at {}, {devices} devices expected", door.at());
    while run(&mut h, "SELECT device FROM ready").len() < devices {
        std::thread::sleep(Duration::from_millis(200));
    }
    println!("hub:  {}; {} came second", sheet(&mut h), run(&mut h, "SELECT id::text FROM wb_lost").len());
    // Time for the devices to fetch the end of it.
    std::thread::sleep(Duration::from_secs(20));
    door.close();
}

fn device(file: &Path, changes: usize) {
    let text = std::fs::read_to_string(file).unwrap();
    let (first, pem) = text.split_once('\n').unwrap();
    let f: Vec<_> = first.split(' ').collect();
    let byte = |i: usize| u8::from_str_radix(&f[2][2 * i..2 * i + 2], 16).unwrap();
    let way = Way {
        host: f[0].into(),
        port: f[1].parse().unwrap(),
        fingerprint: std::array::from_fn(byte),
        device: f[3].into(),
        certificate: pem.into(),
        key: pem.into(),
    };
    let db = Database::open(MEMORY, "").unwrap();
    let mut d = open(&db);
    make_device(&mut d);
    run(&mut d, "SYNC SHAPE ready AS SELECT * FROM ready");
    let (mut session, mut away, mut took) = (None, None::<Instant>, vec![]);
    let mut round = |d: &mut Client| {
        let start = Instant::now();
        if session.is_none() {
            session = way.connect(Duration::from_secs(5)).ok();
        }
        let done = session.as_mut().is_some_and(|s| match sync::round(d, s, None) {
            Ok(()) => true,
            Err(e) => again(&e),
        });
        if done {
            took.push(start.elapsed());
            if let Some(since) = away.take() {
                println!("the hub is back after {:?}", since.elapsed());
            }
        } else {
            session = None;
            if away.is_none() {
                println!("the hub is away; writing goes on");
                away = Some(Instant::now());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        done
    };
    while !round(&mut d) {}
    let mut dice = Dice(way.device.bytes().map(u64::from).sum());
    for n in 0..changes {
        let there = rows(&mut d);
        let mut m = 0;
        let (sql, _) = change(&mut dice, &there, &mut || {
            m += 1;
            format!("{}x{n}x{m}", way.device)
        });
        run(&mut d, &sql);
        round(&mut d);
        std::thread::sleep(Duration::from_millis(20));
    }
    run(&mut d, &format!("INSERT INTO ready VALUES ('{}')", way.device));
    let start = Instant::now();
    let mut same = 0;
    let mut last = String::new();
    let everyone: usize = f[4].parse().unwrap();
    // Until all are done, and nothing new came for three seconds.
    while same < 30 && start.elapsed() < Duration::from_secs(600) {
        let ok = round(&mut d)
            && sync::pending(&mut d).unwrap() == 0
            && run(&mut d, "SELECT device FROM ready").len() == everyone;
        let now = sheet(&mut d);
        same = if ok && now == last { same + 1 } else { 0 };
        last = now;
        std::thread::sleep(Duration::from_millis(100));
    }
    took.sort();
    println!(
        "{}: {last}; a round {:?} in the middle, {:?} at most",
        way.device,
        took[took.len() / 2],
        took[took.len() - 1]
    );
}

fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["hub", dir, at, devices] => hub(Path::new(dir), at, devices.parse().unwrap()),
        ["device", file, changes] => device(Path::new(file), changes.parse().unwrap()),
        _ => eprintln!("hub <new folder> <address:port> <devices>  |  device <file> <changes>"),
    }
}
