// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Help while a formula is written: what each part of it is, what could be
//! meant where the caret stands, and which parameter of which function that
//! is. It reads what is not finished yet, and refuses nothing.

use serde_json::{Value, json};

use super::functions::{Function, Takes, all as functions, by_name};
use super::program::needing;
use super::syntax::{At, Dialect, Node, What, begins, in_word, sheet_at, write};
use super::{Known, words};
use crate::Id;
use crate::alphabet::plain;
use crate::kind::Kind;
use crate::typed::Language;

/// The most that is offered.
const OFFERS: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    /// A word before a bracket; what function, if there is one.
    Function(Option<&'static str>),
    Column(Id),
    /// A cell or a range, from and to by column and row.
    Cells([u32; 4]),
    /// Something else, or not finished.
    Word,
    Text,
    Number,
    Open,
    Close,
    Next,
    Sign,
}

#[derive(Clone, Copy, Debug)]
struct Part {
    is: Is,
    from: usize,
    to: usize,
}

/// How long a name in brackets is, and it.
fn in_brackets(text: &str) -> Option<(usize, String)> {
    let mut i = 1;
    while let Some(n) = text.get(i..)?.find(']') {
        i += n + 1;
        if !text[i..].starts_with(']') {
            return Some((i, text[1..i - 1].replace("]]", "]")));
        }
        i += 1;
    }
    None
}

/// `Orders[Total]` where a sheet's name begins, also one not finished.
fn far_at(text: &str, known: &[Known]) -> Option<(Is, usize)> {
    let (from, sheet) = if text.starts_with('[') {
        in_brackets(text).filter(|(n, _)| text[*n..].starts_with('['))?
    } else {
        sheet_at(text, known)?
    };
    let (sheet, rest) = (sheet.to_lowercase(), &text[from..]);
    let there = known.iter().filter(|k| !k.deleted && k.sheet.to_lowercase() == sheet);
    Some(match in_brackets(rest) {
        None => (Is::Word, text.len()),
        Some((n, name)) => {
            let name = name.trim().to_lowercase();
            let k = there.into_iter().find(|k| k.name.to_lowercase() == name);
            (k.map_or(Is::Word, |k| Is::Column(k.id)), from + n)
        }
    })
}

/// The parts of a formula, whatever is missing.
fn parts(text: &str, l: Language, known: &[Known], cells: bool) -> Vec<Part> {
    let far = |rest: &str| far_at(rest, known);
    let mut out = vec![];
    let mut at = text.find('=').filter(|i| text[..*i].trim().is_empty()).map_or(0, |i| i + 1);
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let from = at;
        // Up to the closing sign, which stands twice where it is meant itself.
        let closed = |sign: char| {
            let mut i = c.len_utf8();
            while let Some(n) = rest[i..].find(sign) {
                i += n + 1;
                if !rest[i..].starts_with(sign) {
                    return Some(i);
                }
                i += 1;
            }
            None
        };
        let (is, long) = match c {
            c if c.is_whitespace() => {
                at += c.len_utf8();
                continue;
            }
            '"' => (Is::Text, closed('"').unwrap_or(rest.len())),
            '[' if far(rest).is_some() => far(rest).unwrap_or((Is::Word, 1)),
            '[' => match closed(']') {
                None => (Is::Word, rest.len()),
                Some(n) => {
                    let name = rest[1..n - 1].replace("]]", "]").to_lowercase();
                    let k = known.iter().find(|k| k.near && !k.deleted && k.name.to_lowercase() == name);
                    (k.map_or(Is::Word, |k| Is::Column(k.id)), n)
                }
            },
            '0'..='9' => {
                let end = |c: char| !(c.is_ascii_digit() || c == '.' || c == ',' && l == Language::Hu);
                (Is::Number, rest.find(end).unwrap_or(rest.len()))
            }
            '(' => (Is::Open, 1),
            ')' => (Is::Close, 1),
            ';' => (Is::Next, 1),
            ',' if l == Language::En => (Is::Next, 1),
            c if cells && (c == '$' || in_word(c)) && At::read(rest).is_some() => {
                let (a, n) = At::read(rest).unwrap_or_default();
                let to = rest[n..].strip_prefix(':').and_then(At::read);
                let (b, m) = to.map_or((a, 0), |(b, m)| (b, m + 1));
                let (left, right) = (a.column.min(b.column), a.column.max(b.column));
                (Is::Cells([left, a.row.min(b.row), right, a.row.max(b.row)]), n + m)
            }
            c if in_word(c) && far(rest).is_some() => far(rest).unwrap_or((Is::Word, 1)),
            c if in_word(c) => {
                let word = rest.find(|c: char| !in_word(c) && c != '.').unwrap_or(rest.len());
                if rest[word..].trim_start().starts_with('(') {
                    (Is::Function(by_name(l, &rest[..word]).map(|f| f.id)), word)
                } else {
                    let of = |k: &Known| Some((begins(rest, &k.name)?, k.id));
                    let name =
                        known.iter().filter(|k| k.near && !k.deleted).filter_map(of).max_by_key(|f| f.0);
                    name.map_or((Is::Word, word), |(n, id)| (Is::Column(id), n))
                }
            }
            c => (Is::Sign, c.len_utf8()),
        };
        at += long;
        out.push(Part { is, from, to: at });
    }
    out
}

