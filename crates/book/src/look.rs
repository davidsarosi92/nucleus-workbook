// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How a sheet is looked at: its order, which rows and columns are seen.
//! The rows themselves stay as they are.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::alphabet::{Key, plain};
use crate::computed::computed;
use crate::engine::Row;
use crate::fault::Fault;
use crate::kind::Kind;
use crate::step::{self, Cell, Column, Step};
use crate::typed::Language;
use crate::workbook::{Workbook, Wrong};

/// How a sheet is looked at.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    /// By these columns, the first above all.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sort: Vec<Sort>,
    /// Rows that pass all of these.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    /// Columns not seen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<Id>,
    /// So many columns stay in view.
    #[serde(skip_serializing_if = "is_zero")]
    pub frozen: usize,
    /// The rows are so many lines high; 0 as 1.
    #[serde(skip_serializing_if = "is_zero")]
    pub lines: usize,
    /// Of columns that are not as wide as they would be by themselves.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub widths: BTreeMap<Id, f64>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // Serde asks so.
fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// By a column.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sort {
    /// Which.
    pub column: Id,
    /// The greatest first. Empty cells are last either way.
    #[serde(default)]
    pub down: bool,
}

/// A test of a column's cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    /// Which.
    pub column: Id,
    /// What they have to be.
    #[serde(flatten)]
    pub test: Test,
}

/// What a cell has to be. Values are in their one form.
#[allow(missing_docs)] // The names say it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "snake_case")]
pub enum Test {
    /// One of these; null is an empty cell.
    OneOf {
        values: Vec<Option<String>>,
    },
    /// Whatever the accents and capitals.
    Containing {
        text: String,
    },
    NotContaining {
        text: String,
    },
    /// From one to another, both in it; one of them may be missing.
    Between {
        #[serde(default)]
        min: Option<String>,
        #[serde(default)]
        max: Option<String>,
    },
    Empty,
    NotEmpty,
}

impl Test {
    /// Whether a value passes. `text` is it as it is shown.
    fn passes(&self, kind: Kind, value: Option<&str>, shown: impl Fn(&str) -> String) -> bool {
        match self {
            Self::OneOf { values } => values.iter().any(|v| v.as_deref() == value),
            Self::Containing { text } => value.is_some_and(|v| plain(&shown(v)).contains(&plain(text))),
            Self::NotContaining { text } => !value.is_some_and(|v| plain(&shown(v)).contains(&plain(text))),
            Self::Between { min, max } => value.is_some_and(|v| {
                min.as_ref().is_none_or(|m| kind.order(v, m).is_ge())
                    && max.as_ref().is_none_or(|m| kind.order(v, m).is_le())
            }),
            Self::Empty => value.is_none(),
            Self::NotEmpty => value.is_some(),
        }
    }
}

/// What is looked for in cells, as they are shown.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sought {
    /// It.
    pub text: String,
    /// Capitals and accents have to be the same too.
    #[serde(default)]
    pub exact: bool,
    /// It has to be all of the cell.
    #[serde(default)]
    pub whole: bool,
}

impl Sought {
    fn is_in(&self, shown: &str) -> bool {
        let (a, b) =
            if self.exact { (shown.into(), self.text.clone()) } else { (plain(shown), plain(&self.text)) };
        if self.whole { a == b } else { a.contains(&b) }
    }

    /// `shown` with every one of it replaced.
    fn replaced(&self, shown: &str, with: &str) -> String {
        if self.whole {
            return with.into();
        }
        if self.exact {
            return shown.replace(&self.text, with);
        }
        // One sign stays one sign without its accent, so they stand alike;
        // `İ` alone becomes two, and is left.
        let signs: Vec<char> = shown.chars().collect();
        let folded: Vec<char> =
            signs.iter().map(|c| plain(&c.to_string()).chars().next().unwrap_or(*c)).collect();
        let sought: Vec<char> = plain(&self.text).chars().collect();
        let (mut out, mut i) = (String::new(), 0);
        while i < signs.len() {
            if folded[i..].starts_with(&sought) {
                out.push_str(with);
                i += sought.len();
            } else {
                out.push(signs[i]);
                i += 1;
            }
        }
        out
    }
}

