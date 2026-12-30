// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What was read from a file, before it is a sheet: cells that know what they
//! are, as far as the file tells it.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use workbook_book::{
    Fault, Id, Key, Kind, Language, Rules, Style, Table, TableColumn, free_name, names_likely,
};

/// A cell. Its values are in the form of the database.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cell {
    /// Nothing.
    #[default]
    Empty,
    /// As it stands in the file.
    Text(String),
    /// Known to be of this kind.
    Is(Kind, String),
}

impl Cell {
    /// Text, or nothing if it is empty.
    pub fn text(t: String) -> Self {
        if t.is_empty() { Self::Empty } else { Self::Text(t) }
    }

    fn is_empty(&self) -> bool {
        *self == Self::Empty
    }

    /// As it is shown.
    pub fn shown(&self, l: Language) -> Option<String> {
        match self {
            Self::Empty => None,
            Self::Text(t) => Some(t.clone()),
            Self::Is(k, v) => Some(l.show(*k, v)),
        }
    }

    /// Its value in a column of a kind, if it can be there.
    fn to(&self, kind: Kind, l: Language) -> Option<String> {
        match self {
            Self::Empty => None,
            Self::Is(k, v) if *k == kind => Some(v.clone()),
            Self::Is(Kind::Date, v) if kind == Kind::Moment => Some(format!("{v} 00:00:00")),
            Self::Is(Kind::Moment, v) if kind == Kind::Date => v.strip_suffix(" 00:00:00").map(Into::into),
            _ if matches!(kind, Kind::Text | Kind::Choice) => self.shown(l),
            Self::Text(t) => l.read(kind, t).ok().or_else(|| common(kind, t)),
            Self::Is(..) => None,
        }
    }
}

/// A day or a moment in the common form: `2026-12-30T14:05:00.000Z`.
fn common(kind: Kind, t: &str) -> Option<String> {
    if t.len() < 10 || !t.is_ascii() || t.as_bytes()[4] != b'-' {
        return None;
    }
    match kind {
        Kind::Date if t.len() == 10 => kind.check(t).ok(),
        Kind::Moment if t.len() >= 16 => {
            let t = t.trim_end_matches('Z').replace('T', " ");
            let t = t.split('.').next()?;
            kind.check(&if t.len() == 16 { format!("{t}:00") } else { t.into() }).ok()
        }
        _ => None,
    }
}

/// A sheet of a file.
#[derive(Clone, Debug, Default)]
pub struct Raw {
    /// Its name there.
    pub name: String,
    /// Not seen there.
    pub hidden: bool,
    /// Each as long as it goes; beside each cell which of `styles` it has.
    pub rows: Vec<Vec<(Cell, u32)>>,
    /// The first is none.
    pub styles: Vec<Style>,
    /// By column: how wide, in the window's units.
    pub widths: BTreeMap<usize, f64>,
    /// Columns not seen.
    pub hidden_columns: Vec<usize>,
    /// So many columns stay in view.
    pub frozen: usize,
    /// How high the rows are.
    pub lines: usize,
    /// Its cells are locked, unless they say otherwise.
    pub locked: bool,
    /// By column: what can be chosen there.
    pub lists: BTreeMap<usize, Vec<String>>,
    /// The first row has the names, by whoever wrote it.
    pub named: bool,
    /// Its values know what they are: what looks like a number is a text on
    /// purpose. Only days are written as texts, in the common form.
    pub typed: bool,
    /// What the file has and a sheet does not: a code and how many.
    pub left_out: BTreeMap<&'static str, usize>,
}

/// How a sheet is taken in.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Taking {
    /// It is left out.
    pub leave: bool,
    /// The row with the names; `Some(None)` that there is none.
    #[serde(deserialize_with = "given")]
    pub names: Option<Option<usize>>,
    /// What columns hold, by their numbers.
    pub kinds: BTreeMap<usize, Kind>,
    /// Columns that are of their kind even if some cells are not: those
    /// become empty.
    pub loose: BTreeSet<usize>,
    /// A row that is there more than once is taken once. None: as last time.
    pub no_doubles: Option<bool>,
    /// The sheet it goes into; none: a new one.
    pub into: Option<Goes>,
}

/// A sheet that is there already, and how a table goes into it.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goes {
    /// Which.
    pub sheet: Id,
    /// By what rows are the same; none: as last time, or what seems right.
    #[serde(default)]
    pub key: Option<Key>,
    /// Rows that are not in the file any more are deleted.
    #[serde(default)]
    pub delete: bool,
}

/// Null is an answer, unlike nothing.
fn given<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<usize>>, D::Error> {
    serde::Deserialize::deserialize(d).map(Some)
}

