// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Cells left out of calculations: formulas and sums take them as empty.
//! Which they are is held in memory, and nucleus asks for it by a number.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, OnceLock, RwLock, Weak};

use serde_json::{Value, json};

use crate::Id;
use crate::computed::now;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::{self, Build, Known, Place, Sql};
use crate::held::Around;
use crate::own::{self, Touched};
use crate::step::{self, Column, Step};
use crate::style::Target;
use crate::workbook::Workbook;

/// The cells of a column that are left out.
#[derive(Debug)]
pub struct Out {
    number: i64,
    /// All of them are, but for some; else only some.
    all: bool,
    some: HashSet<Id>,
}

/// Whether the same cells are; the number is another each time they are read.
impl PartialEq for Out {
    fn eq(&self, o: &Self) -> bool {
        (self.all, &self.some) == (o.all, &o.some)
    }
}

/// By column; one of which nothing is left out has none.
pub(crate) type Outs = HashMap<Id, Arc<Out>>;

static NEXT: AtomicI64 = AtomicI64::new(1);

fn known() -> &'static RwLock<HashMap<i64, Weak<Out>>> {
    static ALL: OnceLock<RwLock<HashMap<i64, Weak<Out>>>> = OnceLock::new();
    ALL.get_or_init(RwLock::default)
}

/// The one with a number, while anybody has it.
pub(crate) fn numbered(n: i64) -> Option<Arc<Out>> {
    known().read().ok()?.get(&n)?.upgrade()
}

impl Out {
    fn new(all: bool, some: HashSet<Id>) -> Arc<Self> {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let out = Arc::new(Self { number, all, some });
        if let Ok(mut k) = known().write() {
            k.retain(|_, w| w.strong_count() > 0);
            k.insert(number, Arc::downgrade(&out));
        }
        out
    }

    /// Whether the cell in this row is.
    pub(crate) fn has(&self, row: Id) -> bool {
        self.all != self.some.contains(&row)
    }

    /// The same, for the table `t` in a statement.
    pub(crate) fn sql(&self, t: &str) -> String {
        format!("wb_out({}, {t}.id)", self.number)
    }
}

/// What is left out in the whole workbook.
pub(crate) fn read(e: &mut Engine, columns: &[Column]) -> Result<Outs, Fault> {
    let sql = "SELECT at, sheet::text, left_out FROM wb_style WHERE left_out IS NOT NULL";
    let mut wide: HashMap<Target, bool> = HashMap::new();
    let mut lines: HashMap<Id, HashMap<Id, bool>> = HashMap::new();
    let mut cells: HashMap<Id, HashMap<Id, bool>> = HashMap::new();
    for r in e.rows(sql, &[])? {
        let [Some(at), sheet, Some(is)] = <[_; 3]>::try_from(r).map_err(|_| "three are asked for")? else {
            continue;
        };
        let is = is == "true";
        match Target::of_key(&at) {
            Some(Target::Row(r)) => {
                if let Some(s) = sheet {
                    lines.entry(s.parse()?).or_default().insert(r, is);
                }
            }
            Some(Target::Cell(r, c)) => drop(cells.entry(c).or_default().insert(r, is)),
            Some(t) => drop(wide.insert(t, is)),
            None => {}
        }
    }
    if wide.is_empty() && lines.is_empty() && cells.is_empty() {
        return Ok(Outs::new());
    }
    let mut outs = Outs::new();
    for c in columns {
        let levels = [Target::Column(c.id), Target::Sheet(c.sheet), Target::Book];
        let all = levels.iter().find_map(|t| wide.get(t)).copied().unwrap_or(false);
        let own = cells.get(&c.id);
        let rows = lines.get(&c.sheet).into_iter().flatten();
        let of_rows = rows.filter(|(r, _)| own.is_none_or(|o| !o.contains_key(*r)));
        let other = of_rows.chain(own.into_iter().flatten()).filter(|(_, is)| **is != all);
        let some: HashSet<Id> = other.map(|(r, _)| *r).collect();
        if all || !some.is_empty() {
            outs.insert(c.id, Out::new(all, some));
        }
    }
    Ok(outs)
}

