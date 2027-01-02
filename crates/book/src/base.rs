// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What a browser does not have as a computer does: threads, locks of files,
//! and a file system that knows a path's one name. There the program is
//! WebAssembly in one page, and its files are the page's.

#[cfg(not(target_os = "wasi"))]
pub use nucleus_embedded::Database;

#[cfg(target_os = "wasi")]
pub use page::Database;

use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

/// A file held, so that nobody else holds it.
pub(crate) struct Hold {
    _file: File,
    #[cfg(target_os = "wasi")]
    path: PathBuf,
}

impl Hold {
    /// Waits until it is free.
    pub fn wait(path: &Path) -> io::Result<Self> {
        let f = File::create(path)?;
        #[cfg(not(target_os = "wasi"))]
        f.lock()?;
        // One thread: who waited would wait for itself.
        #[cfg(target_os = "wasi")]
        page::hold(path)?;
        Ok(Self::of(f, path))
    }

    /// Not if somebody has it.
    pub fn now(path: &Path) -> Result<Self, TryLockError> {
        let f = File::create(path).map_err(TryLockError::Error)?;
        #[cfg(not(target_os = "wasi"))]
        f.try_lock()?;
        #[cfg(target_os = "wasi")]
        page::hold(path)?;
        Ok(Self::of(f, path))
    }

    fn of(file: File, path: &Path) -> Self {
        #[cfg(not(target_os = "wasi"))]
        let _ = path;
        Self {
            _file: file,
            #[cfg(target_os = "wasi")]
            path: path.into(),
        }
    }
}

#[cfg(target_os = "wasi")]
impl Drop for Hold {
    fn drop(&mut self) {
        page::let_go(&self.path);
    }
}

/// A path's one name.
#[cfg(not(target_os = "wasi"))]
pub(crate) fn one_name(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize()
}

/// The page's files have no links, and the window names them whole.
#[cfg(target_os = "wasi")]
pub(crate) fn one_name(path: &Path) -> io::Result<PathBuf> {
    std::fs::metadata(path)?;
    Ok(path.into())
}

/// This run of the program, among those running.
pub(crate) fn run() -> u32 {
    if cfg!(target_os = "wasi") { 0 } else { std::process::id() }
}

#[cfg(target_os = "wasi")]
mod page {
    use std::collections::HashSet;
    use std::fs::TryLockError;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, PoisonError};

    use nucleus_kv::{Kv, Options};

    static HELD: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

    pub fn hold(path: &Path) -> Result<(), TryLockError> {
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        match held.get_or_insert_default().insert(path.into()) {
            true => Ok(()),
            false => Err(TryLockError::WouldBlock),
        }
    }

    pub fn let_go(path: &Path) {
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        held.get_or_insert_default().remove(path);
    }

    /// The embedded edition keeps a folder in files the page opened ahead;
    /// ours are files as anywhere.
    pub struct Database(Arc<dyn Kv>);

    impl Database {
        pub fn open(path: &str, options: &str) -> Result<Self, String> {
            let memory = path == nucleus_embedded::MEMORY;
            let options = nucleus_embedded::options(options, memory)?;
            if memory {
                let db = nucleus_kv::Database::open_in_memory(options).map_err(|e| e.to_string())?;
                return Ok(Self(Arc::new(db)));
            }
            Self::open_with(path, options)
        }

        pub fn open_with(path: &str, options: Options) -> Result<Self, String> {
            let e = |e: &dyn std::fmt::Display| format!("{path}: {e}");
            std::fs::create_dir_all(path).map_err(|x| e(&x))?;
            Ok(Self(Arc::new(nucleus_kv::Database::open(path, options).map_err(|x| e(&x))?)))
        }

        pub fn kv(&self) -> Option<Arc<dyn Kv>> {
            Some(Arc::clone(&self.0))
        }
    }
}
