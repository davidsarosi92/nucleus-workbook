// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What is done to a workbook's tables, in steps that can each be taken back.
//!
//! A step, once done, gives the one that undoes it, with what was there.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::Id;
use crate::again::Source;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::look::Look;
use crate::place::Place;
use crate::style::{self, Style, Target};

/// The format of the tables below. A higher one was made by a newer program.
pub const VERSION: u32 = 1;

/// The tables of a new workbook.
const TABLES: [&str; 5] = [
    "CREATE TABLE wb_meta (key text PRIMARY KEY, value text NOT NULL)",
    "CREATE TABLE wb_sheet (id uuid PRIMARY KEY, name text NOT NULL, place numeric NOT NULL, \
     deleted boolean NOT NULL)",
    "CREATE TABLE wb_column (id uuid PRIMARY KEY, sheet uuid NOT NULL, name text NOT NULL, \
     place numeric NOT NULL, deleted boolean NOT NULL, kind text NOT NULL, field text NOT NULL, rules text NOT NULL)",
    // Every column a sheet's table has, those no longer used too.
    "CREATE TABLE wb_field (field text PRIMARY KEY, sheet uuid NOT NULL, kind text NOT NULL)",
    "INSERT INTO wb_meta VALUES ('format', '1'), ('changes', '0')",
];

/// Changes a workbook of version `n` into one of `n + 1`, at `[n - 1]`.
const MIGRATIONS: [&[&str]; VERSION as usize - 1] = [];

/// Came after the first files were made, before any release: a workbook without
/// it gets it.
const VIEWS: &str = "CREATE TABLE IF NOT EXISTS wb_view (id uuid PRIMARY KEY, sheet uuid NOT NULL, \
     name text NOT NULL, look text NOT NULL, deleted boolean NOT NULL)";

/// So did this: where sheets that were imported came from.
const SOURCES: &str = "CREATE TABLE IF NOT EXISTS wb_source (sheet uuid PRIMARY KEY, source text NOT NULL)";

/// Makes the tables, or brings those of an older program up to date.
pub fn prepare(e: &mut Engine) -> Result<(), Fault> {
    let there = e.rows("SELECT name FROM nc_catalog.tables WHERE name = 'wb_meta'", &[])?;
    if there.is_empty() {
        return e.together(|e| {
            TABLES.iter().chain([&VIEWS, &SOURCES]).try_for_each(|sql| e.rows(sql, &[]).map(drop))?;
            style::tables().iter().try_for_each(|sql| e.rows(sql, &[]).map(drop))
        });
    }
    let format = e.rows("SELECT value FROM wb_meta WHERE key = 'format'", &[])?;
    let is = format.first().and_then(|r| r[0].as_ref()?.parse::<u32>().ok()).filter(|v| *v > 0);
    let is = is.ok_or_else(|| Fault::new("not_a_workbook", "it has no format".into()))?;
    if is > VERSION {
        return Err(Fault::new("newer", format!("made by a newer program (format {is})")));
    }
    e.rows(VIEWS, &[])?;
    e.rows(SOURCES, &[])?;
    style::tables().iter().try_for_each(|sql| e.rows(sql, &[]).map(drop))?;
    for n in is..VERSION {
        e.together(|e| {
            MIGRATIONS[n as usize - 1].iter().try_for_each(|sql| e.rows(sql, &[]).map(drop))?;
            e.rows("UPDATE wb_meta SET value = $1 WHERE key = 'format'", &[&(n + 1).to_string()]).map(drop)
        })?;
    }
    Ok(())
}

/// A sheet's description.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// Lasting.
    pub id: Id,
    /// As shown.
    pub name: String,
    /// Among the sheets.
    pub place: Place,
    /// Not shown any more; it can come back.
    pub deleted: bool,
}

impl Sheet {
    /// Its table.
    pub fn table(&self) -> String {
        table(self.id)
    }
}

/// The table of a sheet.
pub fn table(sheet: Id) -> String {
    format!("s_{}", sheet.plain())
}

/// A column's description.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// Lasting.
    pub id: Id,
    /// Whose it is.
    pub sheet: Id,
    /// As shown.
    pub name: String,
    /// Among the sheet's columns.
    pub place: Place,
    /// Not shown any more; it can come back.
    pub deleted: bool,
    /// What it holds.
    pub kind: Kind,
    /// The table's column its values are in. After a change of kind another.
    pub field: String,
    /// For what is written into it.
    pub rules: Rules,
}

