# Third-party material

Nucleus Workbook's own code is under AGPL-3.0-only ([LICENSE](LICENSE)).
What came from elsewhere:

- **nucleus**, the database and its client, is compiled in: the same
  holder's work, AGPL-3.0-only and MIT, with third-party material of its
  own ([list](https://github.com/davidsarosi92/nucleus/blob/main/THIRD_PARTY.md)).

- **The window's starters** in `app/linux/`, `app/macos/` and `app/windows/`, with the icon in them for now, are made by
  `flutter create` of [Flutter](https://github.com/flutter/flutter) 3.50.1: © 2014 The Flutter Authors, BSD-3-Clause
  ([text](LICENSES/BSD-3-Clause.txt)). Names and settings in them are ours.

## Compiled into the app

<!-- made by tools/third_party.py from here on -->

### Rust crates

| Crate | Version | Licence |
|---|---|---|
| [aho-corasick](https://crates.io/crates/aho-corasick) | 1.1.5 | Unlicense OR MIT |
| [cfg-if](https://crates.io/crates/cfg-if) | 1.0.5 | MIT OR Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom) | 0.4.4 | MIT OR Apache-2.0 |
| [itoa](https://crates.io/crates/itoa) | 1.0.19 | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc) | 0.2.192 | MIT OR Apache-2.0 |
| [memchr](https://crates.io/crates/memchr) | 2.8.4 | Unlicense OR MIT |
| [proc-macro2](https://crates.io/crates/proc-macro2) | 1.0.113 | MIT OR Apache-2.0 |
| [quote](https://crates.io/crates/quote) | 1.0.47 | MIT OR Apache-2.0 |
| [r-efi](https://crates.io/crates/r-efi) | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| [regex](https://crates.io/crates/regex) | 1.13.2 | MIT OR Apache-2.0 |
| [regex-automata](https://crates.io/crates/regex-automata) | 0.4.19 | MIT OR Apache-2.0 |
| [regex-syntax](https://crates.io/crates/regex-syntax) | 0.8.12 | MIT OR Apache-2.0 |
| [serde](https://crates.io/crates/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) | 1.0.157 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn) | 3.0.12 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [zmij](https://crates.io/crates/zmij) | 1.0.23 | MIT |

### Flutter packages

Flutter itself is BSD-3-Clause. The app uses, each under the licence on its page:

- [code_assets](https://pub.dev/packages/code_assets) 2.2.0
- [ffi](https://pub.dev/packages/ffi) 2.2.0
- [hooks](https://pub.dev/packages/hooks) 2.2.0
- [intl](https://pub.dev/packages/intl) 0.20.3
- [material_ui](https://pub.dev/packages/material_ui) 1.14.0
