// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What each role may do, tried past the program: a device can send what it
//! likes, and the hub refuses what is not its user's to do (`PLAN.md` §10).

use std::time::Duration;

use nucleus_client::{Client, Error, Value};
use workbook_book::{Change, Id, Kind, Rules, Set, Workbook};
use workbook_hub::{Host, Role};
use workbook_share::reach::{Device, Way, join};

const SILENCE: Duration = Duration::from_secs(5);

fn come(host: &Host, book: Id, role: Role) -> (Id, Way) {
    let who = host.add(book, role.name(), role).unwrap();
    let link = host.invite(book, who, &[]).unwrap();
    (who, join(&link, &Device::new().unwrap(), role.name(), "laptop").unwrap().0)
}

/// Whether it is let through; what is refused has to be for want of rights.
fn may(c: &mut Client, sql: &str) -> bool {
    match c.rows(sql, &[]) {
        Ok(_) => true,
        Err(Error::Server(e)) if e.code == "42501" => false,
        Err(e) => panic!("{sql}: {e}"),
    }
}

fn texts(c: &mut Client, sql: &str) -> Vec<Vec<String>> {
    let text = |v| match v {
        Value::Null => "-".into(),
        Value::Text(s) | Value::Json(s) => s,
        other => panic!("{sql}: {other:?}"),
    };
    let rows = c.rows(sql, &[]).unwrap_or_else(|e| panic!("{sql}: {e}"));
    rows.into_iter().map(|r| r.into_iter().map(text).collect()).collect()
}

