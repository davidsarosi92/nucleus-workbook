// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! An open workbook: its sheets, what can be changed in them, taking that
//! back, and windows over them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::engine::{Engine, Row};
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::place::Place;
use crate::step::{self, Cell, Column, Kept, Sheet, Step};

/// What a user can change. All of it is done, or nothing.
#[allow(missing_docs)] // The names say it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// A new sheet, last or before another.
    AddSheet {
        name: String,
        #[serde(default)]
        before: Option<Id>,
    },
    RenameSheet {
        sheet: Id,
        name: String,
    },
    /// Before another, or last.
    MoveSheet {
        sheet: Id,
        #[serde(default)]
        before: Option<Id>,
    },
    DeleteSheet {
        sheet: Id,
    },
    /// A new column, last or before another.
    AddColumn {
        sheet: Id,
        name: String,
        kind: Kind,
        #[serde(default)]
        rules: Rules,
        #[serde(default)]
        before: Option<Id>,
    },
    RenameColumn {
        column: Id,
        name: String,
    },
    MoveColumn {
        column: Id,
        #[serde(default)]
        before: Option<Id>,
    },
    DeleteColumn {
        column: Id,
    },
    /// For what is written from now on.
    SetRules {
        column: Id,
        rules: Rules,
    },
    /// New rows, last or before another; each with its values by column.
    AddRows {
        sheet: Id,
        rows: Vec<BTreeMap<Id, String>>,
        #[serde(default)]
        before: Option<Id>,
    },
    DeleteRows {
        sheet: Id,
        rows: Vec<Id>,
    },
    /// Cells of a sheet, wherever they are.
    SetCells {
        sheet: Id,
        cells: Vec<Set>,
    },
}

/// A cell and what is to be in it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    /// Its row.
    pub row: Id,
    /// Its column.
    pub column: Id,
    /// Nothing: it becomes empty.
    #[serde(default)]
    pub value: Option<String>,
}

impl Change {
    /// Its name, as in JSON: by it the window says what would be undone.
    fn name(&self) -> &'static str {
        match self {
            Self::AddSheet { .. } => "add_sheet",
            Self::RenameSheet { .. } => "rename_sheet",
            Self::MoveSheet { .. } => "move_sheet",
            Self::DeleteSheet { .. } => "delete_sheet",
            Self::AddColumn { .. } => "add_column",
            Self::RenameColumn { .. } => "rename_column",
            Self::MoveColumn { .. } => "move_column",
            Self::DeleteColumn { .. } => "delete_column",
            Self::SetRules { .. } => "set_rules",
            Self::AddRows { .. } => "add_rows",
            Self::DeleteRows { .. } => "delete_rows",
            Self::SetCells { .. } => "set_cells",
        }
    }
}

/// A change done, and how it is undone.
struct Done {
    what: &'static str,
    back: Vec<Step>,
}

impl Done {
    /// How much it holds on to, in cells.
    fn size(&self) -> usize {
        let of = |s: &Step| match s {
            Step::Cells { cells, .. } => cells.len(),
            Step::Insert { fields, rows, .. } => rows.len() * (fields.len() + 1),
            Step::Delete { rows, .. } => rows.len(),
            Step::Places { places, .. } => places.len(),
            _ => 1,
        };
        self.back.iter().map(of).sum()
    }
}

/// Cells kept for undoing: past it the oldest changes stay done.
const KEPT: usize = 10_000_000;

/// A sheet's rows with their places, in order: 32 bytes each. With it the row
/// at a place, and the place of a row, are found without asking the database.
type Order = Vec<(Place, Id)>;

/// What steps do to the order of rows.
enum Moved {
    In(Id, Order),
    Out(Id, HashSet<Id>),
    To(Id, HashMap<Id, Place>),
}

/// The most cells wrong that are named.
const NAMED: usize = 100;

/// An open workbook.
pub struct Workbook {
    engine: Engine,
    sheets: Vec<Sheet>,
    columns: Vec<Column>,
    undo: Vec<Done>,
    redo: Vec<Done>,
    /// Of the sheets looked at so far.
    orders: HashMap<Id, Order>,
    /// The windows, and the sheet each is over.
    views: HashMap<u64, Id>,
    next_view: u64,
}

