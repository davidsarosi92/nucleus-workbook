// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Files of other programs in and out: Excel, CSV and JSON are read, those
//! and SQL are written (`PLAN.md` §15).

mod excel;
mod looks;
mod out;
mod plain;
mod raw;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Deserialize;
use serde_json::{Value, json};
use workbook_book::{
    Again, Fault, Id, Kind, Language, Part, Registry, Table, Taken, To, Workbook, arg, file,
};

use crate::plain::Csv;
use crate::raw::{Raw, Taking};

/// How a file is taken in. What is not said is found out.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Import {
    /// The program's language: new names, and texts made of values.
    pub language: Language,
    /// What a column without a name is called; a number comes after it.
    pub column: String,
    /// The letters of a CSV file.
    #[serde(default)]
    pub encoding: Option<String>,
    /// What stands between its values.
    #[serde(default)]
    pub separator: Option<char>,
    /// The language its numbers and days are written in.
    #[serde(default)]
    pub written: Option<Language>,
    /// By the numbers of the sheets.
    #[serde(default)]
    pub sheets: BTreeMap<usize, Taking>,
}

/// A file as it was read.
struct Source {
    /// The file's name.
    name: String,
    sheets: Vec<Raw>,
    csv: Option<Csv>,
}

/// What the last file was read as, so that a look at it is not reading it
/// again: only the choices change.
type Last = Mutex<Option<(Key, Arc<Source>)>>;
type Key = (PathBuf, SystemTime, u64, Option<String>, Option<char>, Option<Language>, Language);

fn io(e: std::io::Error) -> Fault {
    file::Error::Io(e).into()
}

fn read(path: &Path, how: &Import, last: &Last) -> Result<Arc<Source>, Fault> {
    let about = std::fs::metadata(path).map_err(io)?;
    let changed = about.modified().map_err(io)?;
    let key =
        (path.into(), changed, about.len(), how.encoding.clone(), how.separator, how.written, how.language);
    if let Some((k, s)) = &*last.lock().unwrap_or_else(|e| e.into_inner())
        && *k == key
    {
        return Ok(Arc::clone(s));
    }
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let end = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let mut source = match end.as_str() {
        "xlsx" | "xlsm" => {
            let mut f = File::open(path).map_err(io)?;
            let mut head = [0; 4];
            // Excel's old form, or a new one within it for its password.
            if f.read(&mut head).is_ok() && head == [0xD0, 0xCF, 0x11, 0xE0] {
                return Err(Fault::new("old_excel", "an old form, or one with a password".into()));
            }
            f.rewind().map_err(io)?;
            Source { name: String::new(), sheets: excel::read(BufReader::new(f))?, csv: None }
        }
        "xls" | "ods" | "xlsb" => return Err(Fault::new("old_excel", "save it as .xlsx first".into())),
        "json" | "jsonl" | "ndjson" => Source {
            name: String::new(),
            sheets: plain::json(&name, &std::fs::read(path).map_err(io)?)?,
            csv: None,
        },
        _ => {
            let bytes = std::fs::read(path).map_err(io)?;
            let (raw, csv) =
                plain::csv(&name, &bytes, how.encoding.as_deref(), how.separator, how.written, how.language)?;
            Source { name: String::new(), sheets: vec![raw], csv: Some(csv) }
        }
    };
    source.name = path.file_name().unwrap_or_default().to_string_lossy().into();
    let source = Arc::new(source);
    *last.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, Arc::clone(&source)));
    Ok(source)
}

impl Source {
    /// The language its texts are read in.
    fn written(&self, how: &Import) -> Language {
        self.csv.as_ref().map_or(how.language, |c| c.language)
    }

    /// How one of its sheets is taken in, with what the workbook remembers of
    /// such a one; and the sheet it came into before.
    fn taking(&self, how: &Import, i: usize, b: Option<&Workbook>) -> (Taking, Option<Id>) {
        let mut t = how.sheets.get(&i).cloned().unwrap_or_default();
        let (Some(b), Some(raw)) = (b, self.sheets.get(i)) else { return (t, None) };
        let l = self.written(how);
        let mut known = None;
        if let Some(None) = t.names {
            known = b.known(&raw.name, &raw.plan(&t, l).known(), self.sheets.len() == 1);
        } else {
            // By the names it had, the row they are in is found even where
            // it does not look like one.
            for (r, names) in raw.titles(l).enumerate() {
                if t.names.is_some_and(|n| n != Some(r)) {
                    continue;
                }
                known = b.known(&raw.name, &names, self.sheets.len() == 1);
                let into = t.into.as_ref().and_then(|g| b.source(g.sheet));
                if known.is_some() || into.is_some_and(|s| s.is_like(&names)) {
                    t.names = Some(Some(r));
                    break;
                }
            }
            if known.is_none() && t.names.is_none() {
                known = b.known(&raw.name, &raw.plan(&t, l).known(), self.sheets.len() == 1);
            }
        }
        if t.no_doubles.is_none() {
            let into = t.into.as_ref().map(|g| g.sheet).or(known);
            t.no_doubles = into.and_then(|s| b.source(s)).map(|s| s.no_doubles);
        }
        (t, known)
    }

