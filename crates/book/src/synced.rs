// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A shared workbook's side of sync: what it asks of its hub, how it takes
//! what came from others while it is open, and what of one's own was not
//! taken there. The way to the hub is for whoever carries these (`PLAN.md` §9).
//!
//! All of it goes through the workbook's one session, so an answer is never
//! taken in the middle of a change, nor a change made upon half an answer.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Id;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::own::{self, Touched};
use crate::place::Place;
use crate::step::{self, Cell, Column, Kept, Step};
use crate::workbook::{Moved, Workbook};

/// Who the workbook is at its hub, and whom to tell that it changed.
#[derive(Clone)]
pub(crate) struct Apart {
    me: String,
    bell: Arc<dyn Fn() + Send + Sync>,
}

/// A sheet's table as the hub has to have it before it hears of its rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Made {
    /// Its name.
    pub table: String,
    /// Its columns besides the id and the place, with their kinds.
    pub fields: Vec<(String, Kind)>,
}

/// What is asked of the hub.
#[derive(Clone, Debug)]
pub struct Asking {
    /// For the hub, as it is.
    pub request: String,
    /// How many changes are not there yet.
    pub waiting: usize,
    /// What the hub has to have.
    pub made: Vec<Made>,
    /// When that was so: an answer to an older one is not taken.
    pub when: u64,
}

/// What became of an answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Got {
    /// There is more to be asked at once.
    pub more: bool,
    /// Something is not as it was seen.
    pub changed: bool,
}

/// What of one's own is not in the workbook, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unsent {
    /// To answer it by.
    pub id: String,
    /// `cell`: somebody else was first, `now` is there. `gone`: the row was
    /// deleted meanwhile. `kept`: one deleted it, but it was changed. `later`:
    /// somebody changed the sheet's or column's description later. `refused`: `text` says why.
    pub what: &'static str,
    /// The sheet, and its name.
    pub sheet: Option<(Id, String)>,
    /// The row.
    pub row: Option<Id>,
    /// The column.
    pub column: Option<Id>,
    /// The row by its first text, or what else it is about.
    pub name: String,
    /// What one wrote: by column, or for a `cell` alone.
    pub mine: Vec<(Id, Option<String>)>,
    /// One's own is this formula, as it is stored.
    pub formula: Option<String>,
    /// What is there now.
    pub now: Option<String>,
    /// For whoever looks into it.
    pub text: Option<String>,
    /// Who was first, and when, in milliseconds since 1970, if that is known.
    pub by: Option<(Option<String>, i64)>,
}

#[derive(Deserialize)]
struct Answer {
    shapes: Vec<Shape>,
    #[serde(default)]
    results: Vec<Outcome>,
}

#[derive(Deserialize)]
struct Shape {
    table: String,
    #[serde(default)]
    reset: bool,
    #[serde(default)]
    changes: Vec<(i64, Value)>,
}

#[derive(Deserialize)]
struct Outcome {
    table: String,
    key: Value,
    #[serde(default)]
    same: bool,
}

/// Rows as they are kept, by their ids: the place, and the values by field.
type Rows = HashMap<Id, (Place, HashMap<String, Option<String>>)>;

pub(crate) fn sheet_of(table: &str) -> Option<Id> {
    let id = table.strip_prefix("s_")?.parse::<Id>().ok()?;
    (step::table(id) == table).then_some(id)
}

/// Of a sheet's table the rows `which`, or all of them.
fn read(e: &mut Engine, sheet: Id, which: Option<&HashSet<Id>>) -> Result<Rows, Fault> {
    let table = step::table(sheet);
    if e.rows("SELECT name FROM nc_catalog.tables WHERE name = $1", &[&table])?.is_empty() {
        return Ok(Rows::new());
    }
    let names = "SELECT name FROM nc_catalog.columns WHERE table_name = $1 AND name NOT IN ('id', 'place')";
    let fields: Vec<String> = e.rows(names, &[&table])?.into_iter().flatten().flatten().collect();
    let what: String = fields.iter().map(|f| format!(", t.{f}::text")).collect();
    let what = format!(", t.place::text{what}");
    let all = match which {
        Some(ids) => step::look(e, &table, &what, &ids.iter().copied().collect::<Vec<_>>())?,
        None => {
            let mut all = HashMap::new();
            for mut r in e.rows(&format!("SELECT t.id::text{what} FROM {table} AS t"), &[])? {
                all.insert(r.remove(0).ok_or("a row without an id")?.parse()?, r);
            }
            all
        }
    };
    all.into_iter()
        .map(|(id, mut r)| {
            let place = r.remove(0).as_deref().and_then(Place::read).ok_or("a row without a place")?;
            Ok((id, (place, fields.iter().cloned().zip(r).collect())))
        })
        .collect()
}