/// What a sheet would be.
pub struct Planned {
    /// The row with the names.
    pub names: Option<usize>,
    /// Its rows after that.
    pub from: usize,
    /// How many there are.
    pub count: usize,
    /// Its columns.
    pub columns: Vec<PlannedColumn>,
}

/// One of its columns.
pub struct PlannedColumn {
    /// Which one it is in the file.
    pub at: usize,
    /// Its name there.
    pub name: String,
    /// What it holds.
    pub kind: Kind,
    /// What it could hold.
    pub fits: Vec<Kind>,
}

/// Something out of the ordinary, to be looked at before the file is taken in.
#[derive(Debug, serde::Serialize)]
pub struct Check {
    /// What: `text_numbers`, `mostly`, `emptied`, `date_forms`, `doubles`, `far`, `empty`.
    pub code: &'static str,
    /// Of which column, by its number in the file.
    pub column: Option<usize>,
    /// How many cells or rows.
    pub count: usize,
    /// The first of them, as numbered in the file.
    pub rows: Vec<usize>,
    /// The kind that would mend it.
    pub kind: Option<Kind>,
}

/// Rows of a check that are named.
const NAMED: usize = 5;

impl PlannedColumn {
    /// What it is known by the next time: its name, or where it is; unlike
    /// `others`.
    fn known_as(&self, others: &mut Vec<String>) -> String {
        free_name(&self.name, &format!("#{}", self.at + 1), others)
    }
}

impl Planned {
    /// What its columns are known by.
    pub fn known(&self) -> Vec<String> {
        let mut others = vec![];
        self.columns.iter().map(|c| c.known_as(&mut others)).collect()
    }
}

/// Rows a name is looked for in.
const TITLES: usize = 30;

impl Raw {
    fn row(&self, r: usize) -> &[(Cell, u32)] {
        self.rows.get(r).map_or(&[], Vec::as_slice)
    }

    fn cell(&self, r: usize, c: usize) -> &Cell {
        self.row(r).get(c).map_or(&Cell::Empty, |c| &c.0)
    }

    fn texts(&self, r: usize, wide: usize, l: Language) -> Vec<Option<String>> {
        (0..wide).map(|c| self.cell(r, c).shown(l)).collect()
    }

    /// The first rows' texts, as names are known by: one of them may be the
    /// row with the names.
    pub fn titles(&self, l: Language) -> impl Iterator<Item = Vec<String>> {
        (0..self.rows.len().min(TITLES)).map(move |r| {
            let mut others = vec![];
            let texts = self.row(r).iter().filter_map(|c| c.0.shown(l)).filter(|t| !t.trim().is_empty());
            texts.map(|t| free_name(&t, "#", &mut others)).collect()
        })
    }

    /// The row the names are in: the first that looks so, below a title at most.
    fn find_names(&self, l: Language) -> Option<usize> {
        if self.named {
            return Some(0);
        }
        // Below a title, a row reaches as far as the table does.
        let filled = |r: usize| self.row(r).iter().filter(|c| !c.0.is_empty()).count();
        let most = (0..self.rows.len().min(200)).map(filled).max().unwrap_or(0);
        let first = (0..self.rows.len().min(TITLES)).find(|r| filled(*r) * 2 > most)?;
        let there: Vec<usize> =
            self.row(first).iter().enumerate().filter(|(_, c)| !c.0.is_empty()).map(|(i, _)| i).collect();
        if !there.iter().all(|c| matches!(self.cell(first, *c), Cell::Text(_))) {
            return None;
        }
        let block: Vec<Vec<Option<String>>> = (first..self.rows.len().min(first + 1000))
            .map(|r| there.iter().map(|c| self.cell(r, *c).shown(l)).collect())
            .collect();
        // One that stands out from the next by how it looks is one too.
        let looks =
            |r: usize| there.iter().map(|c| self.row(r).get(*c).map_or(0, |c| c.1)).collect::<Vec<_>>();
        let bold = there.iter().all(|c| {
            self.styles.get(self.row(first)[*c].1 as usize).is_some_and(|s| s.get("bold") == Some("true"))
        });
        let apart = bold && self.rows.len() > first + 1 && looks(first) != looks(first + 1);
        (names_likely(&block, l) || apart || first > 0 && there.len() > 1).then_some(first)
    }

