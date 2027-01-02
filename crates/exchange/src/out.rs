// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Writing sheets as CSV, JSON, SQL and Excel's `.xlsx`.

use std::collections::{BTreeMap, HashMap};
use std::io::Write;

use rust_xlsxwriter::{
    Color, DataValidation, DocProperties, Format, FormatAlign, FormatBorder, FormatUnderline, Worksheet,
    XlsxError,
};
use workbook_book::{Column, Fault, Id, Kind, Language, Shape, Style, Workbook, between, file};

use crate::excel::OURS;
use crate::looks::{format, to_rgb};

/// Rows read at a time.
const PART: usize = 5000;

/// What was not written as it is: a code and how many.
pub type Notes = BTreeMap<&'static str, usize>;

fn io(e: std::io::Error) -> Fault {
    file::Error::Io(e).into()
}

fn each_part(
    b: &mut Workbook,
    view: u64,
    mut f: impl FnMut(&mut Workbook, usize, Vec<(Id, Vec<Option<String>>)>) -> Result<(), Fault>,
) -> Result<usize, Fault> {
    let count = b.count(view)?;
    for from in (0..count).step_by(PART) {
        let rows = b.rows(view, from, PART)?;
        f(b, from, rows)?;
    }
    Ok(count)
}

/// As CSV: UTF-8, with the mark by which Excel knows it.
pub fn csv(
    b: &mut Workbook,
    view: u64,
    separator: char,
    l: Language,
    to: &mut impl Write,
) -> Result<usize, Fault> {
    let columns = b.columns_seen(view)?;
    let quoted = |t: &str| {
        let plain = !t.contains([separator, '"', '\n', '\r']) && t.trim() == t;
        if plain { t.to_string() } else { format!("\"{}\"", t.replace('"', "\"\"")) }
    };
    let by = separator.to_string();
    let names: Vec<String> = columns.iter().map(|c| quoted(&c.name)).collect();
    write!(to, "\u{feff}").map_err(io)?;
    // The letters of a calculation sheet are no names.
    if !columns.iter().any(|c| c.kind == Kind::Free) {
        write!(to, "{}\r\n", names.join(&by)).map_err(io)?;
    }
    each_part(b, view, |_, _, rows| {
        for (_, r) in rows {
            let mut line: Vec<String> = r
                .iter()
                .zip(&columns)
                .map(|(v, c)| v.as_deref().map(|v| quoted(&l.show(c.kind, v))).unwrap_or_default())
                .collect();
            // An empty line would be no row.
            if line.len() == 1 && line[0].is_empty() {
                line[0] = "\"\"".into();
            }
            write!(to, "{}\r\n", line.join(&by)).map_err(io)?;
        }
        Ok(())
    })
}

/// As JSON: a list with an object for each row.
pub fn json(b: &mut Workbook, view: u64, to: &mut impl Write) -> Result<usize, Fault> {
    let text = |t: &str| serde_json::Value::from(t).to_string();
    let columns = b.columns_seen(view)?;
    let names: Vec<String> = columns.iter().map(|c| text(&c.name)).collect();
    to.write_all(b"[").map_err(io)?;
    let n = each_part(b, view, |_, from, rows| {
        for (i, (_, r)) in rows.iter().enumerate() {
            let all: Vec<String> = r
                .iter()
                .zip(columns.iter().zip(&names))
                .map(|(v, (c, name))| {
                    let v = match v.as_deref().map(|v| c.kind.of(v)) {
                        None => "null".into(),
                        Some((Kind::Number | Kind::Truth, v)) => v.to_string(),
                        Some((Kind::Moment, v)) => text(&v.replace(' ', "T")),
                        Some((_, v)) => text(v),
                    };
                    format!("{name}: {v}")
                })
                .collect();
            let comma = if from + i > 0 { "," } else { "" };
            write!(to, "{comma}\n  {{{}}}", all.join(", ")).map_err(io)?;
        }
        Ok(())
    })?;
    to.write_all(b"\n]\n").map_err(io)?;
    Ok(n)
}

