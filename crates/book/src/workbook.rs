// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! An open workbook: its sheets, what can be changed in them, taking that
//! back, and windows over them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Id;
use crate::again::Source;
use crate::card::{self, Card};
use crate::computed::{computed, settle};
use crate::engine::{Engine, Key, Row, encrypt};
use crate::fault::Fault;
use crate::held::{self, Around, Held};
use crate::kind::{Kind, Rules};
use crate::leave::{self, Outs};
use crate::look::Look;
use crate::made;
use crate::own;
use crate::page::{self, Form, Page};
use crate::place::Place;
use crate::slice::{self, Slice};
use crate::step::{self, Cell, Column, Kept, Saved, Sheet, Step};
use crate::style::{self, Style, Target};
use crate::summary::Shape;
use crate::typed::Language;
use crate::when::{self, Condition, Named};
use crate::work;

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
    /// A new sheet of free cells, last or before another.
    AddCalculation {
        name: String,
        #[serde(default)]
        before: Option<Id>,
    },
    /// A new sheet that is a summary of another, last or before one.
    AddSummary {
        name: String,
        shape: Shape,
        #[serde(default)]
        before: Option<Id>,
    },
    /// A new sheet of what is seen in another, last or before one: see [`crate::Slice`].
    AddSlice {
        name: String,
        of: Id,
        look: Look,
        #[serde(default)]
        before: Option<Id>,
    },
    /// It is of other rows, or has other columns.
    SetSlice {
        sheet: Id,
        look: Look,
    },
    /// A summary is to show something else.
    SetSummary {
        sheet: Id,
        shape: Shape,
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
    /// A column is computed by what a user wrote; without a text it is not any
    /// more, and keeps the values it shows.
    SetFormula {
        column: Id,
        #[serde(default)]
        text: Option<String>,
        language: Language,
    },
    /// What stands below a column, of the rows seen or of every one; without
    /// a text or a function's id `by` nothing.
    SetBelow {
        column: Id,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        by: Option<String>,
        #[serde(default)]
        every: bool,
        language: Language,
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
    /// Keeps a way of looking at a sheet; over one of the same name.
    SaveView {
        sheet: Id,
        name: String,
        look: Look,
    },
    DeleteView {
        view: Id,
    },
    /// A page filled by a sheet's rows; without an id a new one.
    SetPage {
        #[serde(default)]
        id: Option<Id>,
        sheet: Id,
        name: String,
        form: Form,
    },
    DeletePage {
        id: Id,
    },
    /// The form a sheet's rows are filled in by; without one all its columns
    /// as they stand.
    SetForm {
        sheet: Id,
        #[serde(default)]
        form: Option<Card>,
    },
    /// A look with a name; without an id a new one.
    SetNamed {
        #[serde(default)]
        id: Option<Id>,
        name: String,
        style: BTreeMap<String, String>,
    },
    DeleteNamed {
        id: Id,
    },
    /// How columns, or whole rows if none is named, look where what a user
    /// wrote gives yes; without an id a new one, after the others.
    SetCondition {
        #[serde(default)]
        id: Option<Id>,
        sheet: Id,
        #[serde(default)]
        columns: Vec<Id>,
        text: String,
        style: BTreeMap<String, String>,
        language: Language,
    },
    DeleteCondition {
        id: Id,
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
            Self::AddCalculation { .. } => "add_calculation",
            Self::AddSummary { .. } => "add_summary",
            Self::SetSummary { .. } => "set_summary",
            Self::AddSlice { .. } => "add_slice",
            Self::SetSlice { .. } => "set_slice",
            Self::RenameSheet { .. } => "rename_sheet",
            Self::MoveSheet { .. } => "move_sheet",
            Self::DeleteSheet { .. } => "delete_sheet",
            Self::AddColumn { .. } => "add_column",
            Self::RenameColumn { .. } => "rename_column",
            Self::MoveColumn { .. } => "move_column",
            Self::DeleteColumn { .. } => "delete_column",
            Self::SetRules { .. } => "set_rules",
            Self::SetFormula { .. } => "set_formula",
            Self::SetBelow { .. } => "set_below",
            Self::AddRows { .. } => "add_rows",
            Self::DeleteRows { .. } => "delete_rows",
            Self::SetCells { .. } => "set_cells",
            Self::SaveView { .. } => "save_view",
            Self::SetPage { .. } => "set_page",
            Self::DeletePage { .. } => "delete_page",
            Self::SetForm { .. } => "set_form",
            Self::DeleteView { .. } => "delete_view",
            Self::SetNamed { .. } => "set_named",
            Self::DeleteNamed { .. } => "delete_named",
            Self::SetCondition { .. } => "set_condition",
            Self::DeleteCondition { .. } => "delete_condition",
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
            Step::Styles { styles, .. } => styles.len(),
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
pub(crate) enum Moved {
    In(Id, Order),
    Out(Id, HashSet<Id>),
    To(Id, HashMap<Id, Place>),
}

/// A window over a sheet.
struct Window {
    /// The one that has the rows.
    sheet: Id,
    /// The one it was opened over: that, or a slice of it.
    tab: Id,
    look: Look,
    /// Its rows, if they are not all of the sheet's in the sheet's order.
    /// Writing into a cell moves no row and hides none: that would take it
    /// from under the user's hands.
    rows: Option<Vec<Id>>,
    /// Of a slice that is filtered further: how many rows it has.
    all: Option<usize>,
    /// Where those deleted since were, so that they come back there.
    gone: HashMap<Id, usize>,
}

impl Window {
    fn follow(&mut self, m: &Moved) {
        let Some(rows) = &mut self.rows else { return };
        match m {
            Moved::In(_, new) => {
                let (mut back, mut last) = (vec![], vec![]);
                for (_, id) in new {
                    match self.gone.remove(id) {
                        Some(at) => back.push((at, *id)),
                        None => last.push(*id),
                    }
                }
                if !back.is_empty() {
                    back.sort_unstable();
                    let mut old = std::mem::take(rows).into_iter();
                    for (at, id) in back {
                        rows.extend(old.by_ref().take(at.saturating_sub(rows.len())));
                        rows.push(id);
                    }
                    rows.extend(old);
                }
                rows.extend(last);
            }
            Moved::Out(_, out) => {
                let mut at = 0;
                rows.retain(|id| {
                    let goes = out.contains(id);
                    if goes {
                        self.gone.insert(*id, at);
                    }
                    at += 1;
                    !goes
                });
            }
            Moved::To(..) => {}
        }
    }
}

/// The most cells wrong that are named.
const NAMED: usize = 100;

/// An open workbook.
pub struct Workbook {
    pub(crate) engine: Engine,
    /// It is shared: see [`crate::synced`].
    pub(crate) apart: Option<crate::synced::Apart>,
    /// How often a table was made or got a column since.
    pub(crate) when: u64,
    sheets: Vec<Sheet>,
    columns: Vec<Column>,
    undo: Vec<Done>,
    redo: Vec<Done>,
    /// Of the sheets looked at so far.
    orders: HashMap<Id, Order>,
    /// Ways of looking at sheets, kept; one with its sheet's own id is how
    /// that was last looked at.
    saved: Vec<Saved>,
    /// What sheets that were imported remember.
    sources: HashMap<Id, Source>,
    shapes: HashMap<Id, Shape>,
    pages: Vec<Page>,
    cards: HashMap<Id, Card>,
    slices: HashMap<Id, Slice>,
    pub(crate) held: Held,
    /// Cells of a calculation sheet copied last.
    pub(crate) copied: Option<crate::free::Copied>,
    /// The looks of the workbook, the sheets and the columns.
    styles: HashMap<Target, Style>,
    views: HashMap<u64, Window>,
    next_view: u64,
    /// Of whoever looks at it.
    pub(crate) language: Language,
    /// For whose words and what minute the cells' formulas were last computed.
    pub(crate) settled: Option<(Language, String)>,
    pub(crate) outs: Outs,
    pub(crate) named: Vec<Named>,
    pub(crate) conditions: Vec<Condition>,
    /// Whether an assistant has ever filled a cell in.
    pub(crate) has_made: bool,
    /// While several changes are made as one: what takes back those made.
    one: Option<Vec<Step>>,
}

impl Workbook {
    /// A new one, gone with this value.
    pub fn in_memory() -> Result<Self, Fault> {
        Self::over(Engine::in_memory()?)
    }

    /// The one whose database is in `folder`; a new one if nothing is there.
    pub fn open(folder: &Path) -> Result<Self, Fault> {
        Self::open_with(folder, None)
    }

    /// The same, where the folder is encrypted with `key`.
    pub fn open_with(folder: &Path, key: Option<&Key>) -> Result<Self, Fault> {
        Self::over(Engine::open(folder, key)?)
    }

    /// Encrypts the folder it is in with `key`; what can be undone and what is
    /// looked at stay. After an error the workbook is given back as it was, or
    /// none if it cannot be opened again: its folder is all there is then.
    pub(crate) fn encrypt(mut self, folder: &Path, key: &Key) -> (Option<Self>, Result<(), Fault>) {
        // Closed meanwhile: only what nobody has open can be encrypted.
        let was = std::sync::Arc::downgrade(self.engine.database());
        match Engine::in_memory() {
            Ok(e) => self.engine = e,
            Err(e) => return (Some(self), Err(e.into())),
        }
        // A sum that is being computed has it open too.
        for _ in 0..1000 {
            if was.strong_count() == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let done = encrypt(folder, key);
        let is = !matches!(nucleus_kv::is_encrypted(folder), Ok(Some(false)));
        match Engine::open(folder, is.then_some(key)) {
            Ok(e) => self.engine = e,
            Err(e) => return (None, Err(e.into())),
        }
        (Some(self), if is { Ok(()) } else { done.map_err(Fault::from) })
    }

    fn over(mut engine: Engine) -> Result<Self, Fault> {
        step::prepare(&mut engine)?;
        let (sheets, mut columns) = (step::sheets(&mut engine)?, step::columns(&mut engine)?);
        settle(&mut columns);
        let saved = step::saved(&mut engine)?;
        let styles = style::wide(&mut engine)?;
        let sources = step::sources(&mut engine)?;
        let shapes = step::shapes(&mut engine)?;
        let pages = page::pages(&mut engine)?;
        let cards = card::cards(&mut engine)?;
        let slices = slice::slices(&mut engine)?;
        let outs = leave::read(&mut engine, &columns)?;
        let (named, conditions) = (when::named(&mut engine)?, when::conditions(&mut engine)?);
        let has_made = made::any(&mut engine)?;
        let mut b = Self {
            engine,
            apart: None,
            when: 0,
            sheets,
            columns,
            undo: vec![],
            redo: vec![],
            orders: HashMap::new(),
            saved,
            sources,
            shapes,
            pages,
            cards,
            slices,
            held: Held::default(),
            copied: None,
            styles,
            views: HashMap::new(),
            next_view: 1,
            language: Language::En,
            settled: None,
            outs,
            named,
            conditions,
            has_made,
            one: None,
        };
        b.hold_all()?;
        Ok(b)
    }

    /// Reads all that describes it again; whether anything formulas depend on
    /// is another.
    pub(crate) fn reread(&mut self) -> Result<bool, Fault> {
        let e = &mut self.engine;
        let sheets = step::sheets(e)?;
        let mut columns = step::columns(e)?;
        settle(&mut columns);
        let outs = leave::read(e, &columns)?;
        let conditions = when::conditions(e)?;
        let other = sheets != self.sheets
            || columns != self.columns
            || outs != self.outs
            || conditions != self.conditions;
        self.saved = step::saved(e)?;
        self.styles = style::wide(e)?;
        self.sources = step::sources(e)?;
        self.shapes = step::shapes(e)?;
        self.pages = page::pages(e)?;
        self.cards = card::cards(e)?;
        self.slices = slice::slices(e)?;
        self.named = when::named(e)?;
        (self.sheets, self.columns, self.outs, self.conditions) = (sheets, columns, outs, conditions);
        Ok(other)
    }

    /// Its database.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub(crate) fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// What single parts of it need at once.
    pub(crate) fn around(&mut self) -> (&mut Engine, Around<'_>, &mut Held) {
        let around = Around {
            columns: &self.columns,
            sheets: &self.sheets,
            conditions: &self.conditions,
            outs: &self.outs,
            language: self.language,
        };
        (&mut self.engine, around, &mut self.held)
    }

    /// The columns of every sheet, those deleted too.
    pub(crate) fn columns_all(&self) -> &[Column] {
        &self.columns
    }

    /// Every sheet, those deleted too.
    pub(crate) fn sheets_all(&self) -> &[Sheet] {
        &self.sheets
    }

    pub(crate) fn every_page(&self) -> &[Page] {
        &self.pages
    }

    pub(crate) fn every_sheet(&self) -> impl Iterator<Item = &Sheet> {
        self.sheets.iter()
    }

    pub(crate) fn cards(&self) -> &HashMap<Id, Card> {
        &self.cards
    }

    pub(crate) fn slices(&self) -> &HashMap<Id, Slice> {
        &self.slices
    }

    pub(crate) fn far_numbers(&self) -> &HashMap<Id, i64> {
        &self.held.numbers
    }

    pub(crate) fn shapes(&self) -> &HashMap<Id, Shape> {
        &self.shapes
    }

    pub(crate) fn sources(&self) -> &HashMap<Id, Source> {
        &self.sources
    }

    pub(crate) fn wide_styles(&self) -> &HashMap<Target, Style> {
        &self.styles
    }

    /// The sheets, in order. A slice is there as long as what it is of.
    pub fn sheets(&self) -> impl Iterator<Item = &Sheet> {
        let there = |id: Id| self.sheets.iter().any(|s| s.id == id && !s.deleted);
        self.sheets.iter().filter(move |s| !s.deleted && self.slices.get(&s.id).is_none_or(|p| there(p.of)))
    }

    /// The columns of a sheet, in order.
    pub fn columns(&self, sheet: Id) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(move |c| c.sheet == sheet && !c.deleted)
    }

    /// Those of a sheet that are deleted too.
    pub(crate) fn every_saved(&self) -> impl Iterator<Item = &Saved> {
        self.saved.iter()
    }

    pub(crate) fn every_column(&self, sheet: Id) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(move |c| c.sheet == sheet)
    }

    pub(crate) fn every_marked(&self) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(|c| c.marks.is_some())
    }

    /// What was done beside the user's changes is taken back with the last of
    /// them, and with the first that is done again.
    pub(crate) fn passed_over(&mut self, back: Vec<Step>) {
        for d in [self.undo.last_mut(), self.redo.last_mut()].into_iter().flatten() {
            d.back.splice(0..0, back.iter().cloned());
        }
    }

    /// How many changes were ever made to it, those undone counted twice.
    pub fn changes(&mut self) -> Result<u64, Fault> {
        let r = self.engine.rows("SELECT value FROM wb_meta WHERE key = 'changes'", &[])?;
        Ok(r.first().and_then(|r| r[0].as_ref()?.parse().ok()).unwrap_or(0))
    }

    /// Its sheets and columns, and what would be undone and redone.
    pub fn describe(&self) -> Value {
        let columns = |s: &Sheet| -> Vec<Value> {
            let known = self.known_columns(s.id);
            let drawn = self.drawn(self.whole(s.id));
            self.columns_shown(s.id)
                .map(|c| {
                    let (formula, below) = self.describe_formulas(c, &known);
                    let written = crate::formula::name_of(c.id, self.language, &known);
                    json!({"id": c.id, "name": c.name, "kind": c.kind, "rules": c.rules,
                           "drawn": drawn.contains(&c.id), "formula": formula, "below": below, "written": written})
                })
                .collect()
        };
        let views = |s: &Sheet| -> Vec<Value> {
            let of = self.saved.iter().filter(|v| v.sheet == s.id && v.id != s.id && !v.deleted);
            of.map(|v| json!({"id": v.id, "name": v.name, "look": v.look})).collect()
        };
        json!({
            "sheets": self.sheets()
                .map(|s| json!({"id": s.id, "name": s.name, "free": self.is_free(s.id), "columns": columns(s), "views": views(s),
                                "conditions": self.describe_conditions(self.whole(s.id)),
                                "link": self.describe_link(s.id),
                                "summary": self.shape(s.id), "pages": self.describe_pages(self.whole(s.id)), "form": self.card(s.id),
                                "slice": self.slice(s.id)}))
                .collect::<Vec<_>>(),
            "named": self.named.iter().filter(|n| !n.deleted)
                .map(|n| json!({"id": n.id, "name": n.name, "style": n.style}))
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
        self.done_from(what, steps, None)
    }

    /// The same, where what is written into the sheet `drawn` came from where it is linked to.
    pub(crate) fn done_from(
        &mut self,
        what: &'static str,
        steps: Vec<Step>,
        drawn: Option<Id>,
    ) -> Result<(), Fault> {
        let steps = self.related(steps)?;
        let steps = self.mended(steps)?;
        if drawn.is_none() {
            self.check_drawn(&steps)?;
            self.check_locks(&steps)?;
        }
        let steps = self.unmarked(steps);
        let mut back = self.go(steps)?;
        if let Some(one) = &mut self.one {
            // The last is taken back first.
            back.append(one);
            *one = back;
            return Ok(());
        }
        self.can_undo(what, back);
        Ok(())
    }

    /// Makes several changes as one, which is taken back as one; after an
    /// error none of them.
    pub fn as_one<T>(
        &mut self,
        what: &'static str,
        f: impl FnOnce(&mut Self) -> Result<T, Fault>,
    ) -> Result<T, Fault> {
        if self.one.is_some() {
            return f(self);
        }
        self.one = Some(vec![]);
        let done = f(self);
        let back = self.one.take().unwrap_or_default();
        match &done {
            Ok(_) => self.can_undo(what, back),
            Err(_) if !back.is_empty() => drop(self.go(back)?),
            Err(_) => {}
        }
        done
    }

    fn can_undo(&mut self, what: &'static str, back: Vec<Step>) {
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
    pub(crate) fn go(&mut self, steps: Vec<Step>) -> Result<Vec<Step>, Fault> {
        self.go_from(steps, None, |_| Ok(()))
    }

    /// The same, and `more` in the one transaction. What goes into the sheet
    /// `drawn` is from its database, and does not wait to be written there.
    pub(crate) fn go_from(
        &mut self,
        steps: Vec<Step>,
        drawn: Option<Id>,
        more: impl FnOnce(&mut Engine) -> Result<(), Fault>,
    ) -> Result<Vec<Step>, Fault> {
        self.before(&steps)?;
        let worked: HashMap<String, Id> = steps
            .iter()
            .filter_map(|s| match s {
                Step::Cells { sheet, .. } if Some(*sheet) != drawn => Some(*sheet),
                _ => None,
            })
            .collect::<HashSet<Id>>()
            .into_iter()
            .flat_map(|s| self.worked(s))
            .collect();
        let dressed = steps.iter().any(|s| matches!(s, Step::Named(_) | Step::Condition(_)));
        let mut left = leave::changed(&steps);
        let described = steps.iter().any(|s| {
            matches!(
                s,
                Step::Sheet(_)
                    | Step::Column(_)
                    | Step::View(_)
                    | Step::Source { .. }
                    | Step::Shape { .. }
                    | Step::Page(_)
                    | Step::Card { .. }
                    | Step::Slice { .. }
            )
        });
        let styled = steps.iter().any(|s| matches!(s, Step::Styles { .. }));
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
        let mut touched = own::touched(&steps, &self.columns);
        let dirty = held::changed(&steps, &self.columns);
        let mut held = self.held.clone();
        let (columns, sheets, language) = (&self.columns, &self.sheets, self.language);
        let conditions = &self.conditions;
        let mut outs = self.outs.clone();
        let back = self.engine.together(|e| {
            let mut back = vec![];
            for s in steps {
                let is = s.go(e)?;
                if let Some(Step::Cells { sheet, field, cells, .. }) = &is
                    && let Some(column) = worked.get(field).filter(|_| Some(*sheet) != drawn)
                {
                    work::note(e, *sheet, *column, cells)?;
                }
                back.extend(is);
            }
            more(e)?;
            // Formulas of single cells are computed in the same change.
            let (now, sheets_now, conditions_now);
            let sheets = if described {
                sheets_now = step::sheets(e)?;
                &sheets_now
            } else {
                sheets
            };
            let conditions = if dressed {
                conditions_now = when::conditions(e)?;
                &conditions_now
            } else {
                conditions
            };
            let columns = if described {
                let mut c = step::columns(e)?;
                settle(&mut c);
                now = c;
                &now
            } else {
                columns
            };
            left |= leave::changed(&back);
            if left || described && !outs.is_empty() {
                outs = leave::read(e, columns)?;
            }
            if left {
                touched.extend(columns.iter().map(|c| (c.sheet, None)));
            }
            let around = Around { columns, sheets, conditions, outs: &outs, language };
            back.extend(held.follow(e, around, touched, dirty, described || left)?);
            back.retain(|b| match b {
                Step::Cells { cells, .. } => !cells.is_empty(),
                Step::Insert { rows, .. } => !rows.is_empty(),
                Step::Delete { rows, .. } => !rows.is_empty(),
                Step::Places { places, .. } => !places.is_empty(),
                Step::Styles { styles, .. } => !styles.is_empty(),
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
            settle(&mut self.columns);
            self.saved = step::saved(&mut self.engine)?;
            self.sources = step::sources(&mut self.engine)?;
            self.shapes = step::shapes(&mut self.engine)?;
            self.pages = page::pages(&mut self.engine)?;
            self.cards = card::cards(&mut self.engine)?;
            self.slices = slice::slices(&mut self.engine)?;
        }
        self.outs = outs;
        self.held = held;
        if dressed {
            self.named = when::named(&mut self.engine)?;
            self.conditions = when::conditions(&mut self.engine)?;
        }
        if styled {
            self.styles = style::wide(&mut self.engine)?;
        }
        self.follow(moved);
        self.ring();
        Ok(back)
    }

    // -------------------------------------------------------------- planning

    pub(crate) fn sheet(&self, id: Id) -> Result<&Sheet, Fault> {
        self.sheets().find(|s| s.id == id).ok_or_else(|| Fault::new("no_sheet", format!("no sheet {id}")))
    }

    pub(crate) fn column(&self, id: Id) -> Result<&Column, Fault> {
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
    pub(crate) fn put_sheet(&self, s: Sheet, before: Option<Id>) -> Result<Vec<Step>, Fault> {
        // Those deleted keep their places, so that they come back to them.
        let all = self.sheets.iter().map(|s| (s.id, s.place));
        let put = Self::arrange(all, before, s.id)?.into_iter().filter_map(|(id, place)| {
            let of = if id == s.id { &s } else { self.sheets.iter().find(|o| o.id == id)? };
            Some(Step::Sheet(Sheet { place, ..of.clone() }))
        });
        Ok(put.collect())
    }

    /// The same for a column.
    /// Refuses what a calculation sheet has no use for.
    pub(crate) fn not_free(&self, sheet: Id) -> Result<(), Fault> {
        if self.is_free(sheet) {
            return Err(Fault::new("is_free", "a calculation sheet has no such thing".into()));
        }
        Ok(())
    }

    fn plan_free_column(&self, change: &Change) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let Change::AddColumn { sheet, before, .. } = change else { return Err("it adds no column".into()) };
        if !self.is_free(*sheet) {
            return Err(Fault::new("only_free", "only a calculation sheet has free cells".into()));
        }
        if self.columns(*sheet).count() >= crate::bring::COLUMNS {
            let f = Fault::new("too_many_columns", "a sheet has no more columns".into());
            return Err(f.with("limit", crate::bring::COLUMNS));
        }
        let (mut steps, c) = crate::free::column(*sheet, Place::ZERO);
        let id = c.id;
        steps.pop();
        steps.extend(self.put_column(c, *before)?);
        Ok((steps, vec![id]))
    }

    fn put_column(&self, c: Column, before: Option<Id>) -> Result<Vec<Step>, Fault> {
        let all = self.columns.iter().filter(|o| o.sheet == c.sheet).map(|c| (c.id, c.place));
        let put = Self::arrange(all, before, c.id)?.into_iter().filter_map(|(id, place)| {
            let of = if id == c.id { &c } else { self.columns.iter().find(|o| o.id == id)? };
            Some(Step::Column(Column { place, ..of.clone() }))
        });
        Ok(put.collect())
    }

    /// What is done to the rows and columns of a slice is done to its sheet's.
    fn in_whole(&self, change: &Change) -> Option<Change> {
        let tab = match change {
            Change::AddColumn { sheet, .. }
            | Change::AddRows { sheet, .. }
            | Change::DeleteRows { sheet, .. }
            | Change::SetCells { sheet, .. }
            | Change::SetPage { sheet, .. }
            | Change::SetCondition { sheet, .. } => *sheet,
            _ => return None,
        };
        let of = self.slice(tab)?.of;
        let mut change = change.clone();
        if let Change::AddRows { rows, .. } = &mut change {
            for (c, v) in self.given_by(tab) {
                rows.iter_mut().for_each(|r| {
                    r.entry(c.id).or_insert_with(|| v.into());
                });
            }
        }
        if let Change::AddColumn { sheet, .. }
        | Change::AddRows { sheet, .. }
        | Change::DeleteRows { sheet, .. }
        | Change::SetCells { sheet, .. }
        | Change::SetPage { sheet, .. }
        | Change::SetCondition { sheet, .. } = &mut change
        {
            *sheet = of;
        }
        Some(change)
    }

    pub(crate) fn plan(&mut self, change: &Change) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        let whole = self.in_whole(change);
        let change = whole.as_ref().unwrap_or(change);
        let sheet_name = |name: &str, but: Option<Id>| {
            named(name, self.sheets().filter(|s| Some(s.id) != but).map(|s| s.name.as_str()))
        };
        let column_name = |name: &str, sheet: Id, but: Option<Id>| {
            named(name, self.columns(sheet).filter(|c| Some(c.id) != but).map(|c| c.name.as_str()))
        };
        // What only sheets of data have.
        match change {
            Change::AddColumn { sheet, kind, .. } => {
                if *kind == Kind::Free {
                    return self.plan_free_column(change);
                }
                self.not_free(*sheet)?;
            }
            Change::RenameColumn { column, .. }
            | Change::SetRules { column, .. }
            | Change::SetFormula { column, .. }
            | Change::SetBelow { column, .. } => self.not_free(self.column(*column)?.sheet)?,
            Change::SaveView { sheet, .. }
            | Change::SetPage { sheet, .. }
            | Change::SetForm { sheet, .. }
            | Change::SetCondition { sheet, .. } => self.not_free(*sheet)?,
            Change::AddSummary { shape, .. } | Change::SetSummary { shape, .. } => self.not_free(shape.of)?,
            _ => {}
        }
        Ok(match change {
            Change::AddSheet { name, before } => {
                let id = Id::new();
                let s = Sheet { id, name: sheet_name(name, None)?, place: Place::ZERO, deleted: false };
                let mut steps = vec![Step::Table(id)];
                steps.extend(self.put_sheet(s, *before)?);
                (steps, vec![id])
            }
            Change::AddCalculation { name, before } => {
                let id = Id::new();
                let s = Sheet { id, name: sheet_name(name, None)?, place: Place::ZERO, deleted: false };
                let mut steps = vec![Step::Table(id)];
                steps.extend(self.put_sheet(s, *before)?);
                for place in Place::between(None, None, 26).ok_or("no room for columns")? {
                    steps.extend(crate::free::column(id, place).0);
                }
                (steps, vec![id])
            }
            Change::AddSummary { name, shape, before } => {
                self.plan_shape(shape)?;
                let id = Id::new();
                let s = Sheet { id, name: sheet_name(name, None)?, place: Place::ZERO, deleted: false };
                let mut steps = vec![Step::Table(id)];
                steps.extend(self.put_sheet(s, *before)?);
                steps.push(Step::Shape { sheet: id, shape: Some(shape.clone()) });
                (steps, vec![id])
            }
            Change::AddSlice { name, of, look, before } => {
                self.plan_slice(sheet_name(name, None)?, *of, look, *before)?
            }
            Change::SetSlice { sheet, look } => (self.plan_resliced(*sheet, look)?, vec![]),
            Change::SetSummary { sheet, shape } => {
                let old = self.shape(*sheet);
                if old.is_none() {
                    return Err(Fault::new("not_a_summary", "it is no summary".into()));
                }
                self.plan_shape(shape)?;
                let same = old == Some(shape);
                (
                    if same {
                        vec![]
                    } else {
                        vec![Step::Shape { sheet: *sheet, shape: Some(shape.clone()) }]
                    },
                    vec![],
                )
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
                if self.shape(*sheet).is_some() {
                    return Err(Fault::new("is_a_summary", "it has no columns of its own".into()));
                }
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
                    formula: None,
                    below: None,
                    marks: None,
                };
                self.check_from(&c, &c.rules)?;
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
                if c.formula.is_some() {
                    return Err(computed().with("name", c.name));
                }
                let rules = rules.clone().checked(c.kind)?;
                self.check_from(&c, &rules)?;
                (vec![Step::Column(Column { rules, ..c })], vec![])
            }
            Change::SetFormula { column, text, language } => {
                let c = self.column(*column)?.clone();
                let steps = match text {
                    Some(t) => self.plan_formula(c, t, *language)?,
                    None => self.plan_values(c)?,
                };
                (steps, vec![])
            }
            Change::SetBelow { column, text, by, every, language } => {
                let c = self.column(*column)?.clone();
                (self.plan_below(c, text.as_deref(), by.as_deref(), *every, *language)?, vec![])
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
            Change::SaveView { sheet, name, look } => {
                self.sheet(*sheet)?;
                let name = named(name, std::iter::empty())?;
                let same = |v: &&Saved| {
                    v.sheet == *sheet
                        && v.id != *sheet
                        && !v.deleted
                        && v.name.to_lowercase() == name.to_lowercase()
                };
                let id = self.saved.iter().find(same).map_or_else(Id::new, |v| v.id);
                let v = Saved { id, sheet: *sheet, name, look: look.clone(), deleted: false };
                (vec![Step::View(v)], vec![id])
            }
            Change::SetNamed { id, name, style } => return self.plan_named(*id, name, style),
            Change::DeleteNamed { id } => {
                let n = self.named_look(*id)?.clone();
                (vec![Step::Named(Named { deleted: true, ..n })], vec![])
            }
            Change::SetCondition { id, sheet, columns, text, style, language } => {
                self.sheet(*sheet)?;
                return self.plan_condition(*id, *sheet, columns, text, style, *language);
            }
            Change::DeleteCondition { id } => {
                let c = self.conditions.iter().find(|c| c.id == *id && !c.deleted).cloned();
                let c = c.ok_or_else(|| Fault::new("no_such_condition", "no such condition".into()))?;
                (vec![Step::Condition(Condition { deleted: true, ..c })], vec![])
            }
            Change::SetPage { id, sheet, name, form } => return self.plan_page(*id, *sheet, name, form),
            Change::SetForm { sheet, form } => (self.plan_card(*sheet, form.as_ref())?, vec![]),
            Change::DeletePage { id } => {
                let p = self.page(*id)?.clone();
                (vec![Step::Page(Page { deleted: true, ..p })], vec![])
            }
            Change::DeleteView { view } => {
                let v = self.saved.iter().find(|v| v.id == *view && v.id != v.sheet && !v.deleted);
                let v = v.ok_or_else(|| Fault::new("no_saved_view", format!("no view {view}")))?;
                (vec![Step::View(Saved { deleted: true, ..v.clone() })], vec![])
            }
        })
    }

    /// The columns of a sheet, by id.
    fn by_id(&self, sheet: Id) -> HashMap<Id, &Column> {
        self.columns(sheet).map(|c| (c.id, c)).collect()
    }

    pub(crate) fn plan_cells(&self, sheet: Id, cells: &[Set]) -> Result<Vec<Step>, Fault> {
        let columns = self.by_id(sheet);
        let mut by: BTreeMap<Id, BTreeMap<Id, Option<String>>> = BTreeMap::new();
        let mut wrong = Wrong::default();
        for c in cells {
            let column = columns.get(&c.column).ok_or_else(|| no_column(c.column))?;
            if column.formula.is_some() {
                wrong.add(json!(c.row), c.column, computed());
                continue;
            }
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
                        if c.formula.is_some() {
                            wrong.add(json!(i), c.id, computed());
                            return None;
                        }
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
        let (n, whole, look) = (self.next_view, self.whole(sheet), Look::default());
        let rows = match self.slice(sheet).map(|s| s.under(&look)) {
            Some(look) => self.chosen(whole, &look, self.language)?,
            None => None,
        };
        self.views
            .insert(n, Window { sheet: whole, tab: sheet, look, rows, all: None, gone: HashMap::new() });
        self.next_view += 1;
        Ok((n, self.count(n)?))
    }

    /// Closes a window.
    pub fn close_view(&mut self, view: u64) {
        self.views.remove(&view);
    }

    /// The sheet a window is over.
    pub fn sheet_of(&self, view: u64) -> Result<Id, Fault> {
        self.seen(view)
    }

    /// What a window was opened over: its sheet, or a slice of that.
    pub fn tab_of(&self, view: u64) -> Result<Id, Fault> {
        self.window(view).map(|w| w.tab)
    }

    pub(crate) fn seen(&self, view: u64) -> Result<Id, Fault> {
        self.window(view).map(|w| w.sheet)
    }

    fn window(&self, view: u64) -> Result<&Window, Fault> {
        self.views.get(&view).ok_or_else(|| Fault::new("no_view", format!("no window {view}")))
    }

    /// How the sheet is looked at in a window.
    pub fn how_seen(&self, view: u64) -> Result<&Look, Fault> {
        self.window(view).map(|w| &w.look)
    }

    /// The columns seen in a window, in order.
    pub fn columns_seen(&self, view: u64) -> Result<Vec<Column>, Fault> {
        let w = self.window(view)?;
        Ok(self.columns_shown(w.tab).filter(|c| !w.look.hidden.contains(&c.id)).cloned().collect())
    }

    pub(crate) fn set_look(&mut self, view: u64, look: Look, rows: Option<Vec<Id>>, all: Option<usize>) {
        if let Some(w) = self.views.get_mut(&view) {
            (w.look, w.rows, w.all) = (look, rows, all);
            w.gone.clear();
        }
    }

    /// How a sheet was last looked at.
    pub fn last_look(&self, sheet: Id) -> Look {
        self.saved.iter().find(|v| v.id == sheet).map(|v| v.look.clone()).unwrap_or_default()
    }

    /// Keeps how a window's sheet is looked at for the next time. Undoing
    /// passes over it.
    pub fn keep_look(&mut self, view: u64) -> Result<(), Fault> {
        let w = self.window(view)?;
        let (sheet, look) = (w.tab, w.look.clone());
        if look != self.last_look(sheet) {
            self.go(vec![Step::View(Saved { id: sheet, sheet, name: String::new(), look, deleted: false })])?;
        }
        Ok(())
    }

    /// The rows of a window from the `from`th to the `to`th, that not in it.
    /// The rows seen in a window, from one to before another.
    pub fn ids(&mut self, view: u64, from: usize, to: usize) -> Result<Vec<Id>, Fault> {
        let w = self.window(view)?;
        if let Some(rows) = &w.rows {
            return Ok(rows.get(from..to.min(rows.len())).unwrap_or_default().to_vec());
        }
        let all = self.order(w.sheet)?;
        Ok(all.get(from..to.min(all.len())).unwrap_or_default().iter().map(|r| r.1).collect())
    }

    /// The last `n` rows of a window are put to the `at`th place in it, if
    /// it is not in the sheet's own order.
    pub(crate) fn last_to(&mut self, view: u64, n: usize, at: usize) {
        if let Some(rows) = self.views.get_mut(&view).and_then(|w| w.rows.as_mut())
            && at + n <= rows.len()
        {
            rows[at..].rotate_right(n);
        }
    }

    /// How many rows are in a window.
    pub fn count(&mut self, view: u64) -> Result<usize, Fault> {
        let w = self.window(view)?;
        match &w.rows {
            Some(rows) => Ok(rows.len()),
            None => Ok(self.order(w.sheet)?.len()),
        }
    }

    /// How many rows its sheet has, seen or not.
    pub fn count_all(&mut self, view: u64) -> Result<usize, Fault> {
        let w = self.window(view)?;
        if w.tab != w.sheet {
            let all = w.all;
            return all.map_or_else(|| self.count(view), Ok);
        }
        let sheet = self.seen(view)?;
        Ok(self.order(sheet)?.len())
    }

    /// Where in a window a row is, so that the selection stays on it.
    pub fn find(&mut self, view: u64, row: Id) -> Result<Option<usize>, Fault> {
        let w = self.window(view)?;
        match &w.rows {
            Some(rows) => Ok(rows.iter().position(|r| *r == row)),
            None => Ok(self.order(w.sheet)?.iter().position(|r| r.1 == row)),
        }
    }

    /// `count` rows of a window from the `from`th: each its id, and its
    /// values in the order of [`Workbook::columns_seen`].
    pub fn rows(&mut self, view: u64, from: usize, count: usize) -> Result<Vec<(Id, Row)>, Fault> {
        let sheet = self.seen(view)?;
        let ids = self.ids(view, from, from.saturating_add(count))?;
        let what = self.texts_of(&self.columns_seen(view)?);
        let mut all = step::look(&mut self.engine, &step::table(sheet), &what, &ids)?;
        Ok(ids.into_iter().filter_map(|id| Some((id, all.remove(&id)?))).collect())
    }

    /// Brings the orders and the windows after what was done.
    pub(crate) fn follow(&mut self, moved: Vec<Moved>) {
        // A sheet that is gone is seen no more.
        let there: HashSet<Id> = self.sheets().map(|s| s.id).collect();
        self.views.retain(|_, w| there.contains(&w.tab));
        for m in moved {
            let (Moved::In(sheet, _) | Moved::Out(sheet, _) | Moved::To(sheet, _)) = &m;
            self.views.values_mut().filter(|w| w.sheet == *sheet).for_each(|w| w.follow(&m));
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
pub(crate) fn named<'a>(name: &str, mut others: impl Iterator<Item = &'a str>) -> Result<String, Fault> {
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
