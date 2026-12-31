// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub of a computer, whoever runs it: the service, or a window.

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};
use workbook_book::{Id, Registry};
use workbook_hub::run;

struct Service(Child, PathBuf);

impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = std::fs::remove_dir_all(&self.1);
    }
}

fn command(folder: &std::path::Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_nucleus-workbook-hub"));
    c.arg("--folder").arg(folder).args(args);
    c
}

/// A port nobody has now.
fn free() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// All of it as the window does it: this computer shares, joins, and the hub goes from hand to hand.
#[test]
fn a_window_shares_by_the_service_and_goes_on_without_it() {
    let root = std::env::temp_dir().join(format!("workbook-run-{}", Id::new()));
    let hub = root.join("hub");
    let mut service = Service(
        command(&hub, &["run"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap(),
        root.clone(),
    );
    for _ in 0..200 {
        if hub.join("control.json").exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut r = Registry::new().unwrap();
    r.add(&workbook_share::Share).unwrap();
    r.add(&workbook_hub::Hub).unwrap();
    let ask = |name: &str, mut q: Value| {
        q["do"] = json!(name);
        r.answer(&q)
    };
    let hub_ask = |q: Value| ask("hub.ask", json!({"ask": q}));
    ask("desk.at", json!({"folder": root})).unwrap();
    assert_eq!(hub_ask(json!({"do": "state"})).unwrap()["open"], false);
    assert_eq!(hub_ask(json!({"do": "link"})).unwrap_err().code, "port");
    let port = free();
    hub_ask(json!({"do": "set", "open": true, "port": port})).unwrap();
    assert_eq!(run::run(&hub).unwrap_err().code, "hub_in_use");

    let book = ask("book.new", json!({"sheet": "Goods"})).unwrap();
    let link = hub_ask(json!({"do": "link", "own": true})).unwrap();
    let who = json!({"book": book, "link": link, "name": "Stock", "person": "Anna", "machine": "mine"});
    let shared = ask("share.bring", who).unwrap();
    let is = ask("book.describe", json!({"book": shared})).unwrap();
    assert_eq!(
        (&is["file"]["shared"]["name"], &is["sheets"][0]["name"]),
        (&json!("Stock"), &json!("Goods")),
        "{is}"
    );
    let state = hub_ask(json!({"do": "state"})).unwrap();
    assert_eq!(state["books"][0]["name"], "Stock");
    // Its first backup is of the next look; a line of the service's own tells the same.
    let out = command(&hub, &["state"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("Stock"));

    // Another joins by a link alone.
    let manage = |ask_: Value| ask("share.manage", json!({"book": shared, "ask": ask_}));
    let bela = manage(json!({"do": "add", "name": "Béla", "role": "editor"})).unwrap();
    let link = manage(json!({"do": "invite", "person": bela})).unwrap();
    assert_eq!(ask("share.link", json!({"link": link})).unwrap()["what"], "join");
    let his = ask("share.join", json!({"link": link, "person": "Béla", "machine": "laptop"})).unwrap();
    let is = ask("book.describe", json!({"book": his})).unwrap();
    assert_eq!(is["sheets"][0]["name"], "Goods");
    assert_eq!(manage(json!({"do": "people"})).unwrap()["people"][1]["devices"][0]["name"], "laptop");
    assert_eq!(ask("share.link", json!({"link": "https://x"})).unwrap_err().code, "not_a_link");

    // The service ends, and this process goes on as the hub, open as it was.
    service.0.kill().unwrap();
    service.0.wait().unwrap();
    ask("hub.wake", json!({})).unwrap();
    assert_eq!(hub_ask(json!({"do": "state"})).unwrap()["port"], port);
    assert_eq!(manage(json!({"do": "people"})).unwrap()["people"].as_array().unwrap().len(), 2);
    assert!(run::wanted(&hub));

    // A backup is made by itself.
    let id = state["books"][0]["id"].clone();
    let backups = || hub_ask(json!({"do": "backups", "book": id})).unwrap();
    for _ in 0..200 {
        if backups() != json!([]) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let day = backups()[0].clone();
    hub_ask(json!({"do": "go_back", "book": id, "day": day})).unwrap();
    assert_eq!(manage(json!({"do": "people"})).unwrap()["people"][0]["name"], "Anna");
    // Both are there again. What has come waits to be taken, as with a menu open.
    let state = |b: &Value| ask("share.state", json!({"book": b})).unwrap()["state"].clone();
    for b in [&shared, &his] {
        for _ in 0..400 {
            if state(b)["online"] == true {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!(state(b)["online"], true);
    }
    hub_ask(json!({"do": "end", "book": id})).unwrap();
    assert!(manage(json!({"do": "people"})).is_err());
    // It was the last one: the port closes by itself, and nobody asks there any more.
    let open = || std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
    for _ in 0..200 {
        if !open() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!open() && !run::wanted(&hub));
    assert_eq!(hub_ask(json!({"do": "state"})).unwrap()["open"], false);
    for b in [&shared, &his] {
        for _ in 0..200 {
            if state(b)["trouble"] == "ended" {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert_eq!((&state(b)["trouble"], &state(b)["online"]), (&json!("ended"), &json!(false)));
        let is = ask("book.describe", json!({"book": b})).unwrap();
        assert_eq!(is["file"]["read_only"], true);
        assert_eq!(
            ask("book.change", json!({"book": b, "change": {"what": "add_sheet", "name": "More"}}))
                .unwrap_err()
                .code,
            "not_shared_now"
        );
    }
}