/// As SQL of the standard: a table, and what is in it.
pub fn sql(b: &mut Workbook, view: u64, table: &str, to: &mut impl Write) -> Result<usize, Fault> {
    let name = |t: &str| format!("\"{}\"", t.replace('"', "\"\""));
    let text = |t: &str| format!("'{}'", t.replace('\'', "''"));
    let columns = b.columns_seen(view)?;
    let made: Vec<String> = columns
        .iter()
        .map(|c| {
            let kind = match c.kind {
                Kind::Text | Kind::Choice | Kind::Free => "TEXT",
                Kind::Number => "NUMERIC",
                Kind::Date => "DATE",
                Kind::Moment => "TIMESTAMP",
                Kind::Truth => "BOOLEAN",
            };
            format!("  {} {kind}", name(&c.name))
        })
        .collect();
    let table = name(table);
    write!(to, "CREATE TABLE {table} (\n{}\n);\n", made.join(",\n")).map_err(io)?;
    let names: Vec<String> = columns.iter().map(|c| name(&c.name)).collect();
    let into = format!("INSERT INTO {table} ({}) VALUES", names.join(", "));
    each_part(b, view, |_, _, rows| {
        for part in rows.chunks(500) {
            let rows: Vec<String> = part
                .iter()
                .map(|(_, r)| {
                    let all: Vec<String> = r
                        .iter()
                        .zip(&columns)
                        .map(|(v, c)| match (c.kind, v.as_deref()) {
                            (_, None) => "NULL".into(),
                            (Kind::Free, Some(v)) => text(c.kind.of(v).1),
                            (Kind::Number | Kind::Truth, Some(v)) => v.to_string(),
                            (_, Some(v)) => text(v),
                        })
                        .collect();
                    format!("  ({})", all.join(", "))
                })
                .collect();
            write!(to, "{into}\n{};\n", rows.join(",\n")).map_err(io)?;
        }
        Ok(())
    })
}

fn wrong(e: XlsxError) -> Fault {
    match e {
        XlsxError::IoError(e) => io(e),
        e => e.to_string().into(),
    }
}

/// A sheet's name as Excel lets it be.
fn sheet_name(name: &str, taken: &mut Vec<String>) -> String {
    let clean: String = name.chars().map(|c| if "[]:*?/\\".contains(c) { ' ' } else { c }).collect();
    let clean = clean.trim_matches(|c: char| c == '\'' || c.is_whitespace());
    let base = if clean.is_empty() || clean.eq_ignore_ascii_case("history") { "Sheet" } else { clean };
    // Excel counts as UTF-16 does.
    let cut = |t: &str, most: usize| {
        let mut n = 0;
        t.chars()
            .take_while(|c| {
                n += c.len_utf16();
                n <= most
            })
            .collect::<String>()
    };
    let mut is = cut(base, 31);
    for n in 2.. {
        if !taken.contains(&is.to_lowercase()) {
            break;
        }
        let end = format!(" {n}");
        is = cut(base, 31 - end.len()) + &end;
    }
    taken.push(is.to_lowercase());
    is
}