    /// What it would be as a sheet.
    pub fn plan(&self, how: &Taking, l: Language) -> Planned {
        let wide = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        let names = match how.names {
            Some(n) => n.filter(|n| *n < self.rows.len()),
            None => self.find_names(l),
        };
        let from = names.map_or(0, |n| n + 1);
        let count = (from..self.rows.len()).rev().find(|r| self.row(*r).iter().any(|c| !c.0.is_empty()));
        let count = count.map_or(0, |last| last + 1 - from);
        let titles = names.map(|n| self.texts(n, wide, l)).unwrap_or_default();
        let columns = (0..wide)
            .filter_map(|at| {
                let name = titles.get(at).cloned().flatten().unwrap_or_default();
                let cells = || {
                    self.rows[from.min(self.rows.len())..]
                        .iter()
                        .filter_map(|r| r.get(at).map(|c| &c.0))
                        .filter(|c| !c.is_empty())
                };
                if name.trim().is_empty() && cells().next().is_none() {
                    return None;
                }
                let some = cells().next().is_some();
                let mut fits: Vec<Kind> = [Kind::Number, Kind::Date, Kind::Moment, Kind::Truth]
                    .into_iter()
                    .filter(|k| some && cells().all(|c| c.to(*k, l).is_some()))
                    .collect();
                let guess = self.guess(at, from, &fits, l);
                fits.insert(0, Kind::Text);
                if guess == Kind::Choice {
                    fits.push(Kind::Choice);
                }
                let kind =
                    how.kinds.get(&at).copied().filter(|k| fits.contains(k) || how.loose.contains(&at));
                let kind = kind.unwrap_or(guess);
                Some(PlannedColumn { at, name, kind, fits })
            })
            .collect();
        Planned { names, from, count, columns }
    }

    /// What a column holds, by what its cells are.
    fn guess(&self, at: usize, from: usize, fits: &[Kind], l: Language) -> Kind {
        let cells = || {
            self.rows[from.min(self.rows.len())..]
                .iter()
                .filter_map(move |r| r.get(at).map(|c| &c.0))
                .filter(|c| !c.is_empty())
        };
        if let Some(list) = self.lists.get(&at)
            && cells().all(|c| c.shown(l).is_some_and(|t| list.contains(&t)))
        {
            return Kind::Choice;
        }
        let known = |k: Kind| cells().any(|c| matches!(c, Cell::Is(o, _) if *o == k));
        let texts = || cells().filter_map(|c| if let Cell::Text(t) = c { Some(t.as_str()) } else { None });
        // Excel has no day before 1900: those are texts among the days.
        if let Some(k) = [Kind::Moment, Kind::Date].into_iter().find(|k| known(*k) && fits.contains(k)) {
            return k;
        }
        if texts().next().is_none() {
            return [Kind::Truth, Kind::Number]
                .into_iter()
                .find(|k| known(*k) && fits.contains(k))
                .unwrap_or(Kind::Text);
        }
        if self.typed {
            let all = |k| cells().all(|c| matches!(c, Cell::Text(t) if common(k, t).is_some()));
            return [Kind::Date, Kind::Moment].into_iter().find(|k| all(*k)).unwrap_or(Kind::Text);
        }
        // Texts that all look like something else, among nothing that is known.
        let kind = if texts().count() == cells().count() { l.guess(texts()) } else { Kind::Text };
        if fits.contains(&kind) { kind } else { Kind::Text }
    }

    /// As a sheet to be made.
    pub fn table(&self, how: &Taking, l: Language, column: &str) -> Table {
        self.table_planned(&self.plan(how, l), how, l, column)
    }