/// Makes sure that sync keeps the table of every sheet there is; whether one was new.
fn keep(e: &mut Engine, sheets: impl Iterator<Item = Id>) -> Result<bool, Fault> {
    let shapes = e.rows("SELECT table_name FROM nc_catalog.sync_shapes", &[])?;
    let there: HashSet<String> = shapes.into_iter().flatten().flatten().collect();
    let mut new = false;
    for sheet in sheets.filter(|s| !there.contains(&step::table(*s))) {
        Step::Table(sheet).go(e)?;
        for (field, kind) in step::fields(e, sheet)? {
            let sql =
                format!("ALTER TABLE {} ADD COLUMN IF NOT EXISTS {field} {}", step::table(sheet), kind.sql());
            e.rows(&sql, &[])?;
        }
        // Not in a transaction, and before anything is written into it: what
        // was there earlier would not be sent.
        let t = step::table(sheet);
        e.rows(&format!("SYNC SHAPE {t} AS SELECT * FROM {t}"), &[])?;
        new = true;
    }
    Ok(new)
}

/// A value as a column of `kind` holds it, from its JSON form.
pub(crate) fn held_as(kind: Kind, v: Option<String>) -> Option<String> {
    let v = v?;
    let v = if kind == Kind::Moment { v.replacen('T', " ", 1) } else { v };
    Some(kind.check(&v).unwrap_or(v))
}

fn has_formula(mark: Option<&str>) -> bool {
    mark.is_some_and(|m| !own::parts(m).1.is_empty())
}

impl Workbook {
    /// From here on it is `me` at its hub, and `bell` is told of every change.
    pub fn sync_as(&mut self, me: &str, bell: Arc<dyn Fn() + Send + Sync>) -> Result<(), Fault> {
        self.apart = Some(Apart { me: me.into(), bell });
        let all: Vec<Id> = self.sheets_all().iter().map(|s| s.id).collect();
        keep(self.engine_mut(), all.into_iter()).map(drop)
    }

    /// Tells that it changed.
    pub(crate) fn ring(&self) {
        if let Some(a) = &self.apart {
            (a.bell)();
        }
    }

    /// Before steps are done: what of them cannot be in their transaction.
    pub(crate) fn before(&mut self, steps: &[Step]) -> Result<(), Fault> {
        if self.apart.is_none() {
            return Ok(());
        }
        // A workbook shared by 0.1.1 has no such tables at its hub: nobody
        // else would ever get it, and nobody would be told.
        for (table, _) in [
            ("wb_card", steps.iter().any(|s| matches!(s, Step::Card { .. }))),
            ("wb_slice", steps.iter().any(|s| matches!(s, Step::Slice { .. }))),
        ]
        .into_iter()
        .filter(|(_, needed)| *needed)
        {
            let sql = "SELECT table_name FROM nc_catalog.sync_shapes WHERE table_name = $1";
            if self.engine_mut().rows(sql, &[table])?.is_empty() {
                return Err(Fault::new("shared_before", format!("the hub has no `{table}`")));
            }
        }
        if steps.iter().any(|s| matches!(s, Step::Table(_) | Step::Field { .. })) {
            self.when += 1;
        }
        let new = steps.iter().filter_map(|s| match s {
            Step::Table(id) => Some(*id),
            _ => None,
        });
        keep(&mut self.engine, new).map(drop)
    }

    /// Which hub, in which state of it, the copy here was last evened out with.
    pub fn sync_with(&mut self) -> Result<Option<String>, Fault> {
        let r = self.engine_mut().rows("SELECT value FROM wb_meta WHERE key = 'hub'", &[])?;
        Ok(r.into_iter().flatten().next().flatten())
    }

