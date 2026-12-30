// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Reading Excel's `.xlsx`: a zip of XML files, as the public standard
//! ECMA-376 has it. Only values and looks are read; nothing in it is run, and
//! nothing outside it is asked.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Read, Seek};

use quick_xml::events::{BytesStart, Event};
use workbook_book::{Fault, Kind, Style, later};
use zip::ZipArchive;

use crate::looks::{INDEXED, Is, Shape, built_in, of_rgb, shape, tinted};
use crate::raw::{Cell, Raw};

/// A custom property our own files have.
pub const OURS: &str = "Nucleus Workbook";

/// A row and a column more than any program writes.
const ROWS: usize = 1 << 20;
const WIDE: usize = 1 << 14;

/// Of one part, unpacked: a small file must not fill the memory.
const LARGEST: u64 = 4 << 30;

fn damaged(what: impl std::fmt::Display) -> Fault {
    Fault::new("not_excel", format!("the Excel file cannot be read: {what}"))
}

/// What a part is walked through by.
enum Ev<'a> {
    Open(&'a str, &'a BytesStart<'a>),
    Text(&'a str),
    Close(&'a str),
}

fn attr(e: &BytesStart<'_>, name: &str) -> Option<String> {
    let a = e.attributes().with_checks(false).flatten().find(|a| a.key.local_name().as_ref() == name)?;
    Some(
        a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_or_else(|_| a.value.to_string(), |v| v.into_owned()),
    )
}

fn is_on(e: &BytesStart<'_>, name: &str) -> bool {
    attr(e, name).is_some_and(|v| v == "1" || v == "true" || v == "on")
}

/// Whether an element that stands for "yes" by being there does not say no.
fn yes(e: &BytesStart<'_>) -> bool {
    !attr(e, "val").is_some_and(|v| v == "0" || v == "false" || v == "none")
}

fn num<T: std::str::FromStr>(e: &BytesStart<'_>, name: &str) -> Option<T> {
    attr(e, name)?.trim().parse().ok()
}

/// Walks through a part. Entities of its own are not known, so none can grow.
fn walk(from: impl BufRead, mut f: impl FnMut(Ev<'_>) -> Result<(), Fault>) -> Result<(), Fault> {
    let mut r = quick_xml::Reader::from_reader(from);
    let mut buf = vec![];
    loop {
        match r.read_event_into(&mut buf).map_err(damaged)? {
            Event::Start(e) => f(Ev::Open(e.local_name().as_ref(), &e))?,
            Event::Empty(e) => {
                f(Ev::Open(e.local_name().as_ref(), &e))?;
                f(Ev::Close(e.local_name().as_ref()))?;
            }
            Event::End(e) => f(Ev::Close(e.local_name().as_ref()))?,
            Event::Text(t) => f(Ev::Text(&t.xml10_content()))?,
            Event::CData(t) => f(Ev::Text(&t.xml10_content()))?,
            Event::GeneralRef(t) => {
                let one = match &*t {
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "amp" => Some('&'),
                    "apos" => Some('\''),
                    "quot" => Some('"'),
                    _ => t.resolve_char_ref().ok().flatten(),
                };
                if let Some(c) = one {
                    f(Ev::Text(c.encode_utf8(&mut [0; 4])))?;
                }
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
        buf.clear();
    }
}

/// `_x000D_` is how a file writes a letter XML cannot have.
fn unescaped(t: String) -> String {
    if !t.contains("_x") {
        return t.replace("\r\n", "\n");
    }
    let (mut out, mut rest) = (String::new(), t.as_str());
    while let Some(i) = rest.find("_x") {
        out.push_str(&rest[..i]);
        let code = rest.get(i + 2..i + 6).filter(|_| rest.as_bytes().get(i + 6) == Some(&b'_'));
        match code.and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) {
            Some(c) => {
                out.push(c);
                rest = &rest[i + 7..];
            }
            None => {
                out.push_str("_x");
                rest = &rest[i + 2..];
            }
        }
    }
    out.push_str(rest);
    out.replace("\r\n", "\n").replace('\r', "\n")
}

struct Book<R: Read + Seek> {
    zip: ZipArchive<R>,
    /// The parts by their names in small letters: not every program keeps to them.
    names: HashMap<String, usize>,
}

impl<R: Read + Seek> Book<R> {
    fn part(&mut self, name: &str) -> Result<Option<impl BufRead + '_>, Fault> {
        let Some(i) = self.names.get(&name.to_lowercase()) else { return Ok(None) };
        let f = self.zip.by_index(*i).map_err(damaged)?;
        Ok(Some(BufReader::with_capacity(1 << 16, f.take(LARGEST))))
    }

    /// What a part points to: by id the kind and the name of the part.
    fn links(&mut self, of: &str) -> Result<HashMap<String, (String, String)>, Fault> {
        let (folder, file) = of.rsplit_once('/').unwrap_or(("", of));
        let mut all = HashMap::new();
        let Some(p) = self.part(format!("{folder}/_rels/{file}.rels").trim_start_matches('/'))? else {
            return Ok(all);
        };
        walk(p, |ev| {
            if let Ev::Open("Relationship", e) = ev
                && attr(e, "TargetMode").as_deref() != Some("External")
                && let (Some(id), Some(kind), Some(to)) = (attr(e, "Id"), attr(e, "Type"), attr(e, "Target"))
            {
                let to = match to.strip_prefix('/') {
                    Some(whole) => whole.to_string(),
                    None => {
                        let mut at: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
                        for p in to.split('/') {
                            match p {
                                ".." => drop(at.pop()),
                                "." | "" => {}
                                _ => at.push(p),
                            }
                        }
                        at.join("/")
                    }
                };
                all.insert(id, (kind.rsplit('/').next().unwrap_or_default().to_string(), to));
            }
            Ok(())
        })?;
        Ok(all)
    }
}

/// The texts cells share.
fn shared(p: impl BufRead) -> Result<Vec<String>, Fault> {
    let (mut all, mut one, mut on, mut said) = (vec![], String::new(), false, false);
    walk(p, |ev| {
        match ev {
            Ev::Open("si", _) => one.clear(),
            Ev::Open("t", _) => on = !said,
            Ev::Open("rPh", _) => said = true, // How it is said, not what it is.
            Ev::Close("rPh") => said = false,
            Ev::Close("t") => on = false,
            Ev::Close("si") => all.push(unescaped(std::mem::take(&mut one))),
            Ev::Text(t) if on => one.push_str(t),
            _ => {}
        }
        Ok(())
    })?;
    Ok(all)
}

/// The theme's colours, in the order cells number them.
fn theme(p: impl BufRead) -> Result<Vec<u32>, Fault> {
    let (mut all, mut within) = (vec![], false);
    walk(p, |ev| {
        match ev {
            Ev::Open("clrScheme", _) => within = true,
            Ev::Close("clrScheme") => within = false,
            Ev::Open("srgbClr", e) if within => {
                all.extend(attr(e, "val").and_then(|v| u32::from_str_radix(&v, 16).ok()))
            }
            Ev::Open("sysClr", e) if within => {
                all.extend(attr(e, "lastClr").and_then(|v| u32::from_str_radix(&v, 16).ok()))
            }
            _ => {}
        }
        Ok(())
    })?;
    if all.len() >= 4 {
        all.swap(0, 1);
        all.swap(2, 3);
    }
    Ok(all)
}

/// A colour named in any of the ways.
fn color(e: &BytesStart<'_>, theme: &[u32]) -> Option<u32> {
    let rgb = if let Some(v) = attr(e, "rgb") {
        u32::from_str_radix(v.get(v.len().checked_sub(6)?..)?, 16).ok()?
    } else if let Some(n) = num::<usize>(e, "theme") {
        *theme.get(n)?
    } else {
        let n: usize = num(e, "indexed")?;
        *INDEXED.get(if n >= 8 { n - 8 } else { n })?
    };
    Some(num::<f64>(e, "tint").map_or(rgb, |t| tinted(rgb, t.clamp(-1.0, 1.0))))
}

type Props = Vec<(&'static str, String)>;

/// What the numbered looks of cells are.
#[derive(Default)]
struct Looks {
    styles: Vec<Style>,
    shapes: Vec<Shape>,
    /// Those that may be written in a locked sheet.
    open: Vec<bool>,
}

fn looks(p: impl BufRead, theme: &[u32], ours: bool) -> Result<Looks, Fault> {
    let mut formats: HashMap<u32, String> = HashMap::new();
    let (mut fonts, mut fills, mut borders): (Vec<Props>, Vec<Props>, Vec<Props>) = Default::default();
    let mut sizes: Vec<(f64, String)> = vec![];
    let mut out = Looks::default();
    let mut path: Vec<String> = vec![];
    let mut now: Props = vec![];
    let (mut size, mut font) = (11.0, String::new());
    let mut side: Option<(&'static str, String, Option<u32>)> = None;
    let mut format = 0_u32;
    // Up or down, by our own files.
    let mut upright = None;
    let mut open = false;
    // Black and white that we wrote are meant.
    let own = |e: &BytesStart<'_>| ours && attr(e, "rgb").is_some();
    walk(p, |ev| {
        let section = path.get(1).map(String::as_str).unwrap_or_default().to_string();
        match ev {
            Ev::Open(name, e) => {
                match (section.as_str(), name) {
                    ("numFmts", "numFmt") => {
                        if let (Some(id), Some(code)) = (num(e, "numFmtId"), attr(e, "formatCode")) {
                            formats.insert(id, code);
                        }
                    }
                    ("fonts", "font") => (now, size, font) = (vec![], 11.0, String::new()),
                    ("fonts", "b") if yes(e) => now.push(("bold", "true".into())),
                    ("fonts", "i") if yes(e) => now.push(("italic", "true".into())),
                    ("fonts", "u") if yes(e) => now.push(("underline", "true".into())),
                    ("fonts", "strike") if yes(e) => now.push(("strike", "true".into())),
                    ("fonts", "sz") => size = num(e, "val").unwrap_or(11.0),
                    ("fonts", "name") => font = attr(e, "val").unwrap_or_default(),
                    ("fonts", "color") => {
                        // Black is the window's own, which is light on a dark one.
                        if let Some(c) = color(e, theme).filter(|c| own(e) || *c != 0) {
                            now.push(("color", of_rgb(c, false)));
                        }
                    }
                    ("fills", "fill") => now = vec![],
                    ("fills", "patternFill") if attr(e, "patternType").as_deref() == Some("solid") => {
                        now.push(("fill", String::new()));
                    }
                    ("fills", "fgColor") => {
                        let c = color(e, theme).filter(|c| own(e) || *c != 0xff_ffff);
                        if let (Some(f), Some(c)) = (now.first_mut(), c) {
                            f.1 = of_rgb(c, true);
                        }
                    }
                    ("borders", "border") => now = vec![],
                    ("borders", "color") => {
                        if let Some(s) = &mut side {
                            s.2 = color(e, theme).filter(|c| *c != 0);
                        }
                    }
                    ("borders", _) => {
                        let which = match name {
                            "left" | "start" => "border_left",
                            "right" | "end" => "border_right",
                            "top" => "border_top",
                            "bottom" => "border_bottom",
                            _ => "",
                        };
                        let line = match attr(e, "style").as_deref() {
                            None | Some("none") => "",
                            Some("medium") => "medium",
                            Some("thick") => "thick",
                            Some("double") => "double",
                            Some("dotted" | "hair") => "dotted",
                            Some(s) if s.to_lowercase().contains("dash") => "dashed",
                            Some(_) => "thin",
                        };
                        if !which.is_empty() && !line.is_empty() {
                            side = Some((which, line.into(), None));
                        }
                    }
                    ("cellXfs", "xf") => {
                        let of = |all: &[Props], name: &str| {
                            num::<usize>(e, name).and_then(|i| all.get(i).cloned()).unwrap_or_default()
                        };
                        now = of(&fonts, "fontId");
                        now.extend(of(&fills, "fillId"));
                        now.extend(of(&borders, "borderId"));
                        // What the first font is, is a sheet's own.
                        if let Some((s, f)) = num::<usize>(e, "fontId").and_then(|i| sizes.get(i))
                            && let Some((s0, f0)) = sizes.first()
                        {
                            if (s - s0).abs() > 0.01 {
                                now.push(("size", (s * 13.0 / 11.0).round().clamp(6.0, 72.0).to_string()));
                            }
                            if f != f0 && !f.is_empty() {
                                now.push(("font", f.chars().take(60).collect()));
                            }
                        }
                        format = num(e, "numFmtId").unwrap_or(0);
                        open = false;
                        upright = ours.then_some("bottom");
                    }
                    ("cellXfs", "alignment") => {
                        let across = match attr(e, "horizontal").as_deref() {
                            Some("left") => Some("left"),
                            Some("right") => Some("right"),
                            Some("center" | "centerContinuous") => Some("center"),
                            _ => None,
                        };
                        now.extend(across.map(|a| ("align", a.into())));
                        // Of others the bottom goes without saying, and in a row of one line is all the same.
                        upright = match attr(e, "vertical").as_deref() {
                            Some("top") => Some("top"),
                            Some("center" | "justify" | "distributed") => None,
                            _ => upright,
                        };
                        if is_on(e, "wrapText") {
                            now.push(("wrap", "true".into()));
                        }
                        if let Some(n) = num::<u32>(e, "indent").filter(|n| *n > 0) {
                            now.push(("indent", n.min(15).to_string()));
                        }
                    }
                    ("cellXfs", "protection") => {
                        open = attr(e, "locked").is_some_and(|v| v == "0" || v == "false")
                    }
                    _ => {}
                }
                path.push(name.to_string());
            }
            Ev::Close(name) => {
                path.pop();
                match (section.as_str(), name) {
                    ("fonts", "font") => {
                        fonts.push(std::mem::take(&mut now));
                        sizes.push((size, std::mem::take(&mut font)));
                    }
                    ("fills", "fill") => {
                        now.retain(|p| !p.1.is_empty());
                        fills.push(std::mem::take(&mut now));
                    }
                    ("borders", "border") => borders.push(std::mem::take(&mut now)),
                    ("borders", "left" | "start" | "right" | "end" | "top" | "bottom") => {
                        if let Some((which, line, c)) = side.take() {
                            now.push((
                                which,
                                c.map_or(line.clone(), |c| format!("{line} {}", of_rgb(c, false))),
                            ));
                        }
                    }
                    ("cellXfs", "xf") => {
                        let s = shape(formats.get(&format).map_or_else(|| built_in(format), String::as_str));
                        now.extend(upright.take().map(|a| ("valign", a.to_string())));
                        // One that cannot be is left out: the file may come from anywhere.
                        let can = now
                            .drain(..)
                            .chain(s.looks.iter().cloned())
                            .filter_map(|(k, v)| Style::of([(k.to_string(), v)]).ok());
                        let can: Vec<Style> = can.collect();
                        let all =
                            can.iter().flat_map(Style::all).map(|(k, v)| (k.to_string(), v.to_string()));
                        out.styles.push(Style::of(all)?);
                        out.shapes.push(s);
                        out.open.push(open);
                    }
                    _ => {}
                }
            }
            Ev::Text(_) => {}
        }
        Ok(())
    })?;
    Ok(out)
}

/// `BC12` as row 11, column 54.
fn place(t: &str) -> Option<(usize, usize)> {
    let t = t.replace('$', "");
    let n = t.find(|c: char| c.is_ascii_digit())?;
    let c = t[..n].bytes().try_fold(0_usize, |s, b| {
        b.is_ascii_alphabetic().then(|| s * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1)
    })?;
    let r: usize = t[n..].parse().ok()?;
    ((1..=ROWS).contains(&r) && (1..=WIDE).contains(&c)).then(|| (r - 1, c - 1))
}

/// A number of a file, as Excel shows it: to 15 figures.
fn number(v: &str) -> Option<String> {
    let f: f64 = v.trim().parse().ok()?;
    let f: f64 = format!("{f:.14e}").parse().ok()?;
    f.is_finite().then(|| if f == 0.0 { "0".into() } else { f.to_string() })
}

/// A number under a format.
fn cell(v: &str, is: Is, from_1904: bool) -> Option<Cell> {
    let plain = || number(v).map(|n| Cell::Is(Kind::Number, n));
    if is == Is::Number {
        return plain();
    }
    let f: f64 = v.trim().parse().ok()?;
    // Days beyond the year 9999 are no days.
    if !(0.0..2_958_466.0).contains(&f) {
        return plain();
    }
    let seconds = (f * 86_400.0).round() as i64;
    let (day, s) = (seconds / 86_400, seconds % 86_400);
    let time = format!("{:02}:{:02}", s / 3600, s / 60 % 60);
    let exact = format!("{time}:{:02}", s % 60);
    if is == Is::Span {
        return Some(Cell::Text(format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)));
    }
    if is == Is::Time || day == 0 && !from_1904 {
        return Some(Cell::Text(if s % 60 == 0 { time } else { exact }));
    }
    // Excel counts a 29 February 1900 there was not.
    let begin = if from_1904 {
        "1904-01-01"
    } else if day < 61 {
        "1899-12-31"
    } else {
        "1899-12-30"
    };
    let date = later(begin, day)?;
    Some(if s == 0 { Cell::Is(Kind::Date, date) } else { Cell::Is(Kind::Moment, format!("{date} {exact}")) })
}

struct Context<'a> {
    shared: &'a [String],
    looks: &'a Looks,
    from_1904: bool,
    ours: bool,
}

fn sheet(p: impl BufRead, raw: &mut Raw, cx: &Context<'_>) -> Result<(), Fault> {
    let mut protected = false;
    let left = |raw: &mut Raw, what: &'static str| *raw.left_out.entry(what).or_default() += 1;
    // By column the look of those cells that are not there.
    let mut column_looks: BTreeMap<usize, usize> = BTreeMap::new();
    let (mut r, mut c, mut kind, mut look) = (0, 0, String::new(), 0_usize);
    let (mut value, mut text, mut said) = (String::new(), String::new(), false);
    let mut at = "";
    let mut heights: BTreeMap<usize, usize> = BTreeMap::new();
    let mut usual = 0;
    let mut list: Option<(String, String)> = None;
    let lines = |h: f64| ((h / 15.0).round() as usize).clamp(1, 5);
    walk(p, |ev| {
        match ev {
            Ev::Open(name, e) => match name {
                "row" => {
                    r = num::<usize>(e, "r").map_or(raw.rows.len(), |n| n.saturating_sub(1));
                    if r >= ROWS {
                        return Err(damaged("a row too far"));
                    }
                    if raw.rows.len() <= r {
                        raw.rows.resize_with(r + 1, Vec::new);
                    }
                    c = 0;
                    if is_on(e, "hidden") {
                        left(raw, "hidden_rows");
                    }
                    if let Some(h) = num::<f64>(e, "ht") {
                        *heights.entry(lines(h)).or_default() += 1;
                    }
                }
                "c" => {
                    if let Some((_, there)) = attr(e, "r").and_then(|t| place(&t)) {
                        c = there;
                    }
                    kind = attr(e, "t").unwrap_or_default();
                    look = num(e, "s").unwrap_or(0);
                    value.clear();
                    text.clear();
                }
                "v" => at = "v",
                "t" if !said => at = "t",
                "rPh" => said = true,
                "f" => left(raw, "formulas"),
                "col" => {
                    let (from, to) = (num(e, "min").unwrap_or(1), num(e, "max").unwrap_or(0));
                    let to = WIDE.min(to);
                    let (width, hidden) = (num::<f64>(e, "width"), is_on(e, "hidden"));
                    // Those to the very end are none in particular.
                    for i in (usize::max(from, 1)..=to).take(if to >= WIDE { 1 } else { 1000 }) {
                        if let Some(w) = width.filter(|w| *w > 0.0) {
                            raw.widths.insert(i - 1, (w * 7.0).round().max(24.0));
                        }
                        if hidden {
                            raw.hidden_columns.push(i - 1);
                        }
                        if let Some(s) = num::<usize>(e, "style") {
                            column_looks.insert(i - 1, s);
                        }
                    }
                }
                "pane" if matches!(attr(e, "state").as_deref(), Some("frozen" | "frozenSplit")) => {
                    raw.frozen = num::<f64>(e, "xSplit").unwrap_or(0.0) as usize;
                }
                "sheetFormatPr" => usual = num::<f64>(e, "defaultRowHeight").map_or(0, lines),
                "sheetProtection" => protected = is_on(e, "sheet"),
                "mergeCell" => left(raw, "merged"),
                "conditionalFormatting" => left(raw, "conditions"),
                "drawing" | "legacyDrawing" => left(raw, "drawings"),
                "dataValidation" if attr(e, "type").as_deref() == Some("list") => {
                    list = attr(e, "sqref").map(|at| (at, String::new()));
                }
                "formula1" => at = "formula1",
                _ => {}
            },
            Ev::Text(t) => match at {
                "v" => value.push_str(t),
                "t" => text.push_str(t),
                "formula1" => {
                    if let Some(l) = &mut list {
                        l.1.push_str(t);
                    }
                }
                _ => {}
            },
            Ev::Close(name) => match name {
                "v" | "t" | "formula1" => at = "",
                "rPh" => said = false,
                "c" => {
                    let is = cx.looks.shapes.get(look).map_or(Is::Number, |s| s.is);
                    let read = match kind.as_str() {
                        "s" => value
                            .trim()
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| cx.shared.get(i))
                            .cloned()
                            .map(Cell::text),
                        "str" => Some(Cell::text(unescaped(std::mem::take(&mut value)))),
                        "inlineStr" => Some(Cell::text(unescaped(std::mem::take(&mut text)))),
                        "b" => Some(Cell::Is(Kind::Truth, (value.trim() == "1").to_string())),
                        "e" => {
                            left(raw, "errors");
                            None
                        }
                        "d" => Some(iso(&value)),
                        _ if value.is_empty() => None,
                        _ => cell(&value, is, cx.from_1904).or_else(|| Some(Cell::text(value.clone()))),
                    };
                    if c < WIDE && r < raw.rows.len() {
                        let row = &mut raw.rows[r];
                        if row.len() <= c {
                            row.resize(c + 1, (Cell::Empty, 0));
                        }
                        // Numbered from one: the first is no look at all.
                        row[c] = (
                            read.unwrap_or_default(),
                            if look < cx.looks.styles.len() { look as u32 + 1 } else { 0 },
                        );
                    }
                    c += 1;
                }
                "dataValidation" => {
                    if let Some((at, l)) = list.take()
                        && let Some(l) = l.trim().strip_prefix('"').and_then(|l| l.strip_suffix('"'))
                    {
                        let all: Vec<String> =
                            l.replace("\"\"", "\"").split(',').map(|v| v.trim().to_string()).collect();
                        for part in at.split_whitespace() {
                            let (a, b) = part.split_once(':').unwrap_or((part, part));
                            if let (Some((_, a)), Some((_, b))) = (place(a), place(b))
                                && a == b
                            {
                                raw.lists.insert(a, all.clone());
                            }
                        }
                    }
                }
                _ => {}
            },
        }
        Ok(())
    })?;
    let most = heights.into_iter().max_by_key(|h| h.1).filter(|h| h.1 * 2 > raw.rows.len());
    raw.lines = most.map_or(usual, |h| h.0).max(1);
    raw.styles = std::iter::once(Style::default()).chain(cx.looks.styles.iter().cloned()).collect();
    raw.locked = protected;
    if protected {
        // What may be written has to say so.
        for (s, open) in raw.styles.iter_mut().skip(1).zip(&cx.looks.open) {
            if *open {
                let all = s.all().map(|(k, v)| (k.to_string(), v.to_string()));
                *s = Style::of(all.chain([("locked".to_string(), "false".to_string())]))?;
            }
        }
    }
    if cx.ours {
        // Cells that are not there look as their column says.
        let wide = raw.rows.first().map_or(0, Vec::len);
        for r in raw.rows.iter_mut().skip(1) {
            for (c, s) in column_looks.iter().filter(|(c, _)| **c < wide) {
                if r.len() <= *c {
                    r.resize(c + 1, (Cell::Empty, 0));
                }
                if r[*c].1 == 0 && *s < cx.looks.styles.len() {
                    r[*c].1 = *s as u32 + 1;
                }
            }
        }
    }
    Ok(())
}

/// A day or a moment written out.
fn iso(v: &str) -> Cell {
    let v = v.trim().trim_end_matches('Z').replace('T', " ");
    let v = v.split('.').next().unwrap_or_default();
    match (Kind::Date.check(v), Kind::Moment.check(v)) {
        (Ok(v), _) => Cell::Is(Kind::Date, v),
        (_, Ok(v)) if v.ends_with(" 00:00:00") => Cell::Is(Kind::Date, v[..10].into()),
        (_, Ok(v)) => Cell::Is(Kind::Moment, v),
        _ => Cell::text(v.into()),
    }
}

/// Reads all sheets.
pub fn read(from: impl Read + Seek) -> Result<Vec<Raw>, Fault> {
    let zip = ZipArchive::new(from).map_err(damaged)?;
    let mut names = HashMap::new();
    for (i, n) in zip.file_names().enumerate() {
        names.insert(n.map_err(damaged)?.trim_start_matches('/').to_lowercase(), i);
    }
    let mut b = Book { zip, names };
    let main = b.links("")?.into_values().find(|l| l.0 == "officeDocument").map(|l| l.1);
    let main = main.unwrap_or_else(|| "xl/workbook.xml".into());
    let (mut sheets, mut from_1904) = (vec![], false);
    let p = b.part(&main)?.ok_or_else(|| damaged("it has no workbook"))?;
    walk(p, |ev| {
        match ev {
            Ev::Open("workbookPr", e) => from_1904 = is_on(e, "date1904"),
            Ev::Open("sheet", e) => {
                let hidden = attr(e, "state").is_some_and(|s| s != "visible");
                sheets.push((attr(e, "name").unwrap_or_default(), attr(e, "id").unwrap_or_default(), hidden));
            }
            _ => {}
        }
        Ok(())
    })?;
    let mut ours = false;
    if let Some(p) = b.part("docProps/custom.xml")? {
        walk(p, |ev| {
            if let Ev::Open("property", e) = ev {
                ours |= attr(e, "name").as_deref() == Some(OURS);
            }
            Ok(())
        })?;
    }
    let links = b.links(&main)?;
    let of = |kind: &str| links.values().find(|l| l.0 == kind).map(|l| l.1.clone());
    let texts = match of("sharedStrings") {
        Some(n) => b.part(&n)?.map(shared).transpose()?.unwrap_or_default(),
        None => vec![],
    };
    let colors = match of("theme") {
        Some(n) => b.part(&n)?.map(theme).transpose()?.unwrap_or_default(),
        None => vec![],
    };
    let looks = match of("styles") {
        Some(n) => b.part(&n)?.map(|p| looks(p, &colors, ours)).transpose()?.unwrap_or_default(),
        None => Looks::default(),
    };
    let cx = Context { shared: &texts, looks: &looks, from_1904, ours };
    let mut all = vec![];
    for (name, id, hidden) in sheets {
        // A sheet that is only a chart has no cells.
        let Some((_, part)) = links.get(&id).filter(|l| l.0 == "worksheet") else { continue };
        let mut raw = Raw { name, hidden, named: ours, ..Raw::default() };
        let p = b.part(part)?.ok_or_else(|| damaged(format!("`{part}` is missing")))?;
        sheet(p, &mut raw, &cx)?;
        all.push(raw);
    }
    if all.is_empty() {
        return Err(damaged("it has no sheet"));
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_days() {
        assert_eq!(number("0.30000000000000004").as_deref(), Some("0.3"));
        assert_eq!(number("1.5E-7").as_deref(), Some("0.00000015"));
        assert_eq!(number("-0").as_deref(), Some("0"));
        assert_eq!(number("1234567890123").as_deref(), Some("1234567890123"));
        let day = |v| match cell(v, Is::Moment, false) {
            Some(Cell::Is(_, v) | Cell::Text(v)) => v,
            _ => String::new(),
        };
        assert_eq!(day("1"), "1900-01-01");
        assert_eq!(day("59"), "1900-02-28");
        assert_eq!(day("61"), "1900-03-01");
        assert_eq!(day("46386"), "2026-12-30");
        assert_eq!(day("46386.5868055556"), "2026-12-30 14:05:00");
        assert_eq!(day("0.75"), "18:00");
        assert_eq!(cell("1.5", Is::Span, false), Some(Cell::Text("36:00:00".into())));
        assert_eq!(cell("0", Is::Moment, true), Some(Cell::Is(Kind::Date, "1904-01-01".into())));
        assert_eq!(cell("-5", Is::Moment, false), Some(Cell::Is(Kind::Number, "-5".into())));
    }

    #[test]
    fn places_and_letters() {
        assert_eq!(place("$BC$12"), Some((11, 54)));
        assert_eq!(place("XFD1048576"), Some((ROWS - 1, WIDE - 1)));
        assert_eq!(place("XFE1"), None);
        assert_eq!(place("12"), None);
        assert_eq!(unescaped("a_x000D_\nb_x005F_x000D_ _xyz".into()), "a\nb_x000D_ _xyz");
    }
}
