# Third-party material

Nucleus Workbook's own code is under AGPL-3.0-only ([LICENSE](LICENSE)).
What came from elsewhere:

- **nucleus**, the database and its client, is compiled in: the same
  holder's work, AGPL-3.0-only and MIT, with third-party material of its
  own ([list](https://github.com/davidsarosi92/nucleus/blob/main/THIRD_PARTY.md)).

- **The window's starters** in `app/linux/`, `app/macos/` and `app/windows/`, with the icon in them for now, are made by
  `flutter create` of [Flutter](https://github.com/flutter/flutter) 3.50.1: © 2014 The Flutter Authors, BSD-3-Clause
  ([text](LICENSES/BSD-3-Clause.txt)). Names and settings in them are ours.

- **The letters of a PDF** in `app/assets/fonts/` are [Noto Sans and Noto Sans Mono](https://github.com/notofonts/latin-greek-cyrillic):
  © 2022 The Noto Project Authors, under the SIL Open Font License 1.1 ([text](LICENSES/OFL-1.1.txt)). Taken over from
  nucleus workbench 0.8.0, `app/assets/fonts`.

## Compiled into the app

<!-- made by tools/third_party.py from here on -->

### Rust crates

| Crate | Version | Licence |
|---|---|---|
| [aho-corasick](https://crates.io/crates/aho-corasick) | 1.1.5 | Unlicense OR MIT |
| [aws-lc-rs](https://crates.io/crates/aws-lc-rs) | 1.20.0 | ISC AND (Apache-2.0 OR ISC) |
| [aws-lc-sys](https://crates.io/crates/aws-lc-sys) | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |
| [base64](https://crates.io/crates/base64) | 0.23.1 | MIT OR Apache-2.0 |
| [bitflags](https://crates.io/crates/bitflags) | 2.13.3 | MIT OR Apache-2.0 |
| [bumpalo](https://crates.io/crates/bumpalo) | 3.20.4 | MIT OR Apache-2.0 |
| [cfg-if](https://crates.io/crates/cfg-if) | 1.0.5 | MIT OR Apache-2.0 |
| [constant_time_eq](https://crates.io/crates/constant_time_eq) | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| [core_detect](https://crates.io/crates/core_detect) | 1.0.0 | MIT/Apache-2.0 |
| [crc32fast](https://crates.io/crates/crc32fast) | 1.5.6 | MIT OR Apache-2.0 |
| [deranged](https://crates.io/crates/deranged) | 0.5.9 | MIT OR Apache-2.0 |
| [encoding_rs](https://crates.io/crates/encoding_rs) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| [equivalent](https://crates.io/crates/equivalent) | 1.0.3 | Apache-2.0 OR MIT |
| [errno](https://crates.io/crates/errno) | 0.3.15 | MIT OR Apache-2.0 |
| [fastrand](https://crates.io/crates/fastrand) | 2.5.0 | Apache-2.0 OR MIT |
| [flate2](https://crates.io/crates/flate2) | 1.2.0 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom) | 0.4.4 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown) | 0.17.2 | MIT OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap) | 2.15.0 | Apache-2.0 OR MIT |
| [itoa](https://crates.io/crates/itoa) | 1.0.19 | MIT OR Apache-2.0 |
| [js-sys](https://crates.io/crates/js-sys) | 0.3.108 | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc) | 0.2.192 | MIT OR Apache-2.0 |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [log](https://crates.io/crates/log) | 0.4.35 | MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr) | 2.8.4 | Unlicense OR MIT |
| [multiversion_no_op](https://crates.io/crates/multiversion_no_op) | 1.0.0 | Apache-2.0 OR MIT |
| [nix](https://crates.io/crates/nix) | 0.32.0 | MIT |
| [num-conv](https://crates.io/crates/num-conv) | 0.2.2 | MIT OR Apache-2.0 |
| [once_cell](https://crates.io/crates/once_cell) | 1.21.4 | MIT OR Apache-2.0 |
| [pem](https://crates.io/crates/pem) | 4.0.1 | MIT |
| [pin-project-lite](https://crates.io/crates/pin-project-lite) | 0.2.19 | Apache-2.0 OR MIT |
| [powerfmt](https://crates.io/crates/powerfmt) | 0.2.1 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2) | 1.0.113 | MIT OR Apache-2.0 |
| [quick-xml](https://crates.io/crates/quick-xml) | 0.43.0 | MIT |
| [quote](https://crates.io/crates/quote) | 1.0.47 | MIT OR Apache-2.0 |
| [r-efi](https://crates.io/crates/r-efi) | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [rcgen](https://crates.io/crates/rcgen) | 0.14.12 | MIT OR Apache-2.0 |
| [regex](https://crates.io/crates/regex) | 1.13.2 | MIT OR Apache-2.0 |
| [regex-automata](https://crates.io/crates/regex-automata) | 0.4.19 | MIT OR Apache-2.0 |
| [regex-syntax](https://crates.io/crates/regex-syntax) | 0.8.12 | MIT OR Apache-2.0 |
| [rust_xlsxwriter](https://crates.io/crates/rust_xlsxwriter) | 0.107.0 | MIT OR Apache-2.0 |
| [rustix](https://crates.io/crates/rustix) | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [rustls](https://crates.io/crates/rustls) | 0.23.49 | Apache-2.0 OR ISC OR MIT |
| [rustls-pki-types](https://crates.io/crates/rustls-pki-types) | 1.16.0 | MIT OR Apache-2.0 |
| [rustls-webpki](https://crates.io/crates/rustls-webpki) | 0.103.17 | ISC |
| [scopeguard](https://crates.io/crates/scopeguard) | 1.2.0 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | MIT OR Apache-2.0 |
| [simd-adler32](https://crates.io/crates/simd-adler32) | 0.3.10 | MIT |
| [simdutf8](https://crates.io/crates/simdutf8) | 0.1.5 | MIT OR Apache-2.0 |
| [subtle](https://crates.io/crates/subtle) | 2.6.1 | BSD-3-Clause |
| [syn](https://crates.io/crates/syn) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn) | 3.0.12 | MIT OR Apache-2.0 |
| [tempfile](https://crates.io/crates/tempfile) | 3.27.0 | MIT OR Apache-2.0 |
| [time](https://crates.io/crates/time) | 0.3.55 | MIT OR Apache-2.0 |
| [time-core](https://crates.io/crates/time-core) | 0.1.9 | MIT OR Apache-2.0 |
| [tokio](https://crates.io/crates/tokio) | 1.55.1 | MIT |
| [typed-path](https://crates.io/crates/typed-path) | 0.13.0 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [untrusted](https://crates.io/crates/untrusted) | 0.9.0 | ISC |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen) | 0.2.131 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro) | 0.2.131 | MIT OR Apache-2.0 |
| [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support) | 0.2.131 | MIT OR Apache-2.0 |
| [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared) | 0.2.131 | MIT OR Apache-2.0 |
| [webpki-roots](https://crates.io/crates/webpki-roots) | 1.0.12 | CDLA-Permissive-2.0 |
| [windows-link](https://crates.io/crates/windows-link) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.101.0 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys) | 0.52.0 | MIT OR Apache-2.0 |
| [windows-targets](https://crates.io/crates/windows-targets) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm) | 0.52.6 | MIT OR Apache-2.0 |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc) | 0.52.6 | MIT OR Apache-2.0 |
| [yasna](https://crates.io/crates/yasna) | 0.6.0 | MIT OR Apache-2.0 |
| [zeroize](https://crates.io/crates/zeroize) | 1.9.2 | Apache-2.0 OR MIT |
| [zeroize_derive](https://crates.io/crates/zeroize_derive) | 1.5.0 | Apache-2.0 OR MIT |
| [zip](https://crates.io/crates/zip) | 9.10.1 | MIT |
| [zlib-rs](https://crates.io/crates/zlib-rs) | 0.6.10 | Zlib |
| [zmij](https://crates.io/crates/zmij) | 1.0.23 | MIT |
| [zopfli](https://crates.io/crates/zopfli) | 0.8.4 | Apache-2.0 |

### Flutter packages

Flutter itself is BSD-3-Clause. The app uses, each under the licence on its page:

- [code_assets](https://pub.dev/packages/code_assets) 2.2.0
- [ffi](https://pub.dev/packages/ffi) 2.2.0
- [file_selector](https://pub.dev/packages/file_selector) 1.1.0
- [hooks](https://pub.dev/packages/hooks) 2.2.0
- [intl](https://pub.dev/packages/intl) 0.20.3
- [material_ui](https://pub.dev/packages/material_ui) 1.14.0
- [pdf](https://pub.dev/packages/pdf) 3.14.0
