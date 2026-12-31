// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A hub and devices to try sync with, and what has to be true at the end.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use nucleus_client::{Client, Config, Value};
use nucleus_embedded::Database;
use workbook_share::merge;

pub const CELLS: [&str; 4] = ["a", "b", "c", "d"];

pub fn open(db: &Database) -> Client {
    Client::over(Box::new(db.connect().unwrap()), Config::default()).unwrap()
}

pub fn run(c: &mut Client, sql: &str) -> Vec<Vec<String>> {
    let rows = c.rows(sql, &[]).unwrap_or_else(|e| panic!("{sql}\n{e}"));
    rows.into_iter()
        .map(|r| {
            r.into_iter()
                .map(|v| match v {
                    Value::Null => "NULL".into(),
                    Value::Text(s) | Value::Json(s) => s,
                    Value::Int(n) => n.to_string(),
                    other => panic!("{sql}: cast {other:?} to text"),
                })
                .collect()
        })
        .collect()
}

pub fn one(c: &mut Client, sql: &str, p: &[Value]) -> Result<String, nucleus_client::Error> {
    match c.rows(sql, p)?.pop().and_then(|mut r| r.pop()) {
        Some(Value::Text(s) | Value::Json(s)) => Ok(s),
        other => panic!("{sql}: {other:?}"),
    }
}

/// Whether it met another transaction and is to be run again.
pub fn again(e: &nucleus_client::Error) -> bool {
    matches!(e, nucleus_client::Error::Server(e) if e.code == "40001")
}

/// Numbers that are the same for the same seed (splitmix64).
pub struct Dice(pub u64);

impl Dice {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    pub fn once_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

/// A sheet, its rule, and a log of what happened to it, kept by a trigger.
/// Stopped anywhere in it, it is run again, and goes on.
pub fn make_hub(h: &mut Client) {
    if run(h, "SELECT name FROM nc_catalog.tables WHERE name = 's'").is_empty() {
        run(h, "BEGIN");
        make_tables(h);
        run(h, "COMMIT");
    }
    for sql in merge::by_cell("s") {
        run(h, &sql);
    }
}

fn make_tables(h: &mut Client) {
    run(h, "CREATE TABLE s (id uuid PRIMARY KEY, a text, b text, c text, d text)");
    run(h, &merge::make_lost());
    run(h, &merge::make_who());
    run(h, &workbook_share::guard::make()[0]);
    run(h, "CREATE TABLE log (n bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, old json, new json)");
    run(
        h,
        "CREATE FUNCTION logged() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
            INSERT INTO log (old, new) VALUES (CASE WHEN TG_OP <> 'INSERT' THEN to_json(OLD) END,
                                               CASE WHEN TG_OP <> 'DELETE' THEN to_json(NEW) END);
            RETURN NULL; END $$",
    );
    run(
        h,
        "CREATE TRIGGER logged AFTER INSERT OR UPDATE OR DELETE ON s FOR EACH ROW EXECUTE FUNCTION logged()",
    );
}

pub fn make_device(d: &mut Client) {
    run(d, "SYNC SHAPE s AS SELECT * FROM s");
    run(d, &format!("SYNC SHAPE {0} AS SELECT * FROM {0}", merge::LOST));
}

/// What a user did: a value no other change has, over one they saw; or a deletion.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Done {
    Wrote { value: String, saw: String },
    Deleted(String),
}

/// A user's next change of what they see, as SQL. It changes nothing if that
/// is no longer there.
pub fn change(
    dice: &mut Dice,
    rows: &[Vec<String>],
    fresh: &mut impl FnMut() -> String,
) -> (String, Vec<Done>) {
    if rows.is_empty() || dice.once_in(8) {
        let value = fresh();
        let sql = format!("INSERT INTO s (id, a) VALUES (uuidv7(), '{value}')");
        return (sql, vec![Done::Wrote { value, saw: "NULL".into() }]);
    }
    // Few rows are favoured, so that people meet.
    let row = &rows[dice.below(rows.len().min(3))];
    if dice.once_in(15) {
        return (format!("DELETE FROM s WHERE id = '{}'", row[0]), vec![Done::Deleted(row[0].clone())]);
    }
    let first = dice.below(4);
    let mut cells = vec![first];
    if dice.once_in(2) {
        cells.push((first + 1 + dice.below(3)) % 4);
    }
    let (mut set, mut seen, mut done) = (vec![], format!("id = '{}'", row[0]), vec![]);
    for c in cells {
        let (name, value, saw) = (CELLS[c], fresh(), row[c + 1].clone());
        set.push(format!("{name} = '{value}'"));
        seen +=
            &if saw == "NULL" { format!(" AND {name} IS NULL") } else { format!(" AND {name} = '{saw}'") };
        done.push(Done::Wrote { value, saw });
    }
    (format!("UPDATE s SET {} WHERE {seen}", set.join(", ")), done)
}