fn fits(t: Takes, k: Kind) -> bool {
    let ordered = matches!(k, Kind::Date | Kind::Moment);
    match t {
        Takes::Number | Takes::Numbers | Takes::NumberColumn => k == Kind::Number,
        Takes::Ordered => k == Kind::Number || ordered,
        Takes::Day => ordered,
        Takes::Text => matches!(k, Kind::Text | Kind::Choice),
        Takes::Truth => k == Kind::Truth,
        Takes::Column => false,
        Takes::Any | Takes::Many => true,
    }
}

/// Which parameter the `n`th argument is, where the last ones repeat.
fn parameter(f: &Function, n: usize) -> Option<usize> {
    let all = f.params.len();
    if n < all { Some(n) } else { (f.repeat > 0).then(|| all - f.repeat + (n - all) % f.repeat) }
}

/// Help for `text` with the caret after so many letters, as the window counts
/// them (UTF-16); `column` is the one it will be the formula of.
pub fn help(
    text: &str,
    caret: usize,
    l: Language,
    column: Option<Id>,
    known: &[Known],
    cells: bool,
) -> Value {
    let mut units = 0;
    let caret = text
        .char_indices()
        .find(|(_, c)| {
            let here = units >= caret;
            units += c.len_utf16();
            here
        })
        .map_or(text.len(), |(i, _)| i);
    let at = |n: usize| text[..n].encode_utf16().count();
    let parts = parts(text, l, known, cells);

    // The same column has the same colour wherever it stands.
    let mut seen: Vec<Id> = vec![];
    let mut areas: Vec<[u32; 4]> = vec![];
    let marks: Vec<Value> = parts
        .iter()
        .filter_map(|p| {
            let mut of = Value::Null;
            let (what, color) = match p.is {
                Is::Column(id) => {
                    of = json!(id);
                    let n = seen.iter().position(|s| *s == id).unwrap_or_else(|| {
                        seen.push(id);
                        seen.len() - 1
                    });
                    ("column", json!(n))
                }
                Is::Cells(a) => {
                    of = json!(a);
                    let n = areas.iter().position(|s| *s == a).unwrap_or_else(|| {
                        areas.push(a);
                        areas.len() - 1
                    });
                    ("cells", json!(n))
                }
                Is::Function(Some(_)) => ("function", Value::Null),
                Is::Text => ("text", Value::Null),
                Is::Number => ("number", Value::Null),
                // What is still being typed is not wrong yet.
                Is::Function(None) | Is::Word if !(p.from < caret && caret <= p.to) => {
                    ("unknown", Value::Null)
                }
                _ => return None,
            };
            Some(json!({"at": at(p.from), "length": at(p.to) - at(p.from), "is": what, "color": color, "id": of}))
        })
        .collect();

    // The brackets open before the caret, and how many arguments came.
    let mut open: Vec<(Option<&'static Function>, usize)> = vec![];
    let mut before = None;
    for p in parts.iter().take_while(|p| p.from < caret) {
        match p.is {
            Is::Open => open.push(match before {
                Some(Is::Function(Some(id))) => (super::functions::by_id(id), 0),
                _ => (None, 0),
            }),
            Is::Close if p.to <= caret => drop(open.pop()),
            Is::Next => open.iter_mut().rev().take(1).for_each(|o| o.1 += 1),
            _ => {}
        }
        before = Some(p.is);
    }
    let call = open.iter().rev().find_map(|(f, n)| Some(((*f)?, *n)));
    let takes = call.and_then(|(f, n)| Some(f.params[parameter(f, n)?].takes));
    // Where all rows of a column may stand, and where only they may.
    let only_whole = takes.is_some_and(Takes::is_column);
    let whole_too =
        only_whole || takes.is_some_and(Takes::whole_too) || call.is_some_and(|c| c.0.rows.is_some());

    // The word at the caret; or nothing, where a value could begin.
    let here = parts.iter().find(|p| p.from < caret && caret <= p.to);
    let word = match here.map(|p| p.is) {
        Some(Is::Word | Is::Column(_) | Is::Cells(_) | Is::Function(_)) => here.map(|p| (p.from, p.to)),
        Some(Is::Open | Is::Next | Is::Sign) => Some((caret, caret)),
        Some(_) => None,
        None => match before {
            None | Some(Is::Open | Is::Next | Is::Sign) => Some((caret, caret)),
            _ => None,
        },
    };
    let begun = caret > 0 && !text[..caret].trim().is_empty();
    let (mut offers, mut choose) = (vec![], false);
    if let Some((from, to)) = word.filter(|_| begun) {
        let typed = plain(text[from..caret].trim_start_matches('['));
        let not: Vec<Id> =
            column.map(|c| needing(c, known).into_iter().chain([c]).collect()).unwrap_or_default();
        // 0: it begins so, 1: a word in it does, 2: it is in it.
        let rank = |name: &str| {
            let name = plain(name);
            let word = || name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(&typed));
            if name.starts_with(&typed) {
                Some(0)
            } else if word() {
                Some(1)
            } else {
                (typed.chars().count() > 1 && name.contains(&typed)).then_some(2)
            }
        };
        let mut all: Vec<((u8, bool, u8), Value)> = vec![];
        let whole = known.iter().any(|k| k.near && !k.deleted && plain(&k.name) == typed);
        let usable = |k: &&Known| !k.deleted && !not.contains(&k.id);
        for k in known.iter().filter(usable).filter(|_| whole_too) {
            let insert = write(&Node::new(What::All(k.id)), Dialect::Of(l), known);
            // By the column's name alone it is found too.
            let by = rank(&insert).or_else(|| rank(&k.name).map(|r| r + 1));
            let Some(r) = by.filter(|_| plain(&insert) != typed) else { continue };
            let fit = takes.is_none_or(|t| t == Takes::Column || fits(t, k.kind));
            all.push((
                (r, !fit || k.near, u8::from(!only_whole)),
                json!({"is": "column", "name": insert, "kind": k.kind, "insert": insert, "back": 0}),
            ));
        }
        for k in known.iter().filter(|k| k.near && !only_whole).filter(usable) {
            let Some(r) = rank(&k.name).filter(|_| plain(&k.name) != typed) else { continue };
            let fit = takes.is_none_or(|t| fits(t, k.kind));
            let insert = write(&Node::new(What::Column(k.id)), Dialect::Of(l), known);
            all.push((
                (r, !fit, 0),
                json!({
                    "is": "column", "name": k.name, "kind": k.kind, "insert": insert, "back": 0,
                }),
            ));
        }
        // Nothing typed yet: all the functions would only be in the way.
        if !typed.is_empty() && !text[from..caret].starts_with('[') {
            let bracket = text[to..].trim_start().starts_with('(');
            for f in functions() {
                let (own, english) = (f.name.of(l), f.name.of(Language::En));
                let Some((r, other)) = rank(own).map(|r| (r, 1)).or_else(|| rank(english).map(|r| (r, 2)))
                else {
                    continue;
                };
                let (insert, back) = match (bracket, f.params.is_empty()) {
                    (true, _) => (own.to_string(), 0),
                    (false, none) => (format!("{own}()"), usize::from(!none)),
                };
                let names: Vec<&str> = f.params.iter().map(|p| p.name.of(l)).collect();
                all.push((
                    (r, false, other),
                    json!({
                        "is": "function", "name": own, "id": f.id, "insert": insert, "back": back,
                        "text": f.text.of(l), "params": names,
                    }),
                ));
            }
        }
        all.sort_by_key(|a| a.0);
        choose = !typed.is_empty() && !whole;
        offers = all.into_iter().take(OFFERS).map(|a| a.1).collect();
    }
    let place = word.map(|(from, to)| json!({"at": at(from), "length": at(to) - at(from)}));
    let call = call.map(|(f, n)| {
        let now = parameter(f, n);
        json!({
            "id": f.id,
            "name": f.name.of(l),
            "params": f.params.iter().map(|p| p.name.of(l)).collect::<Vec<_>>(),
            "repeat": f.repeat > 0,
            "now": now,
            "takes": now.map(|n| words::takes(f.params[n].takes).of(l)),
        })
    });
    json!({"marks": marks, "word": place, "offers": offers, "choose": choose, "call": call})
}

