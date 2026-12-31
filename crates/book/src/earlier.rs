// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Earlier states of a workbook's file, kept in the program's own data.
//!
//! Before a file is written over for the first time after it was opened, or
//! for the first time on a day, it is put aside as it was. Each is a whole
//! file, sealed with the password if the workbook has one.
//!
//! ```text
//! earlier/<of the path>/about.json    which file they are of, and their names
//!                       <when>.ncwb   one, by the milliseconds since 1970
//! ```

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::UNIX_EPOCH;

use nucleus_crypto::sha256;
use serde::{Deserialize, Serialize};

use crate::computed::AHEAD;
use crate::desk::{Desk, Paper, canonical, io, private, put};
use crate::fault::Fault;
use crate::file::{self, Lock};

/// One that is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Earlier {
    /// When the file was written so, in milliseconds since 1970; its name.
    pub at: u64,
    /// The one the user gave it. Such a one is kept until they drop it.
    pub name: Option<String>,
    /// In bytes.
    pub size: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct About {
    path: PathBuf,
    names: BTreeMap<u64, String>,
}

const DAY: u64 = 86_400_000;

fn day(at: u64, ahead: i64) -> u64 {
    at.saturating_add_signed(ahead * 60_000) / DAY
}

/// Which of them are not kept any longer: of the last two days all are, but no
/// more than 20; for two weeks the last one of each day, for a year the last
/// one of each 30 days.
fn thin(all: &[u64], now: u64, ahead: i64) -> Vec<u64> {
    let today = day(now, ahead);
    let (mut seen, mut lately) = (HashSet::new(), 0);
    let mut newest = all.to_vec();
    newest.sort_unstable_by(|a, b| b.cmp(a));
    newest.retain(|at| {
        let old = today.saturating_sub(day(*at, ahead));
        let first = |seen: &mut HashSet<(bool, u64)>| {
            // Every one is the last of something wider too.
            let month = seen.insert((true, day(*at, ahead) / 30));
            seen.insert((false, day(*at, ahead))) && (old < 14 || month)
        };
        let last = first(&mut seen);
        lately += usize::from(old < 2);
        !(old < 2 && lately <= 20 || old < 365 && last)
    });
    newest
}

