# Nucleus Workbook

A spreadsheet with a real database beneath it, for people whose work lives in
Excel files.

> **It is a preview.** Keep backups of what matters. Until the first stable release, an update may not work, and has to be installed by hand. “Nucleus” is a code name: the program will have another name. What is still to come, and in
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

macOS and Linux:

```sh
curl -fsSL https://download.workbook.nucleusdb.org/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://download.workbook.nucleusdb.org/install.ps1 | iex
```

Neither needs an administrator. Or download a package from
[the releases](https://github.com/davidsarosi92/nucleus-workbook/releases):
`.dmg` for macOS, `.msi` for Windows, `.deb` or `.rpm` for Linux.

The packages are not signed by Apple or Microsoft yet, so what a browser
downloaded is warned of at its first start. On macOS: **System Settings →
Privacy & Security → Open Anyway**; on Windows: **More info → Run anyway**.

It tells when there is a newer version, and replaces itself when you say so.
Each update is checked against a key built into the program.

## Building it

Rust (the version in `rust-toolchain.toml` comes by itself) and Flutter 3.50.

```sh
cd app
flutter run -d macos    # or linux, windows, an iPhone, an Android phone
```

For a browser, `python3 tools/web.py` makes `app/build/web`, which any web server gives out. There are no packages for phones and no page of it yet: see
[Phones and browsers](DOCS.md#phones-and-browsers).

Changes: [CONTRIBUTING.md](CONTRIBUTING.md). Vulnerabilities are reported
privately: [SECURITY.md](SECURITY.md).

## Licence

Copyright © 2026 Dávid Sárosi. GNU Affero General Public License, version
3 only: see [LICENSE](LICENSE). What came from elsewhere is in
[THIRD_PARTY.md](THIRD_PARTY.md); how that is kept, in [PROVENANCE.md](PROVENANCE.md).
