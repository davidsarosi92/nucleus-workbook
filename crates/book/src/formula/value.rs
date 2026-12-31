// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a formula counts with, and why it has no result in a row.

use std::cmp::Ordering;

use super::number::Number;
use crate::alphabet::Key;
use crate::kind::Kind;
use crate::typed::Language;

/// The longest text a formula makes, in characters: as in Excel.
pub const LONGEST: usize = 32_767;
/// Microseconds.
pub const DAY: i64 = 86_400_000_000;

/// Why there is no result: a code for its words, and the column it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Why {
    /// Lasting: `div0`.
    pub code: &'static str,
    /// The column it is about, if it is about one.
    pub column: Option<crate::Id>,
    /// The cell it is about, on a calculation sheet: its column and row.
    pub cell: Option<(u32, u32)>,
}

impl Why {
    /// About no column.
    pub fn new(code: &'static str) -> Self {
        Self { code, column: None, cell: None }
    }
}

/// What a part of a formula gives, known before it is computed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    /// Always empty: `""`, or an `IF` without its last part.
    Nothing,
    /// A decimal one.
    Number,
    /// Letters.
    Text,
    /// A day.
    Date,
    /// A day and a time.
    Moment,
    /// Yes or no.
    Truth,
}

impl Type {
    /// Of a column.
    pub fn of(kind: Kind) -> Self {
        match kind {
            Kind::Text | Kind::Choice => Self::Text,
            Kind::Number => Self::Number,
            Kind::Date => Self::Date,
            Kind::Moment => Self::Moment,
            Kind::Truth => Self::Truth,
            // Each cell has its own.
            Kind::Free => Self::Nothing,
        }
    }

    /// The kind of a column with such results.
    pub fn kind(self) -> Kind {
        match self {
            Self::Nothing | Self::Text => Kind::Text,
            Self::Number => Kind::Number,
            Self::Date => Kind::Date,
            Self::Moment => Kind::Moment,
            Self::Truth => Kind::Truth,
        }
    }
}

/// A value while it is counted with. Dates count from 1 January 2000, as in
/// the database: days, or microseconds.
#[derive(Clone, Debug)]
pub enum Val {
    Empty,
    Number(Number),
    Text(String),
    Date(i64),
    Moment(i64),
    Truth(bool),
}

/// `value` as a day's year, month and day. The era's own count, as in `typed`.
pub fn civil(day: i64) -> (i64, i64, i64) {
    // From 1 March of the year 0.
    let n = day + 730_425;
    let era = n.div_euclid(146_097);
    let e = n.rem_euclid(146_097);
    let y = (e - e / 1460 + e / 36_524 - e / 146_096) / 365;
    let of = e - (365 * y + y / 4 - y / 100);
    let m = (5 * of + 2) / 153;
    let d = of - (153 * m + 2) / 5 + 1;
    (y + era * 400 + i64::from(m > 9), if m > 9 { m - 9 } else { m + 3 }, d)
}

/// The day of a year's month's day; a month or a day too many goes on into the
/// next. `None`: not between the years 1 and 9999.
pub fn day_of(y: i64, m: i64, d: i64) -> Option<i64> {
    let y = y.checked_add((m - 1).div_euclid(12))?;
    if !(0..=10_000).contains(&y) || d.abs() > 4_000_000 {
        return None;
    }
    let m = (m - 1).rem_euclid(12) + 1;
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let n = y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (m * 153 + 2) / 5 + d - 1;
    is_day(n - 730_425).then_some(n - 730_425)
}

/// Whether a column can hold it.
pub fn is_day(day: i64) -> bool {
    (-730_119..=2_921_939).contains(&day)
}

/// 0 for Monday.
pub fn weekday(day: i64) -> i64 {
    // 1 January 2000 was a Saturday.
    (day + 5).rem_euclid(7)
}

impl Val {
    /// The one form of its kind, as in the workbook's values.
    pub fn plain(&self) -> Option<String> {
        let date = |d: i64| {
            let (y, m, d) = civil(d);
            format!("{y:04}-{m:02}-{d:02}")
        };
        Some(match self {
            Self::Empty => return None,
            Self::Number(n) => n.text(),
            Self::Text(t) => t.clone(),
            Self::Date(d) => date(*d),
            Self::Moment(m) => {
                let s = m.rem_euclid(DAY) / 1_000_000;
                format!("{} {:02}:{:02}:{:02}", date(m.div_euclid(DAY)), s / 3600, s / 60 % 60, s % 60)
            }
            Self::Truth(b) => b.to_string(),
        })
    }