/// A list to choose from is at most so long.
const CHOICES: usize = 200;

/// Rows looked through before all of a sheet is.
const NEAR: usize = 200;

/// What sorts before what: a value by its kind, a text by its language.
enum By {
    Text(Key),
    Other(String),
}

impl Workbook {
    /// Looks at a sheet another way; how many rows are seen.
    pub fn look(&mut self, view: u64, look: Look, language: Language) -> Result<usize, Fault> {
        let sheet = self.seen(view)?;
        // The names of its cells are by all rows and columns, in their order.
        let look = if self.is_free(sheet) {
            Look { sort: vec![], filters: vec![], hidden: Default::default(), ..look }
        } else {
            look
        };
        let slice = self.slice(self.tab_of(view)?).cloned();
        let under = slice.as_ref().map(|s| s.under(&look));
        let rows = self.chosen(sheet, under.as_ref().unwrap_or(&look), language)?;
        let all = match slice.filter(|_| !look.filters.is_empty()) {
            Some(s) => match self.chosen(sheet, &Look { sort: vec![], ..s.look }, language)? {
                Some(rows) => Some(rows.len()),
                None => Some(self.order(sheet)?.len()),
            },
            None => None,
        };
        self.set_look(view, look, rows, all);
        self.count(view)
    }

    /// The rows a look has, in its order; none: all, in the sheet's own.
    pub(crate) fn chosen(
        &mut self,
        sheet: Id,
        look: &Look,
        language: Language,
    ) -> Result<Option<Vec<Id>>, Fault> {
        // What was deleted since is passed over.
        let by = |id: Id| self.columns(sheet).find(|c| c.id == id && c.kind != Kind::Free).cloned();
        let sort: Vec<(Column, bool)> =
            look.sort.iter().filter_map(|s| Some((by(s.column)?, s.down))).collect();
        let filters: Vec<(Column, &Test)> =
            look.filters.iter().filter_map(|f| Some((by(f.column)?, &f.test))).collect();
        let rows = if sort.is_empty() && filters.is_empty() {
            None
        } else {
            let by: Vec<Column> =
                filters.iter().map(|f| &f.0).chain(sort.iter().map(|s| &s.0)).cloned().collect();
            let fields = self.texts_of(&by);
            let sql =
                format!("SELECT t.id::text{fields} FROM {} AS t ORDER BY t.place, t.id", step::table(sheet));
            let mut kept: Vec<(Id, Vec<Option<By>>)> = vec![];
            for mut r in self.engine_mut().rows(&sql, &[])? {
                let passes = filters
                    .iter()
                    .zip(&r[1..])
                    .all(|((c, t), v)| t.passes(c.kind, v.as_deref(), |v| language.show(c.kind, v)));
                if !passes {
                    continue;
                }
                let of = |((c, _), v): (&(Column, bool), Option<String>)| {
                    v.map(|v| match c.kind {
                        Kind::Text => By::Text(Key::of(language, &v)),
                        // In the order they were listed in.
                        Kind::Choice => {
                            let at = c.rules.choices.iter().position(|x| *x == v).unwrap_or(usize::MAX);
                            By::Other(format!("{at:020}{v}"))
                        }
                        _ => By::Other(v),
                    })
                };
                let by = sort.iter().zip(r.drain(1 + filters.len()..)).map(of).collect();
                kept.push((r[0].take().ok_or("a row without an id")?.parse()?, by));
            }
            let order = |a: &Vec<Option<By>>, b: &Vec<Option<By>>| {
                let each = sort.iter().zip(a.iter().zip(b)).map(|((c, down), (a, b))| {
                    let is = match (a, b) {
                        (None, None) => return Ordering::Equal,
                        (None, _) => return Ordering::Greater,
                        (_, None) => return Ordering::Less,
                        (Some(By::Text(a)), Some(By::Text(b))) => a.cmp(b),
                        (Some(By::Other(a)), Some(By::Other(b))) if c.kind == Kind::Number => {
                            c.kind.order(a, b)
                        }
                        (Some(By::Other(a)), Some(By::Other(b))) => a.cmp(b),
                        _ => Ordering::Equal,
                    };
                    if *down { is.reverse() } else { is }
                });
                each.fold(Ordering::Equal, Ordering::then)
            };
            // Those alike stay in the sheet's own order.
            kept.sort_by(|a, b| order(&a.1, &b.1));
            Some(kept.into_iter().map(|k| k.0).collect())
        };
        Ok(rows)
    }

