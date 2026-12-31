// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a column holds, and the rules for what is put into it.
//!
//! Here values are texts in one form for every language: `-1234.5`,
//! `2026-12-30`, `2026-12-30 14:05:00`, `true`. An empty cell is no value.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::fault::Fault;

/// What a column holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Any text.
    Text,
    /// A decimal number, exact.
    Number,
    /// A day.
    Date,
    /// A day and a time, of no time zone.
    Moment,
    /// Yes or no.
    Truth,
    /// One of a list.
    Choice,
    /// On a calculation sheet: each cell has a kind of its own, a letter
    /// before its value: `n12.5`, `tBolt`, `d2026-12-31`.
    Free,
}

impl Kind {
    /// Those a column can be given.
    pub const ALL: [Self; 6] =
        [Self::Text, Self::Number, Self::Date, Self::Moment, Self::Truth, Self::Choice];

    /// Its type in the database.
    pub fn sql(self) -> &'static str {
        match self {
            Self::Text | Self::Choice | Self::Free => "text",
            Self::Number => "numeric",
            Self::Date => "date",
            Self::Moment => "timestamp",
            Self::Truth => "boolean",
        }
    }

    /// Its name, as in JSON.
    pub fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Date => "date",
            Self::Moment => "moment",
            Self::Truth => "truth",
            Self::Choice => "choice",
            Self::Free => "free",
        }
    }

    /// The kind of one value, and the value: on a calculation sheet each
    /// cell has its own.
    pub fn of(self, value: &str) -> (Self, &str) {
        if self == Self::Free { crate::free::split(value).unwrap_or((Self::Text, "")) } else { (self, value) }
    }

    /// By its name.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().chain([Self::Free]).find(|k| k.name() == name)
    }

    /// `value` in its one form, or that it is none of this kind.
    pub fn check(self, value: &str) -> Result<String, Fault> {
        let is = match self {
            // The database keeps no zero byte in a text.
            Self::Text | Self::Choice => (!value.contains('\0')).then(|| value.to_string()),
            Self::Number => number(value),
            Self::Date => date(value).then(|| value.to_string()),
            Self::Moment => moment(value),
            Self::Truth => matches!(value, "true" | "false").then(|| value.to_string()),
            Self::Free => {
                let (kind, v) = crate::free::split(value).unwrap_or((Self::Text, "\0"));
                return kind.check(v).map(|v| crate::free::joined(kind, &v));
            }
        };
        is.ok_or_else(|| {
            let code = match self {
                Self::Text | Self::Choice | Self::Free => "not_text",
                Self::Number => "not_a_number",
                Self::Date => "not_a_date",
                Self::Moment => "not_a_moment",
                Self::Truth => "not_a_truth",
            };
            Fault::new(code, format!("`{value}` is no {}", self.name()))
        })
    }

    /// Which of two values of this kind comes first.
    pub fn order(self, a: &str, b: &str) -> Ordering {
        if self == Self::Number { compare(a, b) } else { a.cmp(b) }
    }
}

/// The most digits a number has, before and after the point together.
const DIGITS: usize = 30;

