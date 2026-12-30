// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Numbers as people count: `0.1 + 0.2` is `0.3`. What has an end is kept
//! exactly. What has none, as a third, is kept to 18 digits and counts to 15,
//! so that three thirds are one.

use std::cmp::Ordering;

use super::value::Why;

/// The most digits of a number, before and after the point together, as in a
/// column ([`crate::Kind`]).
const DIGITS: u32 = 30;
/// Kept of one that is not exact.
const KEPT: u32 = 18;
/// Of those, the ones that count.
const COUNT: u32 = 15;

/// `m` with the point before its last `s` digits.
#[derive(Clone, Copy, Debug)]
pub struct Number {
    m: i128,
    s: u32,
    exact: bool,
}

/// Which way a number is rounded.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// To the nearer; a half away from zero.
    Near,
    /// Away from zero.
    Up,
    /// Towards zero.
    Down,
    /// Towards the smaller.
    Floor,
}

fn ten(n: u32) -> i128 {
    10_i128.pow(n)
}

fn digits(m: i128) -> u32 {
    m.unsigned_abs().checked_ilog10().map_or(0, |n| n + 1)
}

/// `m` without its last `n` digits.
fn cut(m: i128, n: u32, how: Round) -> i128 {
    if n == 0 {
        return m;
    }
    if n > 38 {
        return match how {
            Round::Up if m != 0 => m.signum(),
            Round::Floor if m < 0 => -1,
            _ => 0,
        };
    }
    let (q, r) = (m / ten(n), m % ten(n));
    let more = match how {
        Round::Near => r.unsigned_abs() >= ten(n).unsigned_abs().div_ceil(2),
        Round::Up => r != 0,
        Round::Down => false,
        Round::Floor => r < 0,
    };
    if more { q + if m < 0 { -1 } else { 1 } } else { q }
}

impl Number {
    pub const ZERO: Self = Self { m: 0, s: 0, exact: true };

    pub fn whole(n: i64) -> Self {
        Self { m: n.into(), s: 0, exact: true }
    }

    /// From what the database has; none if it is longer than ours are.
    pub fn of(m: i128, s: u32) -> Option<Self> {
        let n = Self { m, s, exact: true }.short();
        (digits(n.m).max(n.s) <= DIGITS).then_some(n)
    }

    /// For the database: rounded to what counts.
    pub fn parts(self) -> (i128, u32) {
        let v = self.value();
        (v.m, v.s)
    }