/// A way of looking at a sheet, kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    /// Lasting; the sheet's own for how it was last looked at.
    pub id: Id,
    pub sheet: Id,
    pub name: String,
    pub look: Look,
    pub deleted: bool,
}

/// A row as it is kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub id: Id,
    pub place: Place,
    /// By the fields of its [`Step::Insert`].
    pub values: Vec<Option<String>>,
}

/// A cell to be written.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub row: Id,
    pub value: Option<String>,
    /// Written only if the cell holds this, that is, nobody else has
    /// written it since.
    pub over: Option<Option<String>>,
}

/// One thing done to the tables.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// A sheet's table is made.
    Table(Id),
    /// A sheet's table gets a column.
    Field { sheet: Id, field: String, kind: Kind },
    /// A sheet is described so.
    Sheet(Sheet),
    /// A column is described so.
    Column(Column),
    /// A way of looking at a sheet is kept so.
    View(Saved),
    /// Cells of one column.
    Cells { sheet: Id, field: String, kind: Kind, cells: Vec<Cell> },
    /// New rows.
    Insert { sheet: Id, fields: Vec<(String, Kind)>, rows: Vec<Kept> },
    /// Rows gone.
    Delete { sheet: Id, rows: Vec<Id> },
    /// Looks of some places in a sheet, each all of what is set there.
    Styles { sheet: Id, styles: Vec<(Target, Style)> },
    /// What a sheet remembers of the file it came from.
    Source { sheet: Id, source: Option<Source> },
    /// Rows put elsewhere.
    Places { sheet: Id, places: Vec<(Id, Place)> },
}

/// Up to so many rows are looked up one by one, through the key; more by
/// reading the table once.
pub const FEW: usize = 200;

/// Rows in one statement.
const MANY: usize = 200_000;

/// Ids as the database reads a list.
pub fn list(ids: impl IntoIterator<Item = Id>) -> String {
    let ids: Vec<String> = ids.into_iter().map(|i| i.to_string()).collect();
    format!("{{{}}}", ids.join(","))
}

/// `what` of the rows `ids`, after the id, in no order.
pub fn look(
    e: &mut Engine,
    table: &str,
    what: &str,
    ids: &[Id],
) -> Result<HashMap<Id, Vec<Option<String>>>, Fault> {
    // A join reads all of the table: up to some thousand, many short lists are quicker.
    let (one_by_one, size) = if ids.len() <= 50 * FEW { (true, FEW) } else { (false, MANY) };
    let sql = if one_by_one {
        format!("SELECT t.id::text{what} FROM {table} AS t WHERE t.id = ANY($1::uuid[])")
    } else {
        format!("SELECT t.id::text{what} FROM unnest($1::uuid[]) AS v(id) JOIN {table} AS t ON t.id = v.id")
    };
    let mut out = HashMap::with_capacity(ids.len());
    if ids.len() > MANY {
        // Each part would read all of the table.
        let wanted: std::collections::HashSet<Id> = ids.iter().copied().collect();
        for mut r in e.rows(&format!("SELECT t.id::text{what} FROM {table} AS t"), &[])? {
            let id = r.remove(0).ok_or("a row without an id")?.parse::<Id>()?;
            if wanted.contains(&id) {
                out.insert(id, r);
            }
        }
        return Ok(out);
    }
    for part in ids.chunks(size) {
        for mut r in e.rows(&sql, &[&list(part.iter().copied())])? {
            let id = r.remove(0).ok_or("a row without an id")?.parse::<Id>()?;
            out.insert(id, r);
        }
    }
    Ok(out)
}

fn text(v: Option<String>) -> Result<String, Fault> {
    v.ok_or_else(|| "a description is incomplete".into())
}

fn place(v: Option<String>) -> Result<Place, Fault> {
    let v = text(v)?;
    Place::read(&v).ok_or_else(|| format!("`{v}` is no place").into())
}

/// A field's name goes into statements as it is, and a file may come from
/// anywhere: only one of ours is taken.
fn field_name(v: Option<String>) -> Result<String, Fault> {
    let v = text(v)?;
    let ours = v.strip_prefix("c_").and_then(|f| Some(f.parse::<Id>().ok()?.plain() == f));
    if ours == Some(true) { Ok(v) } else { Err(Fault::new("damaged", format!("`{v}` is no field"))) }
}

