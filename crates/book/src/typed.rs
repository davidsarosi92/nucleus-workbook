// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Values as people write and read them, in their language: `1 234,5` and
//! `2026. 12. 30.`, or `1,234.5` and `2026-12-30`; and cells as they go
//! through the clipboard.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::fault::Fault;
use crate::kind::Kind;

/// How values are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Hungarian.
    Hu,
    /// English.
    En,
}

/// What stands beside a number and is not part of it.
const UNITS: [&str; 8] = ["Ft", "HUF", "€", "EUR", "$", "USD", "£", "GBP"];

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

impl Language {
    /// What was typed for a cell of this kind, in the one form of its value.
    pub fn read(self, kind: Kind, typed: &str) -> Result<String, Fault> {
        let t = typed.trim_matches(|c: char| is_space(c) || c == '\t');
        if kind == Kind::Free {
            return self.free(typed);
        }
        let is = match kind {
            // As it is, spaces too.
            Kind::Text => Some(typed.to_string()),
            Kind::Choice | Kind::Free => Some(t.to_string()),
            Kind::Number => self.number(t),
            Kind::Date => self.date(t),
            Kind::Moment => self.moment(t),
            Kind::Truth => match &t.to_lowercase()[..] {
                "true" | "yes" | "igen" | "igaz" => Some("true".into()),
                "false" | "no" | "nem" | "hamis" => Some("false".into()),
                _ => None,
            },
        };
        // What is none of its kind is refused with the code for that.
        kind.check(is.as_deref().unwrap_or("?")).map_err(|f| f.with("typed", typed))
    }

    /// What a free cell holds: what it looks like, or a text. After a `'`
    /// that is always a text.
    fn free(self, typed: &str) -> Result<String, Fault> {
        let of = |kind, v: &str| Ok(crate::free::joined(kind, v));
        if let Some(t) = typed.strip_prefix('\'') {
            return of(Kind::Text, &Kind::Text.check(t)?);
        }
        for t in [true, false] {
            let t_is = [Self::Hu, Self::En].map(|l| crate::formula::truth_word(l, t));
            if t_is.contains(&typed.trim().to_uppercase().as_str()) {
                return of(Kind::Truth, if t { "true" } else { "false" });
            }
        }
        match self.guess([typed].into_iter()) {
            Kind::Truth | Kind::Text => of(Kind::Text, &Kind::Text.check(typed)?),
            kind => of(kind, &self.read(kind, typed)?),
        }
    }