    fn table_planned(&self, plan: &Planned, how: &Taking, l: Language, column: &str) -> Table {
        let taken = self.taken(plan, how.no_doubles == Some(true));
        let count = taken.len();
        let mut t = Table {
            name: self.name.clone(),
            no_doubles: how.no_doubles == Some(true),
            lines: if self.lines > 1 { self.lines } else { 0 },
            ..Table::default()
        };
        t.rows = taken
            .iter()
            .map(|r| plan.columns.iter().map(|c| self.cell(*r, c.at).to(c.kind, l)).collect())
            .collect();
        t.frozen = plan.columns.iter().filter(|c| c.at < self.frozen).count();
        if self.locked {
            t.style = Style::of([("locked".into(), "true".into())]).expect("it can be");
        }
        let mut known = vec![];
        // For each column, what all its cells have is the column's.
        for (j, c) in plan.columns.iter().enumerate() {
            let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
            let mut each = vec![0_usize; self.styles.len()];
            let mut there = 0;
            for r in taken.iter().copied() {
                if let Some((_, s)) = self.row(r).get(c.at) {
                    each[*s as usize] += 1;
                    there += usize::from(*s != 0 || !self.cell(r, c.at).is_empty());
                }
            }
            for (s, n) in self.styles.iter().zip(&each).filter(|(_, n)| **n > 0) {
                for p in s.all() {
                    *counts.entry(p).or_default() += n;
                }
            }
            let all: Vec<(&str, &str)> = counts
                .into_iter()
                // An empty cell without a background is not to get one.
                .filter(|((k, _), n)| {
                    let seen = matches!(*k, "fill" | "locked") || k.starts_with("border");
                    *n == if seen { count } else { there } && *n > 0
                })
                .map(|(p, _)| p)
                .collect();
            let rest: Vec<Style> = self
                .styles
                .iter()
                .map(|s| Style::of(s.all().filter(|p| !all.contains(p)).map(|(k, v)| (k.into(), v.into()))))
                .collect::<Result<_, _>>()
                .expect("they were ones");
            for (i, r) in taken.iter().copied().enumerate() {
                let s = self.row(r).get(c.at).map_or(0, |x| x.1 as usize);
                if !rest[s].is_empty() {
                    t.cell_styles.push((i, j, rest[s].clone()));
                }
            }
            let own = all.into_iter().map(|(k, v)| (k.to_string(), v.to_string()));
            let name = if c.name.trim().is_empty() { format!("{column} {}", j + 1) } else { c.name.clone() };
            t.columns.push(TableColumn {
                name,
                from: c.known_as(&mut known),
                kind: c.kind,
                rules: Rules {
                    choices: if c.kind == Kind::Choice {
                        self.lists.get(&c.at).cloned().unwrap_or_default()
                    } else {
                        vec![]
                    },
                    ..Rules::default()
                },
                style: Style::of(own).expect("it was one"),
                width: self.widths.get(&c.at).copied(),
                hidden: self.hidden_columns.contains(&c.at),
            });
        }
        t
    }

    /// The rows of a plan that are taken in, by their numbers here.
    fn taken(&self, plan: &Planned, no_doubles: bool) -> Vec<usize> {
        let all = plan.from..plan.from + plan.count;
        if !no_doubles {
            return all.collect();
        }
        let doubles: HashSet<usize> = self.doubles(plan).into_iter().collect();
        all.filter(|r| !doubles.contains(r)).collect()
    }

    /// Rows that are the same as one before.
    fn doubles(&self, plan: &Planned) -> Vec<usize> {
        let mut seen: HashSet<Vec<&Cell>> = HashSet::new();
        (plan.from..plan.from + plan.count)
            .filter(|r| {
                let row: Vec<&Cell> = plan.columns.iter().map(|c| self.cell(*r, c.at)).collect();
                !row.iter().all(|c| c.is_empty()) && !seen.insert(row)
            })
            .collect()
    }

    /// As it goes into a sheet that is there: by columns, the kinds it has
    /// there. Beside it the cells that are not of them.
    pub fn table_of(
        &self,
        how: &Taking,
        l: Language,
        column: &str,
        kinds: impl FnOnce(&[String]) -> Vec<Option<Kind>>,
    ) -> (Table, HashSet<(usize, usize)>) {
        let mut plan = self.plan(how, l);
        let known = plan.known();
        for (c, k) in plan.columns.iter_mut().zip(kinds(&known)) {
            c.kind = k.unwrap_or(c.kind);
        }
        let (mut t, mut unfit) = (self.table_planned(&plan, how, l, column), HashSet::new());
        let taken = self.taken(&plan, how.no_doubles == Some(true));
        for (i, (row, r)) in t.rows.iter_mut().zip(taken).enumerate() {
            for (j, (v, c)) in row.iter().zip(&plan.columns).enumerate() {
                if v.is_none() && !self.cell(r, c.at).is_empty() {
                    unfit.insert((i, j));
                }
            }
        }
        // They go by what the sheet has set, not the file.
        t.cell_styles.clear();
        (t, unfit)
    }

