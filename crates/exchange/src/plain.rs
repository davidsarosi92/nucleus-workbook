// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Reading CSV and JSON. The way CSV is walked through comes from our own
//! nucleus workbench 0.7.0 (`crates/wb-core/src/import.rs`).

use encoding_rs::{Encoding, UTF_8, WINDOWS_1250};
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use workbook_book::{Fault, Kind, Language};

use crate::raw::{Cell, Raw};

/// How a CSV file is written.
#[derive(Clone, Debug, PartialEq)]
pub struct Csv {
    /// Its letters.
    pub encoding: String,
    /// Between two values.
    pub separator: char,
    /// How its numbers and days are written.
    pub language: Language,
}

/// The bytes as text, and what they were encoded in: as asked, as its first
/// bytes tell, UTF-8 if it is that, else as Windows writes Central European.
pub fn text(bytes: &[u8], asked: Option<&str>) -> Result<(String, String), Fault> {
    let asked = asked
        .map(|n| {
            Encoding::for_label(n.as_bytes()).ok_or_else(|| Fault::new("no_encoding", format!("no `{n}`")))
        })
        .transpose()?;
    let e = asked
        .or_else(|| Encoding::for_bom(bytes).map(|b| b.0))
        .unwrap_or_else(|| if std::str::from_utf8(bytes).is_ok() { UTF_8 } else { WINDOWS_1250 });
    let (text, e, _) = e.decode(bytes);
    Ok((text.into_owned(), e.name().to_lowercase()))
}

/// Walks through the values: each, and whether it ends its row. A quote means
/// something only where a value begins with it.
fn walk(text: &str, separator: char, mut take: impl FnMut(String, bool) -> bool) {
    let mut chars = text.chars().peekable();
    let mut value = String::new();
    // A value has begun; a row has.
    let (mut begun, mut open) = (false, false);
    while let Some(c) = chars.next() {
        if c == '"' && value.is_empty() && !begun {
            begun = true;
            while let Some(c) = chars.next() {
                if c != '"' {
                    value.push(c);
                } else if chars.peek() == Some(&'"') {
                    value.push('"');
                    chars.next();
                } else {
                    break;
                }
            }
        } else if c == separator {
            (begun, open) = (false, true);
            if !take(std::mem::take(&mut value), false) {
                return;
            }
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            (begun, open) = (false, false);
            if !take(std::mem::take(&mut value), true) {
                return;
            }
        } else {
            begun = true;
            value.push(c);
        }
    }
    if begun || open {
        take(value, true);
    }
}

/// The separator by which most of the first rows have the same number of values,
/// the more the better.
fn separator(text: &str) -> char {
    let mut best = (0, ',');
    for s in [';', ',', '\t', '|'] {
        let (mut rows, mut n) = (vec![], 0);
        walk(text, s, |_, end| {
            n += 1;
            if end {
                rows.push(std::mem::take(&mut n));
            }
            rows.len() < 100
        });
        let same = |n: usize| rows.iter().filter(|r| **r == n).count();
        let usual = rows.iter().copied().filter(|n| *n > 1).max_by_key(|n| (same(*n), *n));
        if let Some(usual) = usual {
            let score = same(usual) * 1000 / rows.len() + usual.min(100);
            if score > best.0 {
                best = (score, s);
            }
        }
    }
    best.1
}

/// The language in which more values are something else than texts; of two
/// that are equal `own`.
fn language(rows: &[Vec<(Cell, u32)>], own: Language) -> Language {
    let known = |l: Language| {
        let cells = rows.iter().take(1000).flatten();
        let texts = cells.filter_map(|c| if let Cell::Text(t) = &c.0 { Some(t.as_str()) } else { None });
        texts.filter(|t| l.guess(std::iter::once(*t)) != Kind::Text).count()
    };
    let other = if own == Language::Hu { Language::En } else { Language::Hu };
    if known(other) > known(own) { other } else { own }
}