/// Whether steps set or take away that something is left out.
pub(crate) fn changed(steps: &[Step]) -> bool {
    steps.iter().any(
        |s| matches!(s, Step::Styles { styles, .. } if styles.iter().any(|s| s.1.get("left_out").is_some())),
    )
}

/// How many of those left out are told one by one.
const TOLD: usize = 50;

/// A formula of a row or below, and what it needs.
struct Needs<'a> {
    known: &'a [Known],
    columns: HashMap<Id, Vec<Id>>,
}

impl<'a> Needs<'a> {
    fn new(known: &'a [Known]) -> Self {
        let of = |k: &Known| Some((k.id, formula::needs(k.formula.as_ref()?)));
        Self { known, columns: known.iter().filter_map(of).collect() }
    }

    /// The columns of a row it needs, near and far; `own` are formulas of
    /// that row's cells, empty for a value typed over one.
    fn of(&self, stored: &str, own: &HashMap<Id, String>) -> Vec<Id> {
        let mut out = formula::needs(stored);
        let mut at = 0;
        while at < out.len() {
            let more = match own.get(&out[at]) {
                Some(f) => formula::needs(f),
                None => self.columns.get(&out[at]).cloned().unwrap_or_default(),
            };
            for c in more {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
            at += 1;
        }
        out
    }

    fn outs(&self) -> impl Iterator<Item = (Id, &Arc<Out>)> {
        self.known.iter().filter(|k| !k.deleted).filter_map(|k| Some((k.id, k.out.as_ref()?)))
    }
}

impl Workbook {
    /// Of some rows, the formulas of their own cells by column.
    fn own_formulas(&mut self, sheet: Id, rows: &[Id]) -> Result<HashMap<Id, HashMap<Id, String>>, Fault> {
        let marked: Vec<(Id, String)> =
            self.every_column(sheet).filter_map(|c| Some((c.id, c.marks.clone()?))).collect();
        if marked.is_empty() || rows.is_empty() {
            return Ok(HashMap::new());
        }
        let what: String = marked.iter().map(|m| format!(", t.{}", m.1)).collect();
        let all = step::look(&mut self.engine, &step::table(sheet), &what, rows)?;
        let of = |r: Vec<Option<String>>| {
            let own = marked.iter().zip(r).filter_map(|(m, v)| Some((m.0, own::parts(&v?).1.to_string())));
            own.collect()
        };
        Ok(all.into_iter().map(|(id, r)| (id, of(r))).collect())
    }

    /// The cells left out that a formula below needs, in these rows, each
    /// with whether the formula names its column.
    fn left_of(&mut self, sheet: Id, stored: &str, rows: &[Id]) -> Result<Vec<(usize, Id, bool)>, Fault> {
        let known = self.known_columns(sheet);
        let needs = Needs::new(&known);
        let outs: Vec<(Id, Arc<Out>)> = needs.outs().map(|(c, o)| (c, Arc::clone(o))).collect();
        if outs.is_empty() {
            return Ok(vec![]);
        }
        let some: Vec<(usize, Id)> =
            rows.iter().copied().enumerate().filter(|r| outs.iter().any(|o| o.1.has(r.1))).collect();
        let ids: Vec<Id> = some.iter().map(|r| r.1).collect();
        let own = self.own_formulas(sheet, &ids)?;
        let (none, near) = (HashMap::new(), formula::needs(stored));
        let plain = needs.of(stored, &none);
        let mut out = vec![];
        for (i, id) in some {
            let its;
            let all = match own.get(&id).filter(|o| !o.is_empty()) {
                Some(o) => {
                    its = needs.of(stored, o);
                    &its
                }
                None => &plain,
            };
            let left = outs.iter().filter(|(c, o)| o.has(id) && all.contains(c));
            out.extend(left.map(|(c, _)| (i, *c, near.contains(c))));
        }
        Ok(out)
    }

