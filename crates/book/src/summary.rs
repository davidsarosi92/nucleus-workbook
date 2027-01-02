// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A sheet's rows gathered into groups, and numbers of each group: what a
//! summary shows, and what an assistant asks to be computed.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::alphabet::Key as Letters;
use crate::computed::now;
use crate::engine::Engine;
use crate::formula::{self, Build, Known, Sql};
use crate::look::{Filter, Look, Test};
use crate::style::{MONTHS, Style};
use crate::{Column, Fault, Id, Kind, Language, Workbook, later, step};

/// Groups there may be, and columns across.
pub const MOST_GROUPS: usize = 100_000;
/// Columns across there may be.
pub const MOST_ACROSS: usize = 100;
/// Columns to group by one within another.
const DEEP: usize = 4;
/// Digits after the point of a computed average, where its column does not tell.
const DIGITS: usize = 4;

/// The part of a date that rows are gathered by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// From 1 January.
    Year,
    /// Three months.
    Quarter,
    /// From its first day.
    Month,
    /// From Monday.
    Week,
    /// Of a moment, without its time.
    Day,
}

/// Rows with the same value of a column are together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// It.
    pub column: Id,
    /// Of a date or a moment: those within the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Part>,
}

/// A number of each group.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Measure {
    /// How many rows.
    Rows,
    /// A function by its id over a column: `sum`, `average`.
    Of {
        /// The function.
        by: String,
        /// The column.
        column: Id,
    },
    /// A formula over the rows, as it is stored.
    Formula(String),
}

/// By which number the groups are in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    /// Of the values, from 0.
    pub value: usize,
    /// The greatest first.
    #[serde(default)]
    pub down: bool,
}

/// What is asked of a sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Summary {
    /// A line for each of these, one within another; with none a single line.
    pub rows: Vec<Group>,
    /// A column for each of these.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across: Option<Group>,
    /// What is computed.
    pub values: Vec<Measure>,
    /// Only of rows that pass these.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<Filter>,
    /// Only of rows this stored formula is true for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<String>,
    /// Not in the order of the groups' own values, but by a number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
}

/// What a summary's chart is like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    /// A lying one for each group.
    Bars,
    /// A standing one for each group.
    Columns,
    /// How it went.
    Lines,
    /// Which part of the whole each group is.
    Shares,
}

/// A summary's chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    /// Of what kind.
    pub kind: ChartKind,
    /// Which of the values it shows, from 0. One chart has one measure.
    #[serde(default)]
    pub value: usize,
}

/// A sheet that is a summary of another. What it shows is not kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    /// The other.
    pub of: Id,
    /// What is asked of that.
    pub ask: Summary,
    /// Drawn too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<Chart>,
}

/// How a group's column is.
struct By {
    group: Group,
    kind: Kind,
    /// In the order they are chosen from.
    choices: Vec<String>,
}

struct Number {
    sql: Sql,
    kind: Kind,
    look: Style,
    /// Rounded where nothing else tells how.
    mean: bool,
    name: String,
}

/// A summary asked but not yet answered; it has a session of its own, so that
/// the workbook can be written into meanwhile.
pub struct Gathering {
    engine: Engine,
    sql: String,
    ids: Option<Vec<Id>>,
    by: Vec<By>,
    across: bool,
    numbers: Vec<Number>,
    order: Option<Order>,
    language: Language,
    known: Vec<Known>,
}

impl Part {
    fn sql(self, v: &str) -> String {
        let name = match self {
            Self::Year => "year",
            Self::Quarter => "quarter",
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
        };
        format!("date_trunc('{name}', ({v})::timestamp)::date")
    }

    /// The last day of the one that begins on `day`.
    fn last(self, day: &str) -> Option<String> {
        let mut p = day.split('-').map(|p| p.parse::<i64>().ok());
        let (y, m) = (p.next()??, p.next()??);
        let after = |n: i64| {
            let m = m - 1 + n;
            later(&format!("{:04}-{:02}-01", y + m / 12, m % 12 + 1), -1)
        };
        match self {
            Self::Year => after(12),
            Self::Quarter => after(3),
            Self::Month => after(1),
            Self::Week => later(day, 6),
            Self::Day => Some(day.into()),
        }
    }

