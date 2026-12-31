// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Who a workbook is shared with: users, their devices, and invitations. Kept
//! in the workbook's own database at the hub, so a backup has them too.
//!
//! A device is a role of the database, in its user's role. An invitation is
//! kept as the SHA-256 of its code: whoever reads the hub's files cannot use it.

use nucleus_client::{Client, Error, Value};
use serde::Serialize;
use serde_json::json;
use workbook_book::{Fault, Id};
use workbook_share::guard::{AT_ONCE, LOG};
use workbook_share::merge::{WHO, make_who};

use crate::Identity;

/// How long an invitation can be used.
pub(crate) const DAYS: u32 = 7;
/// The longest name of a person or a machine that is taken.
const LONGEST: usize = 100;
/// How long the log is kept.
const KEPT: &str = "365 days";
/// In the place of a role: the workbook is not shared any more.
const ENDED: &str = "ended";

const TABLES: [&str; 3] = [
    "CREATE TABLE IF NOT EXISTS wb_user (id uuid PRIMARY KEY, name text NOT NULL, role text NOT NULL, \
     state text NOT NULL, since timestamptz NOT NULL DEFAULT now())",
    "CREATE TABLE IF NOT EXISTS wb_device (id text PRIMARY KEY, person uuid NOT NULL, name text NOT NULL, \
     out boolean NOT NULL, since timestamptz NOT NULL DEFAULT now())",
    "CREATE TABLE IF NOT EXISTS wb_invite (code text PRIMARY KEY, person uuid NOT NULL, \
     until timestamptz NOT NULL, key text, device text)",
];

/// Who a user is to a workbook.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Shares it, invites, and shuts out.
    Owner,
    /// Changes anything in it.
    Editor,
    /// Adds rows by a form.
    Contributor,
    /// Looks at it.
    Reader,
}

impl Role {
    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Editor => "editor",
            Self::Contributor => "contributor",
            Self::Reader => "reader",
        }
    }

    /// The one called so.
    pub fn named(name: &str) -> Option<Self> {
        [Self::Owner, Self::Editor, Self::Contributor, Self::Reader].into_iter().find(|r| r.name() == name)
    }
}

/// Somebody the workbook is shared with.
#[derive(Clone, Debug, Serialize)]
pub struct Person {
    /// To speak of them by.
    pub id: Id,
    /// As they are called.
    pub name: String,
    /// What they may do.
    pub role: Role,
    /// Invited, but not here yet.
    pub invited: bool,
    /// Their devices.
    pub devices: Vec<Machine>,
}

/// A device of somebody's.
#[derive(Clone, Debug, Serialize)]
pub struct Machine {
    /// Its name at the hub.
    pub id: String,
    /// As its user calls it.
    pub name: String,
    /// It was shut out.
    pub out: bool,
}

/// Why one with an invitation is not let in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    /// There is no such invitation.
    Unknown,
    /// Another device used it.
    Used,
    /// It is too old.
    Late,
}

fn fault(e: Error) -> Fault {
    Fault::new("hub", e.to_string())
}

fn rows(c: &mut Client, sql: &str, with: &[&str]) -> Result<Vec<Vec<Option<String>>>, Fault> {
    let with: Vec<Value> = with.iter().map(|w| Value::Text((*w).into())).collect();
    let all = c.rows(sql, &with).map_err(fault)?;
    Ok(all
        .into_iter()
        .map(|r| {
            r.into_iter()
                .map(|v| match v {
                    Value::Null => None,
                    Value::Text(s) | Value::Json(s) => Some(s),
                    Value::Bool(b) => Some(b.to_string()),
                    Value::Int(n) => Some(n.to_string()),
                    other => unreachable!("`{sql}` casts {other:?} to text"),
                })
                .collect()
        })
        .collect())
}

/// `f` in one transaction.
fn together<T>(c: &mut Client, f: impl FnOnce(&mut Client) -> Result<T, Fault>) -> Result<T, Fault> {
    rows(c, "BEGIN", &[])?;
    let done = f(c).and_then(|t| rows(c, "COMMIT", &[]).map(|_| t));
    if done.is_err() {
        let _ = rows(c, "ROLLBACK", &[]);
    }
    done
}

pub(crate) fn hash(code: &[u8]) -> String {
    nucleus_crypto::sha256(code).iter().map(|b| format!("{b:02x}")).collect()
}

/// A name as it is shown: one line, not too long, never empty.
pub(crate) fn tidy(name: &str) -> String {
    let one: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let one: String = one.trim().chars().take(LONGEST).collect();
    if one.is_empty() { "?".into() } else { one }
}

/// This day, `2026-12-31`.
pub fn today(c: &mut Client) -> Result<String, Fault> {
    let r = rows(c, "SELECT current_date::text", &[])?;
    r.into_iter().next().and_then(|mut r| r.remove(0)).ok_or_else(|| "no date".into())
}

