// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Lasting names of sheets, columns and rows: UUIDs of version 7, so that
//! devices which cannot ask each other never make the same one, and later
//! ones sort later.

use std::fmt;
use std::str::FromStr;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// One of them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Id(pub [u8; 16]);

impl Id {
    /// A new one, later than every one made here before.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        /// The time in the last one, in 1/4096 ms: its first 60 bits.
        static LAST: Mutex<u64> = Mutex::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64);
        let now = now / 1000 * 4096 + now % 1000 * 4096 / 1000;
        let t = {
            let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
            *last = now.max(*last + 1);
            *last
        };
        let mut b = [0; 16];
        getrandom::fill(&mut b[8..]).expect("the system gives random numbers");
        b[..6].copy_from_slice(&(t >> 12).to_be_bytes()[2..]);
        b[6] = 0x70 | (t >> 8 & 0x0f) as u8;
        b[7] = t as u8;
        b[8] = 0x80 | b[8] & 0x3f;
        Self(b)
    }

    /// In a name of a table or column: 32 digits.
    pub fn plain(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, b) in self.0.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Id {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let digits: Vec<u8> = s.bytes().filter(|b| *b != b'-').collect();
        let mut out = [0; 16];
        if digits.len() != 32 {
            return Err(format!("`{s}` is no id"));
        }
        for (o, two) in out.iter_mut().zip(digits.chunks(2)) {
            let digit = |b: u8| (b as char).to_digit(16).ok_or_else(|| format!("`{s}` is no id"));
            *o = (digit(two[0])? * 16 + digit(two[1])?) as u8;
        }
        Ok(Self(out))
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.to_string()
    }
}

impl TryFrom<String> for Id {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        s.parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_ones_sort_later() {
        let ids: Vec<Id> = (0..20_000).map(|_| Id::new()).collect();
        assert!(ids.windows(2).all(|w| w[0] < w[1] && w[0].to_string() < w[1].to_string()));
        assert_eq!(ids[7].to_string().parse::<Id>().unwrap(), ids[7]);
        assert_eq!(&ids[7].to_string()[14..15], "7", "its version");
        assert!("x".parse::<Id>().is_err() && "é".repeat(16).parse::<Id>().is_err());
    }
}