    /// The one that begins on `day`, in words.
    fn shown(self, day: &str, l: Language) -> String {
        let (year, rest) = day.split_once('-').unwrap_or((day, "01-01"));
        let month: usize = rest.get(..2).and_then(|m| m.parse().ok()).unwrap_or(1);
        let hu = l == Language::Hu;
        match self {
            Self::Year => year.into(),
            Self::Quarter if hu => format!("{year}. {}. negyedév", month.div_ceil(3)),
            Self::Quarter => format!("{year} Q{}", month.div_ceil(3)),
            Self::Month => match MONTHS.get(month - 1) {
                Some((name, _)) if hu => format!("{year}. {name}"),
                Some((_, name)) => format!("{name} {year}"),
                None => day.into(),
            },
            // By its Monday: people do not know weeks by number everywhere.
            Self::Week => {
                let to = self.last(day).unwrap_or_default();
                format!("{} – {}", l.show(Kind::Date, day), l.show(Kind::Date, &to))
            }
            Self::Day => l.show(Kind::Date, day),
        }
    }
}

impl By {
    fn shown(&self, v: Option<&str>, l: Language) -> Option<String> {
        v.map(|v| self.group.by.map_or_else(|| l.show(self.kind, v), |p| p.shown(v, l)))
    }

    /// The filter that lets the group's rows through.
    fn test(&self, v: Option<&str>) -> Test {
        let Some(v) = v else { return Test::Empty };
        match self.group.by.and_then(|p| p.last(v)) {
            None => Test::OneOf { values: vec![Some(v.into())] },
            Some(last) if self.kind == Kind::Moment => Test::Between {
                min: Some(format!("{v} 00:00:00")),
                max: Some(format!("{last} 23:59:59.999999")),
            },
            Some(last) => Test::Between { min: Some(v.into()), max: Some(last) },
        }
    }

    fn order(&self, a: &Option<String>, b: &Option<String>, l: Language) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) if self.group.by.is_none() => match self.kind {
                Kind::Text => Letters::of(l, a).cmp(&Letters::of(l, b)),
                Kind::Choice => {
                    let at = |v: &String| self.choices.iter().position(|c| c == v).unwrap_or(usize::MAX);
                    at(a).cmp(&at(b)).then_with(|| a.cmp(b))
                }
                k => k.order(a, b),
            },
            (Some(a), Some(b)) => a.cmp(b),
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    }
}

type Keys = Vec<Option<String>>;
/// Values and why there is none, by measure.
type Cells = Vec<(Option<String>, Option<String>)>;