    /// It is another from now on: a hub that went back to a backup counts from
    /// there, and what it says has changed since then is not to be trusted.
    /// Everything is asked for anew; one's own changes that wait still go.
    pub fn sync_anew(&mut self, hub: &str) -> Result<(), Fault> {
        let e = self.engine_mut();
        for r in e.rows("SELECT name, query FROM nc_catalog.sync_shapes ORDER BY name", &[])? {
            let [Some(name), Some(query)] = &r[..] else { continue };
            // The same words would change nothing.
            let or = if query.ends_with(" WHERE true") { "" } else { " WHERE true" };
            e.rows(&format!("SYNC SHAPE {name} AS SELECT * FROM {name}{or}"), &[])?;
        }
        let sql =
            "INSERT INTO wb_meta VALUES ('hub', $1) ON CONFLICT (key) DO UPDATE SET value = excluded.value";
        e.rows(sql, &[hub]).map(drop)
    }

    /// How many changes the hub has not answered yet.
    pub fn sync_waiting(&mut self) -> Result<usize, Fault> {
        let n = self.engine_mut().rows("SELECT count(*) FROM nc_catalog.sync_outbox", &[])?;
        Ok(n[0][0].as_ref().and_then(|n| n.parse().ok()).unwrap_or(0))
    }

    /// What is to be asked of the hub now; with nothing to send, it may wait
    /// `wait` milliseconds for something to say.
    pub fn sync_request(&mut self, wait: u32) -> Result<Asking, Fault> {
        let when = self.when;
        let waiting = self.sync_waiting()?;
        let e = self.engine_mut();
        let request = e.rows(&format!("SYNC REQUEST WAIT {wait}"), &[])?;
        let request = request.into_iter().flatten().next().flatten().ok_or("no request")?;
        let mut made = vec![];
        for table in e.rows("SELECT table_name FROM nc_catalog.sync_shapes ORDER BY table_name", &[])? {
            let Some(table) = table.into_iter().next().flatten() else { continue };
            let Some(sheet) = sheet_of(&table) else { continue };
            made.push(Made { table, fields: step::fields(e, sheet)? });
        }
        Ok(Asking { request, waiting, made, when })
    }

    /// Takes the hub's answer to what was asked at `when`, and brings all that
    /// is open here after it.
    pub fn sync_take(&mut self, answer: &str, when: u64) -> Result<Got, Fault> {
        if when != self.when {
            // A column made here since, which the hub did not know: its table
            // would be made again without it.
            return Ok(Got { more: true, changed: false });
        }
        let is: Answer = serde_json::from_str(answer).map_err(|e| e.to_string())?;
        // Which rows of which tables it may change; none named: all of them.
        let mut named: BTreeMap<String, Option<HashSet<Id>>> = BTreeMap::new();
        for s in is.shapes.iter().filter(|s| s.reset || !s.changes.is_empty()) {
            let ids = s.changes.iter().filter_map(|(_, r)| r["id"].as_str()?.parse().ok());
            named.insert(s.table.clone(), (!s.reset).then(|| ids.collect()));
        }
        for r in is.results.iter().filter(|r| !r.same) {
            let ids = named.entry(r.table.clone()).or_insert_with(|| Some(HashSet::new()));
            if let (Some(ids), Some(id)) = (ids, r.key["id"].as_str().and_then(|i| i.parse().ok())) {
                ids.insert(id);
            }
        }
        let mut was: Vec<(Id, Option<HashSet<Id>>, Rows)> = vec![];
        let mut described = false;
        for (table, ids) in named {
            match sheet_of(&table) {
                Some(sheet) => {
                    let rows = read(self.engine_mut(), sheet, ids.as_ref())?;
                    was.push((sheet, ids, rows));
                }
                None => described = true,
            }
        }
        let tag = self.engine_mut().tag("SYNC APPLY $1", &[answer])?;
        let mut got = Got { more: tag == "SYNC APPLY MORE", changed: described };
        for (sheet, ids, _) in &was {
            if ids.is_none() {
                // The table was made anew, without it.
                let t = step::table(*sheet);
                let sql = format!("CREATE INDEX IF NOT EXISTS {t}_place ON {t} (place, id)");
                self.engine_mut().rows(&sql, &[])?;
            }
        }
        let (mut touched, mut all) = (Touched::new(), false);
        if described {
            let columns = self.columns_all().to_vec();
            all = self.reread()?;
            let sheets: Vec<Id> = self.sheets_all().iter().map(|s| s.id).collect();
            got.more |= keep(self.engine_mut(), sheets.into_iter())?;
            for c in self.columns_all().iter().filter(|c| !columns.contains(c)) {
                touched.insert(c.sheet, None);
            }
        }
        let mut dirty = HashSet::new();
        let mut moved = vec![];
        for (sheet, ids, was) in was {
            let is = read(self.engine_mut(), sheet, ids.as_ref())?;
            self.compare(sheet, &was, &is, &mut touched, &mut dirty, &mut moved);
        }
        got.changed |= !dirty.is_empty() || !moved.is_empty();
        self.follow(moved);
        if all || !touched.is_empty() || !dirty.is_empty() {
            let mut held = self.held.clone();
            let (engine, around, _) = self.around();
            engine.together(|e| held.follow(e, around, touched, dirty, all))?;
            self.held = held;
            self.ring();
        }
        Ok(got)
    }

