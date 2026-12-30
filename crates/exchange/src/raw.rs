// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What was read from a file, before it is a sheet: cells that know what they
//! are, as far as the file tells it.

use std::collections::BTreeMap;

use workbook_book::{Fault, Kind, Language, Rules, Style, Table, TableColumn, names_likely};

/// A cell. Its values are in the form of the database.
#[derive(Clone, Debug, Default, PartialEq)]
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
                let kind = how.kinds.get(&at).copied().filter(|k| fits.contains(k)).unwrap_or(guess);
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
        let plan = self.plan(how, l);
        let mut t = Table {
            name: self.name.clone(),
            lines: if self.lines > 1 { self.lines } else { 0 },
            ..Table::default()
        };
        t.rows = (plan.from..plan.from + plan.count)
            .map(|r| plan.columns.iter().map(|c| self.cell(r, c.at).to(c.kind, l)).collect())
            .collect();
        t.frozen = plan.columns.iter().filter(|c| c.at < self.frozen).count();
        if self.locked {
            t.style = Style::of([("locked".into(), "true".into())]).expect("it can be");
        }
        // For each column, what all its cells have is the column's.
        for (j, c) in plan.columns.iter().enumerate() {
            let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
            let mut each = vec![0_usize; self.styles.len()];
            let mut there = 0;
            for r in plan.from..plan.from + plan.count {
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
                    *n == if seen { plan.count } else { there } && *n > 0
                })
                .map(|(p, _)| p)
                .collect();
            let rest: Vec<Style> = self
                .styles
                .iter()
                .map(|s| Style::of(s.all().filter(|p| !all.contains(p)).map(|(k, v)| (k.into(), v.into()))))
                .collect::<Result<_, _>>()
                .expect("they were ones");
            for r in plan.from..plan.from + plan.count {
                let s = self.row(r).get(c.at).map_or(0, |x| x.1 as usize);
                if !rest[s].is_empty() {
                    t.cell_styles.push((r - plan.from, j, rest[s].clone()));
                }
            }
            let own = all.into_iter().map(|(k, v)| (k.to_string(), v.to_string()));
            let name = if c.name.trim().is_empty() { format!("{column} {}", j + 1) } else { c.name.clone() };
            t.columns.push(TableColumn {
                name,
                kind: c.kind,
                rules: Rules {
                    choices: if c.kind == Kind::Choice { self.lists[&c.at].clone() } else { vec![] },
                    ..Rules::default()
                },
                style: Style::of(own).expect("it was one"),
                width: self.widths.get(&c.at).copied(),
                hidden: self.hidden_columns.contains(&c.at),
            });
        }
        t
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
