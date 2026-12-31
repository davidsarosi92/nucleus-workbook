# Nucleus Workbook

A spreadsheet with a real database beneath it, for people whose work lives in
Excel files.

> **It is being built, and there is no release yet.** What is still to come, and in
> which order, is in [PLAN.md](PLAN.md); how what is there works, in [DOCS.md](DOCS.md).
> For who uses it there is a [guide](docs/guide.md), also [in Hungarian](docs/guide.hu.md).

![The window as it is now](docs/screenshots/sheet.png)

- **A plain program with files.** A workbook is opened, edited and saved. No
  account, no network, no database to install.
- **Columns that know what they hold.** A price is a number and a deadline a
  date, so a mistyped value is told at once.
- **Working together, if you want it.** Several people edit at once, and go on
  without a connection. Off until you switch it on, over your own machines.
- **The way back.** Earlier states can be looked at, compared and brought back.

## The family

| | For |
|---|---|
| [nucleus](https://github.com/davidsarosi92/nucleus) | the database: developers and operators |
| [nucleus workbench](https://github.com/davidsarosi92/nucleus-workbench) | looking into databases: developers |
| **Nucleus Workbook** | everybody else, at a desk |

## Installing it

There is nothing to download yet. When there is, there will be packages for macOS, Windows and
Linux, needing no administrator, and the program will tell of newer versions itself. How they
are made: [docs/releasing.md](docs/releasing.md).

## Building it

Rust (the version in `rust-toolchain.toml` comes by itself) and Flutter 3.50.

```sh
cd app
flutter run -d macos    # or linux, windows
```

Changes: [CONTRIBUTING.md](CONTRIBUTING.md). Vulnerabilities are reported
privately: [SECURITY.md](SECURITY.md).

## Licence

Copyright © 2026 Dávid Sárosi. GNU Affero General Public License, version
3 only: see [LICENSE](LICENSE). What came from elsewhere is in
[THIRD_PARTY.md](THIRD_PARTY.md); how that is kept, in [PROVENANCE.md](PROVENANCE.md).