    /// What of a sheet's rows is another than it was: which rows came, went and
    /// moved, which columns have other values, and where formulas of single
    /// cells are to be computed again. Not where only what was computed is
    /// another: two devices whose clocks or languages differ would answer each
    /// other for ever.
    fn compare(
        &self,
        sheet: Id,
        was: &Rows,
        is: &Rows,
        touched: &mut Touched,
        dirty: &mut HashSet<Id>,
        moved: &mut Vec<Moved>,
    ) {
        let columns: Vec<&Column> = self.columns_all().iter().filter(|c| c.sheet == sheet).collect();
        let by: HashMap<&str, &Column> = columns
            .iter()
            .flat_map(|c| [Some(c.field.as_str()), c.marks.as_deref()].into_iter().flatten().map(|f| (f, *c)))
            .collect();
        let (mut new, mut other, mut rows) = (vec![], HashMap::new(), HashSet::new());
        for (id, (place, values)) in is {
            let Some((had, before)) = was.get(id) else {
                new.push((*place, *id));
                rows.insert(*id);
                continue;
            };
            if had != place {
                other.insert(*id, *place);
            }
            for (field, v) in values {
                if before.get(field).unwrap_or(&None) == v {
                    continue;
                }
                let Some(c) = by.get(field.as_str()) else { continue };
                dirty.insert(c.id);
                let mark = c.marks.as_ref().and_then(|m| values.get(m)?.as_deref());
                if c.marks.as_ref() != Some(field) && !has_formula(mark) {
                    rows.insert(*id);
                }
            }
        }
        let gone: HashSet<Id> = was.keys().filter(|id| !is.contains_key(id)).copied().collect();
        if !new.is_empty() || !gone.is_empty() || !other.is_empty() {
            dirty.extend(columns.iter().map(|c| c.id));
        }
        new.sort_unstable();
        if !gone.is_empty() {
            moved.push(Moved::Out(sheet, gone));
        }
        if !new.is_empty() {
            moved.push(Moved::In(sheet, new));
        }
        if !other.is_empty() {
            moved.push(Moved::To(sheet, other));
        }
        if !rows.is_empty()
            && let Some(all) = touched.entry(sheet).or_insert_with(|| Some(HashSet::new()))
        {
            all.extend(rows);
        }
    }

    /// What of one's own is not in the workbook. What nobody needs to be asked
    /// about is let go here: the order of rows, how a sheet is looked at, and
    /// what was only computed.
    pub fn unsent(&mut self) -> Result<Vec<Unsent>, Fault> {
        let Some(me) = self.apart.as_ref().map(|a| a.me.clone()) else { return Ok(vec![]) };
        let mut out = vec![];
        let there = "SELECT name FROM nc_catalog.tables WHERE name IN ('wb_lost', 'nc_sync_refused')";
        if self.engine_mut().rows(there, &[])?.len() < 2 {
            return Ok(out);
        }
        self.second(&me, &mut out)?;
        self.refused(&mut out)?;
        Ok(out)
    }

    fn sheet_named(&self, id: Id) -> Option<(Id, String)> {
        self.sheets().find(|s| s.id == id).map(|s| (id, s.name.clone()))
    }

