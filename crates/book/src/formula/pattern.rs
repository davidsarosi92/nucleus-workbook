// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The pattern of `TEXT`: `#,##0.00`, `yyyy. mm. dd.`. The same letters in
//! every language, so that a formula means the same to all; the months' names,
//! the point and what stands between thousands are the reader's.

use super::number::{Number, Round};
use super::value::{DAY, Val, Why, civil, weekday};
use crate::style::{DAYS, MONTHS};
use crate::typed::Language;

/// `value` in the form of `pattern`.
pub fn text(value: &Val, pattern: &str, l: Language) -> Result<String, Why> {
    match value {
        Val::Number(n) => number(*n, pattern, l),
        Val::Date(d) => date(d * DAY, pattern, l),
        Val::Moment(m) => date(*m, pattern, l),
        other => Ok(other.words(l)),
    }
}

/// Texts between quotes, and one sign after `\`, are as they are.
fn pieces(pattern: &str) -> Vec<(char, bool)> {
    let (mut out, mut quoted, mut all) = (vec![], false, pattern.chars());
    while let Some(c) = all.next() {
        match c {
            '"' => quoted = !quoted,
            '\\' if !quoted => out.extend(all.next().map(|c| (c, true))),
            c => out.push((c, quoted)),
        }
    }
    out
}

fn number(n: Number, pattern: &str, l: Language) -> Result<String, Why> {
    let p = pieces(pattern);
    let is_digit = |(c, as_is): &(char, bool)| !as_is && matches!(c, '0' | '#');
    let Some(from) = p.iter().position(is_digit) else { return Err(Why::new("bad_pattern")) };
    let to = p.iter().rposition(is_digit).unwrap_or(from) + 1;
    // `.00` has no digit before its point.
    let from = if from > 0 && p[from - 1] == ('.', false) { from - 1 } else { from };
    let middle: String = p[from..to].iter().map(|(c, _)| c).collect();
    if p[from..to].iter().any(|(c, as_is)| *as_is || !matches!(c, '0' | '#' | ',' | '.')) {
        return Err(Why::new("bad_pattern"));
    }
    let (whole, part) = middle.split_once('.').unwrap_or((&middle, ""));
    if part.contains(['.', ',']) || part.len() > 30 || whole.len() > 60 {
        return Err(Why::new("bad_pattern"));
    }
    let per_cent = p.iter().filter(|c| **c == ('%', false)).count().min(3);
    let mut n = n;
    for _ in 0..per_cent {
        n = n.times(Number::whole(100))?;
    }
    let n = n.round(part.len() as i64, Round::Near)?;
    let t = n.abs().text();
    let (w, d) = t.split_once('.').unwrap_or((&t, ""));
    let least = whole.chars().filter(|c| *c == '0').count();
    let w = if w == "0" { "" } else { w };
    let w = format!("{w:0>least$}");
    let (point, between) = match l {
        Language::Hu => (',', '\u{a0}'),
        Language::En => ('.', ','),
    };
    let mut out = String::new();
    if n.is_negative() {
        out.push('-');
    }
    out.extend(p[..from].iter().map(|(c, _)| c));
    for (i, c) in w.chars().enumerate() {
        if i > 0 && whole.contains(',') && (w.len() - i).is_multiple_of(3) {
            out.push(between);
        }
        out.push(c);
    }
    let least = part.rfind('0').map_or(0, |i| i + 1);
    let d = format!("{d:0<least$}");
    if !d.is_empty() {
        out.push(point);
        out.push_str(&d);
    }
    out.extend(p[to..].iter().map(|(c, _)| c));
    Ok(out)
}