impl Gathering {
    /// The answer: `across` (each with `key`, `shown` and a `filter` that lets its rows through), `lines` (each
    /// with `keys` of the same form and `cells`: by the columns across and
    /// then of them all, each by measure), at most `limit` of them; `count`:
    /// how many there are; `total`: the cells of all.
    pub fn answer(mut self, limit: usize) -> Result<Value, Fault> {
        let ids = self.ids.as_ref().map(|ids| step::list(ids.iter().copied()));
        let with: Vec<&str> = ids.iter().map(|s| &s[..]).collect();
        let n = self.by.len();
        let found = self.engine.rows(&self.sql, &with)?;
        if found.len() > MOST_GROUPS {
            return Err(Fault::new("too_many_groups", "too many groups".into()).with("limit", MOST_GROUPS));
        }
        // Which keys a line of the answer has: the others are of all.
        let mut cells: HashMap<(Option<Keys>, Option<Option<String>>), Cells> = HashMap::new();
        let deep = n - usize::from(self.across);
        for r in found {
            let mut r = r.into_iter();
            let mut keys: Vec<(bool, Option<String>)> = Vec::with_capacity(n);
            for _ in 0..n {
                let all = r.next().flatten().is_some_and(|v| v != "0");
                keys.push((all, r.next().flatten()));
            }
            let across = (self.across && !keys[deep].0).then(|| keys[deep].1.clone());
            keys.truncate(deep);
            let of_all = deep > 0 && keys.iter().all(|k| k.0);
            let line = (!of_all).then(|| keys.into_iter().map(|k| k.1).collect());
            let mut values = vec![];
            while let Some(v) = r.next() {
                values.push((v, r.next().flatten()));
            }
            cells.insert((line, across), values);
        }
        let l = self.language;
        let mut across: Vec<Option<String>> = vec![];
        let mut lines: Vec<Keys> = vec![];
        for (line, a) in cells.keys() {
            match (line, a) {
                (Some(line), None) if deep > 0 => lines.push(line.clone()),
                (None, Some(a)) => across.push(a.clone()),
                (Some(_), Some(a)) if deep == 0 => across.push(a.clone()),
                _ => (),
            }
        }
        if across.len() > MOST_ACROSS {
            return Err(Fault::new("too_many_across", "too many columns across".into())
                .with("limit", MOST_ACROSS)
                .with("count", across.len()));
        }
        if let Some(by) = self.by.last().filter(|_| self.across) {
            across.sort_by(|a, b| by.order(a, b, l));
        }
        lines.sort_by(|a, b| {
            let each = self.by.iter().zip(a.iter().zip(b)).map(|(by, (a, b))| by.order(a, b, l));
            each.fold(Ordering::Equal, Ordering::then)
        });
        if let Some(o) = self.order.filter(|o| o.value < self.numbers.len()) {
            let kind = self.numbers[o.value].kind;
            let of = |k: &Keys| cells.get(&(Some(k.clone()), None)).and_then(|c| c[o.value].0.clone());
            let mut by: Vec<(Option<String>, Keys)> = lines.into_iter().map(|k| (of(&k), k)).collect();
            by.sort_by(|(a, _), (b, _)| match (a, b) {
                (Some(a), Some(b)) if o.down => kind.order(b, a),
                (Some(a), Some(b)) => kind.order(a, b),
                (a, b) => b.is_some().cmp(&a.is_some()),
            });
            lines = by.into_iter().map(|l| l.1).collect();
        }
        let key = |by: &By, v: &Option<String>| json!({"key": v, "shown": by.shown(v.as_deref(), l), "filter": Filter { column: by.group.column, test: by.test(v.as_deref()) }});
        let show = |c: Option<&Cells>| -> Value {
            let Some(c) = c else { return json!(vec![Value::Null; self.numbers.len()]) };
            c.iter()
                .zip(&self.numbers)
                .map(|((v, why), n)| self.told(n, v.as_deref(), why.as_deref()))
                .collect()
        };
        let row = |line: Option<Keys>| -> Value {
            let of = |a| show(cells.get(&(line.clone(), a)));
            across.iter().map(|a| of(Some(a.clone()))).chain([of(None)]).collect()
        };
        // Without groups the only line is that of all.
        let all = if deep == 0 { Some(vec![]) } else { None };
        let count = lines.len();
        let told: Vec<Value> = lines
            .into_iter()
            .take(limit)
            .map(|k| {
                let keys: Vec<Value> = self.by.iter().zip(&k).map(|(b, v)| key(b, v)).collect();
                json!({"keys": keys, "cells": row(Some(k))})
            })
            .collect();
        let last = self.by.last();
        Ok(json!({
            "values": self.numbers.iter().map(|n| json!({"name": n.name, "kind": n.kind})).collect::<Vec<_>>(),
            "across": across.iter().filter_map(|a| Some(key(last?, a))).collect::<Vec<_>>(),
            "lines": told,
            "count": count,
            "total": row(all),
        }))
    }

    fn told(&self, n: &Number, value: Option<&str>, why: Option<&str>) -> Value {
        let shown = value.map(|v| {
            let long = n.mean && n.look.get("decimals").is_none();
            match v.split_once('.').filter(|(_, d)| long && d.len() > DIGITS) {
                None => self.language.show_as(n.kind, v, &n.look),
                Some(_) => {
                    let mut s = n.look.clone();
                    s.put("decimals", DIGITS.to_string());
                    self.language.show_as(n.kind, v, &s)
                }
            }
        });
        let why = why.map(|w| formula::reason(&formula::from_code(w), self.language, &self.known));
        json!({"value": value, "shown": shown, "why": why})
    }
}