/// Reads CSV; how it turned out to be written.
pub fn csv(
    name: &str,
    bytes: &[u8],
    encoding: Option<&str>,
    by: Option<char>,
    spoken: Option<Language>,
    own: Language,
) -> Result<(Raw, Csv), Fault> {
    let (text, encoding) = text(bytes, encoding)?;
    // Excel's own way to say it, in the first line.
    let told = text.strip_prefix("sep=").and_then(|t| Some((t.chars().next()?, t.split_once('\n')?.1)));
    let (told, text) = told.map_or((None, text.as_str()), |(s, t)| (Some(s), t));
    let by = by.or(told).unwrap_or_else(|| separator(text));
    let (mut rows, mut row) = (vec![], vec![]);
    walk(text, by, |v, end| {
        row.push((Cell::text(v), 0));
        if end {
            let row = std::mem::take(&mut row);
            // An empty line is not a row.
            if row.len() > 1 || row[0].0 != Cell::Empty {
                rows.push(row);
            }
        }
        true
    });
    let spoken = spoken.unwrap_or_else(|| language(&rows, own));
    let raw = Raw { name: name.into(), rows, styles: vec![Default::default()], ..Raw::default() };
    Ok((raw, Csv { encoding, separator: by, language: spoken }))
}

/// One of JSON's rows, in the order it is written: an object, or a list.
struct Thing<'a>(Vec<(Option<String>, &'a RawValue)>);

impl<'de> Deserialize<'de> for Thing<'de> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Thing<'de>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an object or a list")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut all = vec![];
                while let Some((k, v)) = m.next_entry::<String, &RawValue>()? {
                    all.push((Some(k), v));
                }
                Ok(Thing(all))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Self::Value, A::Error> {
                let mut all = vec![];
                while let Some(v) = s.next_element::<&RawValue>()? {
                    all.push((None, v));
                }
                Ok(Thing(all))
            }
        }
        d.deserialize_any(V)
    }
}

/// A number as the database has it.
pub fn number(v: &str) -> Option<String> {
    if v.contains(['e', 'E']) {
        let f: f64 = v.parse().ok()?;
        return f.is_finite().then(|| f.to_string());
    }
    Kind::Number.check(v).ok()
}

fn value(v: &RawValue) -> Cell {
    match v.get() {
        "null" => Cell::Empty,
        t @ ("true" | "false") => Cell::Is(Kind::Truth, t.into()),
        t if t.starts_with('"') => {
            let t: String = serde_json::from_str(t).unwrap_or_default();
            Cell::text(t)
        }
        t if t.starts_with(['{', '[']) => Cell::Text(t.into()),
        t => number(t).map_or_else(|| Cell::Text(t.into()), |n| Cell::Is(Kind::Number, n)),
    }
}

fn sheet<'a>(name: &str, things: impl IntoIterator<Item = Thing<'a>>) -> Raw {
    let mut names: Vec<String> = vec![];
    let mut at = std::collections::HashMap::new();
    let (mut rows, mut named) = (vec![vec![]], false);
    for t in things {
        let mut row = vec![];
        for (i, (k, v)) in t.0.into_iter().enumerate() {
            let i = match k {
                None => i,
                Some(k) => {
                    named = true;
                    *at.entry(k).or_insert_with_key(|k| {
                        names.push(k.clone());
                        names.len() - 1
                    })
                }
            };
            if row.len() <= i {
                row.resize(i + 1, (Cell::Empty, 0));
            }
            row[i].0 = value(v);
        }
        rows.push(row);
    }
    if named {
        rows[0] = names.into_iter().map(|n| (Cell::Text(n), 0)).collect();
    } else {
        rows.remove(0);
    }
    Raw { name: name.into(), rows, named, typed: true, styles: vec![Default::default()], ..Raw::default() }
}