    /// A column's value from its one form.
    pub fn of(kind: Kind, t: &str) -> Option<Self> {
        Self::read(Type::of(kind), t)
    }

    /// From that form.
    pub fn read(ty: Type, t: &str) -> Option<Self> {
        let day = |t: &str| {
            let p: Vec<i64> = t.split('-').filter_map(|p| p.parse().ok()).collect();
            day_of(p[0], p[1], p[2])
        };
        Some(match ty {
            Type::Nothing => Self::Empty,
            Type::Number => Self::Number(Number::read(t)?),
            Type::Text => Self::Text(t.into()),
            Type::Date => Self::Date(day(t)?),
            Type::Moment => {
                let (d, time) = t.split_once(' ')?;
                let s = time.split(':').filter_map(|p| p.parse::<i64>().ok()).fold(0, |a, p| a * 60 + p);
                Self::Moment(day(d)? * DAY + s * 1_000_000)
            }
            Type::Truth => Self::Truth(t == "true"),
        })
    }

    /// Within a text, as this user reads it.
    pub fn words(&self, l: Language) -> String {
        let kind = match self {
            Self::Empty => return String::new(),
            Self::Text(t) => return t.clone(),
            Self::Truth(b) => return truth(l, *b).into(),
            Self::Number(_) => Kind::Number,
            Self::Date(_) => Kind::Date,
            Self::Moment(_) => Kind::Moment,
        };
        l.show(kind, &self.plain().unwrap_or_default())
    }

    /// Its type.
    pub fn kind(&self) -> Type {
        match self {
            v if v.is_empty() => Type::Nothing,
            Self::Number(_) => Type::Number,
            Self::Date(_) => Type::Date,
            Self::Moment(_) => Type::Moment,
            Self::Truth(_) => Type::Truth,
            _ => Type::Text,
        }
    }

    /// Whether nothing is in it.
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty) || matches!(self, Self::Text(t) if t.is_empty())
    }

    /// As in Excel, capitals do not count. Of the same type, or a day and a moment.
    pub fn same(&self, o: &Self) -> bool {
        match (self, o) {
            (a, b) if a.is_empty() || b.is_empty() => a.is_empty() && b.is_empty(),
            (Self::Text(a), Self::Text(b)) => a.to_lowercase() == b.to_lowercase(),
            _ => self.order(o, Language::En).is_eq(),
        }
    }

    /// Which of two comes first, neither of them empty.
    pub fn order(&self, o: &Self, l: Language) -> Ordering {
        let time = |v: &Self| match v {
            Self::Date(d) => d * DAY,
            Self::Moment(m) => *m,
            _ => 0,
        };
        match (self, o) {
            (Self::Number(a), Self::Number(b)) => a.order(*b),
            (Self::Text(a), Self::Text(b)) if a.to_lowercase() == b.to_lowercase() => Ordering::Equal,
            (Self::Text(a), Self::Text(b)) => Key::of(l, a).cmp(&Key::of(l, b)),
            (Self::Truth(a), Self::Truth(b)) => a.cmp(b),
            _ => time(self).cmp(&time(o)),
        }
    }
}

/// `TRUE`, as it is written in a formula.
pub fn truth(l: Language, is: bool) -> &'static str {
    match (l, is) {
        (Language::Hu, true) => "IGAZ",
        (Language::Hu, false) => "HAMIS",
        (Language::En, true) => "TRUE",
        (Language::En, false) => "FALSE",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_counted_as_the_calendar_has_them() {
        assert_eq!(civil(0), (2000, 1, 1));
        assert_eq!(day_of(2000, 1, 1), Some(0));
        for d in (-730_119..=2_921_939).step_by(37) {
            let (y, m, n) = civil(d);
            assert_eq!(day_of(y, m, n), Some(d));
            assert_eq!(crate::between("2000-01-01", &Val::Date(d).plain().unwrap()), Some(d));
        }
        assert_eq!(day_of(2024, 14, 31), day_of(2025, 3, 3));
        assert_eq!(day_of(2025, 3, 0), day_of(2025, 2, 28));
        assert_eq!((civil(-730_119), civil(2_921_939)), ((1, 1, 1), (9999, 12, 31)));
        assert_eq!((day_of(9999, 12, 32), day_of(0, 12, 31), day_of(i64::MAX, 13, 1)), (None, None, None));
        assert_eq!(weekday(day_of(2026, 12, 30).unwrap()), 2, "a Wednesday");
        let m = "2026-12-30 14:05:09";
        assert_eq!(Val::read(Type::Moment, m).unwrap().plain().unwrap(), m);
    }
}