    /// The different values of a column in the rows that pass every filter
    /// but its own, and how many of each; at most `limit`, and whether that
    /// is all.
    pub fn different(
        &mut self,
        view: u64,
        column: Id,
        language: Language,
        limit: usize,
    ) -> Result<Value, Fault> {
        let sheet = self.seen(view)?;
        let look = self.how_seen(view)?.clone();
        let c = self.columns(sheet).find(|c| c.id == column).cloned();
        let c = c.ok_or_else(|| Fault::new("no_column", format!("no column {column}")))?;
        // What makes a slice is not for choosing: it always counts.
        let slice = self.slice(self.tab_of(view)?).map(|s| &s.look.filters[..]).unwrap_or_default();
        let others: Vec<(Column, Test)> = look
            .filters
            .iter()
            .filter(|f| f.column != column)
            .chain(slice)
            .filter_map(|f| Some((self.columns(sheet).find(|c| c.id == f.column)?.clone(), f.test.clone())))
            .collect();
        let by: Vec<Column> = std::iter::once(&c).chain(others.iter().map(|o| &o.0)).cloned().collect();
        let fields = self.texts_of(&by);
        let sql = format!("SELECT {} FROM {} AS t", fields.trim_start_matches(", "), step::table(sheet));
        let mut count: BTreeMap<Option<String>, usize> = BTreeMap::new();
        for mut r in self.engine_mut().rows(&sql, &[])? {
            let passes = others
                .iter()
                .zip(&r[1..])
                .all(|((c, t), v)| t.passes(c.kind, v.as_deref(), |v| language.show(c.kind, v)));
            if passes {
                *count.entry(r.swap_remove(0)).or_default() += 1;
            }
        }
        let all = count.len() <= limit;
        let mut list: Vec<(Option<String>, usize)> = count.into_iter().collect();
        list.sort_by_cached_key(|(v, _)| {
            v.as_ref().map(|v| (c.kind == Kind::Text).then(|| Key::of(language, v)))
        });
        if c.kind != Kind::Text {
            list.sort_by(|a, b| match (&a.0, &b.0) {
                (Some(a), Some(b)) => c.kind.order(a, b),
                (a, b) => a.is_some().cmp(&b.is_some()),
            });
        }
        list.truncate(limit);
        let list: Vec<Value> = list
            .into_iter()
            .map(|(v, n)| json!({"value": v, "shown": v.as_ref().map(|v| language.show(c.kind, v)), "count": n}))
            .collect();
        Ok(json!({"values": list, "all": all}))
    }

    /// The next cell with `sought` after `from` (row, column), or before it;
    /// round the end, back to `from` itself.
    pub fn search(
        &mut self,
        view: u64,
        sought: &Sought,
        from: (usize, usize),
        back: bool,
        language: Language,
    ) -> Result<Option<(usize, usize)>, Fault> {
        let count = self.count(view)?;
        let kinds: Vec<Kind> = self.columns_seen(view)?.iter().map(|c| c.kind).collect();
        if sought.text.is_empty() || count == 0 || kinds.is_empty() {
            return Ok(None);
        }
        let before = |a: (usize, usize), b: (usize, usize)| if back { a > b } else { a < b };
        // What is near is found at once; for the rest all of it is read.
        let from_row = from.0.min(count - 1);
        let near =
            if back { from_row.saturating_sub(NEAR - 1)..from_row + 1 } else { from_row..from_row + NEAR };
        let rows = self.rows(view, near.start, near.len())?;
        let cells = rows.iter().enumerate().flat_map(|(i, (_, r))| {
            r.iter().enumerate().filter_map(move |(j, v)| Some(((near.start + i, j), v.as_deref()?)))
        });
        let found = cells.filter(|((_, j), v)| sought.is_in(&language.show(kinds[*j], v))).map(|c| c.0);
        let found = found.filter(|at| before(from, *at));
        if let Some(at) = if back { found.max() } else { found.min() } {
            return Ok(Some(at));
        }
        let mut found: Vec<(usize, usize)> = vec![];
        for (j, column) in self.columns_seen(view)?.iter().enumerate() {
            found.extend(self.holding(view, column, sought, language)?.into_iter().map(|(i, _, _)| (i, j)));
        }
        let ahead = found.iter().filter(|at| before(from, **at));
        let next = if back { ahead.max() } else { ahead.min() };
        Ok(next.or(if back { found.iter().max() } else { found.iter().min() }).copied())
    }

