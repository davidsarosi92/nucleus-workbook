// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A formula read from a text, and written as one: in a user's language, or as
//! it is stored, in none.
//!
//! What binds stronger, as in Excel: the sign, `%`, `^`, `*` and `/`, `+` and
//! `-`, `&`, the comparisons.

use super::Known;
use super::functions::{Function, by_id, by_name};
use super::number::Number;
use super::value::truth;
use crate::Id;
use crate::fault::Fault;
use crate::typed::Language;

/// The longest formula, in characters: as in Excel.
const LONGEST: usize = 8192;
/// How many parts may stand in one another. A formula may come from a file,
/// and a file from anywhere.
const DEEPEST: usize = 200;

/// In which words a formula is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// A user's.
    Of(Language),
    /// No language's: functions and columns by their lasting names.
    Stored,
}

/// Between two values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Equal,
    Not,
    Less,
    More,
    AtMost,
    AtLeast,
    Join,
    Plus,
    Minus,
    Times,
    Over,
    Power,
}

/// Those of two signs first.
const OPS: [(&str, Op, u8); 12] = [
    ("<>", Op::Not, 0),
    ("<=", Op::AtMost, 0),
    (">=", Op::AtLeast, 0),
    ("=", Op::Equal, 0),
    ("<", Op::Less, 0),
    (">", Op::More, 0),
    ("&", Op::Join, 1),
    ("+", Op::Plus, 2),
    ("-", Op::Minus, 2),
    ("*", Op::Times, 3),
    ("/", Op::Over, 3),
    ("^", Op::Power, 4),
];

/// What a part of a formula is.
#[derive(Clone, Debug)]
pub enum What {
    Number(Number),
    Text(String),
    Truth(bool),
    /// Its value in the row.
    Column(Id),
    /// All its values.
    All(Id),
    /// One of a calculation sheet's: `B3`.
    Cell(At),
    /// Those between two: `B3:C9`.
    Range(At, At),
    Call(&'static Function, Vec<Node>),
    Negative(Box<Node>),
    PerCent(Box<Node>),
    Within(Box<Node>),
    Two(Op, Box<Node>, Box<Node>),
}

/// Where a cell is on a calculation sheet, by numbers from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct At {
    /// The column, and whether it stays when the formula is repeated: `$B`.
    pub column: u32,
    pub column_stays: bool,
    /// The row, and the same.
    pub row: u32,
    pub row_stays: bool,
    /// It is there no more.
    pub gone: bool,
}

/// The last column and row there can be, as in Excel.
const LAST: (u32, u32) = (16_383, 1_048_575);

impl At {
    /// As it is written: `$B3`, or stored.
    fn text(&self, d: Dialect) -> String {
        let stays = |is: bool| if is { "$" } else { "" };
        match (d, self.gone) {
            (Dialect::Stored, true) => return "@!".into(),
            (_, true) => return "?".into(),
            (Dialect::Stored, _) => {
                return format!(
                    "@{}{}.{}{}",
                    stays(self.column_stays),
                    self.column,
                    stays(self.row_stays),
                    self.row
                );
            }
            _ => {}
        }
        format!(
            "{}{}{}{}",
            stays(self.column_stays),
            letters(self.column),
            stays(self.row_stays),
            self.row + 1
        )
    }

    /// The one that stands here, and how long it is.
    pub fn read(text: &str) -> Option<(Self, usize)> {
        let all = text.as_bytes();
        let mut i = 0;
        let stays = |i: &mut usize| {
            let is = all.get(*i) == Some(&b'$');
            *i += usize::from(is);
            is
        };
        let column_stays = stays(&mut i);
        let (from, mut column) = (i, 0_u32);
        while let Some(c) = all.get(i).filter(|c| c.is_ascii_alphabetic() && i < from + 3) {
            column = column * 26 + u32::from(c.to_ascii_uppercase() - b'A') + 1;
            i += 1;
        }
        let row_stays = stays(&mut i);
        let n = all[i..].iter().take(8).take_while(|c| c.is_ascii_digit()).count();
        let row: u32 = text[i..i + n].parse().ok()?;
        let end = i + n;
        if column == 0
            || row == 0
            || column > LAST.0 + 1
            || row > LAST.1 + 1
            || text[end..].starts_with(in_word)
        {
            return None;
        }
        Some((Self { column: column - 1, column_stays, row: row - 1, row_stays, gone: false }, end))
    }
}