    /// The values that came second.
    fn second(&mut self, me: &str, out: &mut Vec<Unsent>) -> Result<(), Fault> {
        let sql = "SELECT id::text, sheet, row_id::text, col, mine, whole, by_name, extract(epoch FROM by_at)::bigint::text \
                   FROM wb_lost WHERE author = $1 ORDER BY id";
        let mut drop = vec![];
        for r in self.engine_mut().rows(sql, &[me])? {
            let [Some(id), Some(table), Some(row), Some(field), mine, Some(whole), by, at] =
                <[_; 8]>::try_from(r).map_err(|_| "eight are asked for")?
            else {
                continue;
            };
            let row: Id = row.parse()?;
            let is = |c: &&Column| {
                step::table(c.sheet) == table
                    && !c.deleted
                    && (c.field == field || c.marks.as_ref() == Some(&field))
            };
            let found = self.columns_all().iter().find(is).cloned();
            let Some((c, sheet)) =
                found.and_then(|c| Some((self.sheet_named(c.sheet)?, c))).map(|(s, c)| (c, s))
            else {
                drop.push(id);
                continue;
            };
            let marked = match &c.marks {
                Some(m) => {
                    let sql = format!("SELECT $1::json ->> '{m}'");
                    self.engine_mut().rows(&sql, &[&whole])?.into_iter().flatten().next().flatten()
                }
                None => None,
            };
            let is_mark = c.marks.as_ref() == Some(&field);
            // One's formula is asked about by its text, its value is computed;
            // and where one had none, what one typed is asked about.
            if is_mark != has_formula(marked.as_deref()) {
                drop.push(id);
                continue;
            }
            let now = step::look(self.engine_mut(), &table, &format!(", t.{field}::text"), &[row])?;
            // Without its row it is told with that.
            let Some(now) = now.get(&row).map(|r| r[0].clone()) else {
                drop.push(id);
                continue;
            };
            let (mine, now, formula) = if is_mark {
                let f = own::parts(marked.as_deref().unwrap_or_default()).1.to_string();
                let same = now.as_deref().is_some_and(|n| own::parts(n).1 == f);
                let shown = step::look(self.engine_mut(), &table, &format!(", t.{}::text", c.field), &[row])?;
                (None, (same, shown.get(&row).and_then(|r| r[0].clone())), Some(f))
            } else {
                let mine = held_as(c.kind, mine);
                (mine.clone(), (mine == now, now), None)
            };
            if now.0 {
                drop.push(id);
                continue;
            }
            out.push(Unsent {
                id: format!("lost:{id}"),
                what: "cell",
                name: self.row_named(c.sheet, row)?,
                sheet: Some(sheet),
                row: Some(row),
                column: Some(c.id),
                mine: vec![(c.id, mine)],
                formula,
                now: now.1,
                text: None,
                by: at.and_then(|a| Some((by, a.parse::<i64>().ok()? * 1000))),
            });
        }
        for id in drop {
            self.engine_mut().rows("DELETE FROM wb_lost WHERE id = $1::uuid", &[&id])?;
        }
        Ok(())
    }

    pub(crate) fn row_named(&mut self, sheet: Id, row: Id) -> Result<String, Fault> {
        let mut texts: Vec<Column> = self.columns(sheet).filter(|c| c.kind == Kind::Text).cloned().collect();
        texts.retain(|c| c.formula.is_none());
        let what: String = texts.iter().map(|c| format!(", t.{}::text", c.field)).collect();
        let is = step::look(self.engine_mut(), &step::table(sheet), &what, &[row])?;
        Ok(is.into_values().flatten().flatten().find(|v| !v.is_empty()).unwrap_or_default())
    }

