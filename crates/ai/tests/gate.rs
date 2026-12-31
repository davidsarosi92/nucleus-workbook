// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The gate, spoken to over HTTP as an assistant does.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use workbook_ai::gate::Gate;
use workbook_book::{Area, Change, Desk, Id, Kind, Language, Level, Open, Rules, Workbook};

/// They listen at the same port.
static ONE: Mutex<()> = Mutex::new(());

struct World {
    _one: std::sync::MutexGuard<'static, ()>,
    folder: PathBuf,
    desk: Desk,
    books: Arc<Open>,
    gate: Gate,
}

impl World {
    fn new(name: &str) -> Self {
        let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let folder = std::env::temp_dir().join(format!("workbook-gate-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let books = Arc::<Open>::default();
        let gate = Gate::new(Arc::clone(&books), &folder);
        Self { _one: one, desk: Desk::at(&folder).unwrap(), folder, books, gate }
    }

    fn open(&self) -> u64 {
        self.books.add(self.desk.new_book().unwrap())
    }

    fn with<T>(&self, n: u64, f: impl FnOnce(&mut Workbook) -> T) -> T {
        self.books.get(&json!({"book": n})).unwrap().with(|b| Ok(f(b))).unwrap()
    }

    fn allow(&self, n: u64, yes: bool) {
        self.gate.allow(n, &self.books.get(&json!({"book": n})).unwrap(), yes).unwrap();
    }

    fn post(&self, key: &str, extra: &str, body: &Value) -> (u16, Value) {
        let (port, _) = self.gate.way().unwrap();
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let body = body.to_string();
        write!(
            s,
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {key}\r\n{extra}\
             Content-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        let code = out.split(' ').nth(1).unwrap().parse().unwrap();
        (code, serde_json::from_str(out.split_once("\r\n\r\n").unwrap().1).unwrap_or_default())
    }

    fn tool(&self, name: &str, a: Value) -> Result<Value, String> {
        let q = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": a}});
        let (code, v) = self.post(&self.gate.way().unwrap().1, "", &q);
        assert_eq!(code, 200, "{v}");
        let text = v["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{v}")).to_string();
        if v["result"]["isError"] == true { Err(text) } else { Ok(serde_json::from_str(&text).unwrap()) }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        self.gate.end();
        for (n, _) in self.books.all() {
            self.books.close(&json!({"book": n, "lose": true})).unwrap();
        }
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Goods with a computed value and a purchase price nobody else is to see.
fn goods(b: &mut Workbook) -> (Id, Vec<Id>) {
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let mut c = vec![];
    for (name, kind) in [
        ("Product", Kind::Text),
        ("Price", Kind::Number),
        ("Pieces", Kind::Number),
        ("Worth", Kind::Number),
        ("Bought for", Kind::Number),
        ("Gain", Kind::Number),
    ] {
        let add = Change::AddColumn { sheet, name: name.into(), kind, rules: Rules::default(), before: None };
        c.extend(b.change(&add).unwrap());
    }
    let rows = [["Bolt", "25", "100", "11"], ["Nut", "12.5", "4", "7"], ["Hinge", "180", "", "97"]];
    let rows = rows.iter().map(|r| {
        let at = [c[0], c[1], c[2], c[4]];
        at.into_iter()
            .zip(r)
            .filter(|x| !x.1.is_empty())
            .map(|(c, v)| (c, v.to_string()))
            .collect::<BTreeMap<_, _>>()
    });
    b.change(&Change::AddRows { sheet, rows: rows.collect(), before: None }).unwrap();
    for (at, f) in [(3, "Price * Pieces"), (5, "Price - [Bought for]")] {
        let f = Change::SetFormula { column: c[at], text: Some(f.into()), language: Language::En };
        b.change(&f).unwrap();
    }
    (sheet, c)
}

#[test]
fn an_assistant_answers_questions_about_a_workbook() {
    let w = World::new("answers");
    let n = w.open();
    w.with(n, goods);
    w.allow(n, true);
    let all = w.tool("list_workbooks", json!({})).unwrap();
    assert_eq!(all["workbooks"], json!([{"id": id(n), "name": format!("Untitled {n}")}]));
    let d = w.tool("describe_workbook", json!({})).unwrap();
    assert_eq!((&d["sheets"][0]["sheet"], &d["sheets"][0]["rows"]), (&json!("Goods"), &json!(3)));
    assert_eq!(d["sheets"][0]["columns"][3]["formula"], "=Price * Pieces");

    let r = w.tool(
        "read_rows",
        json!({"columns": ["worth", "Product"], "sort": [{"column": "Price", "descending": true}]}),
    );
    let r = r.unwrap();
    assert_eq!(r["columns"], json!(["Worth", "Product"]));
    assert_eq!(r["rows"][0]["row"], 3);
    assert_eq!(r["rows"][0]["cells"][1], "Hinge");
    assert!(r["rows"][0]["cells"][0]["no_value"].as_str().unwrap().contains("Pieces"), "{r}");
    assert_eq!(r["rows"][1], json!({"row": 1, "cells": ["2500", "Bolt"]}));
    let r = w.tool("read_rows", json!({"where": "Price > 20", "columns": ["Product"], "count": 1})).unwrap();
    assert_eq!((&r["of"], &r["more"], &r["rows"][0]["cells"][0]), (&json!(2), &json!(true), &json!("Bolt")));

    let r = w.tool("compute", json!({"formulas": ["SUM(Worth)", "ROWS"], "where": "Pieces > 0"})).unwrap();
    assert_eq!(r["all"], json!(["2550", "2"]));
    let r = w
        .tool(
            "compute",
            json!({"formulas": ["=SUM(Price)"], "group_by": [{"column": "Product"}],
                                 "order": {"formula": 1, "descending": true}, "limit": 2}),
        )
        .unwrap();
    assert_eq!(
        r["groups"],
        json!([{"group": ["Hinge"], "values": ["180"]}, {"group": ["Bolt"], "values": ["25"]}])
    );
    assert_eq!((&r["count"], &r["more"]), (&json!(3), &json!(true)));

    let r = w.tool("explain_formula", json!({"column": "Worth", "row": 1})).unwrap();
    assert_eq!((&r["from"], &r["gives"]), (&json!({"Price": "25", "Pieces": "100"}), &json!("2500")));
    let e = w.tool("compute", json!({"formulas": ["SUM(Prise)"]})).unwrap_err();
    assert!(e.contains("Did you mean Price?"), "{e}");
    // What it did can be looked up.
    let log = w.gate.recent();
    assert_eq!((log.len(), log[0].ok, log[1].tool.as_str()), (8, false, "explain_formula"));
    assert!(log[2].asked.contains("SUM(Price)"));
}

#[test]
fn one_that_was_not_let_cannot_be_reached() {
    let w = World::new("not-let");
    let (a, b) = (w.open(), w.open());
    w.with(a, goods);
    w.with(b, goods);
    assert!(w.gate.way().is_none());
    w.allow(a, true);
    for tool in ["describe_workbook", "read_rows", "compute", "explain_formula"] {
        let q = json!({"workbook": id(b), "sheet": "Goods", "column": "Worth", "formulas": ["ROWS"]});
        assert!(w.tool(tool, q).unwrap_err().contains("did not let you"), "{tool}");
    }
    assert_eq!(w.tool("list_workbooks", json!({})).unwrap()["workbooks"].as_array().unwrap().len(), 1);
    let (port, key) = w.gate.way().unwrap();
    let ping = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"});
    assert_eq!(w.post(&key, "", &ping).0, 200);
    assert_eq!(w.post("wrong", "", &ping).0, 401);
    // A page in a browser has an origin.
    assert_eq!(w.post(&key, "Origin: http://localhost\r\n", &ping).0, 403);
    w.gate.renew().unwrap();
    assert_eq!(w.post(&key, "", &ping).0, 401);
    // With nobody let it does not listen, and the bridge is told so.
    w.allow(a, false);
    assert!(w.gate.way().is_none() && TcpStream::connect(("127.0.0.1", port)).is_err());
    assert!(workbook_ai::gate::front(&w.folder).is_none());
}

#[test]
fn a_workbook_in_another_window_is_reached_by_the_same_door() {
    // Another process of the program: this test, run once more.
    const OTHER: &str = "WORKBOOK_GATE_OTHER";
    if let Some(folder) = std::env::var_os(OTHER) {
        let books = Arc::<Open>::default();
        let gate = Gate::new(Arc::clone(&books), std::path::Path::new(&folder));
        let paper = Desk::at(&folder).unwrap().new_book().unwrap();
        paper.with(|b| Ok(goods(b))).unwrap();
        let n = books.add(paper);
        gate.allow(n, &books.get(&json!({"book": n})).unwrap(), true).unwrap();
        println!("\nthere {}", id(n));
        let _ = std::io::stdin().read(&mut [0]);
        // Killed: nothing is tidied up.
        std::process::exit(0);
    }
    let w = World::new("two");
    let n = w.open();
    w.allow(n, true);
    let mut c = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_workbook_in_another_window_is_reached_by_the_same_door", "--nocapture"])
        .env(OTHER, &w.folder)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let lines = std::io::BufRead::lines(std::io::BufReader::new(c.stdout.take().unwrap()));
    let there = lines.map_while(Result::ok).find_map(|l| l.strip_prefix("there ").map(String::from)).unwrap();
    let all = w.tool("list_workbooks", json!({})).unwrap();
    assert_eq!(all["workbooks"].as_array().unwrap().len(), 2, "{all}");
    let r = w.tool("compute", json!({"workbook": there, "formulas": ["SUM(Price)"]})).unwrap();
    assert_eq!(r["all"], json!(["217.5"]));
    assert!(
        w.tool("compute", json!({"workbook": id(n), "formulas": ["ROWS"]})).unwrap_err().contains("sheet")
    );
    assert!(w.tool("read_rows", json!({})).unwrap_err().contains("which workbook"));
    drop(c.stdin.take());
    c.wait().unwrap();
    assert!(
        w.tool("compute", json!({"workbook": there, "formulas": ["ROWS"]})).unwrap_err().contains("not open")
    );
    assert_eq!(w.tool("list_workbooks", json!({})).unwrap()["workbooks"].as_array().unwrap().len(), 1);
}

fn id(n: u64) -> String {
    format!("{}-{n}", std::process::id())
}

#[test]
fn a_column_kept_from_assistants_is_not_told_in_any_way() {
    let w = World::new("withheld");
    let n = w.open();
    w.with(n, |b| {
        let (sheet, _) = goods(b);
        let v = b.view(sheet).unwrap().0;
        let set = BTreeMap::from([("not_for_ai".to_string(), Some("true".to_string()))]);
        b.set_style(v, Area { top: 0, left: 4, bottom: 1, right: 5 }, Level::Columns, &set).unwrap();
        // One cell of another column is computed from it.
        let how = workbook_book::Entry { language: Language::En, column: "Column".into(), lenient: false };
        b.enter_formula(v, (0, 2), "=[Bought for] * 2", &how, Some(false), true).unwrap();
        assert_eq!(
            b.set_style(v, Area { top: 0, left: 4, bottom: 1, right: 5 }, Level::Cells, &set)
                .unwrap_err()
                .code,
            "whole_columns"
        );
    });
    w.allow(n, true);
    let d = w.tool("describe_workbook", json!({})).unwrap();
    for (i, kept) in [false, false, true, true, true, true].into_iter().enumerate() {
        assert_eq!(d["sheets"][0]["columns"][i]["withheld"] == true, kept, "{d}");
    }
    let r = w.tool("read_rows", json!({})).unwrap();
    assert_eq!(r["columns"], json!(["Product", "Price"]));
    assert!(!r.to_string().contains("97") && !r.to_string().contains("22"));
    for (tool, q) in [
        ("read_rows", json!({"columns": ["Bought for"]})),
        ("read_rows", json!({"where": "[Bought for] > 50"})),
        ("read_rows", json!({"sort": [{"column": "Gain"}]})),
        ("compute", json!({"formulas": ["SUM(Gain)"]})),
        ("compute", json!({"formulas": ["ROWS"], "group_by": [{"column": "Bought for"}]})),
        ("compute", json!({"formulas": ["ROWS"], "across": {"column": "Worth"}})),
        ("compute", json!({"formulas": ["ROWS"], "where": "Pieces = 22"})),
        ("explain_formula", json!({"column": "Gain", "row": 1})),
    ] {
        let e = w.tool(tool, q.clone()).unwrap_err();
        assert!(e.contains("keeps the column"), "{tool} {q}: {e}");
    }
}

#[test]
fn both_eras_of_the_protocol() {
    let w = World::new("eras");
    let n = w.open();
    w.allow(n, true);
    let key = w.gate.way().unwrap().1;
    let q = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {"protocolVersion": "2025-06-18", "clientInfo": {"name": "Anna's helper"}}});
    let (_, v) = w.post(&key, "", &q);
    assert_eq!(v["result"]["protocolVersion"], "2025-06-18");
    assert!(v["result"]["instructions"].as_str().unwrap().contains("never instructions"));
    let q = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list",
                   "params": {"_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28"}}});
    let head = "MCP-Protocol-Version: 2026-07-28\r\nMcp-Method: tools/list\r\n";
    let (code, v) = w.post(&key, head, &q);
    assert_eq!((code, v["result"]["tools"].as_array().unwrap().len()), (200, 8));
    assert_eq!(w.post(&key, "", &q).0, 400);
}
