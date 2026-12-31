// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How cells look, and whether they are locked: set for the workbook, a
//! sheet, a column, a row or a cell. The narrower one wins, property by
//! property.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::area::Area;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::step::{self, Step};
use crate::typed::Language;
use crate::when::Named;
use crate::workbook::Workbook;

/// The properties, each a column of the table: what one user sets does not
/// undo what another did.
pub const PROPERTIES: [&str; 27] = [
    "bold",
    "italic",
    "underline",
    "strike",
    "font",
    "size",
    "color",
    "fill",
    "align",
    "valign",
    "indent",
    "wrap",
    "border_top",
    "border_right",
    "border_bottom",
    "border_left",
    "decimals",
    "grouped",
    "unit",
    "dates",
    "locked",
    "hidden",
    "formula_hidden",
    "left_out",
    "named",
    "not_for_ai",
    "merged",
];

/// Those that say what can be done with a cell, not how it looks.
pub const SWITCHES: [&str; 5] = ["locked", "hidden", "formula_hidden", "left_out", "not_for_ai"];

/// The colours that have a light and a dark form; the window knows them.
const COLORS: [&str; 10] =
    ["gray", "brown", "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"];

/// What is set somewhere: values by property.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Style(BTreeMap<String, String>);

impl Style {
    /// Nothing is set.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn unchecked(all: BTreeMap<String, String>) -> Self {
        Self(all)
    }

    /// What is set, in the order of the names.
    pub fn all(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// One property.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub(crate) fn put(&mut self, name: &str, value: String) {
        self.0.insert(name.into(), value);
    }

    pub(crate) fn drop(&mut self, name: &str) {
        self.0.remove(name);
    }

    fn is(&self, name: &str) -> bool {
        self.get(name) == Some("true")
    }

    /// What `narrower` sets lies over this, and below that what the look it names does.
    fn under(&mut self, narrower: &Self, named: &[Named]) {
        if let Some(n) = narrower.get("named").and_then(|n| {
            let id: Id = n.parse().ok()?;
            named.iter().find(|n| n.id == id && !n.deleted)
        }) {
            self.0.extend(n.style.0.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        self.0.extend(narrower.0.iter().map(|(k, v)| (k.clone(), v.clone())));
    }

    /// Sets some properties; null takes one away.
    fn set(&mut self, what: &BTreeMap<String, Option<String>>) {
        for (k, v) in what {
            match v {
                Some(v) => drop(self.0.insert(k.clone(), v.clone())),
                None => drop(self.0.remove(k)),
            }
        }
    }
}

fn is_color(v: &str) -> bool {
    COLORS.contains(&v)
        || v.strip_prefix('#').is_some_and(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether a property can have this value: a file may come from anywhere, and
/// the window reads what is in it.
pub fn check(name: &str, value: &str) -> Result<(), Fault> {
    let whole = |from: u32, to: u32| {
        value.parse::<u32>().is_ok_and(|n| (from..=to).contains(&n) && value == n.to_string())
    };
    let words = |max: usize| value.chars().count() <= max && !value.chars().any(char::is_control);
    let fine = match name {
        "bold" | "italic" | "underline" | "strike" | "wrap" | "grouped" | "locked" | "hidden"
        | "formula_hidden" | "left_out" | "not_for_ai" => {
            matches!(value, "true" | "false")
        }
        "named" => value.parse::<Id>().is_ok_and(|i| i.to_string() == value),
        "merged" => crate::merge::corner(value).is_some(),
        "font" => !value.is_empty() && words(60),
        "size" => whole(6, 72),
        "color" => is_color(value) || value == "none",
        "fill" => is_color(value) || value == "none",
        "align" => matches!(value, "left" | "center" | "right"),
        "valign" => matches!(value, "top" | "middle" | "bottom"),
        "indent" => whole(0, 15),
        "decimals" => whole(0, 15),
        "unit" => words(8),
        "dates" => matches!(value, "numeric" | "long" | "weekday" | "month"),
        _ if name.starts_with("border_") => {
            let (line, color) = value.split_once(' ').map_or((value, None), |(l, c)| (l, Some(c)));
            matches!(line, "none" | "thin" | "medium" | "thick" | "dashed" | "dotted" | "double")
                && color.is_none_or(is_color)
        }
        _ => false,
    };
    let fine = fine && PROPERTIES.contains(&name);
    fine.then_some(()).ok_or_else(|| Fault::new("no_such_look", format!("`{name}` cannot be `{value}`")))
}

/// What a style is set for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// All of the workbook.
    Book,
    /// A sheet.
    Sheet(Id),
    /// A column.
    Column(Id),
    /// A row.
    Row(Id),
    /// A cell: its row, and its column.
    Cell(Id, Id),
}

impl Target {
    /// Its key in the table.
    fn key(self) -> String {
        match self {
            Self::Book => "b".into(),
            Self::Sheet(s) => format!("s{}", s.plain()),
            Self::Column(c) => format!("c{}", c.plain()),
            Self::Row(r) => format!("r{}", r.plain()),
            Self::Cell(r, c) => format!("x{}{}", r.plain(), c.plain()),
        }
    }

    pub(crate) fn of_key(k: &str) -> Option<Self> {
        let id = |s: &str| s.parse::<Id>().ok().filter(|i| i.plain() == s);
        Some(match (k.get(..1)?, k.get(1..)?) {
            ("b", "") => Self::Book,
            ("s", r) => Self::Sheet(id(r)?),
            ("c", r) => Self::Column(id(r)?),
            ("r", r) => Self::Row(id(r)?),
            ("x", r) => Self::Cell(id(r.get(..32)?)?, id(r.get(32..)?)?),
            _ => return None,
        })
    }

    fn row(self) -> Option<Id> {
        match self {
            Self::Row(r) | Self::Cell(r, _) => Some(r),
            _ => None,
        }
    }

    fn column(self) -> Option<Id> {
        match self {
            Self::Column(c) | Self::Cell(_, c) => Some(c),
            _ => None,
        }
    }
}

/// How wide a selection is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Its cells.
    Cells,
    /// Its rows, all of each.
    Rows,
    /// Its columns.
    Columns,
    /// The sheet.
    Sheet,
    /// The workbook.
    Book,
}

/// The table, made in a workbook that has none.
pub fn tables() -> Vec<String> {
    let all: String = PROPERTIES.iter().map(|p| format!(", {p} text")).collect();
    let mut out = vec![
        format!(
            "CREATE TABLE IF NOT EXISTS wb_style (at text PRIMARY KEY, sheet uuid, col uuid, line uuid{all})"
        ),
        "CREATE INDEX IF NOT EXISTS wb_style_line ON wb_style (line)".into(),
    ];
    // These came after the first files were made.
    let later = SWITCHES[1..].iter().chain(&["named", "merged"]);
    out.extend(later.map(|p| format!("ALTER TABLE wb_style ADD COLUMN IF NOT EXISTS {p} text")));
    out
}

/// Cells that can be given a look one by one at a time.
const CELLS: usize = 200_000;

/// The styles `which` chooses.
fn read(e: &mut Engine, which: &str, with: &[&str]) -> Result<Vec<(Target, Style)>, Fault> {
    let names = PROPERTIES.join(", ");
    let rows = e.rows(&format!("SELECT at, {names} FROM wb_style {which}"), with)?;
    rows.into_iter()
        .map(|mut r| {
            let at = r.remove(0).ok_or("a style without a key")?;
            let at =
                Target::of_key(&at).ok_or_else(|| Fault::new("damaged", format!("`{at}` has no look")))?;
            let mut s = Style::default();
            for (name, v) in PROPERTIES.iter().zip(r) {
                if let Some(v) = v {
                    check(name, &v).map_err(|f| Fault::new("damaged", f.to_string()))?;
                    s.0.insert((*name).into(), v);
                }
            }
            Ok((at, s))
        })
        .collect()
}

/// Those of the workbook, its sheets and columns.
pub fn wide(e: &mut Engine) -> Result<HashMap<Target, Style>, Fault> {
    Ok(read(e, "WHERE line IS NULL", &[])?.into_iter().collect())
}

/// Those of some rows and of their cells.
fn of_rows(e: &mut Engine, rows: &[Id]) -> Result<HashMap<Target, Style>, Fault> {
    if rows.is_empty() {
        return Ok(HashMap::new());
    }
    let mut all = HashMap::new();
    for part in rows.chunks(step::KEYS) {
        all.extend(read(e, "WHERE line = ANY($1::uuid[])", &[&step::list(part.iter().copied())])?);
    }
    Ok(all)
}

/// Sets what each of these has, all of it; what undoes that.
pub fn go(e: &mut Engine, sheet: Id, styles: Vec<(Target, Style)>) -> Result<Vec<(Target, Style)>, Fault> {
    let mut back = vec![];
    for part in styles.chunks(20_000) {
        let keys = json!(part.iter().map(|s| s.0.key()).collect::<Vec<_>>()).to_string();
        let those = "json_array_elements_text($1::json) AS k(at)";
        let old: HashMap<Target, Style> =
            read(e, &format!("WHERE at IN (SELECT k.at FROM {those})"), &[&keys])?.into_iter().collect();
        let part: Vec<&(Target, Style)> =
            part.iter().filter(|(t, s)| old.get(t).unwrap_or(&Style::default()) != s).collect();
        if part.is_empty() {
            continue;
        }
        back.extend(part.iter().map(|(t, _)| (*t, old.get(t).cloned().unwrap_or_default())));
        let keys = json!(part.iter().map(|s| s.0.key()).collect::<Vec<_>>()).to_string();
        if !old.is_empty() {
            e.rows(&format!("DELETE FROM wb_style USING {those} WHERE wb_style.at = k.at"), &[&keys])?;
        }
        // Only of what some of them have: most columns are empty.
        let used: Vec<&str> =
            PROPERTIES.iter().copied().filter(|p| part.iter().any(|(_, s)| s.get(p).is_some())).collect();
        let rows: Vec<Value> = part
            .iter()
            .filter(|(_, s)| !s.is_empty())
            .map(|(t, s)| {
                let whose = if *t == Target::Book { None } else { Some(sheet) };
                let head = [json!(t.key()), json!(whose), json!(t.column()), json!(t.row())];
                head.into_iter().chain(used.iter().map(|p| json!(s.get(p)))).collect()
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        let values: String = (0..used.len()).map(|i| format!(", x->>{}", i + 4)).collect();
        let names: String = used.iter().map(|p| format!(", {p}")).collect();
        e.rows(
            &format!(
                "INSERT INTO wb_style (at, sheet, col, line{names}) SELECT x->>0, (x->>1)::uuid, (x->>2)::uuid, (x->>3)::uuid{values} \
                 FROM json_array_elements($1::json) AS x"
            ),
            &[&Value::from(rows).to_string()],
        )?;
    }
    Ok(back)
}

/// The looks of the rows of a window: the different ones, the first being
/// none, and for each row which one each cell has.
pub struct Looks {
    /// Each once.
    pub each: Vec<Style>,
    /// By row and column; no list for a row all of whose cells have none.
    pub cells: Vec<Option<Vec<usize>>>,
}

impl Workbook {
    /// What the levels above a cell's row give it.
    pub(crate) fn above(&self, sheet: Id, column: Id) -> Style {
        let mut s = Style::default();
        for t in [Target::Book, Target::Sheet(sheet), Target::Column(column)] {
            if let Some(o) = self.wide_styles().get(&t) {
                s.under(o, &self.named);
            }
        }
        s
    }

    /// How the cells of these rows of a window look.
    pub fn looks(&mut self, view: u64, rows: &[Id]) -> Result<Looks, Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?;
        let above: Vec<Style> = columns.iter().map(|c| self.above(sheet, c.id)).collect();
        let own = of_rows(self.engine_mut(), rows)?;
        // By row, what conditions give its cells: the first one's last, over the others.
        let mut held: HashMap<Id, Vec<(Vec<Id>, Style)>> = HashMap::new();
        for (columns, style, rows) in self.holding_in(sheet, rows)?.into_iter().rev() {
            for r in rows {
                held.entry(r).or_default().push((columns.clone(), style.clone()));
            }
        }
        let named = &self.named;
        let mut each = vec![Style::default()];
        let mut place = |s: Style| {
            each.iter().position(|e| *e == s).unwrap_or_else(|| {
                each.push(s);
                each.len() - 1
            })
        };
        // Most rows have nothing of their own.
        let plain: Vec<usize> = above.iter().map(|s| place(s.clone())).collect();
        let styled: HashSet<Id> = own.keys().filter_map(|t| t.row()).chain(held.keys().copied()).collect();
        let cells = rows
            .iter()
            .map(|r| {
                let list: Vec<usize> = if styled.contains(r) {
                    let row = own.get(&Target::Row(*r));
                    let of = |(c, (above, plain)): (&step::Column, (&Style, &usize))| {
                        let cell = own.get(&Target::Cell(*r, c.id));
                        let held = held.get(r).into_iter().flatten();
                        let held: Vec<&Style> = held
                            .filter(|(of, _)| of.is_empty() || of.contains(&c.id))
                            .map(|(_, s)| s)
                            .collect();
                        if row.is_none() && cell.is_none() && held.is_empty() {
                            return *plain;
                        }
                        let mut s = above.clone();
                        row.into_iter().chain(held).chain(cell).for_each(|o| s.under(o, named));
                        // Where cells are merged is told by itself.
                        s.drop(crate::merge::MERGED);
                        place(s)
                    };
                    columns.iter().zip(above.iter().zip(&plain)).map(of).collect()
                } else {
                    plain.clone()
                };
                list.iter().any(|i| *i > 0).then_some(list)
            })
            .collect();
        Ok(Looks { each, cells })
    }

    /// Whether anything in a sheet is locked.
    pub fn any_locked(&mut self, sheet: Id) -> Result<bool, Fault> {
        let sql = "SELECT at FROM wb_style WHERE locked = 'true' AND (sheet = $1::uuid OR at = 'b') LIMIT 1";
        Ok(!self.engine_mut().rows(sql, &[&sheet.to_string()])?.is_empty())
    }

    /// How one cell looks, and which level each property of that comes from.
    /// Beyond the last row or column, what it would have there.
    pub fn look_of(&mut self, view: u64, row: usize, column: usize) -> Result<Value, Fault> {
        let sheet = self.seen(view)?;
        let column = self.columns_seen(view)?.get(column).map(|c| c.id);
        let row = self.ids(view, row, row + 1)?.pop();
        let own = of_rows(self.engine_mut(), row.as_slice())?;
        let (mut s, mut from) = (Style::default(), BTreeMap::new());
        let mut held = Style::default();
        for (of, style, rows) in self.holding_in(sheet, row.as_slice())?.into_iter().rev() {
            if !rows.is_empty() && (of.is_empty() || column.is_some_and(|c| of.contains(&c))) {
                held.under(&style, &[]);
            }
        }
        let levels = [
            ("book", Some(Target::Book)),
            ("sheet", Some(Target::Sheet(sheet))),
            ("column", column.map(Target::Column)),
            ("row", row.map(Target::Row)),
            ("cell", row.zip(column).map(|(r, c)| Target::Cell(r, c))),
        ];
        for (name, t) in levels {
            // Above what is inherited, below what the cell has.
            if name == "cell" {
                s.under(&held, &[]);
                from.extend(held.0.keys().map(|k| (k.clone(), "condition")));
            }
            let Some(o) = t.and_then(|t| self.wide_styles().get(&t).or_else(|| own.get(&t))) else {
                continue;
            };
            let mut all = Style::default();
            all.under(o, &self.named);
            from.extend(all.0.keys().map(|k| (k.clone(), name)));
            s.under(&all, &[]);
        }
        Ok(json!({"style": s, "from": from}))
    }

    /// What an area at a level is: the workbook, or its rows, cells…
    fn targets(&mut self, view: u64, at: Area, level: Level) -> Result<Vec<Target>, Fault> {
        let sheet = self.seen(view)?;
        let columns: Vec<Id> = self.columns_seen(view)?.iter().map(|c| c.id).collect();
        let columns = columns.get(at.left..at.right.min(columns.len())).unwrap_or_default();
        Ok(match level {
            Level::Book => vec![Target::Book],
            Level::Sheet => vec![Target::Sheet(sheet)],
            Level::Columns => columns.iter().map(|c| Target::Column(*c)).collect(),
            Level::Rows | Level::Cells => {
                let rows = self.ids(view, at.top, at.bottom)?;
                let wide = if level == Level::Rows { 1 } else { columns.len() };
                if rows.len() * wide > CELLS {
                    return Err(Fault::new("too_many_cells", "too many cells to format one by one".into())
                        .with("limit", CELLS));
                }
                if level == Level::Rows {
                    rows.into_iter().map(Target::Row).collect()
                } else {
                    rows.iter().flat_map(|r| columns.iter().map(|c| Target::Cell(*r, *c))).collect()
                }
            }
        })
    }

    /// The styles some rows of the table have.
    pub(crate) fn styles_where(&mut self, which: &str, with: &[&str]) -> Result<Vec<(Target, Style)>, Fault> {
        read(self.engine_mut(), which, with)
    }

    /// What these have of their own.
    pub(crate) fn own(&mut self, targets: &[Target]) -> Result<HashMap<Target, Style>, Fault> {
        let mut rows: Vec<Id> = targets.iter().filter_map(|t| t.row()).collect();
        rows.dedup();
        let mut own = self.wide_styles().clone();
        for part in rows.chunks(20_000) {
            let sql = "WHERE line IN (SELECT r::uuid FROM json_array_elements_text($1::json) AS k(r))";
            own.extend(read(self.engine_mut(), sql, &[&json!(part).to_string()])?);
        }
        Ok(own)
    }

    /// Sets properties of an area at a level; null takes one away there, and
    /// what lies above shows.
    pub fn set_style(
        &mut self,
        view: u64,
        at: Area,
        level: Level,
        what: &BTreeMap<String, Option<String>>,
    ) -> Result<(), Fault> {
        for (k, v) in what {
            match v {
                Some(v) if k == "named" => {
                    check(k, v)?;
                    self.named_look(v.parse()?)?;
                }
                Some(v) => check(k, v)?,
                None if PROPERTIES.contains(&&k[..]) => {}
                None => return Err(Fault::new("no_such_look", format!("no `{k}`"))),
            }
        }
        if what.contains_key(crate::merge::MERGED) {
            return Err(Fault::new("no_such_look", "cells are merged by a command of its own".into()));
        }
        if what.contains_key("not_for_ai") && matches!(level, Level::Rows | Level::Cells) {
            return Err(Fault::new("whole_columns", "whole columns are kept from assistants".into()));
        }
        let targets = self.targets(view, at, level)?;
        let mut own = self.own(&targets)?;
        let styles = targets
            .into_iter()
            .map(|t| {
                let mut s = own.remove(&t).unwrap_or_default();
                s.set(what);
                (t, s)
            })
            .collect();
        let sheet = self.seen(view)?;
        self.done("set_style", vec![Step::Styles { sheet, styles }])
    }

    /// Takes away all that an area sets of its own, and what lies within it:
    /// of a column its cells' too. Locks stay.
    pub fn clear_style(&mut self, view: u64, at: Area, level: Level) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        let mut all: HashMap<Target, Style> = match level {
            Level::Cells | Level::Rows => {
                let targets = self.targets(view, at, level)?;
                let own = self.own(&targets)?;
                let rows: HashSet<Id> = targets.iter().filter_map(|t| t.row()).collect();
                let wanted: HashSet<Target> = targets.into_iter().collect();
                own.into_iter()
                    .filter(|(t, _)| {
                        wanted.contains(t)
                            || level == Level::Rows && t.row().is_some_and(|r| rows.contains(&r))
                    })
                    .collect()
            }
            Level::Columns => {
                let ids: Vec<Id> = self.targets(view, at, level)?.iter().filter_map(|t| t.column()).collect();
                read(self.engine_mut(), "WHERE col = ANY($1::uuid[])", &[&step::list(ids)])?
                    .into_iter()
                    .collect()
            }
            Level::Sheet => read(self.engine_mut(), "WHERE sheet = $1::uuid", &[&sheet.to_string()])?
                .into_iter()
                .collect(),
            Level::Book => read(self.engine_mut(), "", &[])?.into_iter().collect(),
        };
        for s in all.values_mut() {
            s.0.retain(|k, _| SWITCHES.contains(&&k[..]));
        }
        self.done("clear_style", vec![Step::Styles { sheet, styles: all.into_iter().collect() }])
    }

    /// Refuses steps that change what is locked. Undoing is let through: it
    /// brings back what there was.
    pub(crate) fn check_locks(&mut self, steps: &[Step]) -> Result<(), Fault> {
        // By sheet, what is asked about: cells by row and column, whole rows, whole columns.
        let mut locks: HashMap<Id, HashMap<Target, bool>> = HashMap::new();
        for s in steps {
            let sheet = match s {
                Step::Cells { sheet, .. } | Step::Delete { sheet, .. } => *sheet,
                Step::Column(c)
                    if c.deleted
                        || self.every_column(c.sheet).any(|o| o.id == c.id && o.formula != c.formula) =>
                {
                    c.sheet
                }
                Step::Sheet(s) if s.deleted => s.id,
                _ => continue,
            };
            if let std::collections::hash_map::Entry::Vacant(v) = locks.entry(sheet) {
                let mut of: HashMap<Target, bool> = self
                    .wide_styles()
                    .iter()
                    .filter_map(|(t, s)| Some((*t, s.get("locked")? == "true")))
                    .collect();
                // Of a few rows theirs, else all there are.
                let mut few = Some(vec![]);
                for s in steps {
                    match s {
                        Step::Cells { sheet: s, cells, .. } if *s == sheet => {
                            few.iter_mut().for_each(|f| f.extend(cells.iter().map(|c| c.row)));
                        }
                        Step::Delete { sheet: s, rows } if *s == sheet => {
                            few.iter_mut().for_each(|f| f.extend(rows));
                        }
                        Step::Column(_) | Step::Sheet(_) => few = None,
                        _ => {}
                    }
                }
                let own = match few.filter(|f| f.len() <= 500) {
                    Some(rows) => of_rows(&mut self.engine, &rows)?.into_iter().collect(),
                    None => {
                        let sql = "WHERE sheet = $1::uuid AND line IS NOT NULL AND locked IS NOT NULL";
                        read(&mut self.engine, sql, &[&sheet.to_string()])?
                    }
                };
                let own = own.into_iter().filter(|(_, s)| s.get("locked").is_some());
                of.extend(own.map(|(t, s)| (t, s.is("locked"))));
                v.insert(of);
            }
        }
        if locks.values().all(|l| !l.values().any(|on| *on)) {
            return Ok(());
        }
        let mut count = 0;
        for s in steps {
            let is = |of: &HashMap<Target, bool>, levels: &[Target]| {
                levels.iter().find_map(|t| of.get(t)).copied() == Some(true)
            };
            match s {
                Step::Cells { sheet, field, cells, .. } => {
                    let of = &locks[sheet];
                    // A field made in these steps is the column's it is made for.
                    let new = steps.iter().find_map(|s| match s {
                        Step::Column(c) if c.field == *field || c.marks.as_ref() == Some(field) => Some(c.id),
                        _ => None,
                    });
                    let there = self
                        .every_column(*sheet)
                        .find(|c| c.field == *field || c.marks.as_ref() == Some(field));
                    let there = there.map(|c| c.id);
                    let Some(c) = new.or(there) else { continue };
                    count += cells
                        .iter()
                        .filter(|x| {
                            let r = x.row;
                            is(
                                of,
                                &[
                                    Target::Cell(r, c),
                                    Target::Row(r),
                                    Target::Column(c),
                                    Target::Sheet(*sheet),
                                    Target::Book,
                                ],
                            )
                        })
                        .count();
                }
                // Another formula changes every cell of the column.
                Step::Column(c)
                    if self.every_column(c.sheet).any(|o| o.id == c.id && o.formula != c.formula) =>
                {
                    let of = &locks[&c.sheet];
                    let levels = [Target::Column(c.id), Target::Sheet(c.sheet), Target::Book];
                    let cells =
                        of.iter().any(|(t, on)| *on && matches!(t, Target::Cell(_, id) if *id == c.id));
                    count += usize::from(cells || is(of, &levels));
                }
                Step::Delete { sheet, rows } => {
                    let of = &locks[sheet];
                    let columns: Vec<Id> = self.columns(*sheet).map(|c| c.id).collect();
                    for r in rows {
                        count += columns
                            .iter()
                            .filter(|c| {
                                is(
                                    of,
                                    &[
                                        Target::Cell(*r, **c),
                                        Target::Row(*r),
                                        Target::Column(**c),
                                        Target::Sheet(*sheet),
                                        Target::Book,
                                    ],
                                )
                            })
                            .count();
                    }
                }
                // One with any locked cell in it stays.
                Step::Column(c) if c.deleted => {
                    let of = &locks[&c.sheet];
                    let some = of
                        .iter()
                        .any(|(t, on)| *on && (t.column() == Some(c.id) || matches!(t, Target::Row(_))));
                    count += usize::from(
                        some || is(of, &[Target::Column(c.id), Target::Sheet(c.sheet), Target::Book]),
                    );
                }
                Step::Sheet(s) if s.deleted => {
                    let of = &locks[&s.id];
                    let columns: Vec<Id> = self.columns(s.id).map(|c| c.id).collect();
                    let some = of.iter().any(|(t, on)| {
                        *on && match t {
                            Target::Column(c) => columns.contains(c),
                            Target::Sheet(o) => *o == s.id,
                            Target::Book | Target::Row(_) | Target::Cell(..) => true,
                        }
                    });
                    count += usize::from(some);
                }
                _ => {}
            }
        }
        if count == 0 {
            Ok(())
        } else {
            Err(Fault::new("locked_cells", "it is locked".into()).with("count", count))
        }
    }
}

pub const MONTHS: [(&str, &str); 12] = [
    ("január", "January"),
    ("február", "February"),
    ("március", "March"),
    ("április", "April"),
    ("május", "May"),
    ("június", "June"),
    ("július", "July"),
    ("augusztus", "August"),
    ("szeptember", "September"),
    ("október", "October"),
    ("november", "November"),
    ("december", "December"),
];

/// From Monday.
pub const DAYS: [(&str, &str); 7] = [
    ("hétfő", "Monday"),
    ("kedd", "Tuesday"),
    ("szerda", "Wednesday"),
    ("csütörtök", "Thursday"),
    ("péntek", "Friday"),
    ("szombat", "Saturday"),
    ("vasárnap", "Sunday"),
];

impl Language {
    /// A value as its cell shows it: rounded, grouped, with its unit. The value
    /// itself is as it was.
    pub fn show_as(self, kind: Kind, value: &str, style: &Style) -> String {
        match kind {
            Kind::Number => self.number_as(value, style),
            Kind::Date | Kind::Moment => {
                self.date_as(value, style.get("dates")).unwrap_or_else(|| self.show(kind, value))
            }
            _ => self.show(kind, value),
        }
    }

    fn number_as(self, value: &str, style: &Style) -> String {
        let unit = style.get("unit").unwrap_or_default();
        let (minus, v) = value.strip_prefix('-').map_or((false, value), |v| (true, v));
        let (mut whole, mut part) =
            v.split_once('.').map_or((v.to_string(), String::new()), |(w, p)| (w.into(), p.into()));
        if unit == "%" {
            while part.len() < 2 {
                part.push('0');
            }
            whole.push_str(&part[..2]);
            part.drain(..2);
            let zeros = whole.len() - whole.trim_start_matches('0').len();
            whole.drain(..zeros.min(whole.len() - 1));
        }
        match style.get("decimals").and_then(|d| d.parse::<usize>().ok()) {
            Some(d) if part.len() > d => {
                // Half goes away from zero, as people round.
                let up = part.as_bytes()[d] >= b'5';
                part.truncate(d);
                if up {
                    let mut all: Vec<u8> = whole.bytes().chain(part.bytes()).collect();
                    let mut i = all.len();
                    loop {
                        if i == 0 {
                            all.insert(0, b'1');
                            break;
                        }
                        i -= 1;
                        if all[i] == b'9' {
                            all[i] = b'0';
                        } else {
                            all[i] += 1;
                            break;
                        }
                    }
                    let all = String::from_utf8(all).expect("digits");
                    let (w, p) = all.split_at(all.len() - d);
                    (whole, part) = (w.into(), p.into());
                }
            }
            Some(d) => part.extend(std::iter::repeat_n('0', d - part.len())),
            None => part.truncate(part.trim_end_matches('0').len()),
        }
        let (point, between) = match self {
            Self::Hu => (',', '\u{a0}'),
            Self::En => ('.', ','),
        };
        if style.is("grouped") {
            let n = whole.len();
            whole = whole
                .chars()
                .enumerate()
                .flat_map(|(i, c)| {
                    let gap = (i > 0 && (n - i).is_multiple_of(3)).then_some(between);
                    gap.into_iter().chain([c])
                })
                .collect();
        }
        // What is rounded to nothing has no sign.
        let minus = minus && whole.bytes().chain(part.bytes()).any(|b| matches!(b, b'1'..=b'9'));
        let sign = if minus { "-" } else { "" };
        let n = if part.is_empty() { whole } else { format!("{whole}{point}{part}") };
        match unit {
            "" => format!("{sign}{n}"),
            "%" if self == Self::En => format!("{sign}{n}%"),
            // In English a sign of money stands before the number.
            "$" | "€" | "£" if self == Self::En => format!("{sign}{unit}{n}"),
            _ => format!("{sign}{n}\u{a0}{unit}"),
        }
    }

    fn date_as(self, value: &str, how: Option<&str>) -> Option<String> {
        let (day, time) = value.split_once(' ').map_or((value, None), |(d, t)| (d, Some(t)));
        let mut p = day.split('-');
        let (y, m, d) = (p.next()?, p.next()?.parse::<usize>().ok()?, p.next()?.parse::<u32>().ok()?);
        let month = MONTHS.get(m.checked_sub(1)?)?;
        let hu = self == Self::Hu;
        let is = match how? {
            "long" | "weekday" => {
                let long =
                    if hu { format!("{y}. {} {d}.", month.0) } else { format!("{} {d}, {y}", month.1) };
                if how == Some("weekday") {
                    // 1 January 2024 was a Monday.
                    let n = crate::typed::between("2024-01-01", day)?.rem_euclid(7);
                    let name = DAYS[usize::try_from(n).ok()?];
                    if hu { format!("{long}, {}", name.0) } else { format!("{}, {long}", name.1) }
                } else {
                    long
                }
            }
            "month" => {
                return Some(if hu { format!("{y}. {}", month.0) } else { format!("{} {y}", month.1) });
            }
            _ => return None,
        };
        Some(match time {
            Some(t) => format!("{is} {}", t.strip_suffix(":00").unwrap_or(t)),
            None => is,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(all: &[(&str, &str)]) -> Style {
        for (k, v) in all {
            check(k, v).unwrap();
        }
        Style(all.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    #[test]
    fn numbers_are_shown_as_wanted() {
        let hu = |v: &str, s: &[(&str, &str)]| {
            Language::Hu.show_as(Kind::Number, v, &style(s)).replace('\u{a0}', " ")
        };
        let en = |v: &str, s: &[(&str, &str)]| {
            Language::En.show_as(Kind::Number, v, &style(s)).replace('\u{a0}', " ")
        };
        assert_eq!(hu("1234567.891", &[]), "1234567,891");
        assert_eq!(
            hu("1234567.891", &[("decimals", "2"), ("grouped", "true"), ("unit", "Ft")]),
            "1 234 567,89 Ft"
        );
        assert_eq!(
            en("-1234567.895", &[("decimals", "2"), ("grouped", "true"), ("unit", "$")]),
            "-$1,234,567.90"
        );
        assert_eq!(en("999.995", &[("decimals", "2")]), "1000.00");
        assert_eq!(en("0.5", &[("decimals", "0")]), "1");
        assert_eq!(en("-0.4", &[("decimals", "0")]), "0");
        assert_eq!(en("9.5", &[("decimals", "0")]), "10");
        assert_eq!(en("12", &[("decimals", "3"), ("grouped", "true")]), "12.000");
        assert_eq!(en("0.125", &[("unit", "%")]), "12.5%");
        assert_eq!(hu("0.125", &[("unit", "%"), ("decimals", "0")]), "13 %");
        assert_eq!(en("0.001", &[("unit", "%")]), "0.1%");
        assert_eq!(en("12", &[("unit", "%")]), "1200%");
        assert_eq!(en("100", &[("grouped", "true")]), "100");
    }

    #[test]
    fn dates_too() {
        let of = |l: Language, how: &str| l.show_as(Kind::Date, "2026-12-30", &style(&[("dates", how)]));
        assert_eq!(of(Language::Hu, "numeric"), "2026. 12. 30.");
        assert_eq!(of(Language::Hu, "weekday"), "2026. december 30., szerda");
        assert_eq!(of(Language::En, "weekday"), "Wednesday, December 30, 2026");
        assert_eq!(of(Language::En, "month"), "December 2026");
        let at = Language::Hu.show_as(Kind::Moment, "2026-12-30 14:05:00", &style(&[("dates", "long")]));
        assert_eq!(at, "2026. december 30. 14:05");
    }

    #[test]
    fn only_what_can_be_is_let_in() {
        for (k, v) in [
            ("bold", "yes"),
            ("size", "5"),
            ("size", "012"),
            ("color", "#12345g"),
            ("color", "beige"),
            ("unit", "too long a unit"),
            ("border_top", "thin red blue"),
            ("border_top", "wavy"),
            ("border_middle", "thin"),
            ("sise", "12"),
            ("font", "a\nb"),
        ] {
            assert!(check(k, v).is_err(), "{k} {v}");
        }
        for (k, v) in
            [("border_top", "thin"), ("border_left", "double #a0b1c2"), ("fill", "none"), ("fill", "teal")]
        {
            check(k, v).unwrap();
        }
    }
}