    /// `-1234.5`.
    pub fn read(t: &str) -> Option<Self> {
        let (minus, t) = t.strip_prefix('-').map_or((false, t), |t| (true, t));
        let (w, p) = t.split_once('.').unwrap_or((t, ""));
        if w.is_empty() || !w.bytes().chain(p.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let w = w.trim_start_matches('0');
        let p = p.trim_end_matches('0');
        if w.len() + p.len() > DIGITS as usize {
            return None;
        }
        let all = format!("{w}{p}");
        let m: i128 = if all.is_empty() { 0 } else { all.parse().ok()? };
        Some(Self { m: if minus { -m } else { m }, s: p.len() as u32, exact: true })
    }

    /// Without zeros at its end.
    fn short(mut self) -> Self {
        while self.s > 0 && self.m % 10 == 0 {
            self.m /= 10;
            self.s -= 1;
        }
        self
    }

    /// Its first `n` digits; those before the point stay.
    fn first(self, n: u32) -> Self {
        let over = digits(self.m).saturating_sub(n).min(self.s);
        Self { m: cut(self.m, over, Round::Near), s: self.s - over, exact: self.exact && over == 0 }
    }

    /// As it can go on: not too long.
    fn settled(self) -> Result<Self, Why> {
        let mut n = self.short();
        if digits(n.m).max(n.s) > DIGITS {
            n.exact = false;
        }
        if !n.exact {
            n = n.first(KEPT);
            let over = n.s.saturating_sub(DIGITS);
            n = Self { m: cut(n.m, over, Round::Near), s: n.s - over, exact: false };
        }
        if digits(n.m) > DIGITS { Err(Why::new("too_large")) } else { Ok(n.short()) }
    }

    /// To the digits that count.
    pub fn value(self) -> Self {
        if self.exact { self } else { Self { exact: true, ..self.first(COUNT).short() } }
    }

    pub fn is_zero(self) -> bool {
        self.value().m == 0
    }

    pub fn is_negative(self) -> bool {
        self.value().m < 0
    }

    pub fn minus(self) -> Self {
        Self { m: -self.m, ..self }
    }

    pub fn abs(self) -> Self {
        Self { m: self.m.abs(), ..self }
    }

    /// The two with the point at the same place; the last digits go if there
    /// is no room for them.
    fn level(a: Self, b: Self) -> (i128, i128, u32, bool) {
        let mut s = a.s.max(b.s);
        let up = |n: Self, s: u32| {
            if s < n.s {
                Some(cut(n.m, n.s - s, Round::Near))
            } else {
                n.m.checked_mul(ten((s - n.s).min(38)))
            }
        };
        let exact = a.exact && b.exact;
        loop {
            // Room for one digit more: the sum may need it.
            let fits = |m: &i128| digits(*m) < 38;
            if let (Some(x), Some(y)) = (up(a, s).filter(fits), up(b, s).filter(fits)) {
                return (x, y, s, exact && s >= a.s.max(b.s));
            }
            s = s.saturating_sub(1);
        }
    }

    pub fn plus(self, o: Self) -> Result<Self, Why> {
        let (a, b, s, exact) = Self::level(self, o);
        let sum = Self { m: a + b, s, exact };
        // `1/3 - 0.3333` has fewer digits than its parts: what they do not
        // know is not made up.
        if !exact {
            let least = digits(self.m.abs().max(1)) as i64 - i64::from(self.s);
            let other = digits(o.m.abs().max(1)) as i64 - i64::from(o.s);
            let known = i64::from(KEPT) - least.max(other);
            if known >= 0 && i64::from(s) > known {
                let over = s - known as u32;
                return Self { m: cut(sum.m, over, Round::Near), s: known as u32, exact }.settled();
            }
        }
        sum.settled()
    }

    pub fn times(self, o: Self) -> Result<Self, Why> {
        let exact = self.exact && o.exact;
        if let Some(m) = self.m.checked_mul(o.m) {
            return Self { m, s: self.s + o.s, exact }.settled();
        }
        let (a, b) = (self.floating(), o.floating());
        let m = a.0 * b.0;
        Self::from_floating(m, i64::from(self.s) + i64::from(o.s) - a.1 - b.1)
    }

    /// Its first digits, and how many after them were left out.
    fn floating(self) -> (i128, i64) {
        let over = digits(self.m).saturating_sub(KEPT);
        (cut(self.m, over, Round::Near), over.into())
    }

    /// `m` with the point before its last `s` digits; less than none are zeros.
    fn from_floating(m: i128, s: i64) -> Result<Self, Why> {
        if m == 0 {
            return Ok(Self::ZERO);
        }
        let (m, s) = match u32::try_from(-s) {
            Ok(up) if up + digits(m) > DIGITS => return Err(Why::new("too_large")),
            Ok(up) => (m * ten(up), 0),
            Err(_) => (m, s),
        };
        Self { m, s: u32::try_from(s).unwrap_or(0), exact: false }.settled()
    }

    pub fn over(self, o: Self) -> Result<Self, Why> {
        if o.is_zero() {
            return Err(Why::new("div0"));
        }
        if self.m == 0 {
            return Ok(Self::ZERO);
        }
        let (b, left) = o.floating();
        let k = 37 - digits(self.m);
        let up = self.m * ten(k);
        let (q, r) = (up / b, up % b);
        let s = i64::from(self.s) + i64::from(k) - i64::from(o.s) + left;
        let n = Self::from_floating(q, s)?;
        // An end was reached: it is all there is.
        let ends = r == 0 && left == 0 && self.exact && o.exact;
        if ends && s >= 0 {
            return Self { m: q, s: s as u32, exact: true }.settled();
        }
        Ok(Self { exact: ends, ..n })
    }

    /// What is left of it after whole `o`s, with the sign of `o`.
    pub fn rest(self, o: Self) -> Result<Self, Why> {
        let times = self.over(o)?.round(0, Round::Floor)?;
        self.plus(o.times(times)?.minus())
    }

    pub fn round(self, places: i64, how: Round) -> Result<Self, Why> {
        let v = self.value();
        // Further than any number reaches.
        let places = places.clamp(-100, 100);
        if places >= i64::from(v.s) {
            return Ok(v);
        }
        let over = u32::try_from(i64::from(v.s) - places).unwrap_or(u32::MAX);
        let m = cut(v.m, over, how);
        if places >= 0 {
            return Self { m, s: places as u32, exact: true }.settled();
        }
        let up = u32::try_from(-places).unwrap_or(u32::MAX);
        if m == 0 {
            return Ok(Self::ZERO);
        }
        if up > DIGITS || digits(m) + up > DIGITS {
            return Err(Why::new("too_large"));
        }
        Ok(Self { m: m * ten(up), s: 0, exact: true })
    }

    /// If it is whole and not huge.
    pub fn int(self) -> Option<i64> {
        let v = self.value();
        (v.s == 0).then(|| i64::try_from(v.m).ok())?
    }

    /// Towards zero; one that is huge is only huge.
    pub fn trunc(self) -> i64 {
        let v = self.value();
        // Room to count on with it.
        let far = i128::from(i64::MAX / 4);
        cut(v.m, v.s, Round::Down).clamp(-far, far) as i64
    }

    pub fn float(self) -> f64 {
        self.text().parse().unwrap_or(0.0)
    }

    pub fn from_float(f: f64) -> Result<Self, Why> {
        if !f.is_finite() {
            return Err(Why::new("too_large"));
        }
        // `-1.4142135623730951e0`
        let t = format!("{f:.16e}");
        let (m, e) = t.split_once('e').ok_or(Why::new("no_result"))?;
        let e: i64 = e.parse().map_err(|_| Why::new("no_result"))?;
        let m: i128 = m.replace('.', "").parse().map_err(|_| Why::new("no_result"))?;
        Self::from_floating(m, 16 - e)
    }

    pub fn power(self, o: Self) -> Result<Self, Why> {
        if self.is_zero() {
            return match (o.is_zero(), o.is_negative()) {
                (true, _) => Err(Why::new("no_result")),
                (_, true) => Err(Why::new("div0")),
                _ => Ok(Self::ZERO),
            };
        }
        if let Some(n) = o.int().filter(|n| n.unsigned_abs() <= 10_000) {
            let (mut left, mut by, mut is) = (n.unsigned_abs(), self, Self::whole(1));
            while left > 0 {
                if left & 1 == 1 {
                    is = is.times(by)?;
                }
                left >>= 1;
                if left > 0 {
                    by = match by.times(by) {
                        Ok(b) => b,
                        // One over it is next to nothing.
                        Err(_) if n < 0 => return Ok(Self::ZERO),
                        Err(e) => return Err(e),
                    };
                }
            }
            return if n < 0 { Self::whole(1).over(is) } else { Ok(is) };
        }
        if self.is_negative() {
            return Err(Why::new("no_result"));
        }
        Self::from_float(self.float().powf(o.float()))
    }

    pub fn root(self) -> Result<Self, Why> {
        if self.is_negative() {
            return Err(Why::new("negative_root"));
        }
        let r = Self::from_float(self.float().sqrt())?;
        let v = r.value();
        // The root of 16 is 4, not nearly.
        Ok(if v.times(v).is_ok_and(|q| q.exact && q.order(self).is_eq()) { v } else { r })
    }

    pub fn order(self, o: Self) -> Ordering {
        let (a, b, _, _) = Self::level(self.value(), o.value());
        a.cmp(&b)
    }

    /// In the form of the database.
    pub fn text(self) -> String {
        let v = self.value();
        let t = format!("{:0>1$}", v.m.unsigned_abs(), v.s as usize + 1);
        let (w, p) = t.split_at(t.len() - v.s as usize);
        let sign = if v.m < 0 { "-" } else { "" };
        if p.is_empty() { format!("{sign}{w}") } else { format!("{sign}{w}.{p}") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(t: &str) -> Number {
        Number::read(t).unwrap()
    }

    #[test]
    fn numbers_are_as_people_count() {
        let third = n("1").over(n("3")).unwrap();
        assert_eq!(third.text(), "0.333333333333333");
        assert_eq!(third.times(n("3")).unwrap().text(), "1");
        assert!(third.plus(third).unwrap().plus(third).unwrap().order(n("1")).is_eq());
        assert_eq!(third.times(third).unwrap().text(), "0.111111111111111");
        assert_eq!(n("0.1").plus(n("0.2")).unwrap().text(), "0.3");
        assert_eq!(n("10").over(n("4")).unwrap().text(), "2.5");
        assert_eq!(n("1").over(third).unwrap().text(), "3");
        assert_eq!(third.plus(third.minus()).unwrap().text(), "0");
        assert!(n("4.35").times(n("100")).unwrap().order(n("435")).is_eq());
        assert_eq!(n("2").root().unwrap().text(), "1.4142135623731");
        assert_eq!(n("2").root().unwrap().power(n("2")).unwrap().text(), "2");
        assert_eq!(n("0.25").root().unwrap().text(), "0.5");
        assert_eq!(n("2").power(n("-2")).unwrap().text(), "0.25");
        assert_eq!(n("8").power(third).unwrap().text(), "2");
        assert_eq!(n("-8").power(n("3")).unwrap().text(), "-512");
        assert_eq!(
            n("123456789012345678901234567890").plus(n("1")).unwrap().text(),
            "123456789012345678901234567891"
        );
        let big = n("123456789012345678901234567890");
        assert_eq!(big.times(n("0.5")).unwrap().text(), "61728394506172839450617283945");
        assert_eq!(big.plus(n("0.4")).unwrap().text(), "123456789012345678901234567890");
        for f in [big.times(big), n("10").power(n("40")), n("2").power(n("9999"))] {
            assert_eq!(f.unwrap_err().code, "too_large");
        }
        assert_eq!(n("2").power(n("-9999")).unwrap().text(), "0");
        assert_eq!(n("1").over(big).unwrap().text(), "0.000000000000000000000000000008");
    }

    #[test]
    fn they_are_rounded_as_people_round() {
        for (v, p, how, is) in [
            ("2.345", 2, Round::Near, "2.35"),
            ("-2.345", 2, Round::Near, "-2.35"),
            ("1.005", 2, Round::Near, "1.01"),
            ("1250", -2, Round::Near, "1300"),
            ("1249", -2, Round::Near, "1200"),
            ("49", -2, Round::Near, "0"),
            ("2.001", 0, Round::Up, "3"),
            ("-2.001", 0, Round::Up, "-3"),
            ("1", -50, Round::Down, "0"),
            ("2.999", 1, Round::Down, "2.9"),
            ("-2.5", 0, Round::Floor, "-3"),
            ("7", 40, Round::Up, "7"),
        ] {
            assert_eq!(n(v).round(p, how).unwrap().text(), is, "{v} {p}");
        }
        for (a, b, is) in
            [("7", "3", "1"), ("-7", "3", "2"), ("7", "-3", "-2"), ("5.5", "2", "1.5"), ("1", "0.1", "0")]
        {
            assert_eq!(n(a).rest(n(b)).unwrap().text(), is, "{a} {b}");
        }
    }

    /// Against whole numbers, which cannot be wrong; and nothing panics.
    #[test]
    fn any_two_can_be_counted_with() {
        let mut x = 88_172_645_463_325_252_u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let mut any = || {
            let long = (next() % 31) as usize;
            let all: String = (0..=long.min(29)).map(|_| char::from(b'0' + (next() % 10) as u8)).collect();
            let point = next() as usize % (all.len() + 1);
            let (w, p) = all.split_at(point);
            let sign = if next() % 2 == 0 { "-" } else { "" };
            n(&format!(
                "{sign}{}{}{p}",
                if w.is_empty() { "0" } else { w },
                if p.is_empty() { "" } else { "." }
            ))
        };
        for _ in 0..200_000 {
            let (a, b) = (any(), any());
            let near = |r: Result<Number, Why>, f: f64| {
                if let Ok(r) = r {
                    let size = a.float().abs().max(b.float().abs()).max(f.abs()).max(1e-15);
                    assert!((r.float() - f).abs() <= size * 1e-13, "{a:?} {b:?}: {r:?}, {f}");
                    let t = r.text();
                    assert_eq!(Number::read(&t).map(Number::text), Some(t), "it is a number of ours");
                }
            };
            near(a.plus(b), a.float() + b.float());
            near(a.times(b), a.float() * b.float());
            if !b.is_zero() {
                near(a.over(b), a.float() / b.float());
            }
            let _ = (a.rest(b), a.power(b), a.root(), a.order(b));
            let _ = a.over(b).and_then(|q| q.times(b)).map(|p| p.plus(a.minus()));
        }
    }
}