impl Workbook {
    /// A new one, gone with this value.
    pub fn in_memory() -> Result<Self, Fault> {
        Self::over(Engine::in_memory()?)
    }

    /// The one whose database is in `folder`; a new one if nothing is there.
    pub fn open(folder: &Path) -> Result<Self, Fault> {
        Self::over(Engine::open(folder)?)
    }

    fn over(mut engine: Engine) -> Result<Self, Fault> {
        step::prepare(&mut engine)?;
        let (sheets, columns) = (step::sheets(&mut engine)?, step::columns(&mut engine)?);
        Ok(Self {
            engine,
            sheets,
            columns,
            undo: vec![],
            redo: vec![],
            orders: HashMap::new(),
            views: HashMap::new(),
            next_view: 1,
        })
    }

    /// Its database.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// The sheets, in order.
    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        self.sheets.iter().filter(|s| !s.deleted)
    }

    /// The columns of a sheet, in order.
    pub fn columns(&self, sheet: Id) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(move |c| c.sheet == sheet && !c.deleted)
    }

    /// Those of a sheet that are deleted too.
    pub(crate) fn every_column(&self, sheet: Id) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(move |c| c.sheet == sheet)
    }

    /// How many changes were ever made to it, those undone counted twice.
    pub fn changes(&mut self) -> Result<u64, Fault> {
        let r = self.engine.rows("SELECT value FROM wb_meta WHERE key = 'changes'", &[])?;
        Ok(r.first().and_then(|r| r[0].as_ref()?.parse().ok()).unwrap_or(0))
    }

    /// Its sheets and columns, and what would be undone and redone.
    pub fn describe(&self) -> Value {
        let columns = |s: &Sheet| -> Vec<Value> {
            self.columns(s.id)
                .map(|c| json!({"id": c.id, "name": c.name, "kind": c.kind, "rules": c.rules}))
                .collect()
        };
        json!({
            "sheets": self.sheets()
                .map(|s| json!({"id": s.id, "name": s.name, "columns": columns(s)}))
                .collect::<Vec<_>>(),
            "undo": self.undo.last().map(|d| d.what),
            "redo": self.redo.last().map(|d| d.what),
        })
    }

    /// Makes a change; the ids of what is new, in order.
    pub fn change(&mut self, change: &Change) -> Result<Vec<Id>, Fault> {
        let (steps, new) = self.plan(change)?;
        self.done(change.name(), steps)?;
        Ok(new)
    }

    /// Does steps as one change, which can be taken back.
    pub(crate) fn done(&mut self, what: &'static str, steps: Vec<Step>) -> Result<(), Fault> {
        let back = self.go(steps)?;
        // What changed nothing is nothing to undo.
        if !back.is_empty() {
            self.redo.clear();
            self.undo.push(Done { what, back });
            let mut size = 0;
            let keep = self.undo.iter().rev().take_while(|d| {
                size += d.size();
                size <= KEPT
            });
            let old = self.undo.len() - keep.count();
            self.undo.drain(..old);
        }
        Ok(())
    }

    /// From here on nothing before can be taken back.
    pub fn forget_undo(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// How many changes can be taken back.
    pub fn undoable(&self) -> usize {
        self.undo.len()
    }

    /// Takes the last change back; whether there was one.
    pub fn undo(&mut self) -> Result<bool, Fault> {
        let Some(d) = self.undo.pop() else { return Ok(false) };
        match self.go(d.back.clone()) {
            Ok(back) => self.redo.push(Done { what: d.what, back }),
            Err(e) => {
                self.undo.push(d);
                return Err(e);
            }
        }
        Ok(true)
    }

    /// Does again what was last taken back; whether there was one.
    pub fn redo(&mut self) -> Result<bool, Fault> {
        let Some(d) = self.redo.pop() else { return Ok(false) };
        match self.go(d.back.clone()) {
            Ok(back) => self.undo.push(Done { what: d.what, back }),
            Err(e) => {
                self.redo.push(d);
                return Err(e);
            }
        }
        Ok(true)
    }

    /// Does all the steps or none; what undoes them.
    fn go(&mut self, steps: Vec<Step>) -> Result<Vec<Step>, Fault> {
        let described = steps.iter().any(|s| matches!(s, Step::Sheet(_) | Step::Column(_)));
        let moved: Vec<Moved> = steps
            .iter()
            .filter_map(|s| match s {
                Step::Insert { sheet, rows, .. } => {
                    Some(Moved::In(*sheet, rows.iter().map(|r| (r.place, r.id)).collect()))
                }
                Step::Delete { sheet, rows } => Some(Moved::Out(*sheet, rows.iter().copied().collect())),
                Step::Places { sheet, places } => Some(Moved::To(*sheet, places.iter().copied().collect())),
                _ => None,
            })
            .collect();
        let back = self.engine.together(|e| {
            let mut back = vec![];
            for s in steps {
                back.extend(s.go(e)?);
            }
            back.retain(|b| match b {
                Step::Cells { cells, .. } => !cells.is_empty(),
                Step::Insert { rows, .. } => !rows.is_empty(),
                Step::Delete { rows, .. } => !rows.is_empty(),
                Step::Places { places, .. } => !places.is_empty(),
                _ => true,
            });
            back.reverse();
            if !back.is_empty() {
                e.rows("UPDATE wb_meta SET value = (value::bigint + 1)::text WHERE key = 'changes'", &[])?;
            }
            Ok(back)
        })?;
        if described {
            self.sheets = step::sheets(&mut self.engine)?;
            self.columns = step::columns(&mut self.engine)?;
        }
        self.follow(moved);
        Ok(back)
    }

    // -------------------------------------------------------------- planning

    fn sheet(&self, id: Id) -> Result<&Sheet, Fault> {
        self.sheets().find(|s| s.id == id).ok_or_else(|| Fault::new("no_sheet", format!("no sheet {id}")))
    }

    fn column(&self, id: Id) -> Result<&Column, Fault> {
        let c = self.columns.iter().find(|c| c.id == id && !c.deleted);
        let c = c.ok_or_else(|| Fault::new("no_column", format!("no column {id}")))?;
        self.sheet(c.sheet)?;
        Ok(c)
    }

    /// Places among `all`, in order, for `id` before one of them or last: its
    /// own, and where there was no room, new ones for all the others. None if
    /// it stands there already.
    fn arrange(
        all: impl Iterator<Item = (Id, Place)>,
        before: Option<Id>,
        id: Id,
    ) -> Result<Vec<(Id, Place)>, Fault> {
        let mut all: Vec<_> = all.collect();
        if let Some(now) = all.iter().position(|(i, _)| *i == id) {
            if before == Some(id) || before == all.get(now + 1).map(|n| n.0) {
                return Ok(vec![]);
            }
            all.remove(now);
        }
        let at = match before {
            None => all.len(),
            Some(b) => all.iter().position(|(i, _)| *i == b).ok_or("it is put before what is not there")?,
        };
        let (lo, hi) = (at.checked_sub(1).map(|i| all[i].1), all.get(at).map(|b| b.1));
        if let Some(p) = Place::between(lo, hi, 1) {
            return Ok(vec![(id, p[0])]);
        }
        let places = Place::between(None, None, all.len() + 1).ok_or("no room at all")?;
        let mut ids: Vec<Id> = all.into_iter().map(|a| a.0).collect();
        ids.insert(at, id);
        Ok(ids.into_iter().zip(places).collect())
    }

    /// The steps that put `s`, new or not, before another.
    fn put_sheet(&self, s: Sheet, before: Option<Id>) -> Result<Vec<Step>, Fault> {
        // Those deleted keep their places, so that they come back to them.
        let all = self.sheets.iter().map(|s| (s.id, s.place));
        let put = Self::arrange(all, before, s.id)?.into_iter().filter_map(|(id, place)| {
            let of = if id == s.id { &s } else { self.sheets.iter().find(|o| o.id == id)? };
            Some(Step::Sheet(Sheet { place, ..of.clone() }))
        });
        Ok(put.collect())
    }

    /// The same for a column.
    fn put_column(&self, c: Column, before: Option<Id>) -> Result<Vec<Step>, Fault> {
        let all = self.columns.iter().filter(|o| o.sheet == c.sheet).map(|c| (c.id, c.place));
        let put = Self::arrange(all, before, c.id)?.into_iter().filter_map(|(id, place)| {
            let of = if id == c.id { &c } else { self.columns.iter().find(|o| o.id == id)? };
            Some(Step::Column(Column { place, ..of.clone() }))
        });
        Ok(put.collect())
    }

    fn plan(&mut self, change: &Change) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let sheet_name = |name: &str, but: Option<Id>| {
            named(name, self.sheets().filter(|s| Some(s.id) != but).map(|s| s.name.as_str()))
        };
        let column_name = |name: &str, sheet: Id, but: Option<Id>| {
            named(name, self.columns(sheet).filter(|c| Some(c.id) != but).map(|c| c.name.as_str()))
        };
        Ok(match change {
            Change::AddSheet { name, before } => {
                let id = Id::new();
                let s = Sheet { id, name: sheet_name(name, None)?, place: Place::ZERO, deleted: false };
                let mut steps = vec![Step::Table(id)];
                steps.extend(self.put_sheet(s, *before)?);
                (steps, vec![id])
            }
            Change::RenameSheet { sheet, name } => {
                let s = self.sheet(*sheet)?.clone();
                let name = sheet_name(name, Some(s.id))?;
                (if name == s.name { vec![] } else { vec![Step::Sheet(Sheet { name, ..s })] }, vec![])
            }
            Change::MoveSheet { sheet, before } => {
                (self.put_sheet(self.sheet(*sheet)?.clone(), *before)?, vec![])
            }
            Change::DeleteSheet { sheet } => {
                let s = self.sheet(*sheet)?.clone();
                (vec![Step::Sheet(Sheet { deleted: true, ..s })], vec![])
            }
            Change::AddColumn { sheet, name, kind, rules, before } => {
                self.sheet(*sheet)?;
                let id = Id::new();
                let c = Column {
                    id,
                    sheet: *sheet,
                    name: column_name(name, *sheet, None)?,
                    place: Place::ZERO,
                    deleted: false,
                    kind: *kind,
                    field: format!("c_{}", id.plain()),
                    rules: rules.clone().checked(*kind)?,
                };
                let f = Step::Field { sheet: *sheet, field: c.field.clone(), kind: *kind };
                let mut steps = vec![f];
                steps.extend(self.put_column(c, *before)?);
                (steps, vec![id])
            }
            Change::RenameColumn { column, name } => {
                let c = self.column(*column)?.clone();
                let name = column_name(name, c.sheet, Some(c.id))?;
                (if name == c.name { vec![] } else { vec![Step::Column(Column { name, ..c })] }, vec![])
            }
            Change::MoveColumn { column, before } => {
                (self.put_column(self.column(*column)?.clone(), *before)?, vec![])
            }
            Change::DeleteColumn { column } => {
                let c = self.column(*column)?.clone();
                (vec![Step::Column(Column { deleted: true, ..c })], vec![])
            }
            Change::SetRules { column, rules } => {
                let c = self.column(*column)?.clone();
                let rules = rules.clone().checked(c.kind)?;
                (vec![Step::Column(Column { rules, ..c })], vec![])
            }
            Change::AddRows { sheet, rows, before } => return self.plan_rows(*sheet, rows, *before),
            Change::DeleteRows { sheet, rows } => {
                self.sheet(*sheet)?;
                (vec![Step::Delete { sheet: *sheet, rows: rows.clone() }], vec![])
            }
            Change::SetCells { sheet, cells } => {
                self.sheet(*sheet)?;
                (self.plan_cells(*sheet, cells)?, vec![])
            }
        })
    }

    /// The columns of a sheet, by id.
    fn by_id(&self, sheet: Id) -> HashMap<Id, &Column> {
        self.columns(sheet).map(|c| (c.id, c)).collect()
    }

    fn plan_cells(&self, sheet: Id, cells: &[Set]) -> Result<Vec<Step>, Fault> {
        let columns = self.by_id(sheet);
        let mut by: BTreeMap<Id, BTreeMap<Id, Option<String>>> = BTreeMap::new();
        let mut wrong = Wrong::default();
        for c in cells {
            let column = columns.get(&c.column).ok_or_else(|| no_column(c.column))?;
            match column.rules.check(column.kind, c.value.as_deref()) {
                // Named twice, the last one holds.
                Ok(v) => drop(by.entry(c.column).or_default().insert(c.row, v)),
                Err(f) => wrong.add(json!(c.row), c.column, f),
            }
        }
        wrong.none()?;
        Ok(by
            .into_iter()
            .map(|(id, cells)| Step::Cells {
                sheet,
                field: columns[&id].field.clone(),
                kind: columns[&id].kind,
                cells: cells.into_iter().map(|(row, value)| Cell { row, value, over: None }).collect(),
            })
            .collect())
    }

    fn plan_rows(
        &mut self,
        sheet: Id,
        rows: &[BTreeMap<Id, String>],
        before: Option<Id>,
    ) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        self.sheet(sheet)?;
        let used: std::collections::BTreeSet<Id> = rows.iter().flat_map(|r| r.keys().copied()).collect();
        let columns = self.by_id(sheet);
        let used: Vec<&Column> = used
            .iter()
            .map(|id| columns.get(id).copied().ok_or_else(|| no_column(*id)))
            .collect::<Result<_, _>>()?;
        let mut wrong = Wrong::default();
        let mut values = Vec::with_capacity(rows.len());
        for (i, r) in rows.iter().enumerate() {
            values.push(
                used.iter()
                    .map(|c| {
                        // What is not given is filled in later, required or not.
                        let v = r.get(&c.id)?;
                        c.rules.check(c.kind, Some(v)).unwrap_or_else(|f| {
                            wrong.add(json!(i), c.id, f);
                            None
                        })
                    })
                    .collect::<Row>(),
            );
        }
        wrong.none()?;
        let fields = used.iter().map(|c| (c.field.clone(), c.kind)).collect();
        let (mut steps, places) = self.room(sheet, before, rows.len())?;
        let ids: Vec<Id> = rows.iter().map(|_| Id::new()).collect();
        let kept = ids.iter().zip(places).zip(values);
        let kept = kept.map(|((id, place), values)| Kept { id: *id, place, values }).collect();
        steps.push(Step::Insert { sheet, fields, rows: kept });
        Ok((steps, ids))
    }

    /// Places for `n` rows before one, or last; and what has to be moved for
    /// them first.
    pub(crate) fn room(
        &mut self,
        sheet: Id,
        before: Option<Id>,
        n: usize,
    ) -> Result<(Vec<Step>, Vec<Place>), Fault> {
        let all = self.order(sheet)?;
        let at = match before {
            None => all.len(),
            Some(b) => all
                .iter()
                .position(|r| r.1 == b)
                .ok_or_else(|| Fault::new("no_row", format!("no row {b}")))?,
        };
        let place = |at: usize| all.get(at).map(|r| r.0);
        if let Some(p) = Place::between(at.checked_sub(1).and_then(place), place(at), n) {
            return Ok((vec![], p));
        }
        // The rows around are spread out: a few, or as many as it takes.
        let mut around = 100;
        loop {
            let (from, to) = (at.saturating_sub(around), (at + around).min(all.len()));
            // Those beyond stay, and are the limits.
            let (lo, hi) = (from.checked_sub(1).and_then(place), place(to));
            if let Some(new) = Place::between(lo, hi, to - from + n) {
                let (first, rest) = new.split_at(at - from);
                let (new, last) = rest.split_at(n);
                let places =
                    all[from..to].iter().map(|r| r.1).zip(first.iter().chain(last).copied()).collect();
                return Ok((vec![Step::Places { sheet, places }], new.to_vec()));
            }
            around *= 10;
        }
    }

    /// A sheet's rows in order.
    pub(crate) fn order(&mut self, sheet: Id) -> Result<&Order, Fault> {
        if !self.orders.contains_key(&sheet) {
            let all = self
                .engine
                .order(&format!("SELECT place, id FROM {} ORDER BY place, id", step::table(sheet)))?;
            self.orders.insert(sheet, all);
        }
        Ok(&self.orders[&sheet])
    }

    // --------------------------------------------------------------- windows

    /// Opens a window over a sheet: its number, and how many rows it has.
    pub fn view(&mut self, sheet: Id) -> Result<(u64, usize), Fault> {
        self.sheet(sheet)?;
        let (n, count) = (self.next_view, self.order(sheet)?.len());
        self.views.insert(n, sheet);
        self.next_view += 1;
        Ok((n, count))
    }

    /// Closes a window.
    pub fn close_view(&mut self, view: u64) {
        self.views.remove(&view);
    }

    /// The sheet a window is over.
    pub(crate) fn seen(&self, view: u64) -> Result<Id, Fault> {
        self.views.get(&view).copied().ok_or_else(|| Fault::new("no_view", format!("no window {view}")))
    }

    /// How many rows are in a window.
    pub fn count(&mut self, view: u64) -> Result<usize, Fault> {
        let sheet = self.seen(view)?;
        Ok(self.order(sheet)?.len())
    }

    /// Where in a window a row is, so that the selection stays on it.
    pub fn find(&mut self, view: u64, row: Id) -> Result<Option<usize>, Fault> {
        let sheet = self.seen(view)?;
        Ok(self.order(sheet)?.iter().position(|r| r.1 == row))
    }

    /// `count` rows of a window from the `from`th: each its id, and its
    /// values in the order of [`Workbook::columns`].
    pub fn rows(&mut self, view: u64, from: usize, count: usize) -> Result<Vec<(Id, Row)>, Fault> {
        let sheet = self.seen(view)?;
        let all = self.order(sheet)?;
        let to = from.saturating_add(count).min(all.len());
        let ids: Vec<Id> = all.get(from..to).unwrap_or_default().iter().map(|r| r.1).collect();
        let what: String = self.columns(sheet).map(|c| format!(", t.{}::text", c.field)).collect();
        let mut all = step::look(&mut self.engine, &step::table(sheet), &what, &ids)?;
        Ok(ids.into_iter().filter_map(|id| Some((id, all.remove(&id)?))).collect())
    }

    /// Brings the orders and the windows after what was done.
    fn follow(&mut self, moved: Vec<Moved>) {
        // A sheet that is gone is seen no more.
        let there: HashSet<Id> = self.sheets().map(|s| s.id).collect();
        self.views.retain(|_, sheet| there.contains(sheet));
        for m in moved {
            let (Moved::In(sheet, _) | Moved::Out(sheet, _) | Moved::To(sheet, _)) = &m;
            // One not looked at yet is read when it is.
            let Some(all) = self.orders.get_mut(sheet) else { continue };
            match m {
                Moved::In(_, new) => match new[..] {
                    [one] => all.insert(all.partition_point(|r| *r < one), one),
                    _ => {
                        all.extend(new);
                        // Two runs, each in order: they are only merged.
                        all.sort();
                    }
                },
                Moved::Out(_, gone) => all.retain(|r| !gone.contains(&r.1)),
                Moved::To(_, places) => {
                    for r in all.iter_mut() {
                        if let Some(p) = places.get(&r.1) {
                            r.0 = *p;
                        }
                    }
                    all.sort();
                }
            }
        }
    }
}

