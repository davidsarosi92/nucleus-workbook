// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Calculation sheets: free cells, with names like `B3`.
//!
//! Such a sheet is a table like any other, of columns whose cells each have
//! a kind of their own ([`Kind::Free`]). A cell's formula stands in the marks,
//! as elsewhere, with the lasting ids of the rows and columns it names, so
//! that it goes on naming the same ones wherever they are moved. It is
//! computed here, by the same functions as those of data sheets.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::Id;
use crate::area::{Area, Entry, GAP};
use crate::computed::now;
use crate::engine::Engine;
use crate::fault::Fault;
use crate::formula::check::free as type_of;
use crate::formula::far::{self, List};
use crate::formula::inside::moment;
use crate::formula::run::{Cx, Memo};
use crate::formula::syntax::{At, Dialect, Node, What, letters, read, write};
use crate::formula::{self, Type, Val, Why};
use crate::held::Around;
use crate::kind::{Kind, Rules};
use crate::own::{mark, parts};
use crate::place::Place;
use crate::step::{self, Cell, Column, Kept, Step};
use crate::typed::Language;
use crate::workbook::Workbook;

/// The most columns and rows a formula may name past the last, and the sheet
/// grows to.
const ROWS: usize = 10_000;

/// The most cells read at every letter of a formula that is being written.
const TRIED: usize = 20_000;

/// A cell's kind and value, from what the table holds.
pub(crate) fn split(v: &str) -> Option<(Kind, &str)> {
    let kind = match v.as_bytes().first()? {
        b'n' => Kind::Number,
        b't' => Kind::Text,
        b'd' => Kind::Date,
        b'm' => Kind::Moment,
        b'b' => Kind::Truth,
        _ => return None,
    };
    Some((kind, &v[1..]))
}

/// What the table holds for a value of a kind.
pub(crate) fn joined(kind: Kind, v: &str) -> String {
    let sign = match kind {
        Kind::Number => 'n',
        Kind::Date => 'd',
        Kind::Moment => 'm',
        Kind::Truth => 'b',
        _ => 't',
    };
    format!("{sign}{v}")
}

/// Whether a sheet is one for calculations.
pub(crate) fn is_free(columns: &[Column], sheet: Id) -> bool {
    columns.iter().any(|c| c.sheet == sheet && c.kind == Kind::Free)
}

/// Its columns are named by where they are.
pub(crate) fn name(columns: &mut [Column]) {
    let mut at: HashMap<Id, u32> = HashMap::new();
    let mut all: Vec<&mut Column> =
        columns.iter_mut().filter(|c| c.kind == Kind::Free && !c.deleted).collect();
    all.sort_by_key(|c| c.place);
    for c in all {
        let n = at.entry(c.sheet).or_default();
        c.name = letters(*n);
        *n += 1;
    }
}

/// Which rows and columns a sheet has, in order.
#[derive(Default)]
pub(crate) struct Lines {
    pub(crate) columns: Vec<Id>,
    pub(crate) rows: Vec<Id>,
    pub(crate) column_at: HashMap<Id, u32>,
    pub(crate) row_at: HashMap<Id, u32>,
}

impl Lines {
    pub(crate) fn new(columns: Vec<Id>, rows: Vec<Id>) -> Self {
        let at = |all: &[Id]| all.iter().enumerate().map(|(i, id)| (*id, i as u32)).collect();
        Self { column_at: at(&columns), row_at: at(&rows), columns, rows }
    }

    /// `@$column.$row` by numbers, from the ids that are stored.
    pub(crate) fn numbers(&self, stored: &str) -> String {
        each(stored, |c, r, stays| {
            let at = |t: &str, all: &HashMap<Id, u32>| all.get(&t.parse::<Id>().ok()?).copied();
            match (at(c, &self.column_at), at(r, &self.row_at)) {
                (Some(c), Some(r)) => token(&c.to_string(), &r.to_string(), stays),
                _ => "@!".into(),
            }
        })
    }

    /// The ids, from numbers.
    pub(crate) fn ids(&self, numbers: &str) -> String {
        each(numbers, |c, r, stays| {
            let at = |t: &str, all: &[Id]| all.get(t.parse::<usize>().ok()?).map(Id::plain);
            match (at(c, &self.columns), at(r, &self.rows)) {
                (Some(c), Some(r)) => token(&c, &r, stays),
                _ => "@!".into(),
            }
        })
    }
}

fn token(c: &str, r: &str, (cs, rs): (bool, bool)) -> String {
    let stays = |is: bool| if is { "$" } else { "" };
    format!("@{}{c}.{}{r}", stays(cs), stays(rs))
}

