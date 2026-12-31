// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Whole columns that formulas read: of another sheet, or all rows of their
//! own. nucleus computes row by row, so a column is held in memory while
//! somebody needs it, and a program names it by a number.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, OnceLock, RwLock, Weak};

use super::value::{DAY, Val, Why};

/// One of them: its values in the order of the sheet's rows.
#[derive(Debug)]
pub struct List {
    number: i64,
    /// Each, or why there is none.
    pub values: Vec<Result<Val, Why>>,
    index: OnceLock<HashMap<String, Vec<u32>>>,
}

static NEXT: AtomicI64 = AtomicI64::new(1);

fn known() -> &'static RwLock<HashMap<i64, Weak<List>>> {
    static ALL: OnceLock<RwLock<HashMap<i64, Weak<List>>>> = OnceLock::new();
    ALL.get_or_init(RwLock::default)
}

/// The one with a number, while anybody has it.
pub(crate) fn numbered(n: i64) -> Option<Arc<List>> {
    known().read().ok()?.get(&n)?.upgrade()
}

/// The same for two values that are the same to a formula, and only for them.
pub fn alike(v: &Val) -> String {
    match v {
        v if v.is_empty() => String::new(),
        Val::Text(t) => format!("t{}", t.to_lowercase()),
        Val::Date(d) => format!("d{}", d * DAY),
        Val::Moment(m) => format!("d{m}"),
        Val::Number(n) => format!("n{}", n.text()),
        Val::Truth(b) => format!("b{b}"),
        Val::Empty => String::new(),
    }
}

impl List {
    /// Of these values.
    pub fn new(values: Vec<Result<Val, Why>>) -> Arc<Self> {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let list = Arc::new(Self { number, values, index: OnceLock::new() });
        if let Ok(mut k) = known().write() {
            k.retain(|_, w| w.strong_count() > 0);
            k.insert(number, Arc::downgrade(&list));
        }
        list
    }

    /// Of these, that no program names.
    pub fn loose(values: Vec<Result<Val, Why>>) -> Arc<Self> {
        Arc::new(Self { number: 0, values, index: OnceLock::new() })
    }

    /// By which a program names it.
    pub fn number(&self) -> i64 {
        self.number
    }

    /// The rows that hold what is the same as `v`.
    pub fn rows(&self, v: &Val) -> &[u32] {
        let index = self.index.get_or_init(|| {
            let mut out: HashMap<String, Vec<u32>> = HashMap::new();
            for (i, v) in self.values.iter().enumerate() {
                if let Ok(v) = v
                    && !v.is_empty()
                {
                    out.entry(alike(v)).or_default().push(i as u32);
                }
            }
            out
        });
        index.get(&alike(v)).map_or(&[], |r| r)
    }
}
