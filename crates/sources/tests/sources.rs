// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Sheets from other workbooks and databases, asked as the window asks.

use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use nucleus_client::{Client, Config, Format};
use nucleus_embedded::{Database, MEMORY};
use serde_json::{Value, json};
use workbook_book::{Fault, Id, Registry};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let f = std::env::temp_dir().join(format!("workbook-sources-{}", Id::new()));
        std::fs::create_dir_all(&f).unwrap();
        Self(f)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Window(Registry);

impl Window {
    fn try_ask(&self, what: &str, mut q: Value) -> Result<Value, Fault> {
        q["do"] = json!(what);
        self.0.answer(&q)
    }

    fn ask(&self, what: &str, q: Value) -> Value {
        self.try_ask(what, q.clone()).unwrap_or_else(|e| panic!("{what} {q}: {} {}", e.code, e.text))
    }

    fn change(&self, book: &Value, change: Value) -> Value {
        self.ask("book.change", json!({"book": book, "change": change}))["new"].clone()
    }

    /// A sheet's description.
    fn sheet(&self, book: &Value, id: &Value) -> Value {
        let d = self.ask("book.describe", json!({"book": book, "language": "en"}));
        d["sheets"].as_array().unwrap().iter().find(|s| s["id"] == *id).unwrap().clone()
    }

    /// A sheet's rows, as they are shown.
    fn rows(&self, book: &Value, sheet: &Value) -> Vec<Vec<String>> {
        let v = self.ask("view.open", json!({"book": book, "sheet": sheet}));
        let q = json!({"book": book, "view": v["view"], "from": 0, "count": 10_000, "language": "en"});
        let r = self.ask("view.rows", q);
        let rows = r.as_array().or(r["rows"].as_array()).unwrap_or_else(|| panic!("{r}"));
        // Its id, then its cells.
        let cells = |r: &Value| {
            let all = r.as_array().unwrap().iter().skip(1);
            all.map(|c| c.as_str().unwrap_or("-").to_string()).collect()
        };
        rows.iter().map(cells).collect()
    }
}

/// Everything here shares the program's one folder for data.
fn window(folder: &Folder) -> Window {
    let mut r = Registry::new().unwrap();
    r.add(&workbook_sources::Sources).unwrap();
    let w = Window(r);
    w.ask("desk.at", json!({"folder": folder.0.join("data")}));
    w
}

fn refused(r: Result<Value, Fault>, code: &str) -> Fault {
    let e = r.expect_err(code);
    assert_eq!(e.code, code, "{}", e.text);
    e
}

/// A book of goods in a file; the file, the book, its sheet and its columns.
fn goods(w: &Window, folder: &Path) -> (PathBuf, Value, Value, Vec<Value>) {
    let book = w.ask("book.new", json!({}));
    let sheet = w.change(&book, json!({"what": "add_sheet", "name": "Goods"}))[0].clone();
    let mut columns = vec![];
    for (name, kind) in [("Good", "text"), ("Price", "number")] {
        let c = json!({"what": "add_column", "sheet": sheet, "name": name, "kind": kind});
        columns.push(w.change(&book, c)[0].clone());
    }
    for (good, price) in [("Bolt", "25"), ("Nut", "10.5"), ("Screw", "7")] {
        row(w, &book, &sheet, &columns, good, price);
    }
    let path = folder.join("goods.ncwb");
    w.ask("book.save", json!({"book": book, "path": path}));
    (path, book, sheet, columns)
}

fn row(w: &Window, book: &Value, sheet: &Value, columns: &[Value], good: &str, price: &str) -> Value {
    let mut r = json!({});
    r[columns[0].as_str().unwrap()] = json!(good);
    r[columns[1].as_str().unwrap()] = json!(price);
    w.change(book, json!({"what": "add_rows", "sheet": sheet, "rows": [r]}))[0].clone()
}

/// The ids of a sheet's rows, by their first column.
fn ids(w: &Window, book: &Value, sheet: &Value) -> std::collections::HashMap<String, Value> {
    let v = w.ask("view.open", json!({"book": book, "sheet": sheet}));
    let q = json!({"book": book, "view": v["view"], "from": 0, "count": 1000, "language": "en"});
    let r = w.ask("view.rows", q);
    let rows = r.as_array().or(r["rows"].as_array()).unwrap().clone();
    rows.iter().map(|r| (r[1].as_str().unwrap_or("").to_string(), r[0].clone())).collect()
}