    /// How many cells a formula below leaves out.
    pub(crate) fn count_left(
        &mut self,
        sheet: Id,
        stored: &str,
        rows: Option<&[Id]>,
    ) -> Result<usize, Fault> {
        if !self.every_column(sheet).any(|c| self.outs.contains_key(&c.id)) {
            return Ok(0);
        }
        let all: Vec<Id> = match rows {
            Some(r) => r.to_vec(),
            None => self.order(sheet)?.iter().map(|r| r.1).collect(),
        };
        self.left_of(sheet, stored, &all).map(|l| l.len())
    }

    /// The computed cells in these rows that take something as empty, as it
    /// is left out: the row's and the column's number.
    pub fn leaving(&mut self, view: u64, ids: &[Id]) -> Result<Vec<(usize, usize)>, Fault> {
        let sheet = self.seen(view)?;
        let known = self.known_columns(sheet);
        let needs = Needs::new(&known);
        let outs: Vec<(Id, Arc<Out>)> = needs.outs().map(|(c, o)| (c, Arc::clone(o))).collect();
        if outs.is_empty() || ids.is_empty() {
            return Ok(vec![]);
        }
        let columns = self.columns_seen(view)?;
        let own = self.own_formulas(sheet, ids)?;
        let none = HashMap::new();
        let mut out = vec![];
        for (i, id) in ids.iter().enumerate().filter(|(_, id)| outs.iter().any(|o| o.1.has(**id))) {
            let its = own.get(id).unwrap_or(&none);
            for (j, c) in columns.iter().enumerate() {
                let f = its.get(&c.id).or(c.formula.as_ref()).filter(|f| !f.is_empty());
                let Some(f) = f else { continue };
                let all = needs.of(f, its);
                if outs.iter().any(|(c, o)| o.has(*id) && all.contains(c)) {
                    out.push((i, j));
                }
            }
        }
        Ok(out)
    }

    /// What is left out of a computed cell, or of the formula below a column
    /// where no row is given: how many cells, the first of them, and what
    /// would be with them. That is not told if one of them is hidden, as its
    /// value could be worked out from it.
    pub fn left_out(&mut self, view: u64, row: Option<usize>, column: usize) -> Result<Value, Fault> {
        let sheet = self.seen(view)?;
        let l = self.language;
        let columns = self.columns_seen(view)?;
        let c =
            columns.get(column).cloned().ok_or_else(|| Fault::new("no_column", "no such column".into()))?;
        let no = || Fault::new("no_formula", "nothing is computed there".into());
        let seen = self.ids(view, 0, usize::MAX)?;
        let (stored, place, rows) = if let Some(row) = row {
            let id = *seen.get(row).ok_or_else(no)?;
            let own = self.own_formulas(sheet, &[id])?.remove(&id).and_then(|mut o| o.remove(&c.id));
            let f = own.or_else(|| c.formula.clone()).filter(|f| !f.is_empty());
            (f.ok_or_else(no)?, Place::Row, vec![id])
        } else {
            let b = c.below.clone().ok_or_else(no)?;
            let narrow = self.slice(self.tab_of(view)?).is_some() || !self.how_seen(view)?.filters.is_empty();
            let rows = if b.every && narrow {
                self.order(sheet)?.iter().map(|r| r.1).collect()
            } else {
                seen.clone()
            };
            (b.formula, Place::Summary, rows)
        };
        let left = self.left_of(sheet, &stored, &rows)?;
        let hidden =
            self.hidden_of(sheet, &left.iter().map(|(i, c, _)| (rows[*i], *c)).collect::<Vec<_>>())?;
        // What is told of the first ones.
        let told: Vec<Id> = left.iter().take(TOLD).map(|(i, _, _)| rows[*i]).collect();
        let all: Vec<Column> = self.columns(sheet).cloned().collect();
        let what = self.texts_of(&all);
        let values = step::look(&mut self.engine, &step::table(sheet), &what, &told)?;
        let places: HashMap<Id, usize> = seen.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let some: Vec<Value> = left
            .iter()
            .take(TOLD)
            .enumerate()
            .filter_map(|(n, (i, c, near))| {
                let (id, j) = (rows[*i], all.iter().position(|a| a.id == *c)?);
                let shown = |j: usize| Some(l.show(all[j].kind, values.get(&id)?[j].as_ref()?));
                // What is written first tells which row it is.
                let name = (0..all.len()).find_map(|j| shown(j).filter(|_| j != all.len()));
                Some(json!({
                    "row": places.get(&id),
                    "id": id,
                    "seen": columns.iter().position(|s| s.id == *c),
                    "column": all[j].name,
                    "of": name,
                    "value": if hidden[n] { None } else { shown(j) },
                    "hidden": hidden[n],
                    "near": near,
                }))
            })
            .collect();
        let with = if left.is_empty() || hidden.iter().any(|h| *h) {
            Value::Null
        } else {
            self.with_all(sheet, &stored, place, &rows)?
        };
        Ok(json!({"count": left.len(), "some": some, "with": with}))
    }

