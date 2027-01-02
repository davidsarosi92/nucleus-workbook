// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The C interface between a program's window and the core.
//!
//! A request and its answer are JSON: `{"do": "engine.version"}` gives
//! `{"ok": "…"}`, or `{"error": "…", "code": "…", "with": {…}}`: a text for
//! whoever builds the program, and what the window makes its words of. A program makes its library of this
//! with [`library!`], which names the parts it is put together from.

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::{Value, json};
use workbook_book::Fault;
pub use workbook_book::{Registry, Taken};

/// Answers a request's bytes. `registry` is `Err` where the parts did not go
/// together, which then is the answer to everything.
pub fn answer(registry: &Result<Registry, Taken>, request: &[u8]) -> Vec<u8> {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let r = registry.as_ref().map_err(|e| Fault::from(e.to_string()))?;
        let q: Value = serde_json::from_slice(request).map_err(|e| Fault::from(e.to_string()))?;
        r.answer(&q)
    }))
    .unwrap_or_else(|_| Err(Fault::new("bug", "the core failed (a bug)".into())));
    match r {
        Ok(v) => json!({ "ok": v }),
        Err(f) => json!({ "error": f.text, "code": f.code, "with": f.with }),
    }
    .to_string()
    .into_bytes()
}

/// Gives bytes to the caller, who gives them back to [`take`].
///
/// # Safety
/// `len` points to a writable length.
pub unsafe fn give(bytes: Vec<u8>, len: *mut usize) -> *mut u8 {
    let b = bytes.into_boxed_slice();
    // SAFETY: as the caller promises.
    unsafe { *len = b.len() };
    Box::into_raw(b).cast()
}

/// Frees what [`give`] gave.
///
/// # Safety
/// `data` and `len` are what one `give` gave, and are not used again.
pub unsafe fn take(data: *mut u8, len: usize) {
    if !data.is_null() {
        // SAFETY: made by `give`, from a boxed slice of this length.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(data, len)) });
    }
}

/// Makes the C functions of a program's library, `workbook_call` and
/// `workbook_free`, and `workbook_room`, which WebAssembly needs. It is given a function that puts the parts together:
///
/// ```
/// use workbook_ffi::{Registry, Taken};
///
/// fn parts() -> Result<Registry, Taken> {
///     let r = Registry::new()?;
///     // r.add(&MyPart)?;
///     Ok(r)
/// }
/// workbook_ffi::library!(parts);
/// # fn main() {}
/// ```
#[macro_export]
macro_rules! library {
    ($parts:path) => {
        /// Answers a request; the answer is given back to `workbook_free`.
        ///
        /// # Safety
        /// `request` points to `request_len` readable bytes, `len` to a
        /// writable length.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn workbook_call(
            request: *const u8,
            request_len: usize,
            len: *mut usize,
        ) -> *mut u8 {
            static PARTS: ::std::sync::OnceLock<Result<$crate::Registry, $crate::Taken>> =
                ::std::sync::OnceLock::new();
            // SAFETY: as the caller promises.
            let request = unsafe { ::std::slice::from_raw_parts(request, request_len) };
            // SAFETY: as the caller promises.
            unsafe { $crate::give($crate::answer(PARTS.get_or_init($parts), request), len) }
        }

        /// Room for a request, where the caller has no memory in common with
        /// the library: a browser's page. It is given back to `workbook_free`.
        #[unsafe(no_mangle)]
        pub extern "C" fn workbook_room(len: usize) -> *mut u8 {
            ::std::boxed::Box::into_raw(::std::vec![0u8; len].into_boxed_slice()).cast()
        }

        /// Frees an answer, or the room for a request.
        ///
        /// # Safety
        /// `data` and `len` are one answer's or one room's, and are not used again.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn workbook_free(data: *mut u8, len: usize) {
            // SAFETY: as the caller promises.
            unsafe { $crate::take(data, len) }
        }
    };
}