fn another_workbook(w: &Window, folder: &Folder) {
    let (path, there, far, columns) = goods(w, &folder.0);
    let before = std::fs::read(&path).unwrap();
    let book = w.ask("book.new", json!({}));
    let place = json!({"kind": "book", "path": path, "sheet": far});
    let sheets = w.ask("sources.look", json!({"from": place}));
    assert_eq!(sheets, json!([{"id": far, "name": "Goods"}]));
    let added = w.ask("sources.add", json!({"book": book, "from": place, "name": "Goods", "every": 60}));
    assert_eq!(added["is"], json!({"new": 3, "changed": 0, "gone": 0, "unfit": 0}));
    let sheet = added["sheet"].clone();
    assert_eq!(w.rows(&book, &sheet), [["Bolt", "25"], ["Nut", "10.5"], ["Screw", "7"]]);
    let d = w.sheet(&book, &sheet);
    assert_eq!(
        (d["link"]["from"]["kind"].as_str(), d["link"]["every"].as_u64()),
        (Some("book"), Some(60)),
        "{d}"
    );

    // It is only read: neither cells nor rows, rules or formulas.
    let mine: Vec<Value> = d["columns"].as_array().unwrap().iter().map(|c| c["id"].clone()).collect();
    let nut = ids(w, &book, &sheet)["Nut"].clone();
    for c in [
        json!({"what": "set_cells", "sheet": sheet, "cells": [{"row": nut, "column": mine[1], "value": "1"}]}),
        json!({"what": "add_rows", "sheet": sheet, "rows": [{}]}),
        json!({"what": "delete_rows", "sheet": sheet, "rows": [nut]}),
        json!({"what": "set_rules", "column": mine[0], "rules": {"required": true}}),
        json!({"what": "set_formula", "column": mine[1], "text": "=1", "language": "en"}),
    ] {
        refused(w.try_ask("book.change", json!({"book": book, "change": c})), "from_source");
    }

    // A column of one's own beside it, and a computed one.
    let c = json!({"what": "add_column", "sheet": sheet, "name": "Note", "kind": "text"});
    let note = w.change(&book, c)[0].clone();
    let c = json!({"what": "add_column", "sheet": sheet, "name": "Double", "kind": "number"});
    let double = w.change(&book, c)[0].clone();
    w.change(&book, json!({"what": "set_formula", "column": double, "text": "=[Price]*2", "language": "en"}));
    w.change(&book, json!({"what": "set_cells", "sheet": sheet, "cells": [{"row": nut, "column": note, "value": "mine"}]}));
    assert_eq!(w.rows(&book, &sheet)[1], ["Nut", "10.5", "mine", "21"]);

    // Nothing changed there: nothing is read, only the moment is kept.
    let again = w.ask("sources.renew", json!({"book": book, "sheet": sheet}));
    assert_eq!(again["is"], Value::Null);
    assert_eq!(std::fs::read(&path).unwrap(), before, "the file is as it was");

    // Another price, a row gone, a row new.
    let far_ids = ids(w, &there, &far);
    let c = json!({"row": far_ids["Nut"], "column": columns[1], "value": "11"});
    w.change(&there, json!({"what": "set_cells", "sheet": far, "cells": [c]}));
    w.change(&there, json!({"what": "delete_rows", "sheet": far, "rows": [far_ids["Bolt"]]}));
    row(w, &there, &far, &columns, "Washer", "3");
    w.ask("book.save", json!({"book": there}));
    let is = w.ask("sources.renew", json!({"book": book, "sheet": sheet}));
    assert_eq!(is["is"], json!({"new": 1, "changed": 1, "gone": 1, "unfit": 0}));
    let now =
        vec![vec!["Nut", "11", "mine", "22"], vec!["Screw", "7", "-", "14"], vec!["Washer", "3", "-", "6"]];
    assert_eq!(w.rows(&book, &sheet), now);

    // One undo takes the reading back, with the row that went; and again.
    w.ask("book.undo", json!({"book": book}));
    assert_eq!(w.rows(&book, &sheet)[0][0], "Bolt");
    w.ask("book.redo", json!({"book": book}));
    assert_eq!(w.rows(&book, &sheet), now);

    // The file is gone: the last copy stays, all goes on.
    let away = folder.0.join("away.ncwb");
    std::fs::rename(&path, &away).unwrap();
    refused(w.try_ask("sources.renew", json!({"book": book, "sheet": sheet})), "no_file");
    assert_eq!(w.rows(&book, &sheet), now);
    // It is found elsewhere, once somebody says so.
    let to = json!({"kind": "book", "path": away, "sheet": far});
    let q = json!({"book": book, "sheet": sheet, "from": to});
    refused(w.try_ask("sources.renew", q.clone()), "not_agreed");
    let mut q = q;
    q["agree"] = json!(true);
    assert_eq!(w.ask("sources.renew", q)["is"]["changed"], 0);

    // Saved, and opened by somebody else: nothing is read before they say so.
    let mine = folder.0.join("mine.ncwb");
    w.ask("book.save", json!({"book": book, "path": mine}));
    w.ask("book.close", json!({"book": book, "lose": true}));
    w.ask("desk.at", json!({"folder": folder.0.join("another's data")}));
    let book = w.ask("book.open", json!({"path": mine}));
    assert_eq!(w.rows(&book, &sheet), now);
    refused(w.try_ask("sources.renew", json!({"book": book, "sheet": sheet})), "not_agreed");
    w.ask("sources.renew", json!({"book": book, "sheet": sheet, "agree": true}));
    w.ask("sources.renew", json!({"book": book, "sheet": sheet}));

    // Let go, it is a sheet like any other.
    w.ask("sources.unlink", json!({"book": book, "sheet": sheet}));
    refused(w.try_ask("sources.renew", json!({"book": book, "sheet": sheet})), "no_link");
    w.change(&book, json!({"what": "add_rows", "sheet": sheet, "rows": [{}]}));

    // A sealed file asks for its password.
    w.ask("book.password", json!({"book": there, "password": "secret"}));
    let sealed = folder.0.join("sealed.ncwb");
    w.ask("book.save", json!({"book": there, "path": sealed}));
    let place = json!({"kind": "book", "path": sealed, "sheet": far});
    refused(w.try_ask("sources.look", json!({"from": place})), "needs_password");
    refused(w.try_ask("sources.look", json!({"from": place, "password": "no"})), "wrong_password");
    w.ask("sources.look", json!({"from": place, "password": "secret"}));
    // For as long as the program runs it is not asked again.
    let q = json!({"book": book, "from": place, "name": "Goods"});
    assert_eq!(w.ask("sources.add", q)["is"]["new"], 3);
}