fn date(at: i64, pattern: &str, l: Language) -> Result<String, Why> {
    let p = pieces(pattern);
    let (y, month, d) = civil(at.div_euclid(DAY));
    let s = at.rem_euclid(DAY) / 1_000_000;
    let (h, min, s) = (s / 3600, s / 60 % 60, s % 60);
    let mut runs: Vec<(char, usize, bool)> = vec![];
    for (c, as_is) in p {
        let c = if as_is { c } else { c.to_ascii_lowercase() };
        match runs.last_mut() {
            Some(r) if r.0 == c && r.2 == as_is => r.1 += 1,
            _ => runs.push((c, 1, as_is)),
        }
    }
    let is = |r: &(char, usize, bool)| !r.2 && matches!(r.0, 'y' | 'm' | 'd' | 'h' | 's');
    if !runs.iter().any(is) {
        return Err(Why::new("bad_pattern"));
    }
    let name = |n: &(&'static str, &'static str)| if l == Language::Hu { n.0 } else { n.1 };
    let short = |n: &str| n.chars().take(3).collect::<String>();
    let mut out = String::new();
    for (i, r) in runs.iter().enumerate() {
        // An `m` beside an hour or a second is a minute.
        let minute = r.0 == 'm'
            && (runs[..i].iter().rev().find(|r| is(r)).is_some_and(|r| r.0 == 'h')
                || runs[i + 1..].iter().find(|r| is(r)).is_some_and(|r| r.0 == 's'));
        let n = match (r.0, is(r)) {
            ('y', true) if r.1 <= 2 => {
                out.push_str(&format!("{:02}", y % 100));
                continue;
            }
            ('y', true) => {
                out.push_str(&format!("{y:04}"));
                continue;
            }
            ('m', true) if !minute && r.1 > 2 => {
                let m = name(&MONTHS[month as usize - 1]);
                out.push_str(&if r.1 == 3 { short(m) } else { m.into() });
                continue;
            }
            ('d', true) if r.1 > 2 => {
                let d = name(&DAYS[weekday(at.div_euclid(DAY)) as usize]);
                out.push_str(&if r.1 == 3 { short(d) } else { d.into() });
                continue;
            }
            ('m', true) if minute => min,
            ('m', true) => month,
            ('d', true) => d,
            ('h', true) => h,
            ('s', true) => s,
            (c, _) => {
                out.extend(std::iter::repeat_n(c, r.1));
                continue;
            }
        };
        out.push_str(&if r.1 > 1 { format!("{n:02}") } else { n.to_string() });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::value::Type;

    #[test]
    fn a_value_takes_the_form_of_its_pattern() {
        for (ty, v, pattern, en, hu) in [
            (Type::Number, "1234567.891", "#,##0.00", "1,234,567.89", "1 234 567,89"),
            (Type::Number, "-1234.5", "#,##0 \"Ft\"", "-1,235 Ft", "-1 235 Ft"),
            (Type::Number, "0.256", "0.0%", "25.6%", "25,6%"),
            (Type::Number, "7", "000", "007", "007"),
            (Type::Number, "7", "0.0#", "7.0", "7,0"),
            (Type::Number, "0.5", "#.##", ".5", ",5"),
            (Type::Number, "12.5", "$0.00", "$12.50", "$12,50"),
            (Type::Date, "2026-03-05", "yyyy. mm. dd.", "2026. 03. 05.", "2026. 03. 05."),
            (Type::Date, "2026-03-05", "dddd, mmmm d", "Thursday, March 5", "csütörtök, március 5"),
            (Type::Date, "2026-03-05", "MMM yy", "Mar 26", "már 26"),
            (Type::Moment, "2026-03-05 08:07:09", "h:mm:ss", "8:07:09", "8:07:09"),
            (Type::Moment, "2026-03-05 08:07:09", "m/d hh\"h\"mm", "3/5 08h07", "3/5 08h07"),
        ] {
            let v = Val::read(ty, v).unwrap();
            assert_eq!(text(&v, pattern, Language::En).unwrap(), en, "{pattern}");
            assert_eq!(text(&v, pattern, Language::Hu).unwrap().replace('\u{a0}', " "), hu, "{pattern}");
        }
        for (v, pattern) in
            [(Val::Number(Number::ZERO), "abc"), (Val::Date(0), "0.0"), (Val::Number(Number::ZERO), "0.0.0")]
        {
            assert_eq!(text(&v, pattern, Language::En).unwrap_err().code, "bad_pattern");
        }
    }
}