/// When a file was last written.
fn written(path: &Path) -> Option<u64> {
    let at = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
    at.duration_since(UNIX_EPOCH).ok().map(|d| d.as_millis() as u64)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

impl Desk {
    fn place(&self, path: &Path) -> PathBuf {
        let hash = sha256(path.as_os_str().as_encoded_bytes());
        let name: String = hash[..16].iter().map(|b| format!("{b:02x}")).collect();
        self.root().join("earlier").join(name)
    }

    fn about(&self, path: &Path) -> About {
        let read = std::fs::read(self.place(path).join("about.json")).ok();
        let about = read.and_then(|r| serde_json::from_slice(&r).ok());
        about.unwrap_or_else(|| About { path: path.into(), ..About::default() })
    }

    fn one(&self, path: &Path, at: u64) -> PathBuf {
        self.place(path).join(format!("{at}.ncwb"))
    }

    /// The earlier states kept of the file at `path`, the last one first.
    pub fn earlier(&self, path: &Path) -> Result<Vec<Earlier>, Fault> {
        let path = canonical(path)?;
        let about = self.about(&path);
        let Ok(there) = std::fs::read_dir(self.place(&path)) else { return Ok(vec![]) };
        let mut all = vec![];
        for e in there {
            let e = e.map_err(io)?;
            let name = e.file_name();
            let at = name.to_str().and_then(|n| n.strip_suffix(".ncwb")).and_then(|n| n.parse().ok());
            let Some(at) = at else { continue };
            let size = e.metadata().map_err(io)?.len();
            all.push(Earlier { at, name: about.names.get(&at).cloned(), size });
        }
        all.sort_by_key(|e| std::cmp::Reverse(e.at));
        Ok(all)
    }

    /// Puts the file at `path` aside as it is now, under a name if it has one.
    pub fn keep(&self, path: &Path, name: Option<&str>) -> Result<(), Fault> {
        let path = canonical(path)?;
        let _turn = self.turn()?;
        self.put_aside(&path, name)
    }

    fn put_aside(&self, path: &Path, name: Option<&str>) -> Result<(), Fault> {
        // Only a workbook is one of its states.
        file::mark(path)?;
        let folder = self.place(path);
        private(&folder).map_err(io)?;
        let at = written(path).ok_or_else(|| Fault::new("not_found", "the file has no time".into()))?;
        let to = self.one(path, at);
        if !to.exists() {
            // Whole, or not at all.
            let beside = to.with_extension("new");
            std::fs::copy(path, &beside).map_err(io)?;
            std::fs::rename(&beside, &to).map_err(io)?;
        }
        let mut about = self.about(path);
        if let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) {
            about.names.insert(at, name.chars().take(200).collect());
        }
        put(&folder.join("about.json"), &serde_json::to_vec(&about).expect("it is JSON")).map_err(io)
    }

    /// Drops one of them.
    pub fn drop_earlier(&self, path: &Path, at: u64) -> Result<(), Fault> {
        let path = canonical(path)?;
        let _turn = self.turn()?;
        std::fs::remove_file(self.one(&path, at)).map_err(io)?;
        let mut about = self.about(&path);
        about.names.remove(&at);
        put(&self.place(&path).join("about.json"), &serde_json::to_vec(&about).expect("it is JSON"))
            .map_err(io)
    }

    /// Before the file at `path` is written over: puts it aside if this is
    /// the first time for this opening, or today, and lets go of the oldest.
    pub(crate) fn before_saving(&self, path: &Path, first: bool) -> Result<(), Fault> {
        if self.settings()["earlier"] == false {
            return Ok(());
        }
        let Some(at) = written(path) else { return Ok(()) };
        let ahead = i64::from(AHEAD.load(Ordering::Relaxed));
        if !first && day(at, ahead) == day(now(), ahead) {
            return Ok(());
        }
        self.put_aside(path, None)?;
        let all: Vec<u64> =
            self.earlier(path)?.into_iter().filter(|e| e.name.is_none()).map(|e| e.at).collect();
        for at in thin(&all, now(), ahead) {
            let _ = std::fs::remove_file(self.one(path, at));
        }
        Ok(())
    }

    /// Seals them as the workbook's file is sealed now. One under yet another
    /// password stays as it is.
    pub(crate) fn seal_earlier(
        &self,
        path: &Path,
        had: Option<&Lock>,
        with: Option<&Lock>,
    ) -> Result<(), Fault> {
        for e in self.earlier(path)? {
            let one = self.one(path, e.at);
            match file::seal_again(&one, had, with) {
                Ok(()) | Err(file::Error::Locked | file::Error::WrongPassword) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    /// Opens one of them, only to be looked at. `with`: what the workbook
    /// itself is open with, so its password is not asked for again.
    pub fn open_earlier(
        &self,
        path: &Path,
        at: u64,
        password: Option<&str>,
        with: Option<&Lock>,
    ) -> Result<Paper, Fault> {
        let path = canonical(path)?;
        self.look_at(&self.one(&path, at), (path.clone(), at), password, with)
    }

    /// Puts one of them in the place of the file, which is put aside itself.
    /// Nobody may have it open.
    pub fn go_back(&self, path: &Path, at: u64) -> Result<(), Fault> {
        let path = canonical(path)?;
        let turn = self.turn()?;
        if self.in_use(&turn, &path)? {
            return Err(Fault::new("open_elsewhere", "that file is open".into()));
        }
        let from = self.one(&path, at);
        file::mark(&from)?;
        if path.exists() {
            self.put_aside(&path, None)?;
        }
        file::replace(&from, &path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_of_each_day_and_month_stay() {
        let now = 400 * DAY + 5000;
        // Every six hours, for a bit over a year.
        let all: Vec<u64> = (0..1600).map(|i| i * DAY / 4).collect();
        let gone: HashSet<u64> = thin(&all, now, 0).into_iter().collect();
        let left: Vec<u64> = all.iter().copied().filter(|a| !gone.contains(a)).collect();
        let of = |from: u64, to: u64| left.iter().filter(|a| (from..to).contains(&(400 - **a / DAY))).count();
        assert_eq!((of(0, 2), of(2, 14), of(365, 500)), (4, 12, 0), "{left:?}");
        assert!((11..=13).contains(&of(14, 365)), "{}", of(14, 365));
        // Thinned again, nothing more goes.
        assert_eq!(thin(&left, now, 0), Vec::<u64>::new());
        // The day is the user's.
        assert_eq!((day(DAY - 1, 0), day(DAY - 1, 60)), (0, 1));
        assert_eq!(day(1000, -60), 0);
        // Many in one day.
        let many: Vec<u64> = (0..50).map(|i| now - i).collect();
        assert_eq!(thin(&many, now, 0).len(), 30);
    }
}