/// The same on any database, by what runs its statements.
fn a_database(w: &Window, place: Value, sql: &mut dyn FnMut(&str)) {
    for s in [
        "CREATE TABLE good (id integer PRIMARY KEY, name text NOT NULL, price numeric(10,2), weight double precision, \
         since date, sold boolean, seen timestamp, at timestamptz, picture bytea)",
        "INSERT INTO good VALUES \
         (1, 'Bolt', 25, 1e21, '2026-12-31', true, '2026-12-31 14:05:09.75', '2026-07-01 12:00:00+00', '\\x00'), \
         (2, 'Ő \"nut\"', -10.50, 0.1, NULL, false, NULL, NULL, NULL)",
        "CREATE TABLE line (of integer, n integer, note text, PRIMARY KEY (of, n))",
        "INSERT INTO line VALUES (1, 1, 'a'), (1, 2, 'a'), (2, 1, 'b')",
        "CREATE TABLE loose (word text)",
        "INSERT INTO loose VALUES ('same'), ('same'), ('other')",
        "CREATE VIEW cheap AS SELECT name FROM good WHERE price < 0",
        "CREATE SCHEMA \"Other one\"",
        "CREATE TABLE \"Other one\".\"Odd \"\"name\" (\"Its \"\"column\" text)",
        "INSERT INTO \"Other one\".\"Odd \"\"name\" VALUES ('there')",
    ] {
        sql(s);
    }
    let all = w.ask("sources.look", json!({"from": place}));
    let names: Vec<(String, String)> = (all.as_array().unwrap().iter())
        .map(|t| (t["schema"].as_str().unwrap().into(), t["name"].as_str().unwrap().into()))
        .collect();
    let find = |name: &str| {
        let is = |n: &&(String, String)| n.1 == name;
        let (schema, table) = names.iter().find(is).unwrap_or_else(|| panic!("{name} of {names:?}"));
        let mut p = place.clone();
        (p["schema"], p["table"]) = (json!(schema), json!(table));
        p
    };
    let book = w.ask("book.new", json!({}));
    let add = |name: &str| w.ask("sources.add", json!({"book": book, "from": find(name), "name": name}));
    let good = add("good");
    assert_eq!(good["left_out"], json!(["picture"]));
    let sheet = &good["sheet"];
    let d = w.sheet(&book, sheet);
    let kinds: Vec<&str> =
        d["columns"].as_array().unwrap().iter().map(|c| c["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["number", "text", "number", "number", "date", "truth", "moment", "moment"]);
    let rows = w.rows(&book, sheet);
    assert_eq!(
        rows[0][..6],
        ["1", "Bolt", "25", "1000000000000000000000", "2026-12-31", "yes"].map(String::from)
    );
    assert!(rows[0][6].starts_with("2026-12-31 14:05"), "{rows:?}");
    assert_eq!(rows[1][..5], ["2", "Ő \"nut\"", "-10.5", "0.1", "-"].map(String::from));
    for (name, n) in [("line", 3), ("loose", 3), ("cheap", 1), ("Odd \"name", 1)] {
        assert_eq!(add(name)["is"]["new"], n, "{name}");
    }

    // What is beside a row stays with it, whatever comes before it.
    let c = json!({"what": "add_column", "sheet": sheet, "name": "Mine", "kind": "text"});
    let mine = w.change(&book, c)[0].clone();
    let nut = ids(w, &book, sheet)["2"].clone();
    let c = json!({"row": nut, "column": mine, "value": "mine"});
    w.change(&book, json!({"what": "set_cells", "sheet": sheet, "cells": [c]}));
    sql("INSERT INTO good (id, name) VALUES (0, 'First')");
    sql("UPDATE good SET name = 'Nut', price = 11 WHERE id = 2");
    sql("DELETE FROM good WHERE id = 1");
    let renew = || w.try_ask("sources.renew", json!({"book": book, "sheet": sheet}));
    assert_eq!(renew().unwrap()["is"], json!({"new": 1, "changed": 1, "gone": 1, "unfit": 0}));
    let rows = w.rows(&book, sheet);
    let nut = rows.iter().find(|r| r[0] == "2").unwrap();
    assert_eq!((&nut[1][..], &nut[2][..], nut.last().unwrap().as_str()), ("Nut", "11", "mine"));
    assert_eq!(renew().unwrap()["is"], json!({"new": 0, "changed": 0, "gone": 0, "unfit": 0}));

    // Another column, and one gone: what came of it before stays.
    sql("ALTER TABLE good ADD COLUMN color text");
    sql("ALTER TABLE good DROP COLUMN sold");
    renew().unwrap();
    let names: Vec<Value> =
        w.sheet(&book, sheet)["columns"].as_array().unwrap().iter().map(|c| c["name"].clone()).collect();
    assert!(names.contains(&json!("color")) && names.contains(&json!("sold")), "{names:?}");
    sql("DROP VIEW cheap");
    sql("DROP TABLE good");
    refused(renew(), "no_table");
    assert_eq!(w.rows(&book, sheet).len(), 2, "the last copy");
}

fn on_nucleus(w: &Window) {
    let db = Database::open(MEMORY, "").unwrap();
    let kv = db.kv().unwrap();
    let auth = nucleus_server::Password { user: "reader".into(), password: "open".into() };
    let config = nucleus_server::Config { auth: Arc::new(auth), ..Default::default() };
    let config = Arc::new(config.with_registry(nucleus_embedded::registry()));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        static NEXT: AtomicU32 = AtomicU32::new(1000);
        for s in listener.incoming().flatten() {
            let (kv, config) = (Arc::clone(&kv), Arc::clone(&config));
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            nucleus_platform_thread(move || drop(nucleus_server::handle_native(s, kv, &config, id)));
        }
    });
    let mut admin = Client::connect(Config {
        port,
        user: "reader".into(),
        password: Some("open".into()),
        ..Config::default()
    })
    .unwrap();
    let place = json!({"kind": "nucleus", "host": "127.0.0.1", "port": port, "database": "nucleus", "user": "reader"});
    refused(w.try_ask("sources.look", json!({"from": place})), "needs_password");
    refused(w.try_ask("sources.look", json!({"from": place, "password": "no"})), "login_refused");
    w.ask("sources.look", json!({"from": place, "password": "open"}));
    a_database(w, place, &mut |sql| {
        for r in admin.query(sql, &[], Format::Text).unwrap() {
            r.unwrap_or_else(|e| panic!("{sql}: {e:?}"));
        }
    });
}