    /// What a formula would give if nothing were left out anywhere.
    fn with_all(&mut self, sheet: Id, stored: &str, place: Place, rows: &[Id]) -> Result<Value, Fault> {
        let l = self.language;
        let mut known = self.known_columns(sheet);
        known.iter_mut().for_each(|k| k.out = None);
        let now = now();
        let build = Build { known: &known, language: l, now: &now, table: "t", far: &self.held.numbers };
        let sql = build.sql(stored, place).unwrap_or_else(|f| Sql::none(f.code));
        let numbers = self.held.numbers.clone();
        let t = step::table(sheet);
        let (head, from) = match place {
            Place::Row => ("", format!("{t} AS t WHERE t.id = ANY($1::uuid[])")),
            _ => ("count(*), ", format!("unnest($1::uuid[]) AS v(id) JOIN {t} AS t ON t.id = v.id")),
        };
        let statement = format!("SELECT {head}({})::text, {} FROM {from}", sql.value, sql.why);
        let ids = step::list(rows.iter().copied());
        // Cells' own formulas keep what they gave: they are computed anew, and
        // all of it is taken back.
        let mut got = None;
        let (engine, around, _) = self.around();
        let none = Outs::new();
        let around = Around { outs: &none, ..around };
        let done: Result<(), Fault> = engine.together(|e| {
            let touched = Touched::from([(sheet, None)]);
            own::compute(e, around, &touched, &numbers)?;
            got = Some(e.rows(&statement, &[&ids])?);
            Err("it was only asked".into())
        });
        let Some(rows) = got else { return done.map(|()| Value::Null) };
        let mut r = rows.into_iter().next().ok_or("a value has a row")?;
        let (why, value) = (r.pop().flatten(), r.pop().flatten());
        Ok(json!({
            "shown": value.map(|v| l.show(sql.gives.kind(), &v)),
            "why": why.map(|w| formula::reason(&formula::from_code(&w), l, &known)),
        }))
    }

    /// Of cells by row and column, whether each one's value is hidden.
    pub(crate) fn hidden_of(&mut self, sheet: Id, cells: &[(Id, Id)]) -> Result<Vec<bool>, Fault> {
        let mut rows: Vec<Id> = cells.iter().map(|c| c.0).collect();
        rows.dedup();
        let own = self.set_in(&rows, "hidden")?;
        let is = |(r, c): &(Id, Id)| {
            let levels = [
                Target::Cell(*r, *c),
                Target::Row(*r),
                Target::Column(*c),
                Target::Sheet(sheet),
                Target::Book,
            ];
            let of = |t: &Target| {
                own.get(t).copied().or_else(|| Some(self.wide_styles().get(t)?.get("hidden")? == "true"))
            };
            levels.iter().find_map(of) == Some(true)
        };
        Ok(cells.iter().map(is).collect())
    }

    /// One switch, as it is set in rows and their cells.
    fn set_in(&mut self, rows: &[Id], name: &str) -> Result<HashMap<Target, bool>, Fault> {
        let mut out = HashMap::new();
        for part in rows.chunks(step::KEYS) {
            let sql = format!(
                "SELECT at, {name} FROM wb_style WHERE line = ANY($1::uuid[]) AND {name} IS NOT NULL"
            );
            for r in self.engine.rows(&sql, &[&step::list(part.iter().copied())])? {
                if let [Some(at), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")?
                    && let Some(t) = Target::of_key(&at)
                {
                    out.insert(t, v == "true");
                }
            }
        }
        Ok(out)
    }
}