/// A look as Excel's.
fn cell_format(kind: Kind, value: Option<&str>, s: &Style, locks: bool, l: Language) -> Format {
    let mut f = Format::new();
    let is = |p: &str| s.get(p) == Some("true");
    if is("bold") {
        f = f.set_bold();
    }
    if is("italic") {
        f = f.set_italic();
    }
    if is("underline") {
        f = f.set_underline(FormatUnderline::Single);
    }
    if is("strike") {
        f = f.set_font_strikethrough();
    }
    if is("wrap") {
        f = f.set_text_wrap();
    }
    if let Some(name) = s.get("font") {
        f = f.set_font_name(name);
    }
    if let Some(size) = s.get("size").and_then(|n| n.parse::<f64>().ok()) {
        f = f.set_font_size((size * 11.0 / 13.0 * 100.0).round() / 100.0);
    }
    if let Some(c) = s.get("color").and_then(|c| to_rgb(c, false)) {
        f = f.set_font_color(Color::RGB(c));
    }
    if let Some(c) = s.get("fill").and_then(|c| to_rgb(c, true)) {
        f = f.set_background_color(Color::RGB(c));
    }
    let indent = s.get("indent").and_then(|n| n.parse::<u8>().ok()).filter(|n| *n > 0);
    match s.get("align") {
        Some("left") => f = f.set_align(FormatAlign::Left),
        Some("right") => f = f.set_align(FormatAlign::Right),
        Some("center") => f = f.set_align(FormatAlign::Center),
        _ => {}
    }
    if let Some(n) = indent {
        f = f.set_indent(n);
    }
    f = f.set_align(match s.get("valign") {
        Some("top") => FormatAlign::Top,
        Some("bottom") => FormatAlign::Bottom,
        _ => FormatAlign::VerticalCenter,
    });
    for side in ["border_top", "border_right", "border_bottom", "border_left"] {
        let Some(v) = s.get(side) else { continue };
        let (line, color) = v.split_once(' ').unwrap_or((v, ""));
        let line = match line {
            "thin" => FormatBorder::Thin,
            "medium" => FormatBorder::Medium,
            "thick" => FormatBorder::Thick,
            "dashed" => FormatBorder::Dashed,
            "dotted" => FormatBorder::Dotted,
            "double" => FormatBorder::Double,
            _ => continue,
        };
        let color = to_rgb(color, false).map_or(Color::Automatic, Color::RGB);
        f = match side {
            "border_top" => f.set_border_top(line).set_border_top_color(color),
            "border_right" => f.set_border_right(line).set_border_right_color(color),
            "border_bottom" => f.set_border_bottom(line).set_border_bottom_color(color),
            _ => f.set_border_left(line).set_border_left_color(color),
        };
    }
    if let Some(n) = format(kind, value, s, l == Language::Hu) {
        f = f.set_num_format(n);
    }
    if locks && !is("locked") {
        f = f.set_unlocked();
    }
    f
}

/// A day as Excel counts it; none before March 1900, where it counts wrong.
fn day(v: &str) -> Option<f64> {
    between("1899-12-30", v).filter(|n| *n >= 61).map(|n| n as f64)
}

fn write_cell(
    w: &mut Worksheet,
    (r, c): (u32, u16),
    kind: Kind,
    v: &str,
    f: &Format,
    l: Language,
    notes: &mut Notes,
) -> Result<(), XlsxError> {
    let (kind, v) = kind.of(v);
    let number = match kind {
        Kind::Number => v.parse::<f64>().ok().inspect(|n| {
            if n.to_string() != v {
                *notes.entry("rounded").or_default() += 1;
            }
        }),
        Kind::Truth => {
            w.write_boolean_with_format(r, c, v == "true", f)?;
            return Ok(());
        }
        Kind::Date => day(v),
        Kind::Moment => v.split_once(' ').and_then(|(d, t)| {
            let mut t = t.split(':').map(|p| p.parse::<f64>().unwrap_or(0.0));
            let s = t.next()? * 3600.0 + t.next()? * 60.0 + t.next().unwrap_or(0.0);
            Some(day(d)? + s / 86_400.0)
        }),
        Kind::Text | Kind::Choice | Kind::Free => None,
    };
    if let Some(n) = number {
        w.write_number_with_format(r, c, n, f)?;
        return Ok(());
    }
    let mut t = l.show(kind, v);
    if t.encode_utf16().count() > 32_767 {
        *notes.entry("cut").or_default() += 1;
        t = t.chars().take(16_000).collect();
    }
    w.write_string_with_format(r, c, t, f)?;
    Ok(())
}