/// The sheets, those deleted too, in order.
pub fn sheets(e: &mut Engine) -> Result<Vec<Sheet>, Fault> {
    let rows = e.rows("SELECT id::text, name, place::text, deleted FROM wb_sheet ORDER BY place, id", &[])?;
    rows.into_iter()
        .map(|r| {
            let [id, name, at, deleted] = <[_; 4]>::try_from(r).expect("four");
            Ok(Sheet {
                id: text(id)?.parse()?,
                name: text(name)?,
                place: place(at)?,
                deleted: text(deleted)? == "true",
            })
        })
        .collect()
}

/// The columns of all sheets, those deleted too, in order.
pub fn columns(e: &mut Engine) -> Result<Vec<Column>, Fault> {
    some_columns(e, "ORDER BY place, id", &[])
}

fn some_columns(e: &mut Engine, which: &str, with: &[&str]) -> Result<Vec<Column>, Fault> {
    let what = "id::text, sheet::text, name, place::text, deleted, kind, field, rules";
    let rows = e.rows(&format!("SELECT {what} FROM wb_column {which}"), with)?;
    rows.into_iter()
        .map(|r| {
            let [id, sheet, name, at, deleted, kind, field, rules] = <[_; 8]>::try_from(r).expect("eight");
            let kind = text(kind)?;
            Ok(Column {
                id: text(id)?.parse()?,
                sheet: text(sheet)?.parse()?,
                name: text(name)?,
                place: place(at)?,
                deleted: text(deleted)? == "true",
                kind: Kind::named(&kind).ok_or_else(|| format!("`{kind}` is no kind"))?,
                field: field_name(field)?,
                rules: serde_json::from_str(&text(rules)?).map_err(|e| e.to_string())?,
            })
        })
        .collect()
}

/// The ways of looking at sheets, those deleted too, by name.
pub fn saved(e: &mut Engine) -> Result<Vec<Saved>, Fault> {
    let sql = "SELECT id::text, sheet::text, name, look, deleted FROM wb_view ORDER BY lower(name), id";
    e.rows(sql, &[])?
        .into_iter()
        .map(|r| {
            let [id, sheet, name, look, deleted] = <[_; 5]>::try_from(r).expect("five");
            Ok(Saved {
                id: text(id)?.parse()?,
                sheet: text(sheet)?.parse()?,
                name: text(name)?,
                look: serde_json::from_str(&text(look)?).map_err(|e| e.to_string())?,
                deleted: text(deleted)? == "true",
            })
        })
        .collect()
}

/// What sheets remember of the files they came from.
pub fn sources(e: &mut Engine) -> Result<HashMap<Id, Source>, Fault> {
    e.rows("SELECT sheet::text, source FROM wb_source", &[])?
        .into_iter()
        .map(|r| {
            let [sheet, source] = <[_; 2]>::try_from(r).expect("two");
            Ok((text(sheet)?.parse()?, serde_json::from_str(&text(source)?).map_err(|e| e.to_string())?))
        })
        .collect()
}

/// Every field of a sheet's table.
fn fields(e: &mut Engine, sheet: Id) -> Result<Vec<(String, Kind)>, Fault> {
    let rows = e.rows(
        "SELECT field, kind FROM wb_field WHERE sheet = $1::uuid ORDER BY field",
        &[&sheet.to_string()],
    )?;
    rows.into_iter()
        .map(|mut r| {
            let kind = text(r.pop().flatten())?;
            let field = field_name(r.pop().flatten())?;
            Ok((field, Kind::named(&kind).ok_or_else(|| format!("`{kind}` is no kind"))?))
        })
        .collect()
}