    /// What is out of the ordinary in it. Nothing is changed by it.
    pub fn checks(&self, plan: &Planned, how: &Taking, l: Language) -> Vec<Check> {
        let mut all = vec![];
        let rows = plan.from..plan.from + plan.count;
        let mut add = |code, column, found: Vec<usize>, kind| {
            if !found.is_empty() {
                let rows = found.iter().take(NAMED).map(|r| r + 1).collect();
                all.push(Check { code, column, count: found.len(), rows, kind });
            }
        };
        let doubles = self.doubles(plan);
        // A column alone may well have the same twice.
        if plan.columns.len() > 1 {
            add("doubles", None, doubles, None);
        }
        for c in &plan.columns {
            let cells: Vec<(usize, &Cell)> =
                rows.clone().map(|r| (r, self.cell(r, c.at))).filter(|(_, x)| !x.is_empty()).collect();
            let not = |k: Kind| -> Vec<usize> {
                cells.iter().filter(|(_, x)| x.to(k, l).is_none()).map(|x| x.0).collect()
            };
            // `007` is a code, and would lose its zeros.
            let code = |x: &Cell| {
                matches!(x, Cell::Text(t) if t.len() > 1 && t.starts_with('0')
                    && t.bytes().all(|b| b.is_ascii_digit()))
            };
            if c.kind == Kind::Text && !cells.iter().any(|(_, x)| code(x)) {
                let known = cells.iter().any(|(_, x)| matches!(x, Cell::Is(Kind::Number, _)));
                if known && c.fits.contains(&Kind::Number) {
                    let texts = cells.iter().filter(|(_, x)| matches!(x, Cell::Text(_))).map(|x| x.0);
                    add("text_numbers", Some(c.at), texts.collect(), Some(Kind::Number));
                } else if cells.len() >= 10 && !self.typed {
                    let most = [Kind::Number, Kind::Date, Kind::Moment].into_iter().find_map(|k| {
                        let not = not(k);
                        (!not.is_empty() && not.len() * 10 <= cells.len()).then_some((k, not))
                    });
                    if let Some((k, not)) = most {
                        add("mostly", Some(c.at), not, Some(k));
                    }
                }
            }
            if how.loose.contains(&c.at) {
                add("emptied", Some(c.at), not(c.kind), None);
            }
            if matches!(c.kind, Kind::Date | Kind::Moment) {
                // `2026-12-30` and `12/30/2026`.
                let form = |t: &str| -> String {
                    let mut f: Vec<char> = t.chars().filter(|c| !c.is_alphanumeric()).collect();
                    f.dedup();
                    f.into_iter().collect()
                };
                let mut forms: BTreeMap<String, Vec<usize>> = BTreeMap::new();
                for (r, x) in &cells {
                    if let Cell::Text(t) = x {
                        forms.entry(form(t)).or_default().push(*r);
                    }
                }
                let most = forms.values().map(Vec::len).max().unwrap_or(0);
                let usual = forms.iter().find(|f| f.1.len() == most).map(|f| f.0.clone());
                let mut others: Vec<usize> =
                    forms.into_iter().filter(|f| Some(&f.0) != usual.as_ref()).flat_map(|f| f.1).collect();
                others.sort_unstable();
                add("date_forms", Some(c.at), others, None);
            }
            if c.kind == Kind::Number && cells.len() >= 20 {
                let number = |x: &Cell| x.to(Kind::Number, l).and_then(|v| v.parse::<f64>().ok());
                let values: Vec<(usize, f64)> =
                    cells.iter().filter_map(|(r, x)| Some((*r, number(x)?))).collect();
                let mut sorted: Vec<f64> = values.iter().map(|v| v.1).collect();
                sorted.sort_unstable_by(f64::total_cmp);
                let at = |part: usize| sorted.get(sorted.len() * part / 4).copied().unwrap_or(0.0);
                let (low, high) = (at(1), at(3));
                let wide = 5.0 * (high - low);
                let far: Vec<usize> =
                    values.iter().filter(|v| v.1 < low - wide || v.1 > high + wide).map(|v| v.0).collect();
                // Where many are, that is how such numbers are.
                if wide > 0.0 && far.len() * 100 <= values.len().max(100) {
                    add("far", Some(c.at), far, None);
                }
            }
            if plan.count >= 20 && cells.len() < plan.count && cells.len() * 100 >= plan.count * 95 {
                let filled: HashSet<usize> = cells.iter().map(|x| x.0).collect();
                let empty = rows.clone().filter(|r| {
                    !filled.contains(r) && plan.columns.iter().any(|c| !self.cell(*r, c.at).is_empty())
                });
                add("empty", Some(c.at), empty.collect(), None);
            }
        }
        all
    }

    /// The first rows, as `window` shows them, for a look before they are taken in.
    pub fn sample(
        &self,
        plan: &Planned,
        rows: usize,
        l: Language,
        window: Language,
    ) -> Result<Vec<Vec<Option<String>>>, Fault> {
        Ok((plan.from..plan.from + plan.count.min(rows))
            .map(|r| {
                let cell = |c: &PlannedColumn| {
                    let t = self.cell(r, c.at).to(c.kind, l).map(|v| window.show(c.kind, &v))?;
                    Some(t.chars().take(80).collect())
                };
                plan.columns.iter().map(cell).collect()
            })
            .collect())
    }
}
