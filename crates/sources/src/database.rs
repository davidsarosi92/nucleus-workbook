// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Reading tables of databases. Each time in a transaction that can only
//! read, so that nothing is written there whatever is asked.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use nucleus_client::{Format, Value};
use nucleus_pg_fdw::client::{Error as PgError, Isolation, SslMode};
use nucleus_tls_client::ClientTls;
use serde::Serialize;
use workbook_book::{Drawn, Fault, Kind};

use crate::place::{Server, Tls};

/// Rows a sheet takes from a table.
pub const MOST: usize = 1_000_000;

/// How long a server may take to be reached.
const REACH: Duration = Duration::from_secs(10);

/// How long it may be silent.
const SILENCE: Duration = Duration::from_secs(120);

type Row = Vec<Option<String>>;

/// A table or a view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Table {
    /// Empty where there is none.
    pub schema: String,
    /// Its name.
    pub name: String,
}

/// A connection to a database, for reading.
pub trait Reader {
    /// The rows of one statement, as texts.
    fn ask(&mut self, sql: &str, with: &[&str]) -> Result<Vec<Row>, Fault>;
    /// What gives the schema and name of all that can be read.
    fn tables_sql(&self) -> &'static str;
    /// What gives, for the schema $1 and the table $2, the name, the type and
    /// whether it is in the key, of each column.
    fn columns_sql(&self) -> &'static str;
}

fn unreachable(e: impl std::fmt::Display) -> Fault {
    Fault::new("unreachable", e.to_string())
}

/// What a server said, by its SQLSTATE.
fn said(code: &str, message: &str) -> Fault {
    let ours = match code {
        c if c.starts_with("28") => "login_refused",
        "3D000" => "no_database",
        "42P01" | "3F000" => "no_table",
        "42501" => "no_right",
        _ => "database_said",
    };
    Fault::new(ours, message.to_string()).with("said", message)
}

struct Postgres(nucleus_pg_fdw::Client);

fn of_pg(e: PgError) -> Fault {
    match &e {
        PgError::Server(s) => said(&s.code, &s.message),
        PgError::Auth(_) => Fault::new("login_refused", e.to_string()),
        PgError::Tls(_) => Fault::new("not_secure", e.to_string()),
        PgError::Io(_) | PgError::Timeout | PgError::Closed | PgError::Broken => unreachable(&e),
        _ => Fault::new("database_said", e.to_string()).with("said", e.to_string()),
    }
}

impl Reader for Postgres {
    fn ask(&mut self, sql: &str, with: &[&str]) -> Result<Vec<Row>, Fault> {
        let with: Vec<Option<&str>> = with.iter().map(|w| Some(*w)).collect();
        Ok(self.0.query(sql, &with).map_err(of_pg)?.rows)
    }

    fn tables_sql(&self) -> &'static str {
        "SELECT n.nspname::text, c.relname::text FROM pg_catalog.pg_class c \
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f') AND NOT c.relispartition \
         AND n.nspname <> 'information_schema' AND n.nspname !~ '^pg_' \
         AND has_schema_privilege(n.oid, 'USAGE') AND has_table_privilege(c.oid, 'SELECT') ORDER BY 1, 2"
    }

    fn columns_sql(&self) -> &'static str {
        "SELECT a.attname::text, format_type(CASE WHEN t.typtype = 'd' THEN t.typbasetype ELSE t.oid END, NULL), \
         EXISTS (SELECT 1 FROM pg_catalog.pg_index i WHERE i.indrelid = c.oid AND i.indisprimary \
                 AND a.attnum = ANY (i.indkey))::text \
         FROM pg_catalog.pg_class c JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace \
         JOIN pg_catalog.pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped \
         JOIN pg_catalog.pg_type t ON t.oid = a.atttypid \
         WHERE n.nspname = $1 AND c.relname = $2 ORDER BY a.attnum"
    }
}

struct Nucleus(nucleus_client::Client);

fn of_nucleus(e: nucleus_client::Error) -> Fault {
    use nucleus_client::Error as E;
    match &e {
        E::Server(s) => said(&s.code, &s.message),
        E::Insecure(_) => Fault::new("not_secure", e.to_string()),
        E::Io(_) => unreachable(&e),
        _ => Fault::new("database_said", e.to_string()).with("said", e.to_string()),
    }
}