impl Step {
    /// Does it; what undoes it. `None`: there is nothing to undo, as nothing
    /// shows of it.
    pub fn go(self, e: &mut Engine) -> Result<Option<Self>, Fault> {
        match self {
            Self::Table(id) => {
                let t = table(id);
                e.rows(&format!("CREATE TABLE {t} (id uuid PRIMARY KEY, place numeric NOT NULL)"), &[])?;
                e.rows(&format!("CREATE INDEX {t}_place ON {t} (place, id)"), &[])?;
                Ok(None)
            }
            Self::Field { sheet, field, kind } => {
                e.rows(&format!("ALTER TABLE {} ADD COLUMN {field} {}", table(sheet), kind.sql()), &[])?;
                e.rows(
                    "INSERT INTO wb_field VALUES ($1, $2::uuid, $3)",
                    &[&field, &sheet.to_string(), kind.name()],
                )?;
                Ok(None)
            }
            Self::Sheet(s) => {
                let old = sheets(e)?.into_iter().find(|o| o.id == s.id);
                e.rows(
                    "INSERT INTO wb_sheet VALUES ($1::uuid, $2, $3::numeric, $4::boolean) ON CONFLICT (id) DO UPDATE \
                     SET name = excluded.name, place = excluded.place, deleted = excluded.deleted",
                    &[&s.id.to_string(), &s.name, &s.place.to_string(), &s.deleted.to_string()],
                )?;
                Ok(Some(Self::Sheet(old.unwrap_or(Sheet { deleted: true, ..s }))))
            }
            Self::Column(c) => {
                // Not all of them: an import brings a thousand.
                let old = some_columns(e, "WHERE id = $1::uuid", &[&c.id.to_string()])?.pop();
                let rules = json!(c.rules).to_string();
                e.rows(
                    "INSERT INTO wb_column VALUES ($1::uuid, $2::uuid, $3, $4::numeric, $5::boolean, $6, $7, $8) \
                     ON CONFLICT (id) DO UPDATE SET name = excluded.name, place = excluded.place, \
                     deleted = excluded.deleted, kind = excluded.kind, field = excluded.field, rules = excluded.rules",
                    &[
                        &c.id.to_string(),
                        &c.sheet.to_string(),
                        &c.name,
                        &c.place.to_string(),
                        &c.deleted.to_string(),
                        c.kind.name(),
                        &c.field,
                        &rules,
                    ],
                )?;
                Ok(Some(Self::Column(old.unwrap_or(Column { deleted: true, ..c }))))
            }
            Self::View(v) => {
                let old = saved(e)?.into_iter().find(|o| o.id == v.id);
                e.rows(
                    "INSERT INTO wb_view VALUES ($1::uuid, $2::uuid, $3, $4, $5::boolean) ON CONFLICT (id) DO UPDATE \
                     SET name = excluded.name, look = excluded.look, deleted = excluded.deleted",
                    &[
                        &v.id.to_string(),
                        &v.sheet.to_string(),
                        &v.name,
                        &json!(v.look).to_string(),
                        &v.deleted.to_string(),
                    ],
                )?;
                Ok(Some(Self::View(old.unwrap_or(Saved { deleted: true, ..v }))))
            }
            Self::Source { sheet, source } => {
                let old = sources(e)?.remove(&sheet);
                let id = sheet.to_string();
                match &source {
                    Some(s) => e.rows(
                        "INSERT INTO wb_source VALUES ($1::uuid, $2) ON CONFLICT (sheet) DO UPDATE \
                         SET source = excluded.source",
                        &[&id, &json!(s).to_string()],
                    )?,
                    None => e.rows("DELETE FROM wb_source WHERE sheet = $1::uuid", &[&id])?,
                };
                Ok(Some(Self::Source { sheet, source: old }))
            }
            Self::Styles { sheet, styles } => {
                Ok(Some(Self::Styles { sheet, styles: style::go(e, sheet, styles)? }))
            }
            Self::Cells { sheet, field, kind, cells } => cells_go(e, sheet, field, kind, cells),
            Self::Insert { sheet, fields, rows } => {
                let names: String = fields.iter().map(|(f, _)| format!(", {f}")).collect();
                let values: String = fields
                    .iter()
                    .enumerate()
                    .map(|(i, (_, k))| format!(", (x->>{})::{}", i + 2, k.sql()))
                    .collect();
                let sql = format!(
                    "INSERT INTO {} (id, place{names}) SELECT (x->>0)::uuid, (x->>1)::numeric{values} \
                     FROM json_array_elements($1::json) AS x",
                    table(sheet)
                );
                for part in rows.chunks(MANY) {
                    let part: Vec<Value> = part
                        .iter()
                        .map(|r| {
                            let head = [json!(r.id), json!(r.place.to_string())];
                            head.into_iter().chain(r.values.iter().map(|v| json!(v))).collect()
                        })
                        .collect();
                    e.rows(&sql, &[&Value::from(part).to_string()])?;
                }
                Ok(Some(Self::Delete { sheet, rows: rows.into_iter().map(|r| r.id).collect() }))
            }
            Self::Delete { sheet, rows } => {
                let t = table(sheet);
                let fields = fields(e, sheet)?;
                let what: String = fields.iter().map(|(f, _)| format!(", t.{f}::text")).collect();
                let mut old = look(e, &t, &format!(", t.place::text{what}"), &rows)?;
                let mut kept = Vec::with_capacity(old.len());
                for id in rows {
                    // Gone already, or named twice.
                    let Some(mut values) = old.remove(&id) else { continue };
                    let place = place(values.remove(0))?;
                    kept.push(Kept { id, place, values });
                }
                // Not `id = ANY(…)`: in nucleus 0.5.4 its time grows with the square of the list.
                let sql = format!("DELETE FROM {t} USING unnest($1::uuid[]) AS v(id) WHERE {t}.id = v.id");
                let few = format!("DELETE FROM {t} WHERE id = ANY($1::uuid[])");
                for part in kept.chunks(MANY) {
                    let sql = if part.len() <= FEW { &few } else { &sql };
                    e.rows(sql, &[&list(part.iter().map(|r| r.id))])?;
                }
                Ok(Some(Self::Insert { sheet, fields, rows: kept }))
            }
            Self::Places { sheet, places } => {
                let t = table(sheet);
                let ids: Vec<Id> = places.iter().map(|p| p.0).collect();
                let old = look(e, &t, ", t.place::text", &ids)?;
                let sql = format!(
                    "UPDATE {t} SET place = v.p FROM (SELECT (x->>0)::uuid AS id, (x->>1)::numeric AS p \
                     FROM json_array_elements($1::json) AS x) AS v WHERE {t}.id = v.id"
                );
                for part in places.chunks(MANY) {
                    let part: Vec<Value> = part.iter().map(|(id, p)| json!([id, p.to_string()])).collect();
                    e.rows(&sql, &[&Value::from(part).to_string()])?;
                }
                let places = old
                    .into_iter()
                    .map(|(id, mut r)| Ok((id, place(r.remove(0))?)))
                    .collect::<Result<_, Fault>>()?;
                Ok(Some(Self::Places { sheet, places }))
            }
        }
    }
}