impl Workbook {
    fn grouped(&self, sheet: Id, g: Group) -> Result<(By, Column), Fault> {
        let c = self.columns(sheet).find(|c| c.id == g.column).cloned();
        let c = c.ok_or_else(|| {
            Fault::new("no_column", format!("no column {}", g.column)).with("column", json!(g.column))
        })?;
        let dated = matches!(c.kind, Kind::Date | Kind::Moment);
        if g.by.is_some() && !dated || g.by == Some(Part::Day) && c.kind == Kind::Date {
            return Err(
                Fault::new("not_a_date", format!("`{}` has no such parts", c.name)).with("name", c.name)
            );
        }
        Ok((By { group: g, kind: c.kind, choices: c.rules.choices.clone() }, c))
    }

    fn measured(&self, sheet: Id, m: &Measure, build: &Build) -> Result<Number, Fault> {
        let stored = match m {
            Measure::Rows => {
                let sql =
                    Sql { value: "count(*)".into(), why: "NULL::text".into(), gives: formula::Type::Number };
                let name = formula::Say("Sorok száma", "Rows").of(self.language).into();
                return Ok(Number { sql, kind: Kind::Number, look: Style::default(), mean: false, name });
            }
            Measure::Of { by, column } => formula::over(by, *column, build.known)?.stored,
            Measure::Formula(f) => f.clone(),
        };
        let sql = build.sql(&stored, formula::Place::Summary).unwrap_or_else(|f| Sql::none(f.code));
        let kind = sql.gives.kind();
        // It looks as the column does, where it is of the same kind and not a count.
        let of = match m {
            Measure::Of { by, column } if !by.starts_with("count") => {
                self.columns(sheet).find(|c| c.id == *column && c.kind == kind)
            }
            _ => None,
        };
        let look = of.map(|c| self.above(sheet, c.id)).unwrap_or_default();
        let name = formula::show(&stored, self.language, build.known).unwrap_or_default();
        let name = name.trim_start_matches('=').to_string();
        let mean = !matches!(m, Measure::Of { by, .. } if by == "sum" || by == "min" || by == "max");
        Ok(Number { sql, kind, look, mean, name })
    }

    /// Asks for a summary of a sheet; [`Gathering::answer`] can be waited for
    /// without the workbook.
    pub fn summarise(&mut self, sheet: Id, s: &Summary) -> Result<Gathering, Fault> {
        self.sheet(sheet)?;
        // Of a slice: of its sheet, and only the rows it has.
        if let Some(slice) = self.slice(sheet).cloned() {
            let filters = slice.look.filters.into_iter().chain(s.filters.iter().cloned()).collect();
            return self.summarise(slice.of, &Summary { filters, ..s.clone() });
        }
        if s.values.is_empty() {
            return Err(Fault::new("no_values_asked", "a summary computes something".into()));
        }
        if s.rows.len() > DEEP {
            return Err(
                Fault::new("too_deep", "too many groups within one another".into()).with("limit", DEEP)
            );
        }
        let language = self.language;
        let (by, columns): (Vec<By>, Vec<Column>) = s
            .rows
            .iter()
            .chain(&s.across)
            .map(|g| self.grouped(sheet, *g))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .unzip();
        let known = self.known_columns(sheet);
        let now = now();
        if let Some(f) = &s.only {
            self.hold(&[f])?;
        }
        let build = Build { known: &known, language, now: &now, table: "t", far: &self.held.numbers };
        let numbers =
            s.values.iter().map(|m| self.measured(sheet, m, &build)).collect::<Result<Vec<_>, _>>()?;
        let only = match &s.only {
            None => String::new(),
            Some(f) => format!(" WHERE ({}) IS TRUE", build.truth(f)?),
        };
        let look = Look { filters: s.filters.clone(), ..Look::default() };
        let ids = self.chosen(sheet, &look, language)?;
        let keys: String = self
            .sources_of(&columns)
            .iter()
            .zip(&by)
            .enumerate()
            .map(|(i, (v, by))| {
                let v = by.group.by.map_or_else(|| v.value.clone(), |p| p.sql(&v.value));
                format!(", {v} AS wb_g{i}")
            })
            .collect();
        let from = match &ids {
            None => format!("{} AS t", step::table(sheet)),
            Some(_) => format!("unnest($1::uuid[]) AS v(id) JOIN {} AS t ON t.id = v.id", step::table(sheet)),
        };
        let what: Vec<String> = (0..by.len())
            .map(|i| format!("GROUPING(t.wb_g{i})::text, t.wb_g{i}::text"))
            .chain(numbers.iter().map(|n| format!("({})::text, {}", n.sql.value, n.sql.why)))
            .collect();
        // Each line and each column across, and what there is of all of them.
        let g = |r: std::ops::Range<usize>| r.map(|i| format!("t.wb_g{i}")).collect::<Vec<_>>().join(", ");
        let (n, deep) = (by.len(), s.rows.len());
        let mut sets = vec![format!("({})", g(0..n))];
        if s.across.is_some() && deep > 0 {
            sets.push(format!("({})", g(0..deep)));
            sets.push(format!("({})", g(deep..n)));
        }
        if n > 0 {
            sets.push("()".into());
        }
        let grouped =
            if n == 0 { String::new() } else { format!(" GROUP BY GROUPING SETS ({})", sets.join(", ")) };
        let sql = format!(
            "SELECT {} FROM (SELECT t.*{keys} FROM {from}{only}) AS t{grouped} LIMIT {}",
            what.join(", "),
            MOST_GROUPS + 1
        );
        Ok(Gathering {
            engine: self.engine().beside()?,
            sql,
            ids,
            by,
            across: s.across.is_some(),
            numbers,
            order: s.order,
            language,
            known,
        })
    }