/// The cells a stored formula names, each replaced.
fn each(stored: &str, mut with: impl FnMut(&str, &str, (bool, bool)) -> String) -> String {
    let mut out = String::with_capacity(stored.len());
    let (mut rest, mut quoted) = (stored, false);
    while let Some(i) = rest.find(['"', '@']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if rest.starts_with('"') || quoted {
            quoted ^= rest.starts_with('"');
            out.push_str(&rest[..1]);
            rest = &rest[1..];
            continue;
        }
        let end = rest[1..]
            .find(|c: char| !c.is_ascii_hexdigit() && !matches!(c, '$' | '.'))
            .map_or(rest.len(), |n| n + 1);
        match rest[1..end].split_once('.') {
            Some((c, r)) => {
                let bare = |t: &'_ str| t.trim_start_matches('$').to_string();
                out.push_str(&with(&bare(c), &bare(r), (c.starts_with('$'), r.starts_with('$'))));
            }
            None => out.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    out + rest
}

/// The formula a cell has when it is repeated so far down and to the right.
fn shifted(numbers: &str, down: i64, right: i64) -> String {
    each(numbers, |c, r, (cs, rs)| {
        let to = |t: &str, stays: bool, by: i64| {
            let n = t.parse::<i64>().ok()?;
            Some(if stays { n } else { n + by }).filter(|n| (0..=1_048_575).contains(n))
        };
        match (to(c, cs, right), to(r, rs, down)) {
            (Some(c), Some(r)) => token(&c.to_string(), &r.to_string(), (cs, rs)),
            _ => "@!".into(),
        }
    })
}

/// The cells a formula names.
fn named(n: &Node) -> Vec<(At, At)> {
    let mut out = vec![];
    n.each(&mut |n| match &n.what {
        What::Cell(a) if !a.gone => out.push((*a, *a)),
        What::Range(a, b) => out.push((*a, *b)),
        _ => {}
    });
    out
}

type There = (u32, u32);

/// Rows of cells: what the table holds of each, and its formula by numbers.
type Cells = Vec<Vec<(Option<String>, Option<String>)>>;

/// What a formula would give.
type Tried = Result<(Kind, String), Why>;

/// The most cells copied with their formulas.
const KEPT: usize = 200_000;

/// Cells as they were when they were copied.
pub(crate) struct Copied {
    sheet: Id,
    from: (usize, usize),
    text: String,
    cells: Cells,
    cut: bool,
}

struct Sums {
    /// By column and row.
    values: HashMap<There, Result<Val, Why>>,
    formulas: Vec<(There, Node, String)>,
}

/// Its formulas in an order in which each comes after those it needs.
fn ordered(s: &Sums) -> Result<Vec<usize>, Fault> {
    let at: HashMap<There, usize> = s.formulas.iter().enumerate().map(|(i, f)| (f.0, i)).collect();
    let mut waits = vec![0_usize; s.formulas.len()];
    let mut next: Vec<Vec<usize>> = vec![vec![]; s.formulas.len()];
    for (i, (_, n, _)) in s.formulas.iter().enumerate() {
        let mut needs: HashSet<usize> = HashSet::new();
        for (a, b) in named(n) {
            let size = u64::from(b.column - a.column + 1) * u64::from(b.row - a.row + 1);
            if size as usize <= at.len() {
                let all = (a.row..=b.row).flat_map(|r| (a.column..=b.column).map(move |c| (c, r)));
                needs.extend(all.filter_map(|p| at.get(&p).copied()));
            } else {
                let within =
                    |p: &&There| (a.column..=b.column).contains(&p.0) && (a.row..=b.row).contains(&p.1);
                needs.extend(
                    s.formulas.iter().map(|f| &f.0).filter(within).filter_map(|p| at.get(p).copied()),
                );
            }
        }
        waits[i] = needs.len();
        needs.into_iter().for_each(|n| next[n].push(i));
    }
    let mut out = Vec::with_capacity(waits.len());
    let mut free: VecDeque<usize> = (0..waits.len()).filter(|i| waits[*i] == 0).collect();
    while let Some(i) = free.pop_front() {
        out.push(i);
        for n in &next[i] {
            waits[*n] -= 1;
            if waits[*n] == 0 {
                free.push_back(*n);
            }
        }
    }
    if out.len() == waits.len() {
        return Ok(out);
    }
    // Back along those that wait one comes round.
    let mut way = vec![];
    let mut i = (0..waits.len()).find(|i| waits[*i] > 0).ok_or("one waits")?;
    while !way.contains(&i) {
        way.push(i);
        i = (0..waits.len()).find(|n| waits[*n] > 0 && next[*n].contains(&i)).ok_or("one before it waits")?;
    }
    let mut round: Vec<usize> = way[way.iter().position(|w| *w == i).unwrap_or(0)..].to_vec();
    round.push(i);
    round.reverse();
    let names: Vec<String> =
        round.iter().map(|i| s.formulas[*i].0).map(|(c, r)| format!("{}{}", letters(c), r + 1)).collect();
    Err(Fault::new("circle", format!("it needs itself: {}", names.join(" → "))).with("names", names))
}

/// Computes all of a sheet; the steps that undo what that changed.
pub(crate) fn compute(
    e: &mut Engine,
    a: Around<'_>,
    sheet: Id,
    numbers: &HashMap<Id, i64>,
) -> Result<Vec<Step>, Fault> {
    let mut columns: Vec<&Column> =
        a.columns.iter().filter(|c| c.sheet == sheet && !c.deleted && c.marks.is_some()).collect();
    columns.sort_by_key(|c| c.place);
    let table = step::table(sheet);
    let any = columns.iter().filter_map(|c| c.marks.as_ref()).map(|m| format!("{m} IS NOT NULL"));
    let any = any.collect::<Vec<_>>().join(" OR ");
    if columns.is_empty()
        || e.rows(&format!("SELECT 1::text FROM {table} WHERE {any} LIMIT 1"), &[])?.is_empty()
    {
        return Ok(vec![]);
    }
    let what: String =
        columns.iter().map(|c| format!(", {}, {}", c.field, c.marks.as_deref().unwrap_or("NULL"))).collect();
    let rows = e.rows(&format!("SELECT id::text{what} FROM {table} ORDER BY place, id"), &[])?;
    let ids: Vec<Id> = rows
        .iter()
        .map(|r| Ok(r[0].as_deref().unwrap_or_default().parse::<Id>()?))
        .collect::<Result<_, Fault>>()?;
    let lines = Lines::new(columns.iter().map(|c| c.id).collect(), ids);
    let mut s = Sums { values: HashMap::new(), formulas: vec![] };
    let mut had: HashMap<There, (Option<String>, String)> = HashMap::new();
    for (i, mut r) in rows.into_iter().enumerate() {
        for j in 0..columns.len() {
            let at = (j as u32, i as u32);
            let (v, m) = (r[2 * j + 1].take(), r[2 * j + 2].take());
            match m.as_deref().map(|m| parts(m).1).filter(|f| !f.is_empty()) {
                Some(f) => {
                    let f = lines.numbers(f);
                    let n = read(&f, Dialect::Stored, &[])
                        .map_err(|f| Fault::new("damaged", format!("a stored formula: {}", f.text)))?;
                    s.formulas.push((at, n, f));
                    had.insert(at, (v, m.unwrap_or_default()));
                }
                None => {
                    if let Some((kind, v)) = v.as_deref().and_then(split)
                        && let Some(v) = Val::of(kind, v)
                    {
                        s.values.insert(at, Ok(v));
                    }
                }
            }
        }
    }
    let order = ordered(&s)?;
    let known = a.known(sheet);
    let far: HashMap<Id, Arc<List>> =
        numbers.iter().filter_map(|(id, n)| Some((*id, far::numbered(*n)?))).collect();
    let now = moment(&now()).ok_or("no moment")?;
    let values = RefCell::new(std::mem::take(&mut s.values));
    let cell = |c: u32, r: u32| values.borrow().get(&(c, r)).cloned().unwrap_or(Ok(Val::Empty));
    let kind = |c: u32, r: u32| match values.borrow().get(&(c, r)) {
        Some(Ok(v)) => v.kind(),
        _ => Type::Nothing,
    };
    let mut change: BTreeMap<usize, (Vec<Cell>, Vec<Cell>)> = BTreeMap::new();
    for i in order {
        let (at, n, text) = &s.formulas[i];
        let is = match type_of(n, text, &known, &kind) {
            Err(f) => Err(match f.code {
                "wrong_type" | "mixed_types" => Why::new("other_type"),
                code => formula::from_code(code),
            }),
            Ok(_) => {
                let memo = Memo::default();
                let cx = Cx {
                    language: a.language,
                    now,
                    values: HashMap::new(),
                    far: &far,
                    cells: Some(&cell),
                    memo: &memo,
                };
                cx.value(n)
            }
        };
        let held = is.as_ref().ok().and_then(|v| Some(joined(v.kind().kind(), &v.plain()?)));
        let why = is.as_ref().err().map(formula::code).unwrap_or_default();
        let (was, m) = &had[at];
        let row = lines.rows[at.1 as usize];
        let (v, marks) = change.entry(at.0 as usize).or_default();
        if held != *was {
            v.push(Cell { row, value: held, over: None });
        }
        let now = mark(&why, parts(m).1);
        if now != *m {
            marks.push(Cell { row, value: Some(now), over: None });
        }
        values.borrow_mut().insert(*at, is);
    }
    let mut back = vec![];
    for (j, (values, marks)) in change {
        let c = columns[j];
        for (field, kind, cells) in
            [(c.field.clone(), c.kind, values), (c.marks.clone().unwrap_or_default(), Kind::Text, marks)]
        {
            if !cells.is_empty() {
                back.extend(Step::Cells { sheet, field, kind, cells }.go(e)?);
            }
        }
    }
    Ok(back)
}

/// A new column of such a sheet, and the steps that make it.
pub(crate) fn column(sheet: Id, place: Place) -> (Vec<Step>, Column) {
    let id = Id::new();
    let marks = format!("c_{}", Id::new().plain());
    let c = Column {
        id,
        sheet,
        // Until it is read again it has none that is seen.
        name: id.plain(),
        place,
        deleted: false,
        kind: Kind::Free,
        field: format!("c_{}", id.plain()),
        rules: Rules::default(),
        formula: None,
        below: None,
        marks: Some(marks.clone()),
    };
    let steps = vec![
        Step::Field { sheet, field: c.field.clone(), kind: Kind::Free },
        Step::Field { sheet, field: marks, kind: Kind::Text },
        Step::Column(c.clone()),
    ];
    (steps, c)
}

impl Workbook {
    /// Whether a sheet is one of free cells.
    pub fn is_free(&self, sheet: Id) -> bool {
        is_free(self.columns_all(), sheet)
    }

    pub(crate) fn lines(&mut self, sheet: Id) -> Result<Lines, Fault> {
        let rows = self.order(sheet)?.iter().map(|r| r.1).collect();
        Ok(Lines::new(self.columns(sheet).map(|c| c.id).collect(), rows))
    }

    /// A formula of a cell, as a user reads it.
    pub(crate) fn show_free(
        &mut self,
        sheet: Id,
        stored: &[&str],
        l: Language,
    ) -> Result<Vec<String>, Fault> {
        let (lines, known) = (self.lines(sheet)?, self.known_columns(sheet));
        Ok(stored.iter().map(|f| formula::show(&lines.numbers(f), l, &known).unwrap_or_default()).collect())
    }

    /// Reads what a user wrote into a cell: the formula by numbers.
    fn read_free(&self, sheet: Id, text: &str, l: Language) -> Result<Node, Fault> {
        let known = self.known_columns(sheet);
        let n = read(text, Dialect::Of(l), &known)?;
        // What cells hold can change: of them anything goes.
        type_of(&n, text, &known, &|_, _| Type::Nothing)?;
        Ok(n)
    }

    /// The steps that make a sheet at least so wide and high, and its lines then.
    pub(crate) fn grown(
        &mut self,
        sheet: Id,
        wide: usize,
        high: usize,
    ) -> Result<(Vec<Step>, Lines, Vec<Column>), Fault> {
        let mut columns: Vec<Column> = self.columns(sheet).cloned().collect();
        let mut rows: Vec<Id> = self.order(sheet)?.iter().map(|r| r.1).collect();
        let limit = crate::bring::COLUMNS;
        if wide > limit {
            let f = Fault::new("too_many_columns", format!("a sheet has at most {limit} columns"));
            return Err(f.with("limit", limit));
        }
        if high > rows.len() + ROWS.max(GAP) {
            return Err(Fault::new("too_far", "too far below the last row".into()));
        }
        let mut steps = vec![];
        let new = wide.saturating_sub(columns.len());
        let last = self.every_column(sheet).map(|c| c.place).max();
        for place in Place::between(last, None, new).ok_or("no room for columns")? {
            let (more, c) = column(sheet, place);
            steps.extend(more);
            columns.push(c);
        }
        let new = high.saturating_sub(rows.len());
        if new > 0 {
            let last = self.order(sheet)?.last().map(|r| r.0);
            let places = Place::between(last, None, new).ok_or("no room for rows")?;
            let kept: Vec<Kept> =
                places.into_iter().map(|place| Kept { id: Id::new(), place, values: vec![] }).collect();
            rows.extend(kept.iter().map(|k| k.id));
            steps.push(Step::Insert { sheet, fields: vec![], rows: kept });
        }
        Ok((steps, Lines::new(columns.iter().map(|c| c.id).collect(), rows), columns))
    }

    /// Writes cells by column and row: a value as the table holds it, or a
    /// formula by numbers.
    fn write_free(
        &mut self,
        what: &'static str,
        sheet: Id,
        cells: Vec<(There, Option<String>, Option<String>)>,
    ) -> Result<(), Fault> {
        let (mut wide, mut high) = (0, 0);
        for ((c, r), _, f) in &cells {
            (wide, high) = (wide.max(*c + 1), high.max(*r + 1));
            if let Some(f) = f {
                let n = read(f, Dialect::Stored, &[])?;
                for (_, b) in named(&n) {
                    (wide, high) = (wide.max(b.column + 1), high.max(b.row + 1));
                }
            }
        }
        let (mut steps, lines, columns) = self.grown(sheet, wide as usize, high as usize)?;
        let mut by: BTreeMap<u32, (Vec<Cell>, Vec<Cell>)> = BTreeMap::new();
        for ((c, r), value, f) in cells {
            let row = lines.rows[r as usize];
            let (values, marks) = by.entry(c).or_default();
            if f.is_none() {
                values.push(Cell { row, value, over: None });
            }
            marks.push(Cell { row, value: f.map(|f| mark("", &lines.ids(&f))), over: None });
        }
        for (c, (values, marks)) in by {
            let c = &columns[c as usize];
            for (field, kind, cells) in
                [(c.field.clone(), c.kind, values), (c.marks.clone().unwrap_or_default(), Kind::Text, marks)]
            {
                if !cells.is_empty() {
                    steps.push(Step::Cells { sheet, field, kind, cells });
                }
            }
        }
        self.done(what, steps)
    }

    /// Writes a formula into a cell.
    pub(crate) fn enter_free(
        &mut self,
        sheet: Id,
        at: (usize, usize),
        text: &str,
        l: Language,
    ) -> Result<(), Fault> {
        let n = self.read_free(sheet, text, l)?;
        let f = write(&n, Dialect::Stored, &self.known_columns(sheet));
        self.write_free("set_formula", sheet, vec![((at.1 as u32, at.0 as u32), None, Some(f))])
    }

    /// Writes typed or pasted texts from a cell on; those with `=` are formulas.
    pub(crate) fn type_free(
        &mut self,
        what: &'static str,
        sheet: Id,
        (top, left): (usize, usize),
        cells: &[Vec<Option<String>>],
        how: &Entry,
    ) -> Result<(), Fault> {
        let mut out = vec![];
        let known = self.known_columns(sheet);
        for (i, r) in cells.iter().enumerate() {
            for (j, t) in r.iter().enumerate() {
                let at = ((left + j) as u32, (top + i) as u32);
                let f = t.as_ref().filter(|t| t.len() > 1 && t.starts_with('='));
                // A text that is no formula stays what it is.
                let f = f.and_then(|t| self.read_free(sheet, t, how.language).ok());
                let f = f.map(|n| write(&n, Dialect::Stored, &known));
                let v = t.as_deref().filter(|t| !t.is_empty()).map(|t| how.language.read(Kind::Free, t));
                out.push((at, v.transpose()?, f));
            }
        }
        self.write_free(what, sheet, out)
    }

    /// What cells hold: values, or formulas by numbers.
    fn cells_free(&mut self, sheet: Id, at: Area) -> Result<Cells, Fault> {
        let columns: Vec<Column> =
            self.columns(sheet).skip(at.left).take(at.right - at.left).cloned().collect();
        let lines = self.lines(sheet)?;
        let rows: Vec<Id> = lines.rows.iter().skip(at.top).take(at.bottom - at.top).copied().collect();
        let what: String = columns
            .iter()
            .map(|c| format!(", t.{}, t.{}", c.field, c.marks.as_deref().unwrap_or("NULL")))
            .collect();
        let mut there = step::look(self.engine_mut(), &step::table(sheet), &what, &rows)?;
        let wide = at.right - at.left;
        let mut out = vec![];
        for i in 0..at.bottom - at.top {
            let mut line = vec![(None, None); wide];
            if let Some(r) = rows.get(i).and_then(|id| there.remove(id)) {
                for (j, two) in r.chunks(2).enumerate() {
                    let f = two[1].as_deref().map(|m| parts(m).1).filter(|f| !f.is_empty());
                    line[j] = (two[0].clone(), f.map(|f| lines.numbers(f)));
                }
            }
            out.push(line);
        }
        Ok(out)
    }

    /// How many cells of an area but the first hold something, and the steps
    /// that empty them.
    pub(crate) fn lost_free(&mut self, sheet: Id, at: Area) -> Result<(usize, Vec<Step>), Fault> {
        let cells = self.cells_free(sheet, at)?;
        let lines = self.lines(sheet)?;
        let columns: Vec<Column> = self.columns(sheet).cloned().collect();
        let (mut count, mut steps) = (0, vec![]);
        for (j, c) in columns.iter().enumerate().take(at.right).skip(at.left) {
            let mut rows = vec![];
            for (i, line) in cells.iter().enumerate() {
                let (v, f) = &line[j - at.left];
                if (i, j) != (0, at.left) && (v.is_some() || f.is_some()) {
                    rows.push(lines.rows[at.top + i]);
                }
            }
            count += rows.len();
            for (field, kind) in [(Some(c.field.clone()), c.kind), (c.marks.clone(), Kind::Text)] {
                if let Some(field) = field.filter(|_| !rows.is_empty()) {
                    let cells = rows.iter().map(|row| Cell { row: *row, value: None, over: None });
                    steps.push(Step::Cells { sheet, field, kind, cells: cells.collect() });
                }
            }
        }
        Ok((count, steps))
    }

    /// What a formula that is being written would give; none if it names too
    /// many cells to be read at every letter.
    pub(crate) fn try_free(
        &mut self,
        sheet: Id,
        (row, column): (usize, usize),
        text: &str,
    ) -> Result<Option<Tried>, Fault> {
        let l = self.language;
        let Ok(n) = self.read_free(sheet, text, l) else { return Ok(None) };
        let known = self.known_columns(sheet);
        let stored = write(&n, Dialect::Stored, &known);
        let all = named(&n);
        let size = |(a, b): &(At, At)| (b.column - a.column + 1) as usize * (b.row - a.row + 1) as usize;
        let itself = |(a, b): &(At, At)| {
            (a.row as usize..=b.row as usize).contains(&row)
                && (a.column as usize..=b.column as usize).contains(&column)
        };
        if all.iter().map(size).sum::<usize>() > TRIED || all.iter().any(itself) {
            return Ok(None);
        }
        let mut values: HashMap<There, Result<Val, Why>> = HashMap::new();
        for (a, b) in all {
            let at = Area {
                top: a.row as usize,
                left: a.column as usize,
                bottom: b.row as usize + 1,
                right: b.column as usize + 1,
            };
            for (i, (r, why)) in
                self.cells_free(sheet, at)?.into_iter().zip(self.reasons_free(sheet, at)?).enumerate()
            {
                for (j, ((v, _), why)) in r.into_iter().zip(why).enumerate() {
                    let v = match why {
                        Some(w) => Some(Err(w)),
                        None => v.as_deref().and_then(split).and_then(|(k, v)| Val::of(k, v)).map(Ok),
                    };
                    if let Some(v) = v {
                        values.insert((a.column + j as u32, a.row + i as u32), v);
                    }
                }
            }
        }
        let kind = |c: u32, r: u32| match values.get(&(c, r)) {
            Some(Ok(v)) => v.kind(),
            _ => Type::Nothing,
        };
        if type_of(&n, text, &known, &kind).is_err() {
            return Ok(Some(Err(Why::new("other_type"))));
        }
        self.hold(&[&stored])?;
        let far: HashMap<Id, Arc<List>> =
            self.held.numbers.iter().filter_map(|(id, n)| Some((*id, far::numbered(*n)?))).collect();
        let cell = |c: u32, r: u32| values.get(&(c, r)).cloned().unwrap_or(Ok(Val::Empty));
        let memo = Memo::default();
        let now = moment(&now()).ok_or("no moment")?;
        let cx = Cx { language: l, now, values: HashMap::new(), far: &far, cells: Some(&cell), memo: &memo };
        Ok(Some(cx.value(&n).map(|v| (v.kind().kind(), v.plain().unwrap_or_default()))))
    }

    /// Why cells of an area have no value.
    fn reasons_free(&mut self, sheet: Id, at: Area) -> Result<Vec<Vec<Option<Why>>>, Fault> {
        let columns: Vec<Column> =
            self.columns(sheet).skip(at.left).take(at.right - at.left).cloned().collect();
        let rows: Vec<Id> =
            self.order(sheet)?.iter().skip(at.top).take(at.bottom - at.top).map(|r| r.1).collect();
        let what: String =
            columns.iter().map(|c| format!(", t.{}", c.marks.as_deref().unwrap_or("NULL"))).collect();
        let mut there = step::look(self.engine_mut(), &step::table(sheet), &what, &rows)?;
        let wide = at.right - at.left;
        Ok((0..at.bottom - at.top)
            .map(|i| {
                let mut line = vec![None; wide];
                for (j, m) in rows.get(i).and_then(|id| there.remove(id)).into_iter().flatten().enumerate() {
                    let why = m.as_deref().map(|m| parts(m).0).filter(|w| !w.is_empty());
                    line[j] = why.map(formula::from_code);
                }
                line
            })
            .collect())
    }

    /// Keeps copied cells with their formulas: the text of the clipboard has
    /// only what they show.
    pub(crate) fn copy_free(&mut self, view: u64, at: Area, text: &str, cut: bool) -> Result<(), Fault> {
        self.copied = None;
        let sheet = self.seen(view)?;
        if !self.is_free(sheet) {
            return Ok(());
        }
        let at = Area {
            bottom: at.bottom.min(self.order(sheet)?.len()),
            right: at.right.min(self.columns(sheet).count()),
            ..at
        };
        // What is hidden is not given away by a copy.
        let hidden = self.hidden_in(view, at)?.contains(&true);
        let size = at.bottom.saturating_sub(at.top) * at.right.saturating_sub(at.left);
        if hidden || size == 0 || size > KEPT {
            return Ok(());
        }
        let cells = self.cells_free(sheet, at)?;
        self.copied = Some(Copied { sheet, from: (at.top, at.left), text: text.into(), cells, cut });
        Ok(())
    }

    /// Pastes the cells copied last, if the text is of them; where to.
    pub(crate) fn paste_free(&mut self, sheet: Id, to: Area, text: &str) -> Result<Option<Area>, Fault> {
        let Some(c) = self.copied.as_ref().filter(|c| c.sheet == sheet && c.text == text) else {
            return Ok(None);
        };
        // Cells that were cut are moved: they go on naming the same ones.
        let (cells, from, moved) = (c.cells.clone(), c.from, c.cut);
        self.repeat_cells(sheet, &cells, from, to, moved).map(Some)
    }

    /// Repeats the cells of an area over another: formulas name what stands
    /// as far from them as it did.
    pub fn repeat(&mut self, view: u64, from: Area, to: Area) -> Result<(), Fault> {
        let sheet = self.seen(view)?;
        if !self.is_free(sheet) {
            return Err("only cells of a calculation sheet are repeated".into());
        }
        let cells = self.cells_free(sheet, from)?;
        self.repeat_cells(sheet, &cells, (from.top, from.left), to, false).map(drop)
    }

    fn repeat_cells(
        &mut self,
        sheet: Id,
        cells: &Cells,
        from: (usize, usize),
        to: Area,
        moved: bool,
    ) -> Result<Area, Fault> {
        let (high, wide) = (cells.len(), cells.first().map_or(0, Vec::len));
        if high == 0 || wide == 0 {
            return Ok(to);
        }
        // In a larger area as often as they fit into it.
        let times = |room: usize, one: usize| if room.is_multiple_of(one) { (room / one).max(1) } else { 1 };
        let rows = high * times(to.bottom.saturating_sub(to.top), high);
        let columns = wide * times(to.right.saturating_sub(to.left), wide);
        let mut out = vec![];
        for i in 0..rows {
            for j in 0..columns {
                let (v, f) = &cells[i % high][j % wide];
                let down = (to.top + i) as i64 - (from.0 + i % high) as i64;
                let right = (to.left + j) as i64 - (from.1 + j % wide) as i64;
                let at = ((to.left + j) as u32, (to.top + i) as u32);
                let f = f.as_deref().map(|f| if moved { f.to_string() } else { shifted(f, down, right) });
                out.push((at, v.clone(), f));
            }
        }
        self.write_free("paste", sheet, out)?;
        Ok(Area { bottom: to.top + rows, right: to.left + columns, ..to })
    }

    /// Fills `to` from the cells of `from` within it, in one direction.
    pub(crate) fn fill_free(&mut self, sheet: Id, from: Area, to: Area) -> Result<(), Fault> {
        let cells = self.cells_free(sheet, from)?;
        let (high, wide) = (cells.len() as i64, cells.first().map_or(0, Vec::len) as i64);
        if high == 0 || wide == 0 {
            return Ok(());
        }
        let down = to.left == from.left && to.right == from.right;
        // Each line in the direction goes on by itself.
        let lines: Vec<Vec<_>> = if down {
            (0..wide as usize).map(|j| cells.iter().map(|r| r[j].clone()).collect()).collect()
        } else {
            cells.clone()
        };
        let series: Vec<Option<(Kind, crate::area::Series)>> = lines
            .iter()
            .map(|l| {
                let all: Option<Vec<(Kind, &str)>> =
                    l.iter().map(|(v, f)| v.as_deref().filter(|_| f.is_none()).and_then(split)).collect();
                let all = all?;
                let kind = all.first()?.0;
                let even = all.iter().all(|v| v.0 == kind);
                let line = all.iter().map(|v| Some(v.1.to_string())).collect();
                even.then(|| (kind, crate::area::Series::of(kind, line)))
            })
            .collect();
        let mut out = vec![];
        for r in to.top..to.bottom {
            for c in to.left..to.right {
                if (from.top..from.bottom).contains(&r) && (from.left..from.right).contains(&c) {
                    continue;
                }
                let (i, j) = (r as i64 - from.top as i64, c as i64 - from.left as i64);
                let (si, sj) = (i.rem_euclid(high), j.rem_euclid(wide));
                let (line, at) = if down { (sj, i) } else { (si, j) };
                let (v, f) = &cells[si as usize][sj as usize];
                let v = match &series[line as usize] {
                    Some((kind, s)) => s.at(at).map(|v| joined(*kind, &v)),
                    None => v.clone(),
                };
                out.push(((c as u32, r as u32), v, f.as_deref().map(|f| shifted(f, i - si, j - sj))));
            }
        }
        self.write_free("fill", sheet, out)
    }

    /// What deleting rows or columns of such a sheet does to the formulas
    /// that name ranges, and to merged cells: they end at the next one.
    pub(crate) fn mended(&mut self, steps: Vec<Step>) -> Result<Vec<Step>, Fault> {
        let mut gone: HashMap<Id, HashSet<Id>> = HashMap::new();
        for s in &steps {
            match s {
                Step::Delete { sheet, rows } if self.is_free(*sheet) => {
                    gone.entry(*sheet).or_default().extend(rows);
                }
                Step::Column(c) if c.kind == Kind::Free && c.deleted => {
                    gone.entry(c.sheet).or_default().insert(c.id);
                }
                _ => {}
            }
        }
        let mut out = vec![];
        for (sheet, gone) in gone {
            out.extend(self.mend_merged(sheet, &gone)?);
            let lines = self.lines(sheet)?;
            let columns: Vec<Column> = self.columns(sheet).cloned().collect();
            for c in &columns {
                let mut cells = vec![];
                for (row, m) in self.marks_of(c)? {
                    let (why, f) = parts(&m);
                    let is = mend(&lines, f, &gone);
                    if is != f && !gone.contains(&row) {
                        cells.push(Cell { row, value: Some(mark(why, &is)), over: None });
                    }
                }
                if let Some(field) = c.marks.clone().filter(|_| !cells.is_empty()) {
                    out.push(Step::Cells { sheet, field, kind: Kind::Text, cells });
                }
            }
        }
        out.extend(steps);
        Ok(out)
    }
}

/// A stored formula with the ends of its ranges on lines that stay.
fn mend(lines: &Lines, stored: &str, gone: &HashSet<Id>) -> String {
    let mut out = String::new();
    let mut rest = stored;
    // A range is two cells with `:` between; anywhere else that is in a text.
    while let Some(i) = rest.find(':') {
        let begins = rest[..i].rfind('@');
        let is_end = |t: &str| t.bytes().all(|b| b.is_ascii_hexdigit() || matches!(b, b'$' | b'.'));
        let (Some(from), Some(after)) =
            (begins.filter(|b| is_end(&rest[b + 1..i])), rest[i + 1..].strip_prefix('@'))
        else {
            out.push_str(&rest[..=i]);
            rest = &rest[i + 1..];
            continue;
        };
        let end =
            after.find(|c: char| !c.is_ascii_hexdigit() && !matches!(c, '$' | '.')).unwrap_or(after.len());
        let split = |t: &str| {
            let (c, r) = t.split_once('.')?;
            Some((
                c.trim_start_matches('$').parse::<Id>().ok()?,
                r.trim_start_matches('$').parse::<Id>().ok()?,
            ))
        };
        let (a, b) = (&rest[from + 1..i], &after[..end]);
        out.push_str(&rest[..from]);
        let Some((x, y)) = split(a).zip(split(b)) else {
            out.push_str(&rest[from..i + 2 + end]);
            rest = &after[end..];
            continue;
        };
        let is = (|| {
            let (c0, c1) = within(&lines.columns, &lines.column_at, (x.0, y.0), gone)?;
            let (r0, r1) = within(&lines.rows, &lines.row_at, (x.1, y.1), gone)?;
            let stays = |t: &str| (t.starts_with('$'), t.contains(".$"));
            Some(format!(
                "{}:{}",
                token(&c0.plain(), &r0.plain(), stays(a)),
                token(&c1.plain(), &r1.plain(), stays(b))
            ))
        })();
        out.push_str(&is.unwrap_or_else(|| "@!".into()));
        rest = &after[end..];
    }
    out + rest
}

/// The first and the last of the lines between two that stay.
pub(crate) fn within(
    all: &[Id],
    at: &HashMap<Id, u32>,
    ends: (Id, Id),
    gone: &HashSet<Id>,
) -> Option<(Id, Id)> {
    let (a, b) = (*at.get(&ends.0)? as usize, *at.get(&ends.1)? as usize);
    let stay: Vec<&Id> = all.get(a.min(b)..=a.max(b))?.iter().filter(|l| !gone.contains(l)).collect();
    Some((**stay.first()?, **stay.last()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_formula_names_what_is_as_far_from_it() {
        assert_eq!(shifted("sum(@1.2:@$1.$4)*@0.0&\"@1.1\"", 2, 1), "sum(@2.4:@$1.$4)*@1.2&\"@1.1\"");
        assert_eq!(shifted("@1.2+1", -3, 0), "@!+1");
    }

    #[test]
    fn a_range_ends_where_there_is_still_a_line() {
        let ids: Vec<Id> = (0..5).map(|_| Id::new()).collect();
        let l = Lines::new(vec![ids[0]], ids[1..].to_vec());
        let f = l.ids("sum(@0.0:@0.3)&\"a:@b\"");
        let gone = [ids[1], ids[4]].into();
        assert_eq!(l.numbers(&mend(&l, &f, &gone)), "sum(@0.1:@0.2)&\"a:@b\"");
        assert_eq!(l.numbers(&mend(&l, &f, &ids[1..].iter().copied().collect())), "sum(@!)&\"a:@b\"");
    }
}