/// The sheet as one sees it: the id and the cells.
pub fn rows(c: &mut Client) -> Vec<Vec<String>> {
    run(c, "SELECT id::text, a, b, c, d FROM s ORDER BY id")
}

/// Everything sent and everything received, by everyone.
pub fn settle(hub: &Database, devices: &mut [Client]) {
    for _ in 0..2 {
        for d in devices.iter_mut() {
            assert!(nucleus_client::sync::settle(d, &mut open(hub), 50).unwrap(), "still something to send");
        }
    }
}

/// Every device holds what the hub does, and each change is in it once and
/// over what its author saw, or noted as second, or refused; `sure` ones must be, `maybe` ones may be.
pub fn check(
    h: &mut Client,
    devices: &mut [Client],
    sure: &[Done],
    maybe: &[Done],
) -> Result<[usize; 3], String> {
    let sheet = "SELECT id::text, a, b, c, d FROM s ORDER BY id";
    let lost = format!("SELECT id::text, row_id::text, col, mine FROM {} ORDER BY id", merge::LOST);
    let (there, second) = (run(h, sheet), run(h, &lost));
    let mut refused = String::new();
    for (i, d) in devices.iter_mut().enumerate() {
        if run(d, sheet) != there {
            return Err(format!("device {i} differs from the hub"));
        }
        if run(d, &lost) != second {
            return Err(format!("device {i} does not know all that came second"));
        }
        for r in run(d, "SELECT op, key, coalesce(after, 'null'::json) FROM nc_sync_refused") {
            refused += &r.join(" ");
        }
    }
    let mut taken = BTreeMap::<String, Vec<String>>::new();
    for c in CELLS {
        for r in run(
            h,
            &format!(
                "SELECT new ->> '{c}', old ->> '{c}' FROM log WHERE new ->> '{c}' IS DISTINCT FROM old ->> '{c}' AND new IS NOT NULL"
            ),
        ) {
            taken.entry(r[0].clone()).or_default().push(r[1].clone());
        }
    }
    let mut noted = BTreeMap::<&str, usize>::new();
    for r in &second {
        *noted.entry(&*r[3]).or_default() += 1;
    }
    let left: BTreeSet<&str> = there.iter().map(|r| &*r[0]).collect();
    let mut count = [0; 3];
    for (w, must) in sure.iter().map(|w| (w, true)).chain(maybe.iter().map(|w| (w, false))) {
        match w {
            Done::Wrote { value: v, saw } => {
                let (t, n) = (taken.get(v).map_or(0, Vec::len), noted.get(&**v).copied().unwrap_or(0));
                let no = refused.contains(&format!("\"{v}\""));
                if t + n > 1 {
                    return Err(format!("{v}: written {t} times, noted as second {n} times"));
                }
                if let Some(over) = taken.get(v).and_then(|o| o.iter().find(|o| *o != saw)) {
                    return Err(format!("{v} went over {over}, but its author saw {saw}"));
                }
                if must && t + n == 0 && !no {
                    return Err(format!("{v} is lost without a word"));
                }
                count[if t == 1 {
                    0
                } else if n == 1 {
                    1
                } else {
                    2
                }] += 1;
            }
            Done::Deleted(id) => {
                if must && left.contains(&**id) && !refused.contains(id.as_str()) {
                    return Err(format!("the deletion of {id} is lost without a word"));
                }
            }
        }
    }
    Ok(count)
}
