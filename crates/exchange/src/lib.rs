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
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Deserialize;
use serde_json::{Value, json};
use workbook_book::{Fault, Id, Language, Part, Registry, Table, Taken, Workbook, arg, file};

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
    let source = match end.as_str() {
        "xlsx" | "xlsm" => {
            Source { sheets: excel::read(BufReader::new(File::open(path).map_err(io)?))?, csv: None }
        }
        "xls" | "ods" | "xlsb" => return Err(Fault::new("old_excel", "save it as .xlsx first".into())),
        "json" | "jsonl" | "ndjson" => {
            Source { sheets: plain::json(&name, &std::fs::read(path).map_err(io)?)?, csv: None }
        }
        _ => {
            let bytes = std::fs::read(path).map_err(io)?;
            let (raw, csv) =
                plain::csv(&name, &bytes, how.encoding.as_deref(), how.separator, how.written, how.language)?;
            Source { sheets: vec![raw], csv: Some(csv) }
        }
    };
    let source = Arc::new(source);
    *last.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, Arc::clone(&source)));
    Ok(source)
}

impl Source {
    /// The language its texts are read in.
    fn written(&self, how: &Import) -> Language {
        self.csv.as_ref().map_or(how.language, |c| c.language)
    }

    fn look(&self, how: &Import) -> Result<Value, Fault> {
        let l = self.written(how);
        let sheets = self.sheets.iter().enumerate().map(|(i, s)| {
            let taking = how.sheets.get(&i).cloned().unwrap_or_default();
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
            }))
        });
        let csv = self.csv.as_ref();
        let csv =
            csv.map(|c| json!({"encoding": c.encoding, "separator": c.separator, "written": c.language}));
        Ok(json!({"csv": csv, "sheets": sheets.collect::<Result<Vec<_>, Fault>>()?}))
    }

    fn tables(&self, how: &Import) -> Vec<Table> {
        let l = self.written(how);
        let taken = self.sheets.iter().enumerate().filter_map(|(i, s)| {
            let taking = how.sheets.get(&i).cloned().unwrap_or_default();
            (!taking.leave).then(|| s.table(&taking, l, &how.column))
        });
        taken.collect()
    }
}

/// What importing a file would give: its sheets, their columns and first rows.
pub fn look(path: &Path, how: &Import) -> Result<Value, Fault> {
    read(path, how, &Last::default())?.look(how)
}

/// The tables of a file, for [`Workbook::bring`].
pub fn tables(path: &Path, how: &Import) -> Result<Vec<Table>, Fault> {
    Ok(read(path, how, &Last::default())?.tables(how))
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
        let l = Arc::clone(&last);
        r.command("file.look", move |q| {
            let how: Import = arg(q, "how")?;
            read(&arg::<PathBuf>(q, "path")?, &how, &l)?.look(&how)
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
            let tables = read(&arg::<PathBuf>(q, "path")?, &how, &last)?.tables(&how);
            let new = paper.with(|b| b.bring(tables))?;
            *last.lock().unwrap_or_else(|e| e.into_inner()) = None;
            Ok(json!({"new": new}))
        })?;
        let books = r.books();
        r.command("book.export", move |q| {
            let what: Export = arg(q, "what")?;
            books.get(q)?.with(|b| export(b, &what, &arg::<PathBuf>(q, "path")?))
        })
    }
}
