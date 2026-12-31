// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub that starts by itself, when the app it came with is updated.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;
use workbook_hub::run;

#[test]
fn it_ends_when_a_newer_one_is_in_its_place() {
    let d = std::env::temp_dir().join(format!("workbook-renew-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let (hub, app) = (d.join("hub"), d.join("app"));
    std::fs::create_dir_all(&app).unwrap();
    let built = std::path::Path::new(env!("CARGO_BIN_EXE_nucleus-workbook-hub"));
    let in_app = app.join(built.file_name().unwrap());
    std::fs::copy(built, &in_app).unwrap();

    // Where none starts by itself, none is made.
    assert!(!run::renew(&hub, &app).unwrap());
    let own = run::keep_program(&hub, &in_app).unwrap();
    assert!(own.starts_with(&hub));
    let mut runs =
        Command::new(&own).arg("--folder").arg(&hub).arg("run").stdout(Stdio::null()).spawn().unwrap();
    let start = Instant::now();
    while !hub.join("control.json").exists() {
        assert!(start.elapsed() < Duration::from_secs(30), "it did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
    // It answers, from its own process.
    assert_eq!(run::ask(&hub, &json!({"do": "state"})).unwrap()["open"], false);
    // The same one again changes nothing.
    assert!(!run::renew(&hub, &app).unwrap());
    std::thread::sleep(Duration::from_millis(1500));
    assert!(runs.try_wait().unwrap().is_none());

    std::fs::write(&in_app, "a newer one").unwrap();
    assert!(run::renew(&hub, &app).unwrap());
    let start = Instant::now();
    let ended = loop {
        if let Some(s) = runs.try_wait().unwrap() {
            break s;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "it did not end");
        std::thread::sleep(Duration::from_millis(50));
    };
    // Not well, so that what started it starts the new one.
    assert_eq!(ended.code(), Some(3));
    assert_eq!(std::fs::read(&own).unwrap(), b"a newer one");
    let _ = std::fs::remove_dir_all(&d);
}