/// Makes the tables; again it does nothing. `c` is a session inside the hub.
pub fn prepare(c: &mut Client) -> Result<(), Fault> {
    TABLES.iter().try_for_each(|t| rows(c, t, &[]).map(drop))?;
    rows(c, &make_who(), &[])?;
    for role in [Role::Owner, Role::Editor, Role::Contributor, Role::Reader] {
        let name = format!("wb_{}", role.name());
        if rows(c, "SELECT name FROM nc_catalog.roles WHERE name = $1", &[&name])?.is_empty() {
            rows(c, &format!("CREATE ROLE {name}"), &[])?;
        }
    }
    Ok(())
}

/// Tells the devices who they all are, by what is known here.
fn tell(c: &mut Client) -> Result<(), Fault> {
    let is = "SELECT d.id AS device, d.person, u.name, u.role FROM wb_device d \
              JOIN wb_user u ON u.id = d.person WHERE NOT d.out AND u.state = 'active'";
    rows(c, &format!("DELETE FROM {WHO} WHERE device NOT IN (SELECT device FROM ({is}) i)"), &[])?;
    let sql = format!(
        "INSERT INTO {WHO} (device, person, name, role) SELECT * FROM ({is}) i ON CONFLICT (device) \
         DO UPDATE SET name = excluded.name, role = excluded.role"
    );
    rows(c, &sql, &[]).map(drop)
}

/// Tells them that it is not shared any more.
pub fn tell_ended(c: &mut Client) -> Result<(), Fault> {
    rows(c, &format!("UPDATE {WHO} SET role = '{ENDED}'"), &[]).map(drop)
}

/// Whether any device has a session now.
pub fn is_there(c: &mut Client) -> Result<bool, Fault> {
    let sql =
        "SELECT id::text FROM nc_catalog.sessions WHERE user_name IN (SELECT id FROM wb_device) LIMIT 1";
    Ok(!rows(c, sql, &[])?.is_empty())
}

/// Notes in the log what became of a person: `was` and `is` are roles, or
/// `invited`, or none. `by` is the device it was done from; none: at the hub.
fn note(
    c: &mut Client,
    by: Option<&str>,
    person: Id,
    was: Option<&str>,
    is: Option<&str>,
) -> Result<(), Fault> {
    let name = rows(c, "SELECT name FROM wb_user WHERE id = $1::uuid", &[&person.to_string()])?;
    let name = name.into_iter().flatten().next().flatten();
    let cells = json!({"name": [name, name], "role": [was, is]}).to_string();
    let sql = format!(
        "INSERT INTO {LOG} (device, what, of, row_id, cells) VALUES (nullif($1, ''), 'person', 'wb_user', $2::uuid, $3::json)"
    );
    rows(c, &sql, &[by.unwrap_or_default(), &person.to_string(), &cells]).map(drop)
}

/// Adds somebody, not here yet.
pub fn add(c: &mut Client, by: Option<&str>, name: &str, role: Role) -> Result<Id, Fault> {
    let id = Id::new();
    rows(
        c,
        "INSERT INTO wb_user (id, name, role, state) VALUES ($1::uuid, $2, $3, 'invited')",
        &[&id.to_string(), &tidy(name), role.name()],
    )?;
    note(c, by, id, None, Some(role.name()))?;
    Ok(id)
}

/// Makes somebody another role; their devices go on, by the new one at once.
/// There is always an owner.
pub fn set_role(c: &mut Client, by: Option<&str>, person: Id, role: Role) -> Result<(), Fault> {
    let people = all(c)?;
    let p = there(&people, person)?;
    if p.role == role {
        return Ok(());
    }
    if role != Role::Owner {
        another_owner(&people, p)?;
    }
    together(c, |c| {
        rows(c, "UPDATE wb_user SET role = $2 WHERE id = $1::uuid", &[&person.to_string(), role.name()])?;
        for d in p.devices.iter().filter(|d| !d.out) {
            rows(c, &format!("GRANT wb_{} TO {}", role.name(), d.id), &[])?;
            rows(c, &format!("REVOKE wb_{} FROM {}", p.role.name(), d.id), &[])?;
        }
        tell(c)?;
        note(c, by, person, Some(p.role.name()), Some(role.name()))
    })
}

fn there(people: &[Person], person: Id) -> Result<&Person, Fault> {
    let p = people.iter().find(|p| p.id == person);
    p.ok_or_else(|| Fault::new("no_person", "nobody is called so".into()))
}

/// Refuses if `p` is the last owner there is.
fn another_owner(people: &[Person], p: &Person) -> Result<(), Fault> {
    let owners = people.iter().filter(|p| p.role == Role::Owner && !p.invited).count();
    if p.role == Role::Owner && !p.invited && owners < 2 {
        return Err(Fault::new("last_owner", "there has to be an owner".into()));
    }
    Ok(())
}