fn no_column(id: Id) -> Fault {
    Fault::new("no_column", format!("no column {id} in this sheet"))
}

/// A name without spaces around, if none of `others` is the same but for case.
fn named<'a>(name: &str, mut others: impl Iterator<Item = &'a str>) -> Result<String, Fault> {
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err(Fault::new("no_name", "a name has to be given".into()));
    }
    if name.chars().count() > 100 {
        return Err(Fault::new("long_name", "a name has at most 100 characters".into()).with("limit", 100));
    }
    if others.any(|o| o.to_lowercase() == name.to_lowercase()) {
        return Err(Fault::new("name_taken", format!("there is a `{name}` already")).with("name", name));
    }
    Ok(name.into())
}

/// The cells that cannot be written, and why.
#[derive(Default)]
pub(crate) struct Wrong {
    count: usize,
    cells: Vec<Value>,
    first: Option<Fault>,
}

impl Wrong {
    pub fn add(&mut self, row: Value, column: Id, f: Fault) {
        self.count += 1;
        if self.cells.len() < NAMED {
            self.cells.push(json!({"row": row, "column": column, "code": f.code, "with": f.with}));
        }
        self.first.get_or_insert(f);
    }

    /// The first one's reason, with all of them.
    pub fn none(self) -> Result<(), Fault> {
        match self.first {
            None => Ok(()),
            Some(f) => Err(f.with("count", self.count).with("cells", self.cells)),
        }
    }
}