    /// The cells of a column that have `sought` in them: where in the window
    /// each is, its row, and it as it is shown.
    fn holding(
        &mut self,
        view: u64,
        column: &Column,
        sought: &Sought,
        language: Language,
    ) -> Result<Vec<(usize, Id, String)>, Fault> {
        let what = self.texts_of(std::slice::from_ref(column));
        let sql = format!("SELECT t.id::text{what} FROM {} AS t", step::table(column.sheet));
        let mut found: HashMap<Id, String> = HashMap::new();
        for r in self.engine_mut().rows(&sql, &[])? {
            if let [Some(id), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? {
                let shown = language.show(column.kind, &v);
                if sought.is_in(&shown) {
                    found.insert(id.parse()?, shown);
                }
            }
        }
        if found.is_empty() {
            return Ok(vec![]);
        }
        let ids = self.ids(view, 0, usize::MAX)?.into_iter().enumerate();
        Ok(ids.filter_map(|(i, id)| Some((i, id, found.remove(&id)?))).collect())
    }

    /// Replaces `sought` in all cells seen, or in one (row, column); in how
    /// many it did.
    pub fn replace(
        &mut self,
        view: u64,
        sought: &Sought,
        with: &str,
        at: Option<(usize, usize)>,
        language: Language,
    ) -> Result<usize, Fault> {
        let sheet = self.seen(view)?;
        let columns = self.columns_seen(view)?;
        if sought.text.is_empty() {
            return Ok(0);
        }
        if let Some(c) = at.and_then(|at| columns.get(at.1)).filter(|c| !Self::is_typed(c)) {
            return Err(computed().with("name", c.name.as_str()));
        }
        let mut wrong = Wrong::default();
        let mut cells: Vec<Vec<Cell>> = vec![vec![]; columns.len()];
        let here = |j: usize, c: &Column| at.is_none_or(|at| at.1 == j) && Self::is_typed(c);
        for (j, c) in columns.iter().enumerate().filter(|(j, c)| here(*j, c)) {
            let holding = match at {
                None => self.holding(view, c, sought, language)?,
                Some((i, _)) => {
                    let row = self.rows(view, i, 1)?.pop();
                    let shown =
                        row.and_then(|(id, mut r)| Some((i, id, language.show(c.kind, &r.swap_remove(j)?))));
                    shown.into_iter().filter(|(_, _, shown)| sought.is_in(shown)).collect()
                }
            };
            // What a cell's own formula gives is not typed over.
            let own = self.marks_of(c)?;
            for (i, row, shown) in holding.into_iter().filter(|h| !own.contains_key(&h.1)) {
                let new = sought.replaced(&shown, with);
                let read = if new.is_empty() { Ok(None) } else { language.read(c.kind, &new).map(Some) };
                match read.and_then(|v| c.rules.check(c.kind, v.as_deref())) {
                    Ok(value) => cells[j].push(Cell { row, value, over: None }),
                    Err(f) => wrong.add(json!(i), c.id, f),
                }
            }
        }
        wrong.none()?;
        let n = cells.iter().map(Vec::len).sum();
        let steps = columns.into_iter().zip(cells).filter(|(_, cells)| !cells.is_empty());
        let steps =
            steps.map(|(c, cells)| Step::Cells { sheet, field: c.field, kind: c.kind, cells }).collect();
        self.done("replace", steps)?;
        Ok(n)
    }

    /// The steps that make a column hold another kind of values. If one of
    /// them is no such value, none, and those in the way are told.
    /// The rows of the window are numbered first, then those not seen in it.
    fn plan_kind(
        &mut self,
        view: u64,
        column: Id,
        kind: Kind,
        language: Language,
    ) -> Result<Vec<Step>, Fault> {
        let sheet = self.seen(view)?;
        let c = self.columns(sheet).find(|c| c.id == column).cloned();
        let c = c.ok_or_else(|| Fault::new("no_column", format!("no column {column}")))?;
        if c.formula.is_some() {
            return Err(computed().with("name", c.name));
        }
        if c.kind == kind {
            return Ok(vec![]);
        }
        let mut ids = self.ids(view, 0, usize::MAX)?;
        if ids.len() < self.order(sheet)?.len() {
            let seen: HashSet<Id> = ids.iter().copied().collect();
            ids.extend(self.order(sheet)?.iter().map(|r| r.1).filter(|r| !seen.contains(r)));
        }
        let sql = format!(
            "SELECT id::text, {f}::text FROM {t} WHERE {f} IS NOT NULL",
            f = c.field,
            t = step::table(c.sheet)
        );
        let mut old: HashMap<Id, String> = HashMap::new();
        for r in self.engine_mut().rows(&sql, &[])? {
            if let [Some(id), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? {
                old.insert(id.parse()?, v);
            }
        }
        let mut wrong = Wrong::default();
        let mut cells = Vec::with_capacity(old.len());
        let mut choices: Vec<String> = vec![];
        for (i, row) in ids.into_iter().enumerate() {
            let Some(v) = old.remove(&row) else { continue };
            let shown = match (c.kind, kind) {
                // A day at midnight is only a day.
                (Kind::Moment, Kind::Date) => v.strip_suffix(" 00:00:00").unwrap_or(&v).to_string(),
                _ => language.show(c.kind, &v),
            };
            match language.read(kind, &shown) {
                Ok(v) => {
                    if kind == Kind::Choice && choices.len() <= CHOICES && !choices.contains(&v) {
                        choices.push(v.clone());
                    }
                    // Nothing but spaces is no choice, and an empty one.
                    let value = (!v.is_empty()).then_some(v);
                    cells.push(Cell { row, value, over: None });
                }
                Err(f) => wrong.add(json!(i), c.id, f.with("typed", shown)),
            }
        }
        wrong.none()?;
        if choices.len() > CHOICES {
            return Err(Fault::new("too_many_choices", format!("more than {CHOICES} different values"))
                .with("limit", CHOICES));
        }
        choices.retain(|v| !v.is_empty());
        choices.sort_by_cached_key(|v| Key::of(language, v));
        // What of the rules has a meaning for the new kind.
        let ordered = |k| matches!(k, Kind::Number | Kind::Date | Kind::Moment);
        let same = ordered(kind) && ordered(c.kind) && (c.kind == Kind::Number) == (kind == Kind::Number);
        let limit = |v: &Option<String>| {
            v.as_ref().filter(|_| same).and_then(|v| language.read(kind, &language.show(c.kind, v)).ok())
        };
        let rules = crate::kind::Rules {
            required: c.rules.required,
            min: limit(&c.rules.min),
            max: limit(&c.rules.max),
            choices,
            from: None,
        };
        // The old values stay in their own field, for taking it back.
        let field = format!("c_{}", Id::new().plain());
        Ok(vec![
            Step::Field { sheet, field: field.clone(), kind },
            Step::Cells { sheet, field: field.clone(), kind, cells },
            Step::Column(Column { kind, field, rules, marks: None, ..c }),
        ])
    }

    /// What a column would become as another kind: how many cells, and the
    /// first few as they are and as they would be. The error names those that
    /// cannot be.
    pub fn preview_kind(
        &mut self,
        view: u64,
        column: Id,
        kind: Kind,
        language: Language,
    ) -> Result<Value, Fault> {
        let steps = self.plan_kind(view, column, kind, language)?;
        let Some(Step::Cells { cells, .. }) = steps.get(1) else {
            return Ok(json!({"count": 0, "some": []}));
        };
        let sheet = self.seen(view)?;
        let was = self.columns(sheet).find(|c| c.id == column).cloned().ok_or("it was there")?;
        let first: Vec<Id> = cells.iter().take(5).map(|c| c.row).collect();
        let mut old =
            step::look(self.engine_mut(), &step::table(sheet), &format!(", t.{}::text", was.field), &first)?;
        let some: Vec<Value> = cells
            .iter()
            .take(5)
            .map(|c| {
                let old = old.remove(&c.row).and_then(|mut r| r.pop()).flatten();
                json!([
                    old.map(|v| language.show(was.kind, &v)),
                    c.value.as_ref().map(|v| language.show(kind, v)),
                ])
            })
            .collect();
        Ok(json!({"count": cells.len(), "some": some}))
    }

    /// Makes a column hold another kind of values, all of them or none.
    pub fn set_kind(&mut self, view: u64, column: Id, kind: Kind, language: Language) -> Result<(), Fault> {
        self.not_free(self.column(column)?.sheet)?;
        let steps = self.plan_kind(view, column, kind, language)?;
        self.done("set_kind", steps)
    }

    /// Makes a row the names of the columns; then those of texts hold what
    /// their values are.
    pub fn names_from(&mut self, view: u64, row: usize, language: Language) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        self.not_free(sheet)?;
        let (id, values): (Id, Row) =
            self.rows(view, row, 1)?.pop().ok_or_else(|| Fault::new("no_row", format!("no row {row}")))?;
        let columns = self.columns_seen(view)?;
        let mut names: Vec<String> = self
            .columns(sheet)
            .filter(|c| !columns.iter().any(|o| o.id == c.id))
            .map(|c| c.name.to_lowercase())
            .collect();
        let mut steps = vec![Step::Delete { sheet, rows: vec![id] }];
        for (c, v) in columns.into_iter().zip(values) {
            let given = v.map(|v| language.show(c.kind, &v)).unwrap_or_default();
            let given: String =
                given.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(90).collect();
            let base = if given.is_empty() { c.name.clone() } else { given };
            let mut name = base.clone();
            for n in 2.. {
                if !names.contains(&name.to_lowercase()) {
                    break;
                }
                name = format!("{base} {n}");
            }
            names.push(name.to_lowercase());
            // Another kind, if all the rest are of it.
            let mut c = Column { name, ..c };
            if c.kind == Kind::Text && c.formula.is_none() {
                let sql = format!("SELECT id::text, {} FROM {}", c.field, step::table(sheet));
                let mut cells: Vec<(Id, String)> = vec![];
                for r in self.engine_mut().rows(&sql, &[])? {
                    if let [Some(row), Some(v)] = <[_; 2]>::try_from(r).map_err(|_| "two are asked for")? {
                        let row: Id = row.parse()?;
                        if row != id {
                            cells.push((row, v));
                        }
                    }
                }
                let kind = language.guess(cells.iter().map(|c| c.1.as_str()));
                if kind != Kind::Text {
                    let field = format!("c_{}", Id::new().plain());
                    let read = |(row, v): (Id, String)| {
                        Some(Cell { row, value: Some(language.read(kind, &v).ok()?), over: None })
                    };
                    let cells = cells.into_iter().filter_map(read).collect();
                    steps.push(Step::Field { sheet, field: field.clone(), kind });
                    steps.push(Step::Cells { sheet, field: field.clone(), kind, cells });
                    c = Column {
                        kind,
                        field,
                        rules: crate::kind::Rules { required: c.rules.required, ..Default::default() },
                        marks: None,
                        ..c
                    };
                }
            }
            steps.push(Step::Column(c));
        }
        self.done("names_from_row", steps)
    }
}

/// Whether the first of these rows looks like names of columns: all of it
/// texts, no two the same, and below it something else than texts: mostly,
/// as an `n/a` among prices makes the names no less names.
pub fn names_likely(cells: &[Vec<Option<String>>], language: Language) -> bool {
    let [first, rest @ ..] = cells else { return false };
    if rest.is_empty() {
        return false;
    }
    let mut seen = vec![];
    for n in first {
        let Some(n) = n.as_deref().map(str::trim).filter(|n| !n.is_empty()) else { return false };
        if language.guess(std::iter::once(n)) != Kind::Text || seen.contains(&n) {
            return false;
        }
        seen.push(n);
    }
    (0..first.len()).any(|j| {
        let below = rest.iter().take(1000).filter_map(|r| r.get(j)?.as_deref());
        let all = below.clone().count();
        let texts = below.filter(|v| language.guess(std::iter::once(*v)) == Kind::Text).count();
        all > 0 && texts * 10 <= all
    })
}
