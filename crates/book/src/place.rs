// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Where rows, columns and sheets stand: numbers with room between them, so
//! that one put between two moves no other.

/// Digits after the point.
const DIGITS: usize = 20;
const ONE: i128 = 10_i128.pow(DIGITS as u32);
/// The first one; there is room before it.
const FIRST: i128 = 1_000_000 * ONE;
/// Room left for others after each, where there is.
const ROOM: i128 = 1000;

/// A place, kept as a decimal number in the database.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place(i128);

impl Place {
    /// Until it is given one.
    pub(crate) const ZERO: Self = Self(0);

    /// As the database gives it.
    pub fn read(text: &str) -> Option<Self> {
        let (minus, t) = text.strip_prefix('-').map_or((false, text), |t| (true, t));
        let (whole, part) = t.split_once('.').unwrap_or((t, ""));
        if part.len() > DIGITS || !(whole.bytes().chain(part.bytes())).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let part = format!("{part:0<DIGITS$}").parse::<i128>().ok()?;
        let n = whole.parse::<i128>().ok()?.checked_mul(ONE)?.checked_add(part)?;
        Some(Self(if minus { -n } else { n }))
    }

    /// Of a number whose last `scale` digits are after the point.
    pub fn of(digits: i128, scale: u32) -> Option<Self> {
        let more = (DIGITS as u32).checked_sub(scale)?;
        digits.checked_mul(10_i128.checked_pow(more)?).map(Self)
    }

    /// `n` places in order between two, or after the last, or before the
    /// first. `None`: there is no room, and those around have to be moved.
    pub fn between(after: Option<Self>, before: Option<Self>, n: usize) -> Option<Vec<Self>> {
        let n = n as i128;
        let (start, step) = match (after, before) {
            (None, None) => (FIRST - ONE, ONE),
            (Some(a), None) => (a.0.div_euclid(ONE) * ONE, ONE),
            (None, Some(b)) => ((b.0.div_euclid(ONE) - n - 1) * ONE, ONE),
            (Some(a), Some(b)) => {
                let gap = b.0 - a.0;
                let mut step = ONE;
                while step > 1 && step * (n + 1) * ROOM > gap {
                    step /= 10;
                }
                if step * (n + 1) > gap {
                    return None;
                }
                // Many at once are spread over all the room.
                (a.0.div_euclid(step) * step, step * (gap / step / (n + 1) / ROOM).max(1))
            }
        };
        let all: Vec<Self> = (1..=n).map(|i| Self(start + i * step)).collect();
        debug_assert!(after.is_none_or(|a| all.first().is_none_or(|f| a < *f)));
        debug_assert!(before.is_none_or(|b| all.last().is_none_or(|l| *l < b)));
        Some(all)
    }
}

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let a = self.0.unsigned_abs();
        let part = format!("{:0DIGITS$}", a % ONE.unsigned_abs());
        let part = part.trim_end_matches('0');
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}{}{}{part}", a / ONE.unsigned_abs(), if part.is_empty() { "" } else { "." })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(a: Option<Place>, b: Option<Place>) -> Option<Place> {
        Place::between(a, b, 1).map(|v| v[0])
    }

    #[test]
    fn one_goes_between_any_two() {
        let first = one(None, None).unwrap();
        let last = one(Some(first), None).unwrap();
        assert_eq!((first.to_string(), last.to_string()), ("1000000".into(), "1000001".into()));
        assert!(one(None, Some(first)).unwrap() < first);
        // One after the other, as somebody types rows into the middle.
        let (mut a, mut many) = (first, 0);
        while let Some(p) = one(Some(a), Some(last)) {
            assert!(a < p && p < last);
            assert_eq!(Place::read(&p.to_string()), Some(p));
            (a, many) = (p, many + 1);
        }
        assert!(many > 10_000, "{many}");
        // Each before the last one: fewer, then the others have to move.
        let (mut b, mut few) = (last, 0);
        while let Some(p) = one(Some(first), Some(b)) {
            (b, few) = (p, few + 1);
        }
        assert!(few >= 6, "{few}");
    }

    #[test]
    fn many_are_in_order() {
        let ends =
            [None, Place::read("-3.5"), Place::read("-3.4999"), Place::read("7"), Place::read("12.25")];
        for (i, a) in ends.iter().enumerate() {
            for b in ends[i + 1..].iter().chain([&None]) {
                let all = Place::between(*a, *b, 5000).unwrap();
                assert!(all.windows(2).all(|w| w[0] < w[1]) && all.len() == 5000);
                assert!(a.is_none_or(|a| a < all[0]) && b.is_none_or(|b| all[4999] < b), "{a:?} {b:?}");
            }
        }
        assert_eq!(Place::read("x"), None);
        assert_eq!(Place::read("-0.05").unwrap().to_string(), "-0.05");
    }
}