#[test]
fn the_hub_refuses_what_a_role_may_not_do() {
    let root = std::env::temp_dir().join(format!("workbook-roles-{}", Id::new()));
    let host = Host::at(&root).unwrap();
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let mut b = Workbook::in_memory().unwrap();
    let sheet = b.change(&Change::AddSheet { name: "Goods".into(), before: None }).unwrap()[0];
    let add = Change::AddColumn {
        sheet,
        name: "A".into(),
        kind: Kind::Text,
        rules: Rules::default(),
        before: None,
    };
    let column = b.change(&add).unwrap()[0];
    let rows = Change::AddRows { sheet, rows: vec![Default::default(); 2], before: None };
    let row = b.change(&rows).unwrap()[0];
    b.change(&Change::SetCells { sheet, cells: vec![Set { row, column, value: Some("first".into()) }] })
        .unwrap();
    let (book, _) = host.take_in(b.engine().database(), "Goods", "Anna").unwrap();
    let table = format!("s_{}", sheet.plain());
    let all = [Role::Owner, Role::Editor, Role::Contributor, Role::Reader];
    let ways: Vec<(Id, Way)> = all.iter().map(|r| come(&host, book, *r)).collect();
    let mut field = String::new();

    for (role, (_, way)) in all.iter().zip(&ways) {
        let c = &mut way.connect(SILENCE).unwrap();
        let writes = matches!(role, Role::Owner | Role::Editor);
        let adds = writes || *role == Role::Contributor;
        field = texts(c, "SELECT field FROM wb_column")[0][0].clone();
        let new = Id::new();
        // Whoever is let in may read all of it.
        assert!(may(c, &format!("SELECT * FROM {table}")), "{role:?}");
        for (sql, expected) in [
            (format!("INSERT INTO {table} (id, place, {field}) VALUES ('{new}', 9, 'new')"), adds),
            (format!("UPDATE {table} SET {field} = '{}' WHERE id = '{row}'", role.name()), writes),
            (format!("DELETE FROM {table} WHERE id = '{new}'"), writes),
            ("UPDATE wb_sheet SET place = place".into(), writes),
            ("DELETE FROM wb_style".into(), writes),
            // Nobody's from afar, an owner's neither.
            ("SELECT * FROM wb_log".into(), false),
            ("INSERT INTO wb_log (what, of, cells) VALUES ('insert', 'x', '{}')".into(), false),
            ("DELETE FROM wb_log".into(), false),
            ("SELECT * FROM wb_user".into(), false),
            ("SELECT * FROM wb_device".into(), false),
            ("SELECT * FROM wb_invite".into(), false),
            ("UPDATE wb_who SET role = 'owner'".into(), false),
            (format!("INSERT INTO wb_lost (author, sheet, row_id, col, whole) VALUES ('x', 'x', '{row}', 'x', '')"), false),
            ("UPDATE wb_state SET id = id".into(), false),
            (format!("GRANT wb_owner TO {}", way.device), false),
            ("CREATE ROLE another LOGIN".into(), false),
            (format!("DROP TABLE {table}"), false),
            (format!("ALTER TABLE {table} DISABLE TRIGGER ALL"), false),
            ("CREATE TABLE of_mine (id uuid PRIMARY KEY)".into(), false),
            // These run in transactions of their own.
            (format!("ALTER TABLE {table} SET (sync_conflict = 'last_writer_wins')"), false),
            (format!("ALTER TABLE {table} SET (engine = 'lsm')"), false),
            (format!("ALTER TABLE {table} SET STORAGE COLUMN"), false),
            (format!("ALTER TABLE {table} ALTER COLUMN {field} TYPE varchar CONCURRENTLY"), false),
            (format!("CREATE INDEX CONCURRENTLY of_mine ON {table} ({field})"), false),
            (format!("CREATE UNIQUE INDEX CONCURRENTLY only_mine ON {table} ({field})"), false),
            (format!("VACUUM {table}"), false),
            ("CREATE OR REPLACE FUNCTION wb_typed(k text, o json, n json) RETURNS boolean LANGUAGE sql AS 'SELECT false'".into(), false),
        ] {
            assert_eq!(may(c, &sql), expected, "{role:?}: {sql}");
        }
        let asked = |what| way.manage(&serde_json::json!({"do": what}));
        assert_eq!(asked("people").is_ok(), *role == Role::Owner);
        assert_eq!(asked("log").is_ok(), writes);
        if *role != Role::Owner {
            assert_eq!(asked("end").unwrap_err().code, "not_owner");
        }
    }

    // Another role holds at once, in a session that was there before.
    let (editor, way) = &ways[1];
    let mut c = way.connect(SILENCE).unwrap();
    let write = format!("UPDATE {table} SET {field} = 'again' WHERE id = '{row}'");
    host.set_role(book, *editor, Role::Reader).unwrap();
    assert!(!may(&mut c, &write));
    assert_eq!(
        texts(&mut c, &format!("SELECT role FROM wb_who WHERE device = '{}'", way.device)),
        [["reader"]]
    );
    host.set_role(book, *editor, Role::Editor).unwrap();
    assert!(may(&mut c, &write));

    // What is locked stays, though its rights would do.
    let lock = |at: String, on: bool| {
        format!(
            "INSERT INTO wb_style (at, sheet, locked) VALUES ('{at}', '{sheet}', '{on}') ON CONFLICT (at) DO UPDATE SET locked = excluded.locked"
        )
    };
    let locked = |c: &mut Client, sql: &str| match c.rows(sql, &[]) {
        Ok(_) => false,
        Err(Error::Server(e)) if e.code == "WB001" => true,
        Err(e) => panic!("{sql}: {e}"),
    };
    texts(&mut c, &lock(format!("s{}", sheet.plain()), true));
    let write = format!("UPDATE {table} SET {field} = 'more' WHERE id = '{row}'");
    let delete = format!("DELETE FROM {table} WHERE id = '{row}'");
    assert!(locked(&mut c, &write) && locked(&mut c, &delete));
    assert!(!locked(&mut c, &format!("UPDATE {table} SET place = 77 WHERE id = '{row}'")));
    texts(&mut c, &lock(format!("x{}{}", row.plain(), column.plain()), false));
    assert!(!locked(&mut c, &write));
    texts(&mut c, &lock(format!("x{}{}", row.plain(), column.plain()), true));
    texts(&mut c, &lock(format!("s{}", sheet.plain()), false));
    let write = format!("UPDATE {table} SET {field} = 'too late' WHERE id = '{row}'");
    assert!(locked(&mut c, &write) && locked(&mut c, &delete));

    // Who did it is what the hub knows, not what a device says.
    let log = ways[0].1.manage(&serde_json::json!({"do": "log", "row": row, "field": field})).unwrap();
    let who: Vec<_> = log.as_array().unwrap().iter().map(|e| e["who"].as_str().unwrap()).collect();
    assert_eq!(who, ["editor", "editor", "editor", "owner"], "{log}");
    assert_eq!(log[0]["cells"][&field], serde_json::json!(["again", "more"]));

    // The last owner stays one.
    // The one who made it has no device, so nobody could take over.
    let owner = ways[0].0;
    assert_eq!(host.drop_person(book, owner).unwrap_err().code, "last_owner");
    assert_eq!(host.set_role(book, owner, Role::Editor).unwrap_err().code, "last_owner");
    host.set_role(book, ways[1].0, Role::Owner).unwrap();
    host.drop_person(book, owner).unwrap();
    drop(c);
    host.close();
    let _ = std::fs::remove_dir_all(&root);
}
