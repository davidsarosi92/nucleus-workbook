// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A library as another program would make it: with a part of its own, and
//! without a change to anything here.

use serde_json::{Value, json};
use workbook_book::Part;
use workbook_ffi::{Registry, Taken};

struct Trial;

impl Part for Trial {
    fn name(&self) -> &'static str {
        "trial"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        r.command("trial.twice", |q| Ok(json!(q["n"].as_i64().ok_or("no `n`")? * 2)))?;
        r.command("trial.fail", |_| panic!("on purpose"))
    }
}

fn parts() -> Result<Registry, Taken> {
    let mut r = Registry::new()?;
    r.add(&Trial)?;
    Ok(r)
}

workbook_ffi::library!(parts);

fn call(request: &str) -> Value {
    let mut len = 0;
    // SAFETY: the request is readable, the length writable; the answer is
    // copied before it is freed, once.
    unsafe {
        let a = workbook_call(request.as_ptr(), request.len(), &mut len);
        let v = serde_json::from_slice(std::slice::from_raw_parts(a, len)).unwrap();
        workbook_free(a, len);
        v
    }
}

#[test]
fn a_part_from_outside_answers_through_c() {
    assert_eq!(call(r#"{"do":"parts"}"#), json!({"ok": ["book", "trial"]}));
    assert_eq!(call(r#"{"do":"trial.twice","n":21}"#), json!({"ok": 42}));
    assert!(call(r#"{"do":"engine.version"}"#)["ok"].is_string());
}

#[test]
fn what_goes_wrong_is_an_answer_too() {
    assert_eq!(call(r#"{"do":"trial.twice"}"#), json!({"error": "no `n`", "code": "failed", "with": {}}));
    assert_eq!(
        call(r#"{"do":"trial.fail"}"#),
        json!({"error": "the core failed (a bug)", "code": "bug", "with": {}})
    );
    assert!(call("not json")["error"].is_string());
}