    /// With `b`, also which of its sheets each came into before.
    fn look(&self, how: &Import, b: Option<&Workbook>) -> Result<Value, Fault> {
        let l = self.written(how);
        let sheets = self.sheets.iter().enumerate().map(|(i, s)| {
            let (taking, known) = self.taking(how, i, b);
            let plan = s.plan(&taking, l);
            let columns: Vec<Value> = plan
                .columns
                .iter()
                .map(|c| json!({"at": c.at, "name": c.name, "kind": c.kind, "fits": c.fits}))
                .collect();
            Ok(json!({
                "name": s.name,
                "hidden": s.hidden,
                "take": !taking.leave,
                "names": plan.names,
                "rows": plan.count,
                "columns": columns,
                "sample": s.sample(&plan, 30, l, how.language)?,
                "left_out": s.left_out,
                "no_doubles": taking.no_doubles == Some(true),
                "checks": s.checks(&plan, &taking, l),
                "known": known,
            }))
        });
        let csv = self.csv.as_ref();
        let csv =
            csv.map(|c| json!({"encoding": c.encoding, "separator": c.separator, "written": c.language}));
        Ok(json!({"csv": csv, "sheets": sheets.collect::<Result<Vec<_>, Fault>>()?}))
    }

    /// One of its sheets, for the sheet it goes into.
    fn again(&self, i: usize, how: &Import, b: &Workbook) -> Result<(Id, Again), Fault> {
        let taking = self.taking(how, i, Some(b)).0;
        let goes = taking.into.as_ref().ok_or("it goes into a new sheet")?;
        let raw = self.sheets.get(i).ok_or("the file has no such sheet")?;
        let kinds = |names: &[String]| -> Vec<Option<Kind>> {
            let to = b.columns_for(goes.sheet, names).into_iter();
            to.map(|t| {
                let To::Column(id) = t else { return None };
                b.columns(goes.sheet).find(|c| c.id == id).map(|c| c.kind)
            })
            .collect()
        };
        let (mut table, unfit) = raw.table_of(&taking, self.written(how), &how.column, kinds);
        table.from = Some((self.name.clone(), raw.name.clone()));
        let no_doubles = table.no_doubles;
        Ok((goes.sheet, Again { table, unfit, ids: None, key: goes.key, delete: goes.delete, no_doubles }))
    }

    /// Those that become new sheets.
    fn tables(&self, how: &Import) -> Vec<Table> {
        let l = self.written(how);
        let taken = self.sheets.iter().enumerate().filter_map(|(i, s)| {
            let taking = how.sheets.get(&i).cloned().unwrap_or_default();
            (!taking.leave && taking.into.is_none()).then(|| {
                let mut t = s.table(&taking, l, &how.column);
                t.from = Some((self.name.clone(), s.name.clone()));
                t
            })
        });
        taken.collect()
    }
}

/// What importing a file would give: its sheets, their columns and first rows.
pub fn look(path: &Path, how: &Import) -> Result<Value, Fault> {
    read(path, how, &Last::default())?.look(how, None)
}

/// The tables of a file, for [`Workbook::bring`].
pub fn tables(path: &Path, how: &Import) -> Result<Vec<Table>, Fault> {
    Ok(read(path, how, &Last::default())?.tables(how))
}

/// The same, with which sheets of a workbook its sheets came into before.
pub fn look_for(path: &Path, how: &Import, b: &Workbook) -> Result<Value, Fault> {
    read(path, how, &Last::default())?.look(how, Some(b))
}

/// How the `at`th sheet of a file differs from the one it goes into.
pub fn compare(b: &mut Workbook, path: &Path, how: &Import, at: usize) -> Result<Value, Fault> {
    differ(b, &*read(path, how, &Last::default())?, how, at)
}

fn differ(b: &mut Workbook, s: &Source, how: &Import, at: usize) -> Result<Value, Fault> {
    let (sheet, a) = s.again(at, how, b)?;
    let d = b.differ(sheet, &a)?;
    b.tell(sheet, &d, how.language)
}

/// Takes a file into a workbook, as one change: the ids of the new sheets, and
/// of those that were there.
pub fn import(b: &mut Workbook, path: &Path, how: &Import) -> Result<(Vec<Id>, Vec<Id>), Fault> {
    take(b, &*read(path, how, &Last::default())?, how)
}

fn take(b: &mut Workbook, s: &Source, how: &Import) -> Result<(Vec<Id>, Vec<Id>), Fault> {
    let into = how.sheets.iter().filter(|(_, t)| !t.leave && t.into.is_some());
    let again = into.map(|(i, _)| s.again(*i, how, b)).collect::<Result<Vec<_>, _>>()?;
    let there = again.iter().map(|a| a.0).collect();
    Ok((b.bring_all(s.tables(how), again)?.0, there))
}

