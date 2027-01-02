// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What assistants propose (`PLAN.md` §16). An assistant changes nothing: what
//! it wants is looked over here, waits, and is made only when the user accepts
//! it, all of it or some, as one step to be undone.
//!
//! What is new has an id of its own while it waits, so that a formula or a
//! cell can be of a column that is only proposed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use workbook_book::formula::{self, Known, Place};
use workbook_book::{Change, Column, Fault, Id, Kind, Language, Rules, Set, Workbook};

const EN: Language = Language::En;
/// Waiting in one workbook at most.
const MOST: usize = 5000;
/// Rows a proposed formula is tried on.
const TRIED: usize = 3;

/// What is asked for; everything in one call or nothing.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    #[serde(default, rename = "workbook")]
    _workbook: Option<String>,
    #[serde(default)]
    sheet: Option<String>,
    #[serde(default)]
    note: String,
    #[serde(default)]
    new_sheet: Option<String>,
    #[serde(default)]
    new_columns: Vec<NewColumn>,
    #[serde(default)]
    rename_columns: Vec<Renamed>,
    #[serde(default)]
    rules: Vec<Ruled>,
    #[serde(default)]
    formulas: Vec<Formed>,
    #[serde(default)]
    below: Vec<Formed>,
    #[serde(default)]
    cells: Vec<Celled>,
    #[serde(default)]
    new_rows: Vec<BTreeMap<String, Value>>,
    #[serde(default)]
    delete_rows: Vec<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewColumn {
    name: String,
    #[serde(default)]
    kind: Option<Kind>,
    #[serde(default)]
    formula: Option<String>,
    #[serde(default)]
    rules: Limits,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Renamed {
    column: String,
    to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ruled {
    column: String,
    rules: Limits,
}

/// Rules an assistant can give: not where values come from.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Limits {
    required: bool,
    min: Option<String>,
    max: Option<String>,
    choices: Vec<String>,
}

impl Limits {
    fn rules(self, from: Option<Id>, kind: Kind) -> Result<Rules, Fault> {
        let Self { required, min, max, choices } = self;
        Rules { required, min, max, choices, from }.checked(kind)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Formed {
    column: String,
    formula: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Celled {
    row: usize,
    column: String,
    value: Value,
}

#[derive(Clone)]
enum What {
    Sheet { id: Id, name: String },
    Column { id: Id, name: String, kind: Kind, rules: Rules, formula: Option<String> },
    Rename { column: Id, was: String, name: String },
    Rules { column: Id, kind: Kind, was: Rules, rules: Rules },
    Formula { column: Id, was: Option<String>, stored: Option<String> },
    Below { column: Id, was: Option<String>, stored: Option<String> },
    Cell { row: Id, column: Id, kind: Kind, was: Option<String>, value: Option<String> },
    Row { values: BTreeMap<Id, String> },
    Gone { row: Id },
}

/// One thing that can be accepted or declined.
#[derive(Clone)]
struct Item {
    id: u32,
    who: String,
    note: String,
    /// The sheet it is in, there or proposed.
    sheet: Id,
    what: What,
    /// Those without which it cannot be.
    needs: Vec<u32>,
}

/// Those of a workbook.
#[derive(Default)]
struct Waiting {
    last: u32,
    items: Vec<Item>,
    /// What was proposed and is there now.
    made: HashMap<Id, Id>,
    accepted: usize,
    declined: usize,
}

/// Those of every open workbook, by its number.
#[derive(Default)]
pub struct Proposals(Mutex<HashMap<u64, Waiting>>);

fn no(text: impl Into<String>) -> Fault {
    Fault::new("bad_proposal", text.into())
}

/// A sheet as it would be with what waits.
struct Sheet {
    id: Id,
    name: String,
    /// The one that makes it.
    by: Option<u32>,
    columns: Vec<Shown>,
}

#[derive(Clone)]
struct Shown {
    id: Id,
    name: String,
    kind: Kind,
    rules: Rules,
    formula: Option<String>,
    below: Option<String>,
    by: Option<u32>,
    withheld: bool,
}

impl Shown {
    fn of(c: &Column, withheld: &HashSet<Id>) -> Self {
        Self {
            id: c.id,
            name: c.name.clone(),
            kind: c.kind,
            rules: c.rules.clone(),
            formula: c.formula.clone(),
            below: c.below.as_ref().map(|b| b.formula.clone()),
            by: None,
            withheld: withheld.contains(&c.id),
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// The sheets with what waits in them.
fn sheets(b: &mut Workbook, w: &Waiting) -> Result<Vec<Sheet>, Fault> {
    let withheld = b.withheld()?;
    let mut all: Vec<Sheet> =
        b.sheets().map(|s| Sheet { id: s.id, name: s.name.clone(), by: None, columns: vec![] }).collect();
    for s in &mut all {
        s.columns = b.columns(s.id).map(|c| Shown::of(c, &withheld)).collect();
    }
    for i in &w.items {
        match &i.what {
            What::Sheet { id, name } => {
                all.push(Sheet { id: *id, name: name.clone(), by: Some(i.id), columns: vec![] });
            }
            What::Column { id, name, kind, rules, formula } => {
                if let Some(s) = all.iter_mut().find(|s| s.id == i.sheet) {
                    s.columns.push(Shown {
                        id: *id,
                        name: name.clone(),
                        kind: *kind,
                        rules: rules.clone(),
                        formula: formula.clone(),
                        below: None,
                        by: Some(i.id),
                        withheld: false,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(all)
}

/// The columns formulas of a sheet can name, those that wait too.
fn known(b: &Workbook, all: &[Sheet], sheet: Id) -> Vec<Known> {
    let mut out = b.known_columns(sheet);
    for s in all {
        out.extend(s.columns.iter().filter(|c| c.by.is_some()).map(|c| Known {
            id: c.id,
            name: c.name.clone(),
            sheet: s.name.clone(),
            near: s.id == sheet,
            kind: c.kind,
            field: String::new(),
            formula: c.formula.clone(),
            marks: None,
            out: None,
            deleted: false,
        }));
    }
    // Its own first: a name is looked for in order.
    out.sort_by_key(|k| !k.near);
    out
}

struct Plan<'a> {
    b: &'a mut Workbook,
    all: Vec<Sheet>,
    at: usize,
    last: u32,
    items: Vec<Item>,
    who: &'a str,
    note: &'a str,
}

impl Plan<'_> {
    fn sheet(&self) -> &Sheet {
        &self.all[self.at]
    }

    fn put(&mut self, what: What, needs: Vec<u32>) -> u32 {
        self.last += 1;
        let mut needs: Vec<u32> = needs.into_iter().chain(self.sheet().by).collect();
        needs.sort_unstable();
        needs.dedup();
        self.items.push(Item {
            id: self.last,
            who: self.who.into(),
            note: self.note.into(),
            sheet: self.sheet().id,
            what,
            needs,
        });
        self.last
    }

    fn column(&self, name: &str) -> Result<Shown, Fault> {
        let name = name.strip_prefix('[').and_then(|n| n.strip_suffix(']')).unwrap_or(name);
        let s = self.sheet();
        let is = s.columns.iter().find(|c| c.name == name);
        let c = is.or_else(|| s.columns.iter().find(|c| same(&c.name, name)));
        let c = c.ok_or_else(|| no(format!("There is no column {name:?} in {:?}.", s.name)))?;
        if c.withheld {
            return Err(Fault::new("withheld", format!("The user keeps the column {:?} from you.", c.name)));
        }
        Ok(c.clone())
    }

    /// A formula as it is stored, what it gives, and those it needs that wait.
    fn formula(&self, text: &str, place: Place, of: Option<Id>) -> Result<(String, Kind, Vec<u32>), Fault> {
        let known = known(self.b, &self.all, self.sheet().id);
        let f = formula::accept(text, EN, place, of, &known)?;
        let mut needs = vec![];
        for id in formula::columns_in(&f.stored) {
            let c = self.all.iter().flat_map(|s| &s.columns).find(|c| c.id == id);
            if c.is_some_and(|c| c.withheld) {
                let name = c.map_or("", |c| &c.name);
                return Err(Fault::new("withheld", format!("The user keeps the column {name:?} from you.")));
            }
            needs.extend(c.and_then(|c| c.by));
        }
        Ok((f.stored, f.gives.kind(), needs))
    }

    fn free(&self, name: &str) -> Result<String, Fault> {
        let name = name.trim();
        if name.is_empty() {
            return Err(no("A column needs a name."));
        }
        match self.sheet().columns.iter().any(|c| same(&c.name, name)) {
            true => Err(no(format!("There is a column {name:?} already."))),
            false => Ok(name.into()),
        }
    }

    fn rows(&mut self, wanted: &[usize]) -> Result<HashMap<usize, Id>, Fault> {
        if wanted.is_empty() {
            return Ok(HashMap::new());
        }
        let s = self.sheet();
        if s.by.is_some() {
            return Err(no("The sheet is only proposed, and has no rows yet: use new_rows."));
        }
        let (view, count) = self.b.view(s.id)?;
        let mut out = HashMap::new();
        let mut look = || {
            for n in wanted {
                if *n == 0 || *n > count {
                    return Err(no(format!("There is no row {n}, only {count}.")));
                }
                if !out.contains_key(n) {
                    out.extend(self.b.ids(view, n - 1, *n)?.pop().map(|id| (*n, id)));
                }
            }
            Ok(())
        };
        let r = look();
        self.b.close_view(view);
        r.map(|()| out)
    }

    /// A value as an assistant writes it, for a column.
    fn value(c: &Shown, v: &Value) -> Result<Option<String>, Fault> {
        if c.formula.is_some() {
            return Err(no(format!("{:?} is computed by a formula: change that instead.", c.name)));
        }
        let text = match v {
            Value::Null => None,
            Value::String(s) if s.is_empty() => None,
            Value::String(s) => Some(s.clone()),
            Value::Bool(_) | Value::Number(_) => Some(v.to_string()),
            _ => return Err(no("A value is a text, a number, true, false or null.")),
        };
        c.rules.check(c.kind, text.as_deref()).map_err(|f| {
            let text = format!("{} in {:?}: {}", text.as_deref().unwrap_or("nothing"), c.name, f.text);
            Fault { text, ..f }
        })
    }

    fn go(&mut self, a: Asked) -> Result<(), Fault> {
        for n in a.new_columns {
            let name = self.free(&n.name)?;
            let (formula, kind, needs) = match (&n.formula, n.kind) {
                (Some(f), _) => {
                    let (stored, kind, needs) = self.formula(f, Place::Row, None)?;
                    (Some(stored), kind, needs)
                }
                (None, Some(Kind::Free)) | (None, None) => {
                    return Err(no(format!("The column {name:?} needs a kind or a formula.")));
                }
                (None, Some(kind)) => (None, kind, vec![]),
            };
            let rules = n.rules.rules(None, kind)?;
            let id = Id::new();
            let what =
                What::Column { id, name: name.clone(), kind, rules: rules.clone(), formula: formula.clone() };
            let by = Some(self.put(what, needs));
            let at = self.at;
            let new = Shown { id, name, kind, rules, formula, below: None, by, withheld: false };
            self.all[at].columns.push(new);
        }
        for r in a.rename_columns {
            let c = self.column(&r.column)?;
            let name = if same(&c.name, r.to.trim()) { r.to.trim().to_string() } else { self.free(&r.to)? };
            self.put(What::Rename { column: c.id, was: c.name, name }, c.by.into_iter().collect());
        }
        for r in a.rules {
            let c = self.column(&r.column)?;
            let rules = r.rules.rules(c.rules.from, c.kind)?;
            let what = What::Rules { column: c.id, kind: c.kind, was: c.rules, rules };
            self.put(what, c.by.into_iter().collect());
        }
        for (all, place) in [(a.formulas, Place::Row), (a.below, Place::Summary)] {
            for f in all {
                let c = self.column(&f.column)?;
                let of = (place == Place::Row).then_some(c.id);
                let made = f.formula.as_deref().map(|t| self.formula(t, place, of)).transpose()?;
                let (stored, needs) = made.map_or((None, vec![]), |(s, _, n)| (Some(s), n));
                let what = match place {
                    Place::Row => What::Formula { column: c.id, was: c.formula, stored },
                    _ => What::Below { column: c.id, was: c.below, stored },
                };
                self.put(what, needs.into_iter().chain(c.by).collect());
            }
        }
        self.cells(&a.cells)?;
        for r in a.new_rows {
            let (mut values, mut needs) = (BTreeMap::new(), vec![]);
            for (name, v) in &r {
                let c = self.column(name)?;
                needs.extend(c.by);
                values.extend(Self::value(&c, v)?.map(|v| (c.id, v)));
            }
            if values.is_empty() {
                return Err(no("A new row needs at least one value."));
            }
            self.put(What::Row { values }, needs);
        }
        let rows = self.rows(&a.delete_rows)?;
        let mut seen = HashSet::new();
        for n in a.delete_rows.iter().filter(|n| seen.insert(**n)) {
            self.put(What::Gone { row: rows[n] }, vec![]);
        }
        Ok(())
    }

    fn cells(&mut self, cells: &[Celled]) -> Result<(), Fault> {
        let rows = self.rows(&cells.iter().map(|c| c.row).collect::<Vec<_>>())?;
        let mut of: Vec<(&Celled, Shown, Option<String>)> = vec![];
        for c in cells {
            let column = self.column(&c.column)?;
            let value = Self::value(&column, &c.value)?;
            of.push((c, column, value));
        }
        // What is there now; a column that waits has nothing yet.
        let mut there: Vec<Id> = of.iter().filter(|c| c.1.by.is_none()).map(|c| c.1.id).collect();
        there.sort_unstable();
        there.dedup();
        let ids: Vec<Id> = rows.values().copied().collect();
        let held = match there.is_empty() {
            true => HashMap::new(),
            false => self.b.held_by(self.sheet().id, &ids, &there)?,
        };
        for (c, column, value) in of {
            let row = rows[&c.row];
            let at = there.iter().position(|t| *t == column.id);
            let was = at.and_then(|at| held.get(&row)?.get(at)?.clone());
            // It is so already.
            if was.as_deref().and_then(|w| column.kind.check(w).ok()) == value {
                continue;
            }
            let what = What::Cell { row, column: column.id, kind: column.kind, was, value };
            self.put(what, column.by.into_iter().collect());
        }
        Ok(())
    }
}

impl Proposals {
    fn all(&self) -> MutexGuard<'_, HashMap<u64, Waiting>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Forgets those of workbooks that are not open any more.
    pub fn only(&self, open: &[u64]) {
        self.all().retain(|n, _| open.contains(n));
    }

    /// Takes in what an assistant asks for, if every part of it can be; the
    /// workbook is only read. How many things it became.
    pub fn propose(
        &self,
        book: u64,
        b: &mut Workbook,
        who: &str,
        a: &Value,
    ) -> Result<(usize, Value), Fault> {
        let mut a: Asked = serde_json::from_value(a.clone()).map_err(|e| no(e.to_string()))?;
        let mut books = self.all();
        let w = books.entry(book).or_default();
        let all = sheets(b, w)?;
        let note: String = a.note.chars().filter(|c| !c.is_control()).take(300).collect();
        let mut p = Plan { b, all, at: 0, last: w.last, items: vec![], who, note: &note };
        if let Some(name) = a.new_sheet.take() {
            let name = name.trim().to_string();
            if name.is_empty() || p.all.iter().any(|s| same(&s.name, &name)) {
                return Err(no(format!("A sheet cannot be called {name:?}: there is one, or it is empty.")));
            }
            let id = Id::new();
            p.all.push(Sheet { id, name: name.clone(), by: None, columns: vec![] });
            p.at = p.all.len() - 1;
            let by = p.put(What::Sheet { id, name }, vec![]);
            p.all[p.at].by = Some(by);
        } else {
            p.at = match &a.sheet {
                None if p.all.len() == 1 => 0,
                None => return Err(Fault::new("which_sheet", "Say which sheet.".into())),
                Some(n) => {
                    let is = p.all.iter().position(|s| s.name == *n);
                    let is = is.or_else(|| p.all.iter().position(|s| same(&s.name, n)));
                    is.ok_or_else(|| Fault::new("no_sheet", format!("There is no sheet {n:?}.")))?
                }
            };
            let id = p.sheet().id;
            if p.b.shape(id).is_some() || p.b.slice(id).is_some() || p.b.is_free(id) || p.b.link(id).is_some()
            {
                return Err(no(format!(
                    "{:?} is a summary, shows rows of another sheet, is a calculation sheet or from another source: nothing can be proposed there.",
                    p.sheet().name
                )));
            }
        }
        p.go(a)?;
        let (last, items) = (p.last, p.items);
        if items.is_empty() {
            return Err(no("Nothing would change."));
        }
        if w.items.len() + items.len() > MOST {
            return Err(no(format!(
                "More than {MOST} changes would wait: let the user decide on those first."
            )));
        }
        let n = items.len();
        w.last = last;
        w.items.extend(items);
        let say = "Nothing has changed yet: the user sees it in the window, and accepts or declines it.";
        Ok((n, json!({"proposed": n, "waiting": w.items.len(), "note": say})))
    }

    /// What became of those of a workbook, for an assistant.
    pub fn status(&self, book: u64) -> Value {
        let all = self.all();
        let of = |f: fn(&Waiting) -> usize| all.get(&book).map_or(0, f);
        json!({"waiting": of(|w| w.items.len()), "accepted": of(|w| w.accepted), "declined": of(|w| w.declined)})
    }

    /// How many wait in a workbook.
    pub fn count(&self, book: u64) -> usize {
        self.all().get(&book).map_or(0, |w| w.items.len())
    }

    /// Those that wait, as the user is shown them.
    pub fn show(&self, book: u64, b: &mut Workbook, l: Language) -> Result<Vec<Value>, Fault> {
        let books = self.all();
        let Some(w) = books.get(&book) else { return Ok(vec![]) };
        let all = sheets(b, w)?;
        let numbers = numbers(b, &w.items)?;
        let now = now(b, &w.items)?;
        let mut out = vec![];
        for i in &w.items {
            let sheet = w.made.get(&i.sheet).copied().unwrap_or(i.sheet);
            let known = known(b, &all, sheet);
            let column = |id: &Id| -> Option<&Shown> {
                let id = w.made.get(id).unwrap_or(id);
                all.iter().flat_map(|s| &s.columns).find(|c| c.id == *id)
            };
            let name = |id: &Id| column(id).map(|c| c.name.clone());
            let text = |f: &Option<String>| -> Option<String> {
                formula::show(&real(f.as_ref()?, &w.made), l, &known).ok()
            };
            let value = |k: Kind, v: &Option<String>| v.as_ref().map(|v| l.show(k, v));
            let mut m = match &i.what {
                What::Sheet { name, .. } => json!({"what": "sheet", "value": name}),
                What::Column { name, kind, rules, formula, .. } => {
                    json!({"what": "column", "value": name, "kind": kind, "rules": limits(rules, *kind, l), "formula": text(formula),
                           "gives": tried(b, sheet, formula, &all, *kind, l)})
                }
                What::Rename { column, was, name: to } => {
                    json!({"what": "rename", "was": was, "value": to, "gone": name(column).is_none()})
                }
                What::Rules { column, kind, was, rules } => {
                    json!({"what": "rules", "column": name(column), "kind": kind, "was": limits(was, *kind, l), "rules": limits(rules, *kind, l),
                           "gone": name(column).is_none()})
                }
                What::Formula { column: c, was, stored } => {
                    let kind = column(c).map_or(Kind::Text, |c| c.kind);
                    json!({"what": "formula", "column": name(c), "was": text(was), "value": text(stored),
                           "gives": tried(b, sheet, stored, &all, kind, l), "gone": name(c).is_none()})
                }
                What::Below { column, was, stored } => {
                    json!({"what": "below", "column": name(column), "was": text(was), "value": text(stored),
                           "gone": name(column).is_none()})
                }
                What::Cell { row, column, kind, was, value: v } => {
                    let gone = name(column).is_none() || !stands(&now, w, i);
                    json!({"what": "cell", "column": name(column), "row": numbers.get(row),
                           "was": value(*kind, was), "value": value(*kind, v), "gone": gone})
                }
                What::Row { values } => {
                    let of = |(id, v): (&Id, &String)| Some((name(id)?, json!(l.show(column(id)?.kind, v))));
                    let values: Vec<Value> =
                        values.iter().filter_map(of).map(|(n, v)| json!([n, v])).collect();
                    json!({"what": "row", "values": values})
                }
                What::Gone { row } => {
                    let of: Vec<&Shown> = all
                        .iter()
                        .filter(|s| s.id == sheet)
                        .flat_map(|s| &s.columns)
                        .filter(|c| c.by.is_none() && c.formula.is_none())
                        .take(6)
                        .collect();
                    let ids: Vec<Id> = of.iter().map(|c| c.id).collect();
                    let held = b.held_by(sheet, &[*row], &ids).unwrap_or_default().remove(row);
                    let gone = held.is_none();
                    let values: Vec<Value> = of
                        .iter()
                        .zip(held.unwrap_or_default())
                        .filter_map(|(c, v)| Some(json!([c.name, l.show(c.kind, &v?)])))
                        .collect();
                    json!({"what": "gone", "row": numbers.get(row), "values": values, "gone": gone})
                }
            };
            m["id"] = json!(i.id);
            m["who"] = json!(i.who);
            m["note"] = json!(i.note);
            m["sheet"] = json!(all.iter().find(|s| s.id == sheet).map(|s| &s.name));
            m["needs"] =
                json!(i.needs.iter().filter(|n| w.items.iter().any(|i| i.id == **n)).collect::<Vec<_>>());
            out.push(m);
        }
        Ok(out)
    }

    /// Makes those of `ids`, as one step; the others wait on. Cells that hold
    /// something else by now are left as they are, and told.
    pub fn accept(&self, book: u64, b: &mut Workbook, ids: &[u32]) -> Result<Value, Fault> {
        let mut books = self.all();
        let w = books.entry(book).or_default();
        let chosen: HashSet<u32> = ids.iter().copied().collect();
        let items: Vec<Item> = w.items.iter().filter(|i| chosen.contains(&i.id)).cloned().collect();
        let waits: HashSet<u32> = w.items.iter().map(|i| i.id).collect();
        let lacks = |i: &Item| i.needs.iter().any(|n| waits.contains(n) && !chosen.contains(n));
        if let Some(i) = items.iter().find(|i| lacks(i)) {
            return Err(Fault::new("needs_another", "it needs another one that is not accepted".into())
                .with("item", i.id));
        }
        let now = now(b, &items)?;
        let (items, stale): (Vec<Item>, Vec<Item>) = items.into_iter().partition(|i| stands(&now, w, i));
        let mut made = w.made.clone();
        let mut filled = vec![];
        if !items.is_empty() {
            b.as_one("proposal", |b| make(b, &items, &mut made, &mut filled))?;
        }
        for (who, cells) in filled {
            // They are in: without their marks too.
            b.note_made(&who, &cells)?;
        }
        let left: HashSet<u32> = stale.iter().map(|i| i.id).collect();
        w.made = made;
        w.accepted += items.len();
        w.items.retain(|i| !chosen.contains(&i.id) || left.contains(&i.id));
        Ok(json!({"made": items.len(), "stale": stale.iter().map(|i| i.id).collect::<Vec<_>>()}))
    }

    /// Forgets those of `ids`, and those that cannot be without them.
    pub fn decline(&self, book: u64, ids: &[u32]) {
        let mut books = self.all();
        let Some(w) = books.get_mut(&book) else { return };
        let mut out: HashSet<u32> = ids.iter().copied().collect();
        // One is after those it needs.
        for i in &w.items {
            if i.needs.iter().any(|n| out.contains(n)) {
                out.insert(i.id);
            }
        }
        let had = w.items.len();
        w.items.retain(|i| !out.contains(&i.id));
        w.declined += had - w.items.len();
    }
}

/// What the cells hold now that items are about, by row and column.
type Now = HashMap<(Id, Id), Option<String>>;

fn now(b: &mut Workbook, items: &[Item]) -> Result<Now, Fault> {
    let mut by: BTreeMap<(Id, Id), Vec<Id>> = BTreeMap::new();
    for i in items {
        if let What::Cell { row, column, .. } = &i.what
            && b.columns(i.sheet).any(|c| c.id == *column)
        {
            by.entry((i.sheet, *column)).or_default().push(*row);
        }
    }
    let mut out = HashMap::new();
    for ((sheet, column), rows) in by {
        let held = b.held_by(sheet, &rows, &[column])?;
        out.extend(held.into_iter().map(|(r, mut v)| ((r, column), v.pop().flatten())));
    }
    Ok(out)
}

/// Whether a cell still holds what it did when the change was proposed.
fn stands(now: &Now, w: &Waiting, i: &Item) -> bool {
    match &i.what {
        What::Cell { row, column, was, .. } => match now.get(&(*row, *column)) {
            Some(is) => is == was,
            // Of a column that is new, or was made just now.
            None => w.made.contains_key(column) || i.needs.iter().any(|n| w.items.iter().any(|i| i.id == *n)),
        },
        _ => true,
    }
}

fn numbers(b: &mut Workbook, items: &[Item]) -> Result<HashMap<Id, usize>, Fault> {
    let mut by: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for i in items {
        if let What::Cell { row, .. } | What::Gone { row } = &i.what {
            by.entry(i.sheet).or_default().push(*row);
        }
    }
    let there: HashSet<Id> = b.sheets().map(|s| s.id).collect();
    let mut out = HashMap::new();
    for (sheet, rows) in by.into_iter().filter(|s| there.contains(&s.0)) {
        out.extend(rows.iter().copied().zip(b.numbers(sheet, &rows)?.into_iter().map(|n| n + 1)));
    }
    Ok(out)
}

/// Rules as the user is shown them.
fn limits(r: &Rules, kind: Kind, l: Language) -> Value {
    let mut r = r.clone();
    r.min = r.min.map(|v| l.show(kind, &v));
    r.max = r.max.map(|v| l.show(kind, &v));
    json!(r)
}

/// What a formula would give in the first rows; nothing if it is of something
/// that is only proposed.
fn tried(
    b: &mut Workbook,
    sheet: Id,
    f: &Option<String>,
    all: &[Sheet],
    kind: Kind,
    l: Language,
) -> Vec<Value> {
    let Some(f) = f else { return vec![] };
    let there = |id: &Id| all.iter().flat_map(|s| &s.columns).any(|c| c.id == *id && c.by.is_none());
    if !all.iter().any(|s| s.id == sheet && s.by.is_none()) || !formula::columns_in(f).iter().all(there) {
        return vec![];
    }
    let mut look = || -> Result<Vec<Value>, Fault> {
        let (view, _) = b.view(sheet)?;
        let ids = b.ids(view, 0, TRIED);
        b.close_view(view);
        let mut out = vec![];
        for id in ids? {
            let (value, why) = b.would_give(sheet, id, f, l)?;
            out.push(json!({"value": value.map(|v| l.show(kind, &v)), "why": why}));
        }
        Ok(out)
    };
    look().unwrap_or_default()
}

/// A stored formula with what was made in place of what was proposed.
fn real(f: &str, made: &HashMap<Id, Id>) -> String {
    made.iter().fold(f.to_string(), |f, (was, is)| {
        f.replace(&was.to_string(), &is.to_string()).replace(&was.plain(), &is.plain())
    })
}

type Filled = Vec<(String, Vec<(Id, Id, String)>)>;

fn make(
    b: &mut Workbook,
    items: &[Item],
    made: &mut HashMap<Id, Id>,
    filled: &mut Filled,
) -> Result<(), Fault> {
    let mut at = 0;
    while at < items.len() {
        let i = &items[at];
        // Many cells or rows of one sheet one after the other are one change.
        let alike = |o: &&Item| {
            o.sheet == i.sheet
                && o.who == i.who
                && matches!(
                    (&o.what, &i.what),
                    (What::Cell { .. }, What::Cell { .. })
                        | (What::Row { .. }, What::Row { .. })
                        | (What::Gone { .. }, What::Gone { .. })
                )
        };
        let many = items[at..].iter().take_while(alike).count().max(1);
        let part = &items[at..at + many];
        one(b, part, made, filled).map_err(|f| f.with("item", i.id))?;
        at += many;
    }
    Ok(())
}

fn one(
    b: &mut Workbook,
    part: &[Item],
    made: &mut HashMap<Id, Id>,
    filled: &mut Filled,
) -> Result<(), Fault> {
    let is = |id: &Id, made: &HashMap<Id, Id>| made.get(id).copied().unwrap_or(*id);
    let i = &part[0];
    let sheet = is(&i.sheet, made);
    let text = |b: &Workbook, f: &Option<String>, made: &HashMap<Id, Id>, sheet: Id| {
        f.as_ref().map(|f| formula::show(&real(f, made), EN, &b.known_columns(sheet))).transpose()
    };
    match &i.what {
        What::Sheet { id, name } => {
            let new = b.change(&Change::AddSheet { name: name.clone(), before: None })?;
            made.insert(*id, new[0]);
        }
        What::Column { id, name, kind, rules, formula } => {
            let (name, kind, rules) = (name.clone(), *kind, rules.clone());
            let new = b.change(&Change::AddColumn { sheet, name, kind, rules, before: None })?[0];
            made.insert(*id, new);
            if formula.is_some() {
                let text = text(b, formula, made, sheet)?;
                b.change(&Change::SetFormula { column: new, text, language: EN })?;
            }
        }
        What::Rename { column, name, .. } => {
            b.change(&Change::RenameColumn { column: is(column, made), name: name.clone() })?;
        }
        What::Rules { column, rules, .. } => {
            b.change(&Change::SetRules { column: is(column, made), rules: rules.clone() })?;
        }
        What::Formula { column, stored, .. } => {
            let text = text(b, stored, made, sheet)?;
            b.change(&Change::SetFormula { column: is(column, made), text, language: EN })?;
        }
        What::Below { column, stored, .. } => {
            let (column, text) = (is(column, made), text(b, stored, made, sheet)?);
            b.change(&Change::SetBelow { column, text, by: None, every: false, language: EN })?;
        }
        What::Cell { .. } => {
            let (mut cells, mut marks) = (vec![], vec![]);
            for i in part {
                let What::Cell { row, column, value, .. } = &i.what else { continue };
                let column = is(column, made);
                cells.push(Set { row: *row, column, value: value.clone() });
                marks.extend(value.clone().map(|v| (*row, column, v)));
            }
            b.change(&Change::SetCells { sheet, cells })?;
            filled.push((i.who.clone(), marks));
        }
        What::Row { .. } => {
            let mut rows: Vec<BTreeMap<Id, String>> = vec![];
            for i in part {
                let What::Row { values } = &i.what else { continue };
                rows.push(values.iter().map(|(c, v)| (is(c, made), v.clone())).collect());
            }
            let new = b.change(&Change::AddRows { sheet, rows: rows.clone(), before: None })?;
            let of = new.iter().zip(rows).flat_map(|(r, v)| v.into_iter().map(move |(c, v)| (*r, c, v)));
            filled.push((i.who.clone(), of.collect()));
        }
        What::Gone { .. } => {
            let of = |i: &Item| match &i.what {
                What::Gone { row } => Some(*row),
                _ => None,
            };
            b.change(&Change::DeleteRows { sheet, rows: part.iter().filter_map(of).collect() })?;
        }
    }
    Ok(())
}

/// The tools about proposals, as they are told to an assistant; `tool` puts
/// together one.
pub fn tools(sheet: &Value, tool: impl Fn(&str, &str, Value) -> Value) -> Vec<Value> {
    let rules = json!({"type": "object", "additionalProperties": false, "properties": {
        "required": {"type": "boolean"},
        "min": {"type": "string", "description": "The least number or first day"},
        "max": {"type": "string"},
        "choices": {"type": "array", "items": {"type": "string"}, "description": "Of a choice column: what can be chosen"}}});
    let list = |needs: &[&str], has: Value, about: &str| {
        json!({"type": "array", "description": about, "items": {"type": "object", "required": needs,
            "additionalProperties": false, "properties": has}})
    };
    let mut has = Map::new();
    let mut put = |k: &str, v: Value| has.insert(k.into(), v);
    let mut on = sheet.clone();
    on["description"] = "The sheet it is about, there already or proposed before; can be left out if there is only one, or with new_sheet".into();
    put("sheet", on);
    put(
        "note",
        json!({"type": "string", "description": "One short sentence for the user, in their language: what this is for"}),
    );
    put(
        "new_sheet",
        json!({"type": "string", "description": "A new sheet's name: all else in this call is then about that"}),
    );
    put(
        "new_columns",
        list(
            &["name"],
            json!({"name": {"type": "string"},
                "kind": {"type": "string", "enum": ["text", "number", "date", "moment", "truth", "choice"], "description": "Needed without a formula"},
                "formula": {"type": "string", "description": "It is computed, in each row"}, "rules": rules}),
            "Added after the others",
        ),
    );
    put(
        "rename_columns",
        list(
            &["column", "to"],
            json!({"column": {"type": "string"}, "to": {"type": "string"}}),
            "New names; formulas follow",
        ),
    );
    put(
        "rules",
        list(
            &["column", "rules"],
            json!({"column": {"type": "string"}, "rules": rules}),
            "In place of the rules a column has",
        ),
    );
    let formula = json!({"column": {"type": "string"}, "formula": {"type": ["string", "null"], "description": "null takes it away"}});
    put(
        "formulas",
        list(&["column", "formula"], formula.clone(), "A column is computed by this in each row"),
    );
    put("below", list(&["column", "formula"], formula, "What stands below a column: SUM(Price)"));
    put(
        "cells",
        list(
            &["row", "column", "value"],
            json!({"row": {"type": "integer", "minimum": 1, "description": "Its number, from read_rows"},
                "column": {"type": "string"},
                "value": {"type": ["string", "number", "boolean", "null"], "description": "As read_rows gives them: 12.5, 2026-12-31; null empties it"}}),
            "Values of cells that are not computed",
        ),
    );
    put(
        "new_rows",
        json!({"type": "array", "description": "Added after the others; each its values by column name",
        "items": {"type": "object", "additionalProperties": {"type": ["string", "number", "boolean", "null"]}}}),
    );
    put(
        "delete_rows",
        json!({"type": "array", "items": {"type": "integer", "minimum": 1}, "description": "By number"}),
    );
    let mut propose = tool(
        "propose_changes",
        "Proposes changes of one sheet to the user, who accepts all, some or none of them in the window; nothing \
         changes until then. All of a call is taken, or none with the reason. Several calls can be made one after \
         the other.",
        Value::Object(has),
    );
    propose["annotations"] = json!({"readOnlyHint": false, "destructiveHint": false, "openWorldHint": false});
    let status = tool(
        "proposal_status",
        "How many proposed changes wait for the user, and were accepted or declined.",
        json!({}),
    );
    vec![propose, status]
}