    /// The writes the hub did not take at all.
    fn refused(&mut self, out: &mut Vec<Unsent>) -> Result<(), Fault> {
        let sql = "SELECT seq::text, table_name, op, key ->> 'id', code, message, after ->> 'name' \
                   FROM nc_sync_refused ORDER BY seq";
        let mut drop = vec![];
        for r in self.engine_mut().rows(sql, &[])? {
            let [Some(seq), Some(table), Some(op), id, Some(code), text, name] =
                <[_; 7]>::try_from(r).map_err(|_| "seven are asked for")?
            else {
                continue;
            };
            let met = code == "23N01";
            let row = id.and_then(|i| i.parse::<Id>().ok());
            let is = Unsent {
                id: format!("refused:{seq}"),
                what: "refused",
                sheet: None,
                row,
                column: None,
                name: name.unwrap_or_default(),
                mine: vec![],
                formula: None,
                now: None,
                text,
                by: None,
            };
            let Some(sheet) = sheet_of(&table) else {
                match &table[..] {
                    // How these look is seen, and the later one stays.
                    _ if !met => out.push(is),
                    "wb_sheet" | "wb_column" => out.push(Unsent { what: "later", text: None, ..is }),
                    "wb_formula" => {
                        let c = self.columns_all().iter().find(|c| Some(c.id) == row);
                        let name = c.map(|c| c.name.clone()).unwrap_or_default();
                        out.push(Unsent { what: "later", text: None, name, ..is });
                    }
                    _ => drop.push(seq),
                }
                continue;
            };
            let (Some(sheet), Some(row)) = (self.sheet_named(sheet), row) else {
                drop.push(seq);
                continue;
            };
            let there = !step::look(self.engine_mut(), &table, "", &[row])?.is_empty();
            let what = match (met, &op[..], there) {
                (true, "delete", true) => "kept",
                (true, "delete", false) => {
                    drop.push(seq);
                    continue;
                }
                (true, _, false) => "gone",
                _ => match &code[..] {
                    "WB001" => "locked",
                    "42501" => "role",
                    _ => "refused",
                },
            };
            let mut mine = if op == "delete" { vec![] } else { self.values_of(sheet.0, &seq)? };
            if there && op != "delete" && what != "gone" {
                mine = self.other_than_there(sheet.0, row, &seq, mine)?;
                if mine.is_empty() {
                    // Only what was computed: nobody wrote that.
                    drop.push(seq);
                    continue;
                }
            }
            let name = match there {
                true => self.row_named(sheet.0, row)?,
                false => {
                    let text = |c: Id| self.columns(sheet.0).any(|o| o.id == c && o.kind == Kind::Text);
                    let first = mine.iter().filter(|(c, _)| text(*c)).find_map(|(_, v)| v.clone());
                    first.unwrap_or_default()
                }
            };
            let text = if met { None } else { is.text.clone() };
            out.push(Unsent { what, sheet: Some(sheet), name, mine, text, ..is });
        }
        for seq in drop {
            self.engine_mut().rows("DELETE FROM nc_sync_refused WHERE seq = $1::bigint", &[&seq])?;
        }
        Ok(())
    }

    /// Of the values written those that are not there, and those of the cells
    /// whose own formula is another.
    fn other_than_there(
        &mut self,
        sheet: Id,
        row: Id,
        seq: &str,
        mine: Vec<(Id, Option<String>)>,
    ) -> Result<Vec<(Id, Option<String>)>, Fault> {
        let columns: Vec<Column> = self.columns(sheet).cloned().collect();
        let fields: Vec<&str> =
            columns.iter().flat_map(|c| [Some(&c.field[..]), c.marks.as_deref()]).flatten().collect();
        if fields.is_empty() {
            return Ok(vec![]);
        }
        let what: String = fields.iter().map(|f| format!(", t.{f}::text")).collect();
        let now = step::look(self.engine_mut(), &step::table(sheet), &what, &[row])?;
        let Some(now) = now.into_values().next() else { return Ok(mine) };
        let what: Vec<String> = fields.iter().map(|f| format!("after ->> '{f}'")).collect();
        let sql = format!("SELECT {} FROM nc_sync_refused WHERE seq = $1::bigint", what.join(", "));
        let after = self.engine_mut().rows(&sql, &[seq])?.pop().unwrap_or_default();
        let of = |all: &[Option<String>], f: &str| {
            fields.iter().position(|n| *n == f).and_then(|i| all.get(i).cloned().flatten())
        };
        let mut out = vec![];
        for c in &columns {
            let formula =
                |all| c.marks.as_ref().and_then(|m| of(all, m)).map(|m| own::parts(&m).1.to_string());
            let (was, is) = (formula(&now), formula(&after));
            let after = held_as(c.kind, of(&after, &c.field));
            let typed = is.as_deref().map_or(c.formula.is_none(), str::is_empty);
            if was != is || typed && after != of(&now, &c.field) {
                out.push((c.id, after));
            }
        }
        Ok(out)
    }

    /// Who `me` is in the workbook, as the hub last said: a role, or `ended`.
    pub fn sync_role(&mut self) -> Result<Option<String>, Fault> {
        let Some(me) = self.apart.as_ref().map(|a| a.me.clone()) else { return Ok(None) };
        let e = self.engine_mut();
        if e.rows("SELECT name FROM nc_catalog.tables WHERE name = 'wb_who'", &[])?.is_empty() {
            return Ok(None);
        }
        Ok(e.rows("SELECT role FROM wb_who WHERE device = $1", &[&me])?
            .into_iter()
            .flatten()
            .next()
            .flatten())
    }