    fn number(self, t: &str) -> Option<String> {
        let (minus, mut t) = match t.strip_prefix(['-', '−']) {
            Some(r) => (true, r),
            None => (false, t.strip_prefix('+').unwrap_or(t)),
        };
        for u in UNITS {
            t = t.strip_suffix(u).or_else(|| t.strip_prefix(u)).unwrap_or(t).trim_matches(is_space);
        }
        let per_cent = t.strip_suffix('%').map(|r| r.trim_end_matches(is_space));
        t = per_cent.unwrap_or(t);
        let (point, between) = match self {
            Self::Hu if t.contains(',') => (',', '.'),
            // The point of a numeric keypad.
            Self::Hu => ('.', ' '),
            Self::En => ('.', ','),
        };
        let (whole, part) = t.split_once(point).map_or((t, ""), |(w, p)| (w, p));
        if t.ends_with(point) || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let groups: Vec<&str> = whole.split(|c| is_space(c) || c == between).collect();
        let digits = |g: &&str| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit());
        let grouped = groups.len() == 1 || groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3);
        if !grouped || !groups.iter().all(digits) {
            // `.5`
            if !(whole.is_empty() && !part.is_empty()) {
                return None;
            }
        }
        let (mut whole, mut part) = (groups.concat(), part.to_string());
        if per_cent.is_some() {
            let padded = format!("{whole:0>3}");
            let (w, p) = padded.split_at(padded.len() - 2);
            part = format!("{p}{part}");
            whole = w.to_string();
        }
        if whole.is_empty() {
            whole.push('0');
        }
        let sign = if minus { "-" } else { "" };
        Some(if part.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{part}") })
    }

    fn date(self, t: &str) -> Option<String> {
        let parts: Vec<&str> = t
            .split(|c: char| is_space(c) || matches!(c, '.' | '-' | '/'))
            .filter(|p| !p.is_empty())
            .collect();
        if !parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
            return None;
        }
        let (y, m, d) = match parts[..] {
            [y, m, d] if y.len() == 4 => (y.to_string(), m, d),
            [m, d, y] if y.len() == 4 && self == Self::En && t.contains('/') => (y.to_string(), m, d),
            [m, d] if self == Self::Hu && t.ends_with('.') || t.contains('/') && parts.len() == 2 => {
                (this_year().to_string(), m, d)
            }
            _ => return None,
        };
        (m.len() <= 2 && d.len() <= 2).then(|| format!("{y}-{m:0>2}-{d:0>2}"))
    }

    fn moment(self, t: &str) -> Option<String> {
        let Some(colon) = t.find(':') else { return Some(format!("{} 00:00:00", self.date(t)?)) };
        let from = t[..colon].rfind(|c: char| !c.is_ascii_digit())?;
        let (day, time) = t.split_at(from + t[from..].chars().next()?.len_utf8());
        let time: Vec<String> = time.split(':').map(|p| format!("{p:0>2}")).collect();
        let day = self.date(day.trim_end_matches(|c| is_space(c) || c == 'T'))?;
        Some(format!("{day} {}", time.join(":")))
    }

    /// A value as it is read, and as it stands in the cell while it is edited.
    pub fn show(self, kind: Kind, value: &str) -> String {
        let day = |d: &str| match self {
            Self::Hu => format!("{}.", d.replace('-', ". ")),
            Self::En => d.to_string(),
        };
        match (kind, self) {
            (Kind::Free, _) => match crate::free::split(value) {
                Some((Kind::Truth, v)) => crate::formula::truth_word(self, v == "true").into(),
                Some((kind, v)) => self.show(kind, v),
                None => String::new(),
            },
            (Kind::Text | Kind::Choice, _) | (Kind::Number, Self::En) => value.to_string(),
            (Kind::Number, Self::Hu) => value.replace('.', ","),
            (Kind::Date, _) => day(value),
            (Kind::Moment, _) => match value.split_once(' ') {
                Some((d, time)) => format!("{} {}", day(d), time.strip_suffix(":00").unwrap_or(time)),
                None => day(value),
            },
            (Kind::Truth, Self::Hu) => if value == "true" { "igen" } else { "nem" }.into(),
            (Kind::Truth, Self::En) => if value == "true" { "yes" } else { "no" }.into(),
        }
    }

    /// The kind all of `values` are read as; a text if nothing better.
    pub fn guess<'a>(self, values: impl Iterator<Item = &'a str> + Clone) -> Kind {
        // Digits that are a name, not an amount: a postcode, a phone, a card.
        let named = |v: &str| {
            let t = v.trim();
            let second = t.as_bytes().get(1).is_some_and(u8::is_ascii_digit);
            t.starts_with('+')
                || t.starts_with('0') && second
                || t.bytes().filter(u8::is_ascii_digit).count() > 15
        };
        if values.clone().next().is_none() {
            return Kind::Text;
        }
        let all =
            |kind| values.clone().all(|v| self.read(kind, v).is_ok() && !(kind == Kind::Number && named(v)));
        [Kind::Number, Kind::Truth, Kind::Date, Kind::Moment]
            .into_iter()
            .find(|k| all(*k))
            .unwrap_or(Kind::Text)
    }
}

fn this_year() -> i64 {
    let days = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400);
    // Right but on the last or first day of a year, by the length of a year.
    1970 + (days as f64 / 365.242_5) as i64
}

/// A day, so many days later; none out of the calendar.
pub fn later(day: &str, days: i64) -> Option<String> {
    from_number(to_number(day)?.checked_add(days)?)
}

/// The days between two.
pub fn between(a: &str, b: &str) -> Option<i64> {
    Some(to_number(b)? - to_number(a)?)
}