/// Reads JSON: a list of objects or of lists, one in each line, or an object
/// whose parts are such lists, each a sheet.
pub fn json(name: &str, bytes: &[u8]) -> Result<Vec<Raw>, Fault> {
    let (text, _) = text(bytes, None)?;
    let text = text.trim();
    let wrong = |e: serde_json::Error| {
        Fault::new("not_json", format!("not JSON that has rows: {e}")).with("line", e.line())
    };
    if text.starts_with('[') {
        if let Ok(all) = serde_json::from_str::<Vec<Thing<'_>>>(text) {
            return Ok(vec![sheet(name, all)]);
        }
        // Of single values: a column.
        let all: Vec<&RawValue> = serde_json::from_str(text).map_err(wrong)?;
        return Ok(vec![sheet(name, all.into_iter().map(|v| Thing(vec![(None, v)])))]);
    }
    if let Ok(one) = serde_json::from_str::<Thing<'_>>(text) {
        let parts: Vec<Raw> = one
            .0
            .iter()
            .filter_map(|(k, v)| Some((k.as_deref()?, serde_json::from_str::<Vec<Thing<'_>>>(v.get()).ok()?)))
            .map(|(k, all)| sheet(k, all))
            .collect();
        return Ok(if parts.is_empty() { vec![sheet(name, [one])] } else { parts });
    }
    let lines = serde_json::Deserializer::from_str(text).into_iter::<Thing<'_>>();
    Ok(vec![sheet(name, lines.collect::<Result<Vec<_>, _>>().map_err(wrong)?)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(r: &Raw) -> Vec<Vec<Option<String>>> {
        r.rows.iter().map(|r| r.iter().map(|c| c.0.shown(Language::En)).collect()).collect()
    }

    fn some(rows: &[&[&str]]) -> Vec<Vec<Option<String>>> {
        rows.iter().map(|r| r.iter().map(|v| (!v.is_empty()).then(|| v.to_string())).collect()).collect()
    }

    #[test]
    fn csv_is_found_out() {
        let (r, how) = csv(
            "a",
            "név;ár\r\n\"Kis; \"\"nagy\"\"\";1 200,5\r\n\r\nsor\nvég;\n".as_bytes(),
            None,
            None,
            None,
            Language::En,
        )
        .unwrap();
        assert_eq!((how.separator, how.language, &how.encoding[..]), (';', Language::Hu, "utf-8"));
        assert_eq!(cells(&r), some(&[&["név", "ár"], &["Kis; \"nagy\"", "1 200,5"], &["sor"], &["vég", ""]]));
        // As Windows writes it, and with the comma as a point.
        let (bytes, _, _) = WINDOWS_1250.encode("név;ár\nőr;1,5\nűr;2,25\n");
        let (r, how) = csv("a", &bytes, None, None, None, Language::En).unwrap();
        assert_eq!((how.language, &how.encoding[..]), (Language::Hu, "windows-1250"));
        assert_eq!(cells(&r)[1], [Some("őr".into()), Some("1,5".into())]);
        let mut utf16 = vec![0xff, 0xfe];
        utf16.extend("a\tb\n1\t2".encode_utf16().flat_map(u16::to_le_bytes));
        let (r, how) = csv("a", &utf16, None, None, None, Language::En).unwrap();
        assert_eq!((how.separator, cells(&r)), ('\t', some(&[&["a", "b"], &["1", "2"]])));
        let (r, _) = csv("a", b"sep=|\na|b\n\"x\ny\"|", None, None, None, Language::En).unwrap();
        assert_eq!(cells(&r), some(&[&["a", "b"], &["x\ny", ""]]));
        assert!(csv("a", b"", None, None, None, Language::En).unwrap().0.rows.is_empty());
    }

    #[test]
    fn json_in_its_shapes() {
        let is =
            json("a", br#"[{"b":1.50,"a":"x"},{"a":"2026-12-30","c":[1,2]},{"b":1e3,"a":null}]"#).unwrap();
        assert_eq!(
            cells(&is[0]),
            some(&[&["b", "a", "c"], &["1.5", "x"], &["", "2026-12-30", "[1,2]"], &["1000", ""]])
        );
        let is = json("a", b"{\"a\":1}\n{\"a\":2}\n").unwrap();
        assert_eq!(cells(&is[0]), some(&[&["a"], &["1"], &["2"]]));
        let is = json("a", br#"{"Orders":[{"a":true}],"Who":[["x","007"]]}"#).unwrap();
        assert_eq!(
            (&is[0].name[..], &is[1].name[..], cells(&is[1])),
            ("Orders", "Who", some(&[&["x", "007"]]))
        );
        assert_eq!(cells(&json("a", b"[1,2]").unwrap()[0]), some(&[&["1"], &["2"]]));
        assert_eq!(json("a", b"[{\n").unwrap_err().code, "not_json");
    }
}