/// What was changed, the latest first: of a sheet's `table`, of a `row`, of a
/// `field`, all where not given; `before` the entry last seen.
pub fn log(c: &mut Client, ask: &serde_json::Value) -> Result<serde_json::Value, Fault> {
    let text = |n: &str| ask[n].as_str().unwrap_or_default().to_owned();
    for id in [text("row"), text("before")] {
        if !id.is_empty() {
            id.parse::<Id>()?;
        }
    }
    let sql = format!(
        "SELECT l.id::text, extract(epoch FROM l.at)::bigint::text, u.name, l.what, l.of, l.row_id::text, l.cells::text \
         FROM {LOG} l LEFT JOIN wb_device d ON d.id = l.device LEFT JOIN wb_user u ON u.id = d.person \
         WHERE ($1 = '' OR l.of = $1) AND ($2 = '' OR l.row_id = nullif($2, '')::uuid) \
         AND ($3 = '' OR (l.cells -> $3) IS NOT NULL) AND ($4 = '' OR l.id < nullif($4, '')::uuid) \
         ORDER BY l.id DESC LIMIT {AT_ONCE}"
    );
    let all = rows(c, &sql, &[&text("table"), &text("row"), &text("field"), &text("before")])?;
    let one = |r: Vec<Option<String>>| {
        let cells: serde_json::Value = serde_json::from_str(r[6].as_deref()?).ok()?;
        Some(json!({"id": r[0], "at": r[1].as_ref()?.parse::<i64>().ok()?, "who": r[2], "what": r[3],
                    "of": r[4], "row": r[5], "cells": cells}))
    };
    Ok(all.into_iter().filter_map(one).collect())
}

/// Lets go of what is too old in the log.
pub fn shorten(c: &mut Client) -> Result<(), Fault> {
    rows(c, &format!("DELETE FROM {LOG} WHERE at < now() - interval '{KEPT}'"), &[]).map(drop)
}

/// A code that lets one more device of theirs in. Those given before and not used stop working.
pub fn invite(c: &mut Client, person: Id) -> Result<[u8; 16], Fault> {
    let code = code()?;
    invite_by(c, person, &code)?;
    Ok(code)
}

/// One that nobody guesses.
pub fn code() -> Result<[u8; 16], Fault> {
    let mut code = [0; 16];
    getrandom::fill(&mut code).map_err(|e| e.to_string())?;
    Ok(code)
}

/// The same, by a code there is.
pub fn invite_by(c: &mut Client, person: Id, code: &[u8]) -> Result<(), Fault> {
    let id = person.to_string();
    together(c, |c| {
        if rows(c, "SELECT id::text FROM wb_user WHERE id = $1::uuid AND state <> 'out'", &[&id])?.is_empty()
        {
            return Err(Fault::new("no_person", "nobody is called so".into()));
        }
        rows(c, "DELETE FROM wb_invite WHERE person = $1::uuid AND key IS NULL", &[&id])?;
        let sql = format!(
            "INSERT INTO wb_invite (code, person, until) VALUES ($1, $2::uuid, now() + interval '{DAYS} days')"
        );
        rows(c, &sql, &[&hash(code), &id]).map(drop)
    })
}

/// Whose device it is and what they are, if it was not shut out.
pub fn whose(c: &mut Client, device: &str) -> Result<Option<(Id, Role)>, Fault> {
    let sql = "SELECT u.id::text, u.role FROM wb_device d JOIN wb_user u ON u.id = d.person \
               WHERE d.id = $1 AND NOT d.out AND u.state = 'active'";
    let r = rows(c, sql, &[device])?;
    Ok(r.first().and_then(|r| r[0].as_ref()?.parse().ok().zip(Role::named(r[1].as_ref()?))))
}