/// A summary as its numbers are now: Excel would compute it otherwise. One
/// whose sheet or column is gone is empty.
fn summary(b: &mut Workbook, shape: &Shape, w: &mut Worksheet, l: Language) -> Result<usize, Fault> {
    b.speak(l);
    let Ok(all) = b.summarise(shape.of, &shape.ask) else { return Ok(0) };
    let all = all.answer((1 << 20) - 2)?;
    let list = |v: &serde_json::Value| v.as_array().cloned().unwrap_or_default();
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    let bold = Format::new().set_bold();
    let columns: Vec<Column> = b.columns(b.whole(shape.of)).cloned().collect();
    let mut head: Vec<String> = shape
        .ask
        .rows
        .iter()
        .map(|g| columns.iter().find(|c| c.id == g.column).map(|c| c.name.clone()).unwrap_or_default())
        .collect();
    let deep = head.len();
    let (values, across) = (list(&all["values"]), list(&all["across"]));
    let sum = if l == Language::Hu { "Összesen" } else { "Total" };
    for a in across.iter().map(|a| text(&a["shown"])).chain([sum.to_string()]) {
        for v in &values {
            let v = text(&v["name"]);
            head.push(match (across.len(), values.len()) {
                (0, _) => v,
                (_, 1) => a.clone(),
                _ => format!("{a} · {v}"),
            });
        }
    }
    for (j, h) in head.iter().enumerate() {
        w.write_string_with_format(0, j as u16, h, &bold).map_err(wrong)?;
        w.set_column_width_pixels(j as u16, 140).map_err(wrong)?;
    }
    w.set_freeze_panes(1, deep as u16).map_err(wrong)?;
    let (lines, plain) = (list(&all["lines"]), Format::new());
    let mut line = |r: usize, keys: Vec<String>, cells: &serde_json::Value, f: &Format| {
        for (j, k) in keys.iter().enumerate() {
            w.write_string_with_format(r as u32, j as u16, k, f).map_err(wrong)?;
        }
        for (j, v) in list(cells).iter().flat_map(&list).enumerate() {
            let at = (r as u32, (deep + j) as u16);
            match (v["value"].as_str().and_then(|n| n.parse::<f64>().ok()), v["shown"].as_str()) {
                (Some(n), _) => drop(w.write_number_with_format(at.0, at.1, n, f).map_err(wrong)?),
                (None, Some(t)) => drop(w.write_string_with_format(at.0, at.1, t, f).map_err(wrong)?),
                _ => {}
            }
        }
        Ok::<_, Fault>(())
    };
    for (i, one) in lines.iter().enumerate() {
        line(i + 1, list(&one["keys"]).iter().map(|k| text(&k["shown"])).collect(), &one["cells"], &plain)?;
    }
    if deep > 0 {
        line(lines.len() + 1, vec![sum.into()], &all["total"], &bold)?;
    }
    Ok(lines.len())
}