/// Days since 1 March of the year 0: a year ends with its leap day.
fn to_number(day: &str) -> Option<i64> {
    let mut p = day.split('-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (p.next()??, p.next()??, p.next()??);
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    Some(y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (m * 153 + 2) / 5 + d - 1)
}

fn from_number(n: i64) -> Option<String> {
    let era = n.div_euclid(146_097);
    let e = n.rem_euclid(146_097);
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let of = e - (365 * y + y / 4 - y / 100);
    let m = (5 * of + 2) / 153;
    let d = of - (153 * m + 2) / 5 + 1;
    let (y, m) = (y + era * 400 + i64::from(m > 9), if m > 9 { m - 9 } else { m + 3 });
    (1..=9999).contains(&y).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

/// Cells as a text with tabs, as spreadsheets copy them.
pub fn to_clipboard(rows: impl Iterator<Item = Vec<String>>) -> String {
    let mut out = String::new();
    for (i, r) in rows.enumerate() {
        if i > 0 {
            out.push('\n');
        }
        for (j, c) in r.iter().enumerate() {
            if j > 0 {
                out.push('\t');
            }
            if c.contains(['\t', '\n', '\r']) || c.starts_with('"') {
                out.push('"');
                out.push_str(&c.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(c);
            }
        }
    }
    out
}

/// The cells of such a text. Nothing between two tabs is an empty cell.
pub fn from_clipboard(text: &str) -> Vec<Vec<Option<String>>> {
    let mut rows = vec![];
    let mut row = vec![];
    let mut rest = text;
    loop {
        // A quote is one only if it is closed at the end of the cell.
        let (cell, after) = quoted(rest).unwrap_or_else(|| {
            let end = rest.find(['\t', '\n', '\r']).unwrap_or(rest.len());
            (rest[..end].to_string(), &rest[end..])
        });
        row.push((!cell.is_empty()).then_some(cell));
        match after.as_bytes().first() {
            Some(b'\t') => rest = &after[1..],
            None => {
                rows.push(row);
                break;
            }
            Some(_) => {
                rows.push(std::mem::take(&mut row));
                rest = after.strip_prefix("\r\n").unwrap_or(&after[1..]);
                // The end of the last line begins none.
                if rest.is_empty() {
                    break;
                }
            }
        }
    }
    let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
    rows.iter_mut().for_each(|r| r.resize(wide, None));
    rows
}

fn quoted(s: &str) -> Option<(String, &str)> {
    let mut rest = s.strip_prefix('"')?;
    let mut out = String::new();
    loop {
        let end = rest.find('"')?;
        out.push_str(&rest[..end]);
        rest = &rest[end + 1..];
        match rest.as_bytes().first() {
            Some(b'"') => {
                out.push('"');
                rest = &rest[1..];
            }
            None | Some(b'\t' | b'\n' | b'\r') => return Some((out, rest)),
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{En, Hu};

    #[test]
    fn what_is_typed_is_understood() {
        for (l, k, typed, is) in [
            (Hu, Kind::Number, "1 234,50", "1234.5"),
            (Hu, Kind::Number, "1\u{a0}234\u{a0}567", "1234567"),
            (Hu, Kind::Number, "1.234,5", "1234.5"),
            (Hu, Kind::Number, "3.5", "3.5"),
            (Hu, Kind::Number, "-1 500 Ft", "-1500"),
            (Hu, Kind::Number, "27%", "0.27"),
            (Hu, Kind::Number, "0,5 %", "0.005"),
            (Hu, Kind::Number, ",5", "0.5"),
            (Hu, Kind::Number, "+7", "7"),
            (En, Kind::Number, "1,234.5", "1234.5"),
            (En, Kind::Number, "$1,000,000", "1000000"),
            (Hu, Kind::Date, "2026. 12. 30.", "2026-12-30"),
            (Hu, Kind::Date, "2026.1.5", "2026-01-05"),
            (Hu, Kind::Date, "2026-12-30", "2026-12-30"),
            (En, Kind::Date, "12/30/2026", "2026-12-30"),
            (Hu, Kind::Moment, "2026. 12. 30. 8:05", "2026-12-30 08:05:00"),
            (En, Kind::Moment, "2026-12-30T14:05:09", "2026-12-30 14:05:09"),
            (Hu, Kind::Moment, "2026. 12. 30.", "2026-12-30 00:00:00"),
            (Hu, Kind::Truth, "Igen", "true"),
            (En, Kind::Truth, "no", "false"),
            (En, Kind::Text, " as it is ", " as it is "),
        ] {
            assert_eq!(l.read(k, typed).unwrap(), is, "{typed}");
        }
        for (l, k, typed) in [
            (Hu, Kind::Number, "1 23"),
            (Hu, Kind::Number, "12 34,5"),
            (Hu, Kind::Number, "alma"),
            (Hu, Kind::Number, ""),
            (Hu, Kind::Number, "1,2,3"),
            (Hu, Kind::Number, "5,"),
            (En, Kind::Number, "1,5"),
            (Hu, Kind::Date, "2026. 13. 01."),
            (Hu, Kind::Date, "12/30/2026"),
            (Hu, Kind::Date, "30"),
            (Hu, Kind::Date, "2026. 12. 30. 10:00"),
            (Hu, Kind::Moment, "2026. 12. 30. 25:00"),
            (Hu, Kind::Moment, "8:05"),
            (Hu, Kind::Truth, "talán"),
        ] {
            assert!(l.read(k, typed).is_err(), "{typed}: {:?}", l.read(k, typed));
        }
    }

    /// What is shown is read back as the same value.
    #[test]
    fn what_is_shown_can_be_typed() {
        for l in [Hu, En] {
            for (k, v) in [
                (Kind::Number, "-1234567.891"),
                (Kind::Number, "0.001"),
                (Kind::Number, "123456789012345678901234567890"),
                (Kind::Date, "0987-01-02"),
                (Kind::Moment, "2026-12-30 14:05:00"),
                (Kind::Moment, "2026-12-30 14:05:07"),
                (Kind::Truth, "true"),
                (Kind::Truth, "false"),
                (Kind::Text, "\"a\tb"),
            ] {
                assert_eq!(l.read(k, &l.show(k, v)).unwrap(), v, "{l:?}");
            }
        }
    }

    #[test]
    fn a_column_is_guessed_from_its_values() {
        let g = |v: &[&str]| Hu.guess(v.iter().copied());
        assert_eq!(g(&["1", "2,5"]), Kind::Number);
        assert_eq!(g(&["1", "x"]), Kind::Text);
        assert_eq!(g(&["2026. 12. 30."]), Kind::Date);
        assert_eq!(g(&["2026. 12. 30.", "2026. 12. 30. 10:00"]), Kind::Moment);
        assert_eq!(g(&["igen", "nem"]), Kind::Truth);
        for name in ["0036", "+36301234567", "1234567890123456"] {
            assert_eq!(g(&[name]), Kind::Text, "{name}");
        }
        assert_eq!(g(&["0", "0,5"]), Kind::Number);
        assert_eq!(g(&[]), Kind::Text);
    }

    #[test]
    fn days_go_on() {
        assert_eq!(later("2024-02-28", 1).unwrap(), "2024-02-29");
        assert_eq!(later("2026-12-31", 1).unwrap(), "2027-01-01");
        assert_eq!(later("1900-03-01", -1).unwrap(), "1900-02-28");
        assert_eq!(later("9999-12-31", 1), None);
        assert_eq!(between("2026-12-30", "2027-01-06"), Some(7));
        for n in (1..3_000_000).step_by(997) {
            assert_eq!(from_number(n).and_then(|d| to_number(&d)), from_number(n).map(|_| n));
        }
    }

    #[test]
    fn cells_go_through_the_clipboard() {
        let cells = vec![
            vec!["a".to_string(), "b\tc".into(), String::new()],
            vec!["\"x\" y".into(), "two\nlines".into(), "5\" pipe".into()],
        ];
        let back = from_clipboard(&to_clipboard(cells.clone().into_iter()));
        let back: Vec<Vec<String>> =
            back.into_iter().map(|r| r.into_iter().map(Option::unwrap_or_default).collect()).collect();
        assert_eq!(back, cells);
        // As Excel gives it: \r\n, and one after the last row.
        let x = |s: &str| from_clipboard(s).into_iter().map(|r| r.len()).collect::<Vec<_>>();
        assert_eq!(x("1\t2\r\n3\t4\r\n"), [2, 2]);
        assert_eq!(x("1\t2\r\n3"), [2, 2], "as wide as the widest");
        assert_eq!(from_clipboard("\"not closed"), [[Some("\"not closed".to_string())]]);
        assert_eq!(from_clipboard(""), [[None]]);
    }
}