impl Reader for Nucleus {
    fn ask(&mut self, sql: &str, with: &[&str]) -> Result<Vec<Row>, Fault> {
        let with: Vec<Value> = with.iter().map(|w| Value::Text((*w).into())).collect();
        let mut out = vec![];
        for r in self.0.query(sql, &with, Format::Text).map_err(of_nucleus)? {
            let r = r.map_err(|s| said(&s.code, &s.message))?;
            out = r
                .rows
                .into_iter()
                .map(|row| {
                    let text = |v| match v {
                        Value::Null => None,
                        Value::Text(t) => Some(t),
                        other => Some(format!("{other:?}")),
                    };
                    row.into_iter().map(text).collect()
                })
                .collect();
        }
        Ok(out)
    }

    fn tables_sql(&self) -> &'static str {
        "SELECT schema_name, name FROM nc_catalog.tables \
         UNION ALL SELECT schema_name, name FROM nc_catalog.views ORDER BY 1, 2"
    }

    fn columns_sql(&self) -> &'static str {
        "SELECT name, type, key FROM (\
         SELECT position, name, type, in_primary_key::text AS key FROM nc_catalog.columns \
         WHERE schema_name = $1 AND table_name = $2 \
         UNION ALL SELECT position, name, type, 'false' FROM nc_catalog.view_columns \
         WHERE schema_name = $1 AND view_name = $2\
         ) AS c ORDER BY position"
    }
}

/// How to encrypt, as `s` asks: none, or whether it has to be.
fn tls(s: &Server) -> Option<(Arc<dyn nucleus_client::Tls>, bool)> {
    let here = s.host.starts_with('/') || nucleus_client::is_loopback(&s.host);
    match s.tls {
        Tls::Off => None,
        Tls::Verify if here => Some((Arc::new(ClientTls::without_verification()), false)),
        Tls::Verify => Some((Arc::new(ClientTls::new()), true)),
        Tls::Unverified => Some((Arc::new(ClientTls::without_verification()), true)),
    }
}

/// Connects to PostgreSQL.
pub fn postgres(s: &Server, password: Option<&str>) -> Result<Box<dyn Reader>, Fault> {
    let tls = tls(s);
    let mut c = nucleus_pg_fdw::Client::connect(&nucleus_pg_fdw::Config {
        host: s.host.clone(),
        port: s.port,
        user: s.user.clone(),
        password: password.map(Into::into),
        database: s.database.clone(),
        application_name: "nucleus workbook".into(),
        sslmode: match &tls {
            None => SslMode::Disable,
            Some((_, false)) => SslMode::Prefer,
            Some((_, true)) if s.tls == Tls::Verify => SslMode::VerifyFull,
            Some(_) => SslMode::Require,
        },
        tls: tls.map(|t| t.0),
        connect_timeout: REACH,
        read_timeout: SILENCE,
        ..Default::default()
    })
    .map_err(of_pg)?;
    c.begin(Isolation::RepeatableRead, true).map_err(of_pg)?;
    Ok(Box::new(Postgres(c)))
}

