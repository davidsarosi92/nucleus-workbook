// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A database of made-up goods for the window's test: a nucleus server on
//! this computer, in memory. It prints its port; what comes in by the
//! standard input it runs, as another program would, and prints `done`. It
//! ends with its input.

use std::io::{BufRead, Write};
use std::net::TcpListener;
use std::sync::Arc;

use nucleus_client::{Client, Config, Format};
use nucleus_embedded::{Database, MEMORY};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Database::open(MEMORY, "")?;
    let kv = db.kv().ok_or("it is in memory")?;
    let auth = nucleus_server::Password { user: "clerk".into(), password: "open".into() };
    let config = nucleus_server::Config { auth: Arc::new(auth), ..Default::default() };
    let config = Arc::new(config.with_registry(nucleus_embedded::registry()));
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || {
        for (id, s) in (1000..).zip(listener.incoming().flatten()) {
            let (kv, config) = (Arc::clone(&kv), Arc::clone(&config));
            let serve = move || drop(nucleus_server::handle_native(s, kv, &config, id));
            // The stack a session needs.
            std::thread::Builder::new().stack_size(64 << 20).spawn(serve).expect("a thread");
        }
    });
    let config = Config { port, user: "clerk".into(), password: Some("open".into()), ..Config::default() };
    let mut c = Client::connect(config)?;
    let mut run = move |sql: &str| -> Result<(), Box<dyn std::error::Error>> {
        for r in c.query(sql, &[], Format::Text)? {
            r.map_err(|e| format!("{sql}: {}", e.message))?;
        }
        Ok(())
    };
    run(
        "CREATE TABLE stock (id integer PRIMARY KEY, good text NOT NULL, pieces integer CHECK (pieces >= 0), \
         price numeric(10,2), shelf text)",
    )?;
    run("INSERT INTO stock VALUES (1, 'Bolt M8', 120, 0.25, 'A1'), (2, 'Nut M8', 340, 0.10, 'A1'), \
         (3, 'Washer M8', 500, 0.04, 'A2'), (4, 'Wood screw 4x40', 75, 0.12, 'B3'), \
         (5, 'Wall plug 8', 210, 0.08, 'B4')")?;
    let mut out = std::io::stdout();
    writeln!(out, "{port}")?;
    out.flush()?;
    for sql in std::io::stdin().lock().lines() {
        run(&sql?)?;
        writeln!(out, "done")?;
        out.flush()?;
    }
    Ok(())
}