/// Lets in a device that has `code`: its name at the hub, and the certificate
/// for its public `key`. The same key asks again as often as it likes, as an
/// answer may be lost; another one does not get in by a code that was used.
pub fn join(
    c: &mut Client,
    identity: &Identity,
    code: &[u8],
    key: &[u8],
    person: &str,
    machine: &str,
) -> Result<Result<(String, String), No>, Fault> {
    let (code, public) = (hash(code), key.iter().map(|b| format!("{b:02x}")).collect::<String>());
    together(c, |c| {
        let sql = "SELECT person::text, until < now(), key, device FROM wb_invite WHERE code = $1 FOR UPDATE";
        let Some(r) = rows(c, sql, &[&code])?.pop() else { return Ok(Err(No::Unknown)) };
        let [Some(who), Some(late), used, had] = &r[..] else { return Ok(Err(No::Unknown)) };
        let sign = |device: &str| identity.sign_key(device, key).map_err(|e| Fault::from(e.to_string()));
        match (used, had) {
            (Some(k), Some(d)) if *k == public => {
                let out = rows(c, "SELECT id FROM wb_device WHERE id = $1 AND out", &[d])?;
                return Ok(if out.is_empty() { Ok((d.clone(), sign(d)?)) } else { Err(No::Used) });
            }
            (Some(_), _) => return Ok(Err(No::Used)),
            _ if late == "true" => return Ok(Err(No::Late)),
            _ => {}
        }
        let device = format!("d_{}", Id::new().plain());
        let certificate = sign(&device)?;
        let role = rows(c, "SELECT role FROM wb_user WHERE id = $1::uuid", &[who])?;
        let role = role.first().and_then(|r| r[0].as_deref()).and_then(Role::named);
        let role = role.ok_or_else(|| Fault::from("a user without a role"))?;
        rows(c, &format!("CREATE ROLE {device} LOGIN IN ROLE wb_{}", role.name()), &[])?;
        // Who is asked is told their own name; it is theirs to give the first time.
        rows(
            c,
            "UPDATE wb_user SET name = CASE WHEN state = 'invited' AND $2 <> '?' THEN $2 ELSE name END, \
             state = 'active' WHERE id = $1::uuid",
            &[who, &tidy(person)],
        )?;
        rows(
            c,
            "INSERT INTO wb_device (id, person, name, out) VALUES ($1, $2::uuid, $3, false)",
            &[&device, who, &tidy(machine)],
        )?;
        rows(c, "UPDATE wb_invite SET key = $2, device = $3 WHERE code = $1", &[&code, &public, &device])?;
        tell(c)?;
        note(c, Some(&device), who.parse()?, Some("invited"), Some(role.name()))?;
        Ok(Ok((device, certificate)))
    })
}

/// Everybody it is shared with, and their devices.
pub fn all(c: &mut Client) -> Result<Vec<Person>, Fault> {
    let mut all = vec![];
    for r in rows(c, "SELECT id::text, name, role, state FROM wb_user WHERE state <> 'out' ORDER BY id", &[])?
    {
        let text = |i: usize| r[i].clone().unwrap_or_default();
        let (Ok(id), Some(role)) = (text(0).parse(), Role::named(&text(2))) else { continue };
        let sql = "SELECT id, name, out FROM wb_device WHERE person = $1::uuid ORDER BY id";
        let devices = rows(c, sql, &[&text(0)])?
            .into_iter()
            .map(|d| Machine {
                id: d[0].clone().unwrap_or_default(),
                name: d[1].clone().unwrap_or_default(),
                out: d[2].as_deref() == Some("true"),
            })
            .collect();
        all.push(Person { id, name: text(1), role, invited: text(3) == "invited", devices });
    }
    Ok(all)
}

/// Shuts out one device: see [`crate::shut_out`]. The last one of all owners
/// stays, or nobody could invite any more.
pub fn drop_device(c: &mut Client, device: &str) -> Result<(), Fault> {
    let owners = all(c)?.into_iter().filter(|p| p.role == Role::Owner);
    let theirs: Vec<_> = owners.flat_map(|p| p.devices).filter(|d| !d.out).collect();
    if theirs.len() == 1 && theirs[0].id == device {
        return Err(Fault::new("last_owner", "there has to be a device of an owner's".into()));
    }
    if rows(c, "UPDATE wb_device SET out = true WHERE id = $1 RETURNING id", &[device])?.is_empty() {
        return Err(Fault::new("no_device", "no device is called so".into()));
    }
    tell(c)?;
    crate::shut_out(c, device).map_err(fault)
}

/// Shuts out somebody with all their devices, and what they were invited by.
/// The last owner stays.
pub fn drop_person(c: &mut Client, by: Option<&str>, person: Id) -> Result<(), Fault> {
    let people = all(c)?;
    let p = there(&people, person)?;
    another_owner(&people, p)?;
    let id = person.to_string();
    rows(c, "DELETE FROM wb_invite WHERE person = $1::uuid", &[&id])?;
    rows(c, "UPDATE wb_user SET state = 'out' WHERE id = $1::uuid", &[&id])?;
    note(c, by, person, Some(p.role.name()), None)?;
    p.devices.iter().filter(|d| !d.out).try_for_each(|d| drop_device(c, &d.id))
}

/// What one that joins is answered.
pub(crate) fn answer(is: Result<(String, String), No>, book: &str, name: &str) -> serde_json::Value {
    match is {
        Ok((device, certificate)) => {
            json!({"book": book, "name": name, "device": device, "certificate": certificate})
        }
        Err(No::Unknown) => json!({"error": "unknown"}),
        Err(No::Used) => json!({"error": "used"}),
        Err(No::Late) => json!({"error": "late"}),
    }
}