/// What is written.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", deny_unknown_fields)]
pub enum Export {
    /// All sheets, or some.
    Excel {
        /// None in particular: all.
        #[serde(default)]
        sheets: Option<Vec<Id>>,
        /// Of the forms of days, and of what is written as text.
        language: Language,
    },
    /// One sheet.
    Csv {
        /// By a window on it: its rows as seen.
        view: u64,
        /// All its rows and columns in their own order instead.
        #[serde(default)]
        all: bool,
        /// Between two values.
        separator: char,
        /// Of numbers and days.
        language: Language,
    },
    /// One sheet.
    Json {
        /// By a window on it.
        view: u64,
        /// All its rows and columns in their own order instead.
        #[serde(default)]
        all: bool,
    },
    /// One sheet.
    Sql {
        /// By a window on it.
        view: u64,
        /// All its rows and columns in their own order instead.
        #[serde(default)]
        all: bool,
    },
}

/// Writes a file, and puts it in its place only when it is whole.
pub fn export(b: &mut Workbook, what: &Export, path: &Path) -> Result<Value, Fault> {
    let name = path.file_name().ok_or_else(|| Fault::new("not_found", "a file has to be named".into()))?;
    let beside = path.with_file_name(format!(".{}.{}", name.to_string_lossy(), Id::new().plain()));
    let done = (|| {
        let mut to = BufWriter::with_capacity(1 << 20, File::create(&beside).map_err(io)?);
        let mut notes = out::Notes::new();
        let rows = match what {
            Export::Excel { sheets, language } => {
                let every: Vec<Id> = b.sheets().map(|s| s.id).collect();
                let (n, left) = out::excel(b, sheets.as_ref().unwrap_or(&every), *language, &mut to)?;
                notes = left;
                n
            }
            Export::Csv { view, all, separator, language } => {
                one(b, *view, *all, |b, v| out::csv(b, v, *separator, *language, &mut to))?
            }
            Export::Json { view, all } => one(b, *view, *all, |b, v| out::json(b, v, &mut to))?,
            Export::Sql { view, all } => {
                let sheet = b.sheet_of(*view)?;
                let name = b.sheets().find(|s| s.id == sheet).map(|s| s.name.clone()).unwrap_or_default();
                one(b, *view, *all, |b, v| out::sql(b, v, &name, &mut to))?
            }
        };
        to.flush().map_err(io)?;
        to.get_ref().sync_all().map_err(io)?;
        std::fs::rename(&beside, path).map_err(io)?;
        Ok(json!({"rows": rows, "notes": notes}))
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&beside);
    }
    done
}

/// Over a window as it is, or a new one that sees all.
fn one(
    b: &mut Workbook,
    view: u64,
    all: bool,
    f: impl FnOnce(&mut Workbook, u64) -> Result<usize, Fault>,
) -> Result<usize, Fault> {
    if !all {
        return f(b, view);
    }
    let sheet = b.sheet_of(view)?;
    let (whole, _) = b.view(sheet)?;
    let n = f(b, whole);
    b.close_view(whole);
    n
}

/// Files of other programs.
pub struct Exchange;

impl Part for Exchange {
    fn name(&self) -> &'static str {
        "exchange"
    }

    fn register(&self, r: &mut Registry) -> Result<(), Taken> {
        let last = Arc::new(Last::default());
        let (books, l) = (r.books(), Arc::clone(&last));
        r.command("file.look", move |q| {
            let how: Import = arg(q, "how")?;
            let file = read(&arg::<PathBuf>(q, "path")?, &how, &l)?;
            if q["book"].is_null() {
                return file.look(&how, None);
            }
            books.get(q)?.with(|b| file.look(&how, Some(b)))
        })?;
        let (books, l) = (r.books(), Arc::clone(&last));
        r.command("book.compare", move |q| {
            let how: Import = arg(q, "how")?;
            let file = read(&arg::<PathBuf>(q, "path")?, &how, &l)?;
            let at: usize = arg(q, "at")?;
            books.get(q)?.with(|b| differ(b, &file, &how, at))
        })?;
        // What was read is let go.
        let l = Arc::clone(&last);
        r.command("file.forget", move |_| {
            *l.lock().unwrap_or_else(|e| e.into_inner()) = None;
            Ok(Value::Null)
        })?;
        let books = r.books();
        r.command("book.import", move |q| {
            let paper = books.get(q)?;
            paper.writable()?;
            let how: Import = arg(q, "how")?;
            let file = read(&arg::<PathBuf>(q, "path")?, &how, &last)?;
            let (new, there) = paper.with(|b| take(b, &file, &how))?;
            *last.lock().unwrap_or_else(|e| e.into_inner()) = None;
            Ok(json!({"new": new, "there": there}))
        })?;
        let books = r.books();
        r.command("book.export", move |q| {
            let what: Export = arg(q, "what")?;
            books.get(q)?.with(|b| export(b, &what, &arg::<PathBuf>(q, "path")?))
        })
    }
}