    /// What a sheet is a summary of, if it is one.
    pub fn shape(&self, sheet: Id) -> Option<&Shape> {
        self.shapes().get(&sheet)
    }

    /// A summary a user likely wants of a sheet, given the columns pointed at,
    /// or none: the first that is a date or a name makes the groups, and the
    /// numbers are summed.
    pub fn likely(&mut self, sheet: Id, pointed: &[Id], filters: Vec<Filter>) -> Result<Shape, Fault> {
        self.sheet(sheet)?;
        if self.shape(sheet).is_some() {
            return Err(Fault::new("is_a_summary", "it is a summary itself".into()));
        }
        let all: Vec<Column> = self.columns(sheet).cloned().collect();
        let of: Vec<&Column> = all.iter().filter(|c| pointed.contains(&c.id)).collect();
        let dated = |c: &&&Column| matches!(c.kind, Kind::Date | Kind::Moment);
        let named = |c: &&&Column| matches!(c.kind, Kind::Choice | Kind::Text | Kind::Truth);
        let every: Vec<&Column> = all.iter().collect();
        let find = |of: &[&Column]| of.iter().find(dated).or_else(|| of.iter().find(named)).copied().cloned();
        let by = find(&of).or_else(|| find(&every)).or_else(|| all.first().cloned());
        let by = by.ok_or_else(|| Fault::new("no_columns", "a sheet without columns".into()))?;
        let number = |c: &&&Column| c.kind == Kind::Number && c.id != by.id;
        let mut values: Vec<Measure> =
            of.iter().filter(number).map(|c| Measure::Of { by: "sum".into(), column: c.id }).collect();
        if values.is_empty() {
            values.push(Measure::Rows);
        }
        let few = |c: &&&Column| matches!(c.kind, Kind::Choice | Kind::Truth) && c.id != by.id;
        let across = of.iter().find(few).map(|c| Group { column: c.id, by: None });
        let part = if dated(&&&by) { self.part_of(&by)? } else { None };
        let is_dated = dated(&&&by);
        let kind = match by.kind {
            _ if is_dated => ChartKind::Lines,
            Kind::Choice | Kind::Truth => ChartKind::Columns,
            _ => ChartKind::Bars,
        };
        // Names have no order of their own: the greatest first.
        let order = (kind == ChartKind::Bars).then_some(Order { value: 0, down: true });
        let ask = Summary {
            rows: vec![Group { column: by.id, by: part }],
            across,
            values,
            filters,
            only: None,
            order,
        };
        Ok(Shape { of: sheet, ask, chart: Some(Chart { kind, value: 0 }) })
    }