/// Connects to nucleus.
pub fn nucleus(s: &Server, password: Option<&str>) -> Result<Box<dyn Reader>, Fault> {
    let config = |tls: Option<Arc<dyn nucleus_client::Tls>>| nucleus_client::Config {
        host: s.host.clone(),
        port: s.port,
        user: s.user.clone(),
        password: password.map(Into::into),
        database: s.database.clone(),
        client_name: "nucleus workbook".into(),
        connect_timeout: REACH,
        read_timeout: Some(SILENCE),
        tls,
        ..Default::default()
    };
    let mut c = match tls(s) {
        None => nucleus_client::Client::connect(config(None)),
        Some((t, true)) => nucleus_client::Client::connect(config(Some(t))),
        // On this very computer: encrypted if the server can.
        Some((t, false)) => match nucleus_client::Client::connect(config(Some(t))) {
            Err(nucleus_client::Error::Server(e)) => Err(nucleus_client::Error::Server(e)),
            Err(_) => nucleus_client::Client::connect(config(None)),
            Ok(c) => Ok(c),
        },
    }
    .map_err(of_nucleus)?;
    c.query("BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY", &[], Format::Text)
        .map_err(of_nucleus)?
        .into_iter()
        .try_for_each(|r| r.map(drop).map_err(|s| said(&s.code, &s.message)))?;
    Ok(Box::new(Nucleus(c)))
}

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// What a column of a type holds, and what gives that; none for what is no
/// value to be read, as a picture.
fn taken(name: &str, kind: &str, zone: &str) -> Option<(Kind, String)> {
    let c = quoted(name);
    let base = kind.split('(').next().unwrap_or_default().trim();
    let rest = kind.rsplit(')').next().filter(|_| kind.contains('(')).unwrap_or_default().trim();
    if kind.ends_with("[]") {
        return Some((Kind::Text, format!("{c}::text")));
    }
    Some(match (base, rest) {
        ("bytea" | "blob", _) => return None,
        ("boolean" | "bool", _) => (Kind::Truth, format!("{c}::text")),
        (
            "smallint" | "integer" | "bigint" | "numeric" | "decimal" | "int" | "int2" | "int4" | "int8"
            | "oid",
            _,
        ) => (Kind::Number, format!("{c}::text")),
        // Never as 1e+20.
        ("real" | "double precision" | "float" | "float4" | "float8" | "money", _) => {
            (Kind::Number, format!("{c}::numeric::text"))
        }
        ("date", _) => (Kind::Date, format!("{c}::text")),
        ("timestamptz" | "timestamp with time zone", _) | ("timestamp", "with time zone") => {
            let zone = zone.replace('\'', "''");
            (Kind::Moment, format!("date_trunc('second', {c} AT TIME ZONE '{zone}')::text"))
        }
        ("timestamp" | "timestamp without time zone", _) => {
            (Kind::Moment, format!("date_trunc('second', {c})::text"))
        }
        _ => (Kind::Text, format!("{c}::text")),
    })
}

/// All that can be read there.
pub fn tables(r: &mut dyn Reader) -> Result<Vec<Table>, Fault> {
    let rows = r.ask(r.tables_sql(), &[])?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let [schema, name] = <[_; 2]>::try_from(r).ok()?;
            Some(Table { schema: schema.unwrap_or_default(), name: name? })
        })
        .collect())
}

/// A table's rows, and the columns that were left out.
pub fn read(r: &mut dyn Reader, schema: &str, table: &str) -> Result<(Drawn, Vec<String>), Fault> {
    let columns = r.ask(r.columns_sql(), &[schema, table])?;
    if columns.is_empty() {
        return Err(Fault::new("no_table", format!("no table {table}")));
    }
    let zone = iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into());
    let (mut drawn, mut what, mut keys, mut left) = (Drawn::default(), vec![], vec![], vec![]);
    for c in columns {
        let [Some(name), Some(kind), key] = <[_; 3]>::try_from(c).map_err(|_| "three are asked for")? else {
            continue;
        };
        if matches!(key.as_deref(), Some("true" | "t")) {
            keys.push(quoted(&name));
        }
        match taken(&name, &kind, &zone) {
            Some((kind, sql)) => {
                drawn.columns.push((name, kind));
                what.push(sql);
            }
            None => left.push(name),
        }
    }
    if what.is_empty() {
        return Err(Fault::new("no_columns", "nothing in it can be shown".into()));
    }
    let from = format!("{}.{}", quoted(schema), quoted(table));
    let known: Vec<String> = keys.iter().map(|k| format!("{k}::text")).collect();
    let all = what.iter().chain(&known).cloned().collect::<Vec<_>>().join(", ");
    let order = if keys.is_empty() { String::new() } else { format!(" ORDER BY {}", keys.join(", ")) };
    let rows = r.ask(&format!("SELECT {all} FROM {from}{order} LIMIT {}", MOST + 1), &[])?;
    if rows.len() > MOST {
        return Err(Fault::new("source_rows", "more rows than a sheet takes".into()).with("limit", MOST));
    }
    // Without a key the same row can be there more than once.
    let mut times: HashMap<String, usize> = HashMap::new();
    drawn.rows = rows
        .into_iter()
        .map(|mut row| {
            let own = row.split_off(what.len());
            let is = if own.is_empty() { &row } else { &own };
            let mut key = serde_json::to_string(is).expect("texts are JSON");
            if own.is_empty() {
                let n = times.entry(key.clone()).or_default();
                *n += 1;
                key = format!("{n} {key}");
            }
            (key, row)
        })
        .collect();
    Ok((drawn, left))
}