/// A column's letters: `A`, `Z`, `AA`.
pub fn letters(column: u32) -> String {
    let (mut n, mut out) = (column + 1, vec![]);
    while n > 0 {
        out.push(char::from(b'A' + ((n - 1) % 26) as u8));
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

/// A part of a formula, and where it stood in the text it was read from.
#[derive(Clone, Debug)]
pub struct Node {
    /// What it is.
    pub what: What,
    /// Its first byte there.
    pub from: usize,
    /// The byte after its last.
    pub to: usize,
    deep: usize,
    /// It is the same in every row.
    pub still: bool,
}

impl Node {
    /// Of no text.
    pub fn new(what: What) -> Self {
        let deep = 1 + match &what {
            What::Call(_, a) => a.iter().map(|n| n.deep).max().unwrap_or(0),
            What::Negative(n) | What::PerCent(n) | What::Within(n) => n.deep,
            What::Two(_, a, b) => a.deep.max(b.deep),
            _ => 0,
        };
        let still = match &what {
            What::Column(_) | What::Cell(_) | What::Range(..) => false,
            What::Call(_, a) => a.iter().all(|n| n.still),
            What::Negative(n) | What::PerCent(n) | What::Within(n) => n.still,
            What::Two(_, a, b) => a.still && b.still,
            _ => true,
        };
        Self { what, from: 0, to: 0, deep, still }
    }

    /// Itself and every part of it.
    pub fn each(&self, f: &mut impl FnMut(&Self)) {
        f(self);
        match &self.what {
            What::Call(_, a) => a.iter().for_each(|n| n.each(f)),
            What::Negative(n) | What::PerCent(n) | What::Within(n) => n.each(f),
            What::Two(_, a, b) => {
                a.each(f);
                b.each(f);
            }
            _ => (),
        }
    }
}

/// Why a formula cannot be: with the place in it, counted as the window counts
/// letters (UTF-16).
pub fn fault(text: &str, from: usize, to: usize, code: &'static str, words: String) -> Fault {
    let at = |n: usize| text.get(..n).map_or(0, |t| t.encode_utf16().count());
    Fault::new(code, words).with("at", at(from)).with("length", at(to).saturating_sub(at(from)))
}

/// Reads a formula, with its `=` or without.
pub fn read(text: &str, d: Dialect, known: &[Known]) -> Result<Node, Fault> {
    let mut r = Reader { text, at: 0, d, known, deep: 0 };
    if text.chars().count() > LONGEST {
        return Err(r.fault(0, text.len(), "formula_long", "the formula is too long"));
    }
    r.spaces();
    if d != Dialect::Stored {
        r.take("=");
    }
    let n = r.level(0)?;
    r.spaces();
    if r.at < text.len() { Err(r.unexpected()) } else { Ok(n) }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    d: Dialect,
    known: &'a [Known],
    deep: usize,
}

/// Part of a word.
pub(super) fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn spaces(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
    }

    fn take(&mut self, what: &str) -> bool {
        let is = self.rest().starts_with(what);
        if is {
            self.at += what.len();
        }
        is
    }

    fn fault(&self, from: usize, to: usize, code: &'static str, words: &str) -> Fault {
        fault(self.text, from, to, code, words.into())
    }

    /// What stands here cannot.
    fn unexpected(&self) -> Fault {
        let Some(c) = self.rest().chars().next() else {
            return self.fault(self.at, self.at, "formula_ends", "the formula ends too early");
        };
        let to = self.at + c.len_utf8();
        if c == ',' && self.d == Dialect::Of(Language::Hu) {
            return self.fault(self.at, to, "semicolon", "`;` stands between two arguments");
        }
        self.fault(self.at, to, "unexpected", &format!("`{c}` cannot stand here")).with("sign", c.to_string())
    }

    fn node(&self, what: What, from: usize) -> Result<Node, Fault> {
        let n = Node { from, to: self.at, ..Node::new(what) };
        if n.deep > DEEPEST { Err(self.too_deep()) } else { Ok(n) }
    }

    fn too_deep(&self) -> Fault {
        self.fault(0, self.text.len(), "formula_deep", "too many parts stand in one another")
    }

    /// Parts joined by signs that bind so strongly or stronger.
    fn level(&mut self, least: u8) -> Result<Node, Fault> {
        let mut left = self.signed()?;
        loop {
            self.spaces();
            if self.take("%") {
                left = self.node(What::PerCent(Box::new(left.clone())), left.from)?;
                continue;
            }
            let rest = self.rest();
            let Some((sign, op, strong)) = OPS.iter().find(|o| rest.starts_with(o.0)) else { break };
            if *strong < least {
                break;
            }
            self.at += sign.len();
            let right = self.level(strong + 1)?;
            let from = left.from;
            left = self.node(What::Two(*op, Box::new(left), Box::new(right)), from)?;
        }
        Ok(left)
    }

    fn signed(&mut self) -> Result<Node, Fault> {
        self.deep += 1;
        if self.deep > DEEPEST {
            return Err(self.too_deep());
        }
        self.spaces();
        let from = self.at;
        let is = if self.take("-") {
            let mut n = self.signed()?;
            // `-5%` is the sign of the whole, as of `5%`.
            self.spaces();
            while self.take("%") {
                n = self.node(What::PerCent(Box::new(n.clone())), n.from)?;
                self.spaces();
            }
            self.node(What::Negative(Box::new(n)), from)
        } else if self.take("+") {
            self.signed()
        } else {
            self.atom()
        };
        self.deep -= 1;
        is
    }

    fn atom(&mut self) -> Result<Node, Fault> {
        let from = self.at;
        let Some(c) = self.rest().chars().next() else { return Err(self.unexpected()) };
        match c {
            '(' => {
                self.at += 1;
                let n = self.level(0)?;
                self.spaces();
                if !self.take(")") {
                    return Err(if self.rest().is_empty() { self.open(from) } else { self.unexpected() });
                }
                self.node(What::Within(Box::new(n)), from)
            }
            '"' => {
                let mut out = String::new();
                self.at += 1;
                loop {
                    let Some(end) = self.rest().find('"') else {
                        let all = self.text.len();
                        return Err(self.fault(from, all, "open_text", "a text is not closed"));
                    };
                    out.push_str(&self.text[self.at..self.at + end]);
                    self.at += end + 1;
                    if !self.take("\"") {
                        break;
                    }
                    out.push('"');
                }
                if out.contains('\0') {
                    return Err(self.fault(from, self.at, "unexpected", "a zero byte in a text"));
                }
                self.node(What::Text(out), from)
            }
            '[' if self.d != Dialect::Stored => {
                let name = self.bracketed(from)?;
                if self.rest().starts_with('[') {
                    return self.all(from, name.trim());
                }
                self.column(from, name.trim())
            }
            '{' if self.d == Dialect::Stored => {
                let end = self.rest().find('}').ok_or_else(|| self.unexpected())?;
                let id = self.text[from + 1..from + end].parse::<Id>();
                self.at += end + 1;
                let id = id.map_err(|e| self.fault(from, self.at, "unexpected", &e))?;
                let what = if self.take("[]") { What::All(id) } else { What::Column(id) };
                self.node(what, from)
            }
            c if c.is_ascii_digit() || matches!(c, '.' | ',') => self.number(from),
            c if in_word(c) => self.word(from),
            '$' => match self.cell(from)? {
                Some(n) => Ok(n),
                None => Err(self.unexpected()),
            },
            '@' if self.d == Dialect::Stored => {
                let a = self.token();
                let ranged = self.rest().starts_with(":@");
                self.at += usize::from(ranged);
                let b = if ranged { self.token() } else { a };
                let gone = |a: &At| a.gone;
                self.node(
                    if !ranged || gone(&a) || gone(&b) {
                        What::Cell(At { gone: gone(&a) || gone(&b), ..a })
                    } else {
                        What::Range(a, b)
                    },
                    from,
                )
            }
            _ => Err(self.unexpected()),
        }
    }

    /// `@$1.2`, as a cell is stored: by numbers; anything else is gone.
    fn token(&mut self) -> At {
        self.at += 1;
        let rest = self.rest();
        let end = |c: char| !c.is_ascii_hexdigit() && !matches!(c, '$' | '.' | '!');
        let t = rest[..rest.find(end).unwrap_or(rest.len())].to_string();
        self.at += t.len();
        let (c, r) = t.split_once('.').unwrap_or_default();
        let of = |t: &str| t.trim_start_matches('$').parse::<u32>().ok();
        let is = of(c).zip(of(r)).filter(|(c, r)| *c <= LAST.0 && *r <= LAST.1);
        let (column, row) = is.unwrap_or_default();
        At {
            column,
            column_stays: c.starts_with('$'),
            row,
            row_stays: r.starts_with('$'),
            gone: is.is_none(),
        }
    }

    /// `B3`, `$B$3:C9`, if that stands here.
    fn cell(&mut self, from: usize) -> Result<Option<Node>, Fault> {
        let Some((one, len)) = At::read(self.rest()) else { return Ok(None) };
        self.at += len;
        let Some((other, more)) = self.rest().strip_prefix(':').and_then(At::read) else {
            return self.node(What::Cell(one), from).map(Some);
        };
        self.at += more + 1;
        // From the upper left to the lower right, however it was written.
        let (mut a, mut b) = (one, other);
        if a.column > b.column {
            std::mem::swap(&mut a.column, &mut b.column);
            std::mem::swap(&mut a.column_stays, &mut b.column_stays);
        }
        if a.row > b.row {
            std::mem::swap(&mut a.row, &mut b.row);
            std::mem::swap(&mut a.row_stays, &mut b.row_stays);
        }
        self.node(What::Range(a, b), from).map(Some)
    }

    /// A name in brackets, where one opens; `]]` in it is one `]`.
    fn bracketed(&mut self, from: usize) -> Result<String, Fault> {
        let mut name = String::new();
        self.at += 1;
        loop {
            let Some(end) = self.rest().find(']') else {
                let all = self.text.len();
                return Err(self.fault(from, all, "open_name", "a name is not closed"));
            };
            name.push_str(&self.text[self.at..self.at + end]);
            self.at += end + 1;
            if !self.take("]") {
                return Ok(name);
            }
            name.push(']');
        }
    }

    /// `Orders[Total]`: after the sheet's name, where the column's begins.
    fn all(&mut self, from: usize, sheet: &str) -> Result<Node, Fault> {
        let small = sheet.to_lowercase();
        let there: Vec<&Known> =
            self.known.iter().filter(|k| !k.deleted && k.sheet.to_lowercase() == small).collect();
        if there.is_empty() {
            return Err(self.elsewhere(from).with("name", sheet));
        }
        let at = self.at;
        let name = self.bracketed(at)?;
        let name = name.trim().to_lowercase();
        let Some(k) = there.iter().find(|k| k.name.to_lowercase() == name) else {
            let what = self.text[at + 1..self.at - 1].to_string();
            let f = self.fault(at, self.at, "no_such_name", &format!("no column `{what}` in `{sheet}`"));
            return Err(f.with("name", what));
        };
        let id = k.id;
        self.node(What::All(id), from)
    }

    fn open(&self, from: usize) -> Fault {
        self.fault(from, from + 1, "open_bracket", "a bracket is not closed")
    }

    fn number(&mut self, from: usize) -> Result<Node, Fault> {
        let digits = |t: &str| t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        self.at += digits(self.rest());
        let whole = self.text[from..self.at].to_string();
        // Also in Hungarian a point can be nothing else: the numeric keypad's.
        let comma = self.d == Dialect::Of(Language::Hu);
        let mut part = String::new();
        let point = self.rest().starts_with('.') || comma && self.rest().starts_with(',');
        let n = self.rest().get(1..).map_or(0, digits);
        if point && n > 0 {
            part = self.rest()[1..=n].to_string();
            self.at += n + 1;
        }
        if whole.is_empty() && part.is_empty() {
            return Err(self.unexpected());
        }
        let is = Number::read(&format!("0{whole}{}{part}", if n > 0 && point { "." } else { "" }));
        let is =
            is.ok_or_else(|| self.fault(from, self.at, "number_long", "a number has too many digits"))?;
        self.node(What::Number(is), from)
    }

    /// A function, a truth, or a column by its bare name.
    fn word(&mut self, from: usize) -> Result<Node, Fault> {
        if self.d != Dialect::Stored
            && let Some((len, sheet)) = sheet_at(self.rest(), self.known)
        {
            self.at += len;
            return self.all(from, &sheet);
        }
        let end = |t: &str| t.find(|c: char| !in_word(c) && c != '.').unwrap_or(t.len());
        let word = self.rest()[..end(self.rest())].to_string();
        let after = &self.text[from + word.len()..];
        if after.trim_start().starts_with('(') {
            return self.call(from, &word);
        }
        let is_truth = match self.d {
            Dialect::Stored => ["true", "false"].iter().position(|w| *w == word),
            Dialect::Of(l) => truth_word(l, &word),
        };
        if let Some(i) = is_truth {
            self.at += word.len();
            return self.node(What::Truth(i == 0), from);
        }
        if self.d == Dialect::Stored {
            return Err(self.fault(from, from + word.len(), "unexpected", "no such word"));
        }
        // The longest name that stands here.
        let found = self.known.iter().filter(|k| k.near && !k.deleted).filter_map(|k| {
            let len = begins(self.rest(), &k.name)?;
            Some((len, k.id))
        });
        if let Some((len, id)) = found.max_by_key(|f| f.0) {
            self.at += len;
            if self.rest().starts_with('[') {
                return Err(self.elsewhere(from));
            }
            return self.node(What::Column(id), from);
        }
        if let Some(n) = self.cell(from)? {
            return Ok(n);
        }
        let to = from + word.trim_end_matches('.').len();
        self.at = to;
        if self.rest().starts_with(['[', '!']) {
            return Err(self.elsewhere(from));
        }
        let what = &self.text[from..to];
        Err(self.fault(from, to, "no_such_name", &format!("no column `{what}`")).with("name", what))
    }

    /// `Quantity[Bolt M8]`, or a sheet there is not.
    fn elsewhere(&self, from: usize) -> Fault {
        self.fault(from, self.at, "elsewhere", "no such sheet; one row of a column is found by `XLOOKUP`")
    }

    fn column(&mut self, from: usize, name: &str) -> Result<Node, Fault> {
        let small = name.to_lowercase();
        let is = self.known.iter().find(|k| k.near && !k.deleted && k.name.to_lowercase() == small);
        let Some(is) = is else {
            let f = self.fault(from, self.at, "no_such_name", &format!("no column `{name}`"));
            return Err(f.with("name", name));
        };
        if self.rest().starts_with('[') {
            return Err(self.elsewhere(from));
        }
        self.node(What::Column(is.id), from)
    }

    fn call(&mut self, from: usize, name: &str) -> Result<Node, Fault> {
        let f = match self.d {
            Dialect::Stored => by_id(name),
            Dialect::Of(l) => by_name(l, name),
        };
        self.at += name.len();
        let Some(f) = f else {
            let f = self.fault(from, self.at, "no_such_function", &format!("no function `{name}`"));
            return Err(f.with("name", name));
        };
        self.spaces();
        let open = self.at;
        self.take("(");
        let mut all = vec![];
        self.spaces();
        if !self.take(")") {
            loop {
                all.push(self.level(0)?);
                self.spaces();
                if self.take(")") {
                    break;
                }
                let next = self.take(";") || self.d != Dialect::Of(Language::Hu) && self.take(",");
                if !next {
                    return Err(if self.rest().is_empty() { self.open(open) } else { self.unexpected() });
                }
            }
        }
        if !f.takes(all.len()) {
            let words = format!("`{}` does not take {} arguments", f.id, all.len());
            let least = f.params.iter().filter(|p| !p.optional).count();
            let wrong = self.fault(from, self.at, "arguments", &words);
            return Err(wrong.with("function", f.id).with("few", all.len() < least));
        }
        self.node(What::Call(f, all), from)
    }
}

/// The sheet whose name stands here with a column's in brackets after it, and
/// how long it is.
pub(super) fn sheet_at(text: &str, known: &[Known]) -> Option<(usize, String)> {
    let of = |k: &Known| {
        let len = begins(text, &k.sheet).filter(|n| text[*n..].starts_with('['))?;
        Some((len, k.sheet.clone()))
    };
    known.iter().filter(|k| !k.deleted).find_map(of)
}

/// 0 for true, 1 for false: in the language or in English.
fn truth_word(l: Language, word: &str) -> Option<usize> {
    let word = word.to_uppercase();
    [true, false].iter().position(|t| truth(l, *t) == word || truth(Language::En, *t) == word)
}

/// How much of `text` is `name`, whatever the capitals, if it begins with it
/// and a word ends there.
pub(super) fn begins(text: &str, name: &str) -> Option<usize> {
    let mut name = name.chars().flat_map(char::to_lowercase);
    let mut left = name.next()?;
    let mut all = text.char_indices();
    loop {
        let (at, c) = all.next()?;
        let mut done = false;
        for c in c.to_lowercase() {
            if done || c != left {
                return None;
            }
            match name.next() {
                Some(n) => left = n,
                None => done = true,
            }
        }
        if done {
            let end = at + c.len_utf8();
            return (!text[end..].starts_with(in_word)).then_some(end);
        }
    }
}

/// Whether a column's name can stand without brackets.
fn is_simple(name: &str) -> bool {
    let first = name.split(' ').next().unwrap_or(name);
    name.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && name.chars().all(|c| in_word(c) || c == ' ')
        && !name.contains("  ")
        && !name.ends_with(' ')
        // Read as a cell where such a column is not.
        && At::read(first).is_none()
        // Read as a truth otherwise.
        && truth_word(Language::Hu, first).is_none()
}

/// Writes a formula, without its `=`.
pub fn write(n: &Node, d: Dialect, known: &[Known]) -> String {
    let mut out = String::new();
    put(&mut out, n, d, known);
    out
}

fn put(out: &mut String, n: &Node, d: Dialect, known: &[Known]) {
    match &n.what {
        What::Number(n) => {
            let t = n.text();
            out.push_str(&if d == Dialect::Of(Language::Hu) { t.replace('.', ",") } else { t });
        }
        What::Text(t) => {
            out.push('"');
            out.push_str(&t.replace('"', "\"\""));
            out.push('"');
        }
        What::Truth(b) => match d {
            Dialect::Of(l) => out.push_str(truth(l, *b)),
            Dialect::Stored => out.push_str(if *b { "true" } else { "false" }),
        },
        What::Column(id) => {
            let name = known.iter().find(|k| k.id == *id).map(|k| &k.name[..]);
            match (d, name) {
                (Dialect::Stored, _) => out.push_str(&format!("{{{}}}", id.plain())),
                (_, Some(name)) if is_simple(name) => out.push_str(name),
                (_, name) => {
                    out.push_str(&format!("[{}]", name.unwrap_or("?").replace(']', "]]")));
                }
            }
        }
        What::All(id) => {
            if d == Dialect::Stored {
                out.push_str(&format!("{{{}}}[]", id.plain()));
                return;
            }
            let k = known.iter().find(|k| k.id == *id);
            let (sheet, name) = k.map_or(("?", "?"), |k| (&k.sheet[..], &k.name[..]));
            let within = |t: &str| format!("[{}]", t.replace(']', "]]"));
            out.push_str(&if is_simple(sheet) { sheet.into() } else { within(sheet) });
            out.push_str(&within(name));
        }
        What::Cell(at) => out.push_str(&at.text(d)),
        What::Range(a, b) => out.push_str(&format!("{}:{}", a.text(d), b.text(d))),
        What::Call(f, all) => {
            out.push_str(match d {
                Dialect::Of(l) => f.name.of(l),
                Dialect::Stored => f.id,
            });
            out.push('(');
            for (i, a) in all.iter().enumerate() {
                if i > 0 {
                    out.push_str(match d {
                        Dialect::Of(Language::Hu) => "; ",
                        Dialect::Of(Language::En) => ", ",
                        Dialect::Stored => ",",
                    });
                }
                put(out, a, d, known);
            }
            out.push(')');
        }
        What::Negative(n) => {
            out.push('-');
            put(out, n, d, known);
        }
        What::PerCent(n) => {
            put(out, n, d, known);
            out.push('%');
        }
        What::Within(n) => {
            out.push('(');
            put(out, n, d, known);
            out.push(')');
        }
        What::Two(op, a, b) => {
            put(out, a, d, known);
            let sign = OPS.iter().find(|o| o.1 == *op).map_or("", |o| o.0);
            // `^` stands close, as people write it.
            if d == Dialect::Stored || *op == Op::Power {
                out.push_str(sign);
            } else {
                out.push_str(&format!(" {sign} "));
            }
            put(out, b, d, known);
        }
    }
}
