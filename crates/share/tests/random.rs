// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Devices write, the network breaks, answers are lost, late or doubled: in
//! the end everybody has the same, and no change is lost without a word.
//!
//! `SYNC_RUNS=5000 cargo test -p workbook-share --release --test random`

mod world;

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use nucleus_client::Value;
use nucleus_embedded::{Database, MEMORY};
use world::{Dice, Done, change, check, make_device, make_hub, one, open, rows, run, settle};

fn one_run(seed: u64) -> Result<[usize; 3], String> {
    let mut dice = Dice(seed);
    // One in four has so little history that sheets come whole.
    let history = if dice.once_in(4) { "" } else { "history=1h" };
    let hub = Database::open(MEMORY, history).unwrap();
    let mut h = open(&hub);
    make_hub(&mut h);
    if dice.once_in(4) {
        run(&mut h, "ALTER DATABASE nucleus SET sync_changes = 'whole'");
    }
    let n = 2 + dice.below(3);
    let dbs: Vec<_> = (0..n).map(|_| Database::open(MEMORY, "").unwrap()).collect();
    let mut devices: Vec<_> = dbs.iter().map(open).collect();
    devices.iter_mut().for_each(make_device);
    let mut sessions: Vec<_> = (0..n).map(|_| open(&hub)).collect();
    // The first round makes the tables.
    settle(&hub, &mut devices);
    let mut late: Vec<Vec<String>> = vec![vec![]; n];
    let mut done: Vec<Done> = vec![];
    let mut number = 0;
    let mut fresh = || {
        number += 1;
        format!("v{number}")
    };
    for _ in 0..60 + dice.below(60) {
        let i = dice.below(n);
        if dice.below(5) < 3 {
            // Someone at the hub itself, now and then.
            let who = if dice.once_in(10) { &mut h } else { &mut devices[i] };
            let there = rows(who);
            let (sql, what) = change(&mut dice, &there, &mut fresh);
            run(who, &sql);
            done.extend(what);
            continue;
        }
        if dice.once_in(10) {
            sessions[i] = open(&hub);
        }
        let request = one(&mut devices[i], "SYNC REQUEST", &[]).unwrap();
        if dice.once_in(8) {
            continue; // it never got there
        }
        let answer = one(&mut sessions[i], "SYNC $1", &[Value::Text(request)]).unwrap();
        // Something is typed while the answer is on its way.
        if dice.once_in(4) {
            let there = rows(&mut devices[i]);
            let (sql, what) = change(&mut dice, &there, &mut fresh);
            run(&mut devices[i], &sql);
            done.extend(what);
        }
        match dice.below(8) {
            0 => continue, // the answer is lost
            1 => {
                late[i].push(answer);
                continue;
            }
            _ => {}
        }
        let mut arrive = vec![answer.clone()];
        if dice.once_in(5) {
            arrive.push(answer);
        }
        if dice.once_in(2) {
            arrive.append(&mut late[i]);
        }
        for a in arrive {
            devices[i].execute("SYNC APPLY $1", &[Value::Text(a)]).map_err(|e| format!("apply: {e}"))?;
        }
    }
    settle(&hub, &mut devices);
    check(&mut h, &mut devices, &done, &[])
}

#[test]
fn nothing_is_lost_without_a_word() {
    let runs: u64 = std::env::var("SYNC_RUNS").map_or(200, |r| r.parse().unwrap());
    let from: u64 = std::env::var("SYNC_SEED").map_or(1, |r| r.parse().unwrap());
    let next = AtomicU64::new(from);
    let sums = [const { AtomicUsize::new(0) }; 3];
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1) {
            s.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= from + runs {
                        break;
                    }
                    match one_run(seed) {
                        Ok(c) => c.iter().zip(&sums).for_each(|(c, s)| {
                            s.fetch_add(*c, Ordering::Relaxed);
                        }),
                        Err(e) => panic!("SYNC_SEED={seed} SYNC_RUNS=1: {e}"),
                    }
                }
            });
        }
    });
    let [taken, second, refused] = sums.map(AtomicUsize::into_inner);
    println!("{runs} runs: {taken} values taken, {second} came second, {refused} refused");
    assert!(runs < 50 || (taken > 0 && second > 0 && refused > 0), "the runs try too little");
}