    /// The values of a write not taken, of the columns there are now.
    fn values_of(&mut self, sheet: Id, seq: &str) -> Result<Vec<(Id, Option<String>)>, Fault> {
        let columns: Vec<Column> = self.columns(sheet).filter(|c| c.formula.is_none()).cloned().collect();
        let what: Vec<String> = columns.iter().map(|c| format!("after ->> '{}'", c.field)).collect();
        if what.is_empty() {
            return Ok(vec![]);
        }
        let sql = format!("SELECT {} FROM nc_sync_refused WHERE seq = $1::bigint", what.join(", "));
        let r = self.engine_mut().rows(&sql, &[seq])?.pop().unwrap_or_default();
        Ok(columns.iter().zip(r).map(|(c, v)| (c.id, held_as(c.kind, v))).collect())
    }

    /// Answers some of them, each with what was shown to be there. With `over`,
    /// one's own is made so after all, as a change like any other: the value
    /// written, if the cell still holds what was shown; the row that went put
    /// back; the row that was kept deleted. How many were; the others let go
    /// are only forgotten.
    pub fn answer_unsent(&mut self, which: &[(String, Option<String>)], over: bool) -> Result<usize, Fault> {
        let all = self.unsent()?;
        let (mut steps, mut done, mut made) = (vec![], vec![], 0);
        for (id, shown) in which {
            let Some(u) = all.iter().find(|u| u.id == *id) else { continue };
            if over {
                let is = match u.what {
                    "cell" if u.now == *shown => self.over_cell(u)?,
                    // Asked again, with what is there now.
                    "cell" => continue,
                    "gone" => self.put_back(u)?,
                    "kept" => u
                        .sheet
                        .iter()
                        .zip(u.row)
                        .map(|(s, r)| Step::Delete { sheet: s.0, rows: vec![r] })
                        .collect(),
                    _ => vec![],
                };
                made += usize::from(!is.is_empty());
                steps.extend(is);
            }
            done.push(id.clone());
        }
        if !steps.is_empty() {
            self.done("overwrite", steps)?;
        }
        for id in done {
            let (sql, id) = match id.split_once(':') {
                Some(("lost", id)) => ("DELETE FROM wb_lost WHERE id = $1::uuid", id),
                Some((_, seq)) => ("DELETE FROM nc_sync_refused WHERE seq = $1::bigint", seq),
                None => continue,
            };
            self.engine_mut().rows(sql, &[id])?;
        }
        self.ring();
        Ok(made)
    }

    fn over_cell(&mut self, u: &Unsent) -> Result<Vec<Step>, Fault> {
        let (Some(row), Some(id)) = (u.row, u.column) else { return Ok(vec![]) };
        let c = self.column(id)?.clone();
        let mut steps = vec![];
        let cells = |value| vec![Cell { row, value, over: None }];
        if u.formula.is_none() {
            let value = u.mine.first().and_then(|m| m.1.clone());
            let (sheet, field) = (c.sheet, c.field.clone());
            steps.push(Step::Cells { sheet, field, kind: c.kind, cells: cells(value) });
        }
        if let Some(m) = &c.marks {
            // Without a formula it is typed over the column's, if that has one.
            let mark = match &u.formula {
                Some(f) => Some(own::mark("", f)),
                None => c.formula.is_some().then(|| own::mark("", "")),
            };
            steps.push(Step::Cells {
                sheet: c.sheet,
                field: m.clone(),
                kind: Kind::Text,
                cells: cells(mark),
            });
        }
        Ok(steps)
    }

    /// The row as one had it, with all its fields.
    fn put_back(&mut self, u: &Unsent) -> Result<Vec<Step>, Fault> {
        let (Some((sheet, _)), Some(row), Some(seq)) = (&u.sheet, u.row, u.id.strip_prefix("refused:"))
        else {
            return Ok(vec![]);
        };
        let fields = step::fields(self.engine_mut(), *sheet)?;
        let what: String = fields.iter().map(|(f, _)| format!(", after ->> '{f}'")).collect();
        let sql = format!("SELECT after ->> 'place'{what} FROM nc_sync_refused WHERE seq = $1::bigint");
        let Some(mut r) = self.engine_mut().rows(&sql, &[seq])?.pop() else { return Ok(vec![]) };
        let place = r.remove(0).as_deref().and_then(Place::read).ok_or("a row without a place")?;
        let values = fields.iter().zip(r).map(|((_, k), v)| held_as(*k, v)).collect();
        Ok(vec![Step::Insert { sheet: *sheet, fields, rows: vec![Kept { id: row, place, values }] }])
    }
}