fn number(v: &str) -> Option<String> {
    let (sign, t) = v.strip_prefix('-').map_or(("", v), |t| ("-", t));
    let (whole, part) = t.split_once('.').unwrap_or((t, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(part) {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let part = part.trim_end_matches('0');
    if whole.len() + part.len() > DIGITS {
        return None;
    }
    let whole = if whole.is_empty() { "0" } else { whole };
    let sign = if whole == "0" && part.is_empty() { "" } else { sign };
    Some(format!("{sign}{whole}{}{part}", if part.is_empty() { "" } else { "." }))
}

/// Two numbers in their one form.
fn compare(a: &str, b: &str) -> Ordering {
    let of = |s: &str| {
        let (minus, t) = s.strip_prefix('-').map_or((false, s), |t| (true, t));
        let (w, p) = t.split_once('.').unwrap_or((t, ""));
        (minus, w.len(), format!("{w}.{p}"))
    };
    let (a, b) = (of(a), of(b));
    let size = (a.1, &a.2).cmp(&(b.1, &b.2));
    match (a.0, b.0) {
        (false, false) => size,
        (true, true) => size.reverse(),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
    }
}

fn figures(s: &str, len: usize) -> Option<u32> {
    (s.len() == len && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
}

fn date(v: &str) -> bool {
    let of = || {
        let mut p = v.split('-');
        let (y, m, d) = (figures(p.next()?, 4)?, figures(p.next()?, 2)?, figures(p.next()?, 2)?);
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let days = match m {
            2 => 28 + u32::from(leap),
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        (p.next().is_none() && y > 0 && (1..=days).contains(&d)).then_some(())
    };
    of().is_some()
}

fn moment(v: &str) -> Option<String> {
    let (day, time) = v.split_once([' ', 'T'])?;
    let mut p = time.split(':');
    let (h, m) = (figures(p.next()?, 2)?, figures(p.next()?, 2)?);
    let s = p.next().map_or(Some(0), |s| figures(s, 2))?;
    (date(day) && p.next().is_none() && h < 24 && m < 60 && s < 60)
        .then(|| format!("{day} {h:02}:{m:02}:{s:02}"))
}

/// What may be put into a column.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    /// No cell of it may be made empty. One in a new row is, until it is
    /// filled in.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The least number or the first day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<String>,
    /// The greatest number or the last day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<String>,
    /// What can be chosen, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// The column of another sheet that has every value of this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<crate::Id>,
}

impl Rules {
    /// The rules with their own values in one form, if they fit the kind.
    pub fn checked(mut self, kind: Kind) -> Result<Self, Fault> {
        let ordered = matches!(kind, Kind::Number | Kind::Date | Kind::Moment);
        if !ordered && (self.min.is_some() || self.max.is_some()) {
            return Err(Fault::new(
                "rule_does_not_fit",
                format!("a {} has no least or greatest", kind.name()),
            ));
        }
        if kind != Kind::Choice && !self.choices.is_empty() {
            return Err(Fault::new("rule_does_not_fit", "only a choice has a list".into()));
        }
        if kind == Kind::Choice && self.from.is_some() {
            return Err(Fault::new("rule_does_not_fit", "a choice has a list of its own".into()));
        }
        for v in [&mut self.min, &mut self.max].into_iter().flatten() {
            *v = kind.check(v)?;
        }
        if let (Some(a), Some(b)) = (&self.min, &self.max)
            && kind.order(a, b).is_gt()
        {
            return Err(Fault::new("rule_does_not_fit", format!("{a} is more than {b}")));
        }
        Ok(self)
    }

    /// `value` in its one form, if it is of the kind and the rules let it.
    pub fn check(&self, kind: Kind, value: Option<&str>) -> Result<Option<String>, Fault> {
        let Some(v) = value else {
            return if self.required {
                Err(Fault::new("required", "it may not be empty".into()))
            } else {
                Ok(None)
            };
        };
        let v = kind.check(v)?;
        if let Some(m) = &self.min
            && kind.order(&v, m).is_lt()
        {
            return Err(Fault::new("too_small", format!("{v} is less than {m}"))
                .with("limit", m.as_str())
                .with("kind", kind.name()));
        }
        if let Some(m) = &self.max
            && kind.order(&v, m).is_gt()
        {
            return Err(Fault::new("too_large", format!("{v} is more than {m}"))
                .with("limit", m.as_str())
                .with("kind", kind.name()));
        }
        if kind == Kind::Choice && !self.choices.contains(&v) {
            return Err(Fault::new("not_in_list", format!("`{v}` is not in the list")));
        }
        Ok(Some(v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_have_one_form() {
        let ok = |k: Kind, v: &str, is: &str| assert_eq!(k.check(v).unwrap(), is, "{v}");
        let no = |k: Kind, v: &str| assert!(k.check(v).is_err(), "{v}");
        ok(Kind::Number, "007.50", "7.5");
        ok(Kind::Number, "-0.0", "0");
        ok(Kind::Number, "123456789012345678901234567890", "123456789012345678901234567890");
        for v in [
            "",
            "-",
            "1,5",
            "1e5",
            ".5",
            "5.",
            "1 000",
            "NaN",
            "+1",
            "1.2.3",
            "1234567890123456789012345678901",
        ] {
            no(Kind::Number, v);
        }
        ok(Kind::Date, "2024-02-29", "2024-02-29");
        for v in ["2026-02-29", "2026-13-01", "2026-1-1", "0000-01-01", "2026-01-01-", "26-01-01"] {
            no(Kind::Date, v);
        }
        ok(Kind::Moment, "2026-12-30T14:05", "2026-12-30 14:05:00");
        no(Kind::Moment, "2026-12-30 24:00");
        no(Kind::Truth, "yes");
        no(Kind::Text, "a\0b");
    }

    #[test]
    fn numbers_are_ordered_as_numbers() {
        let all = ["-10", "-9.5", "-9.45", "-1", "0", "0.05", "0.5", "2", "10", "10.1"];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                assert_eq!(Kind::Number.order(a, b), i.cmp(&j), "{a} {b}");
            }
        }
    }

    #[test]
    fn rules_let_in_what_fits() {
        let r = Rules { min: Some("1.0".into()), max: Some("10".into()), ..Rules::default() };
        let r = r.checked(Kind::Number).unwrap();
        assert_eq!(r.check(Kind::Number, Some("9.90")).unwrap().unwrap(), "9.9");
        assert_eq!(r.check(Kind::Number, Some("0.99")).unwrap_err().code, "too_small");
        assert_eq!(r.check(Kind::Number, Some("10.01")).unwrap_err().code, "too_large");
        assert_eq!(r.check(Kind::Number, None).unwrap(), None);
        assert!(r.clone().checked(Kind::Text).is_err());
        assert!(
            Rules { min: Some("3".into()), max: Some("2".into()), ..Rules::default() }
                .checked(Kind::Number)
                .is_err()
        );
        let r = Rules { required: true, choices: vec!["új".into(), "kész".into()], ..Rules::default() };
        assert_eq!(r.check(Kind::Choice, Some("más")).unwrap_err().code, "not_in_list");
        assert_eq!(r.check(Kind::Choice, None).unwrap_err().code, "required");
    }
}
