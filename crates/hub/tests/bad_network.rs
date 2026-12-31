// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Devices sync over TLS through a network that keeps breaking, and a hub that
//! is closed now and then: 0.2's promise holds (`crates/share/tests/random.rs`).
//!
//! `NET_RUNS=300 cargo test --release -p workbook-hub --test bad_network`; many
//! more at once and the machine runs out of ports.

mod net;
#[path = "../../share/tests/world/mod.rs"]
mod world;

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use net::{BREAKS, GOOD, Hub, SILENCE, network};
use nucleus_client::{Client, Error, sync};
use nucleus_embedded::{Database, MEMORY};
use workbook_hub::Door;
use world::{Dice, change, check, make_device, open, rows, run};

fn one_run(seed: u64) -> Result<[usize; 4], String> {
    let mut dice = Dice(seed);
    let mut hub = Hub::new();
    let mut door = hub.door();
    let at = door.at();
    let net = network(at, seed);
    let n = 2 + dice.below(2);
    let ways: Vec<_> = (0..n).map(|i| hub.invite(&format!("d{i}"), net.at)).collect();
    let dbs: Vec<_> = (0..n).map(|_| Database::open(MEMORY, "").unwrap()).collect();
    let mut devices: Vec<_> = dbs.iter().map(open).collect();
    devices.iter_mut().for_each(make_device);
    let mut sessions: Vec<Option<Client>> = ways.iter().map(|w| Some(w.connect(SILENCE).unwrap())).collect();
    for (d, s) in devices.iter_mut().zip(&mut sessions) {
        sync::round(d, s.as_mut().unwrap(), None).map_err(|e| e.to_string())?;
    }
    sessions.fill_with(|| None);
    net.is.store(BREAKS, Ordering::SeqCst);
    let (mut done, mut number) = (vec![], 0);
    for _ in 0..80 {
        let i = dice.below(n);
        if dice.below(2) == 0 {
            let there = rows(&mut devices[i]);
            let (sql, what) = change(&mut dice, &there, &mut || {
                number += 1;
                format!("v{number}")
            });
            run(&mut devices[i], &sql);
            done.extend(what);
        } else if dice.once_in(20) {
            door.close();
            door = Door::open(net::rooms(&hub.db), &hub.identity, at).map_err(|e| e.to_string())?;
        } else {
            if sessions[i].is_none() {
                sessions[i] = ways[i].connect(SILENCE).ok();
            }
            let Some(s) = &mut sessions[i] else { continue };
            match sync::round(&mut devices[i], s, None) {
                Ok(()) => {}
                // The hub's word is an answer; else the connection is gone.
                Err(Error::Server(e)) if !e.code.starts_with("57") => return Err(e.to_string()),
                Err(_) => sessions[i] = None,
            }
        }
    }
    net.is.store(GOOD, Ordering::SeqCst);
    for _ in 0..2 {
        for (d, w) in devices.iter_mut().zip(&ways) {
            let mut s = w.connect(SILENCE).map_err(|e| e.to_string())?;
            assert!(sync::settle(d, &mut s, 50).map_err(|e| e.to_string())?, "still something to send");
        }
    }
    let [a, b, c] = check(&mut hub.admin, &mut devices, &done, &[])?;
    Ok([a, b, c, net.broken.load(Ordering::Relaxed)])
}

#[test]
fn nothing_is_lost_on_a_bad_network() {
    let runs: u64 = std::env::var("NET_RUNS").map_or(24, |r| r.parse().unwrap());
    let from: u64 = std::env::var("NET_SEED").map_or(1, |r| r.parse().unwrap());
    let next = AtomicU64::new(from);
    let sums = [const { AtomicUsize::new(0) }; 4];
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
                        Err(e) => panic!("NET_SEED={seed} NET_RUNS=1: {e}"),
                    }
                }
            });
        }
    });
    let [taken, second, refused, broken] = sums.map(AtomicUsize::into_inner);
    println!(
        "{runs} runs: {taken} values taken, {second} came second, {refused} refused; {broken} times broken"
    );
    assert!(broken as u64 > runs && taken > 0, "the runs try too little");
}