/// Sheets as an Excel workbook. All their rows and columns, in their own
/// order; what is hidden is hidden there too.
pub fn excel(
    b: &mut Workbook,
    sheets: &[Id],
    l: Language,
    to: impl Write + Send + std::io::Seek,
) -> Result<(usize, Notes), Fault> {
    let mut book = rust_xlsxwriter::Workbook::new();
    book.set_properties(&DocProperties::new().set_custom_property(OURS, true));
    let (mut taken, mut notes, mut all) = (vec![], Notes::new(), 0);
    let names: Vec<(Id, String)> =
        b.sheets().filter(|s| sheets.contains(&s.id)).map(|s| (s.id, s.name.clone())).collect();
    for (sheet, name) in names {
        if let Some(shape) = b.shape(sheet).cloned() {
            let w = book.add_worksheet_with_constant_memory().map_err(wrong)?;
            w.set_name(sheet_name(&name, &mut taken)).map_err(wrong)?;
            all += summary(b, &shape, w, l)?;
            continue;
        }
        let (view, count) = b.view(sheet)?;
        if count >= 1 << 20 {
            b.close_view(view);
            return Err(Fault::new("too_many_rows", "more rows than an Excel sheet has".into())
                .with("limit", (1 << 20) - 1)
                .with("name", name));
        }
        let look = b.last_look(sheet);
        let locks = b.any_locked(sheet)?;
        let columns = b.columns_seen(view)?;
        // Its cells begin where they are named; merged ones are written over.
        let free = b.is_free(sheet);
        let first = u32::from(!free);
        let merged = b.merged(view)?;
        let w = if free { Ok(book.add_worksheet()) } else { book.add_worksheet_with_constant_memory() };
        let w = w.map_err(wrong)?;
        w.set_name(sheet_name(&name, &mut taken)).map_err(wrong)?;
        // Beyond the last row a cell looks as its column does.
        let mut above = vec![];
        for (j, c) in columns.iter().enumerate() {
            let s: Style = serde_json::from_value(b.look_of(view, usize::MAX - 1, j)?["style"].take())
                .map_err(|e| e.to_string())?;
            let at = j as u16;
            w.set_column_format(at, &cell_format(c.kind, None, &s, locks, l)).map_err(wrong)?;
            above.push(s);
            let width = look
                .widths
                .get(&c.id)
                .copied()
                .unwrap_or(if matches!(c.kind, Kind::Number | Kind::Free) { 110.0 } else { 150.0 });
            w.set_column_width_pixels(at, width.round() as u32).map_err(wrong)?;
            if look.hidden.contains(&c.id) {
                w.set_column_hidden(at).map_err(wrong)?;
            }
            if c.kind == Kind::Choice
                && let Ok(list) = DataValidation::new().allow_list_strings(&c.rules.choices)
            {
                w.add_data_validation(1, at, (1 << 20) - 1, at, &list).map_err(wrong)?;
            }
        }
        if look.lines > 1 {
            w.set_default_row_height(15.0 * look.lines as f64);
        }
        w.set_freeze_panes(first, look.frozen as u16).map_err(wrong)?;
        if locks {
            w.protect();
        }
        let mut head = Format::new().set_bold().set_align(FormatAlign::VerticalCenter);
        if locks {
            head = head.set_locked();
        }
        for (j, c) in columns.iter().enumerate().filter(|_| !free) {
            w.write_string_with_format(0, j as u16, &c.name, &head).map_err(wrong)?;
        }
        // Each look once, and each format of it.
        let mut styles: Vec<Style> = vec![];
        let mut formats: HashMap<(usize, usize, usize, bool, Kind), Format> = HashMap::new();
        all += each_part(b, view, |b, from, rows| {
            let ids: Vec<Id> = rows.iter().map(|r| r.0).collect();
            let looks = b.looks(view, &ids)?;
            let number: Vec<usize> = looks
                .each
                .into_iter()
                .map(|s| {
                    styles.iter().position(|o| *o == s).unwrap_or_else(|| {
                        styles.push(s);
                        styles.len() - 1
                    })
                })
                .collect();
            for (i, (_, r)) in rows.iter().enumerate() {
                for (j, (v, c)) in r.iter().zip(&columns).enumerate() {
                    let s = number[looks.cells[i].as_ref().map_or(0, |x| x[j])];
                    if v.is_none() && styles[s] == above[j] {
                        continue;
                    }
                    let v = v.as_deref();
                    let part = if v.is_some_and(|v| c.kind.of(v).0 == Kind::Number) {
                        v.and_then(|v| v.split_once('.')).map_or(0, |p| p.1.len())
                    } else {
                        0
                    };
                    let digits = v.is_some_and(|v| {
                        c.kind.of(v).1.starts_with(|c: char| c.is_ascii_digit() || "=+-@".contains(c))
                    });
                    let f = formats
                        .entry((s, j, part, digits, v.map_or(c.kind, |v| c.kind.of(v).0)))
                        .or_insert_with(|| cell_format(c.kind, v, &styles[s], locks, l));
                    let at = ((from + i) as u32 + first, j as u16);
                    match v {
                        Some(v) => write_cell(w, at, c.kind, v, f, l, &mut notes).map_err(wrong)?,
                        None => w.write_blank(at.0, at.1, f).map(drop).map_err(wrong)?,
                    }
                }
            }
            Ok(())
        })?;
        for a in merged {
            // Written with nothing, it leaves the first cell its value only if that comes after.
            let top = b.rows(view, a.top, 1)?.pop();
            let ids = b.ids(view, a.top, a.top + 1)?;
            let looks = b.looks(view, &ids)?;
            let style = &looks.each[looks.cells.first().and_then(|c| Some(c.as_ref()?[a.left])).unwrap_or(0)];
            let v = top.and_then(|mut r| r.1[a.left].take());
            let f = cell_format(Kind::Free, v.as_deref(), style, locks, l);
            let (r, c) = (a.top as u32, a.left as u16);
            w.merge_range(r, c, a.bottom as u32 - 1, a.right as u16 - 1, "", &f).map_err(wrong)?;
            if let Some(v) = v {
                write_cell(w, (r, c), Kind::Free, &v, &f, l, &mut Notes::new()).map_err(wrong)?;
            }
        }
        b.close_view(view);
    }
    book.save_to_writer(to).map_err(wrong)?;
    Ok((all, notes))
}