/// How many letters have to be changed, put in, left out or exchanged with
/// the next to make one of the other.
fn apart(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows: Vec<Vec<usize>> = vec![(0..=b.len()).collect()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let same = usize::from(a[i - 1] != b[j - 1]);
            let mut n = (rows[i - 1][j] + 1).min(row[j - 1] + 1).min(rows[i - 1][j - 1] + same);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                n = n.min(rows[i - 2][j - 2] + 1);
            }
            row.push(n);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

/// The one of `all` that was likely meant.
fn nearest<'a>(name: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let name = plain(name);
    let long = name.chars().count();
    let most = if long < 3 { 0 } else { (long / 3).clamp(1, 3) };
    let with = all.map(|a| (apart(&name, &plain(a)), a)).filter(|(n, _)| *n <= most);
    with.min_by_key(|(n, _)| *n).map(|(_, a)| a)
}

/// A function's name like this one.
pub fn function_like(name: &str, l: Language) -> Option<&'static str> {
    let own = nearest(name, functions().map(|f| f.name.of(l)));
    own.or_else(|| {
        let e = nearest(name, functions().map(|f| f.name.of(Language::En)))?;
        Some(by_name(Language::En, e)?.name.of(l))
    })
}

/// A column's name like this one.
pub fn column_like(name: &str, known: &[Known]) -> Option<String> {
    nearest(name, known.iter().filter(|k| k.near && !k.deleted).map(|k| &k.name[..])).map(String::from)
}