fn cells_go(
    e: &mut Engine,
    sheet: Id,
    field: String,
    kind: Kind,
    cells: Vec<Cell>,
) -> Result<Option<Step>, Fault> {
    let t = table(sheet);
    let ids: Vec<Id> = cells.iter().map(|c| c.row).collect();
    let mut old = look(e, &t, &format!(", t.{field}::text"), &ids)?;
    let (mut write, mut back) = (vec![], vec![]);
    for c in cells {
        // The row is gone, or the cell is named twice.
        let Some(was) = old.remove(&c.row).and_then(|mut r| r.pop()) else { continue };
        if was == c.value || c.over.is_some_and(|o| o != was) {
            continue;
        }
        back.push(Cell { row: c.row, value: was, over: Some(c.value.clone()) });
        write.push((c.row, c.value));
    }
    if write.len() <= FEW {
        let sql = format!("UPDATE {t} SET {field} = $2::{} WHERE id = $1::uuid", kind.sql());
        let none = format!("UPDATE {t} SET {field} = NULL WHERE id = $1::uuid");
        for (id, v) in write {
            match v {
                Some(v) => e.rows(&sql, &[&id.to_string(), &v])?,
                None => e.rows(&none, &[&id.to_string()])?,
            };
        }
    } else {
        let sql = format!(
            "UPDATE {t} SET {field} = v.v FROM (SELECT (x->>0)::uuid AS id, (x->>1)::{} AS v \
             FROM json_array_elements($1::json) AS x) AS v WHERE {t}.id = v.id",
            kind.sql()
        );
        for part in write.chunks(MANY) {
            let part: Vec<Value> = part.iter().map(|(id, v)| json!([id, v])).collect();
            e.rows(&sql, &[&Value::from(part).to_string()])?;
        }
    }
    Ok(Some(Step::Cells { sheet, field, kind, cells: back }))
}