/// With the stack a session needs.
fn nucleus_platform_thread(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(64 << 20).spawn(f).unwrap();
}

/// PostgreSQL's programs, where there are any.
fn postgres_programs() -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    let mut all: Vec<PathBuf> = std::env::split_paths(&paths).collect();
    if let Ok(dirs) = std::fs::read_dir("/usr/lib/postgresql") {
        all.extend(dirs.flatten().map(|d| d.path().join("bin")));
    }
    all.into_iter().find(|p| p.join("initdb").exists() && p.join("postgres").exists())
}

struct Server(std::process::Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn on_postgres(w: &Window, folder: &Folder) {
    let Some(programs) = postgres_programs() else {
        assert!(std::env::var_os("NEED_POSTGRES").is_none(), "there is no PostgreSQL");
        eprintln!("PostgreSQL is not on this computer: not tried");
        return;
    };
    let (data, secret) = (folder.0.join("pg"), folder.0.join("secret"));
    std::fs::write(&secret, "open").unwrap();
    let made = Command::new(programs.join("initdb"))
        .args(["-U", "reader", "-A", "scram-sha-256", "-E", "UTF8", "--no-sync", "--locale=C", "--pwfile"])
        .arg(&secret)
        .arg("-D")
        .arg(&data)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let server = Command::new(programs.join("postgres"))
        .args(["-p", &port.to_string(), "-c", "listen_addresses=127.0.0.1", "-c", "fsync=off"])
        .args(["-c", "unix_socket_directories=", "-D"])
        .arg(&data)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _server = Server(server);
    let config = nucleus_pg_fdw::Config {
        port,
        user: "reader".into(),
        password: Some("open".into()),
        database: "postgres".into(),
        ..Default::default()
    };
    let mut admin = (0..200)
        .find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(50));
            TcpStream::connect(("127.0.0.1", port)).ok()?;
            nucleus_pg_fdw::Client::connect(&config).ok()
        })
        .expect("PostgreSQL starts");
    admin.execute("SET search_path = public").unwrap();
    let place = json!({"kind": "postgres", "host": "127.0.0.1", "port": port, "database": "postgres", "user": "reader"});
    refused(w.try_ask("sources.look", json!({"from": place})), "needs_password");
    let mut other = place.clone();
    other["database"] = json!("none");
    refused(w.try_ask("sources.look", json!({"from": other, "password": "open"})), "no_database");
    let mut far = place.clone();
    far["tls"] = json!("unverified");
    refused(w.try_ask("sources.look", json!({"from": far, "password": "open"})), "not_secure");
    w.ask("sources.look", json!({"from": place, "password": "open"}));
    a_database(w, place.clone(), &mut |sql| {
        admin.execute(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    });

    // Nothing can be written there, whatever is sent.
    let at: workbook_sources::place::Server = serde_json::from_value(place).unwrap();
    let mut r = workbook_sources::database::postgres(&at, Some("open")).unwrap();
    let e = r.ask("DELETE FROM public.line", &[]).unwrap_err();
    assert!(e.text.contains("read-only"), "{}", e.text);
    drop(r);

    // Out of reach.
    drop(_server);
    let e = w.try_ask(
        "sources.look",
        json!({"from": {"kind": "postgres", "host": "127.0.0.1", "port": port,
        "database": "postgres", "user": "reader"}}),
    );
    refused(e, "unreachable");
}

/// One after another: the folder for data is one for the whole program.
#[test]
fn sheets_from_elsewhere() {
    let folder = Folder::new();
    let w = window(&folder);
    another_workbook(&w, &folder);
    on_nucleus(&w);
    on_postgres(&w, &folder);
}
