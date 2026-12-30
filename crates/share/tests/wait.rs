// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A device waits for the others' changes on one session and sends its own on
//! another, so neither holds the other up (`PLAN.md` §5.4).
//!
//! (Breaking the wait off would do with one, but nucleus 0.5.4's `SYNC` does
//! not look at a cancellation while it waits.)

mod world;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nucleus_client::sync;
use nucleus_embedded::{Database, MEMORY};
use world::{again, make_device, make_hub, open, run};

#[test]
fn an_own_change_goes_beside_the_wait() {
    let hub = Database::open(MEMORY, "history=1h").unwrap();
    make_hub(&mut open(&hub));
    let dbs = [(); 2].map(|()| Database::open(MEMORY, "").unwrap());
    for db in &dbs {
        make_device(&mut open(db));
        sync::round(&mut open(db), &mut open(&hub), None).unwrap();
    }
    let stop = AtomicBool::new(false);
    std::thread::scope(|s| {
        for db in &dbs {
            let (hub, stop) = (&hub, &stop);
            s.spawn(move || {
                let (mut device, mut server) = (open(db), open(hub));
                while !stop.load(Ordering::Relaxed) {
                    if let Err(e) = sync::round(&mut device, &mut server, Some(30_000)) {
                        assert!(again(&e), "{e}");
                    }
                }
            });
        }
        let mut writers = dbs.each_ref().map(|db| (open(db), open(&hub)));
        let mut others = dbs.each_ref().map(open);
        let mut slowest = Duration::ZERO;
        for n in 0..40 {
            std::thread::sleep(Duration::from_millis(10));
            let (device, server) = &mut writers[n % 2];
            let start = Instant::now();
            run(device, &format!("INSERT INTO s (id, a) VALUES (uuidv7(), 'v{n}')"));
            while let Err(e) = sync::round(device, server, None) {
                assert!(again(&e), "{e}");
            }
            while run(&mut others[(n + 1) % 2], &format!("SELECT a FROM s WHERE a = 'v{n}'")).is_empty() {
                assert!(start.elapsed() < Duration::from_secs(10), "v{n} does not come");
                std::thread::sleep(Duration::from_millis(1));
            }
            slowest = slowest.max(start.elapsed());
        }
        println!("typed on one, seen on the other: {slowest:?} at most");
        stop.store(true, Ordering::Relaxed);
        run(&mut open(&hub), "INSERT INTO s (id, a) VALUES (uuidv7(), 'end')"); // wakes them
    });
    assert_eq!(
        run(&mut open(&hub), "SELECT a FROM log, s WHERE new ->> 'id' = s.id::text").len(),
        41,
        "each once"
    );
}