    /// By which part a column of dates makes neither too many groups nor too few.
    fn part_of(&mut self, c: &Column) -> Result<Option<Part>, Fault> {
        let v = &self.sources_of(std::slice::from_ref(c))[0].value;
        let sql =
            format!("SELECT min({v})::date::text, max({v})::date::text FROM {} AS t", step::table(c.sheet));
        let r = self.engine_mut().rows(&sql, &[])?.into_iter().next().unwrap_or_default();
        let days = match &r[..] {
            [Some(a), Some(b)] => crate::between(a, b).unwrap_or(0),
            _ => 0,
        };
        Ok(match days {
            0..=62 => (c.kind == Kind::Moment).then_some(Part::Day),
            63..=1100 => Some(Part::Month),
            _ => Some(Part::Year),
        })
    }

    pub(crate) fn plan_shape(&self, shape: &Shape) -> Result<(), Fault> {
        self.sheet(shape.of)?;
        if self.shape(shape.of).is_some() {
            return Err(Fault::new("is_a_summary", "it is a summary itself".into()));
        }
        if shape.ask.values.is_empty() {
            return Err(Fault::new("no_values_asked", "a summary computes something".into()));
        }
        if shape.chart.is_some_and(|c| c.value >= shape.ask.values.len()) {
            return Err(Fault::new("no_such_value", "the chart is of a value that is not there".into()));
        }
        let mut groups = shape.ask.rows.iter().chain(&shape.ask.across);
        groups.try_for_each(|g| self.grouped(self.whole(shape.of), *g).map(drop))
    }

    /// Where rows are in the sheet's own order, from 0.
    pub fn numbers(&mut self, sheet: Id, ids: &[Id]) -> Result<Vec<usize>, Fault> {
        let sought: HashMap<Id, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let mut out = vec![0; ids.len()];
        for (at, (_, id)) in self.order(sheet)?.iter().enumerate() {
            if let Some(i) = sought.get(id) {
                out[*i] = at;
            }
        }
        Ok(out)
    }

    /// Leaves in a window only the rows a stored formula is true for.
    pub fn keep_only(&mut self, view: u64, stored: &str) -> Result<usize, Fault> {
        let sheet = self.sheet_of(view)?;
        let known = self.known_columns(sheet);
        let now = now();
        let build =
            Build { known: &known, language: self.language, now: &now, table: "t", far: &self.held.numbers };
        let truth = build.truth(stored)?;
        let sql = format!("SELECT t.id::text FROM {} AS t WHERE ({truth}) IS TRUE", step::table(sheet));
        let mut pass = std::collections::HashSet::new();
        for r in self.engine_mut().rows(&sql, &[])? {
            pass.insert(r.into_iter().next().flatten().ok_or("a row without an id")?.parse::<Id>()?);
        }
        let ids = self.ids(view, 0, usize::MAX)?.into_iter().filter(|id| pass.contains(id)).collect();
        let look = self.how_seen(view)?.clone();
        self.set_look(view, look, Some(ids), None);
        self.count(view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_dates_in_words_and_to_their_last_day() {
        use Language::{En, Hu};
        for (p, day, last, hu, en) in [
            (Part::Year, "2026-01-01", "2026-12-31", "2026", "2026"),
            (Part::Quarter, "2026-10-01", "2026-12-31", "2026. 4. negyedév", "2026 Q4"),
            (Part::Month, "2024-02-01", "2024-02-29", "2024. február", "February 2024"),
            (Part::Month, "2026-12-01", "2026-12-31", "2026. december", "December 2026"),
            (
                Part::Week,
                "2026-12-28",
                "2027-01-03",
                "2026. 12. 28. – 2027. 01. 03.",
                "2026-12-28 – 2027-01-03",
            ),
        ] {
            assert_eq!(p.last(day).as_deref(), Some(last));
            assert_eq!((&*p.shown(day, Hu), &*p.shown(day, En)), (hu, en));
        }
    }
}
