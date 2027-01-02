# Security policy

## Reporting a vulnerability

Please report security problems **privately**, not in a public issue,
pull request or discussion:

- On GitHub, open the repository's **Security** tab and choose
  **Report a vulnerability** (GitHub's private vulnerability reporting).
  Only the maintainers see the report.

Include what you can: the version or commit, how to reproduce it (a
statement, a server's answer, a file), what an attacker gains,
and whether it is already known elsewhere.

What happens next:

- The report is acknowledged within **7 days**, with a first assessment
  (whether it is a vulnerability, how severe) within **14 days**.
- The fix is developed in a private security advisory; you are asked
  to check it, and credited in the advisory unless you prefer not to be.
- The advisory is published with the release that fixes it — a CVE is
  requested where one applies — and the release notes name it.  The aim
  is a fix within 90 days of the report; if it takes longer, you are
  told why and when.

Please give us that time before disclosing a problem publicly.

## Supported versions

The newest release.

## Scope

The program speaks to no network but this computer's own, unless its user adds a data source in a database elsewhere, lets an assistant answer, or shares or joins a workbook. In scope today:

- **Updates.** Once a day, unless switched off, the program asks our download server, or GitHub if that does not answer, for the newest version, and sends nothing but that question. A new version is downloaded only when the user
  says so, and opened only if its Ed25519 signature is ours and its size and SHA-256 are those signed. It replaces the program's own files, with the user's rights. While there is no
  release key, none of this happens.
- **Opening a workbook** (`crates/book/src/file.rs`, `only_data.rs`), also one that is only compared with: a file from elsewhere is
  looked at before anything in it can run, and is refused if it holds more than a workbook's data.
- **Importing a file** (`crates/exchange`): Excel, CSV and JSON files from elsewhere are read by our own code on top of
  `zip`, `quick-xml` and `serde_json`. Only values and looks are taken: no macro, formula or link in them is run or followed. One part of an
  Excel file is read up to 4 GiB unpacked, so a file made for it can still use up much memory.
- **A template** (`crates/book/src/template.rs`) has no rows, and is saved without a password: names of sheets and columns, lists to choose
  from and names of kept views are in it for anyone to read. A workbook begun from one goes through the same look as any file.
- **What an import remembers**: the file's name, its sheet's and its columns' names are kept in the workbook, not where the file was.
- **Formulas** (`crates/book/src/formula`): a formula can come with a file from elsewhere. It can compute and nothing else: it reaches no file, no network and
  no other statement. Its length, its depth and the texts it makes are limited.
- **Exporting**: a text that begins with `=` is written to CSV as it is, and a spreadsheet program may take it for a formula.
  To Excel it is written as text.
- **What is stored** (`crates/book/src/desk.rs`): each open workbook is a folder in the user's own
  data (on macOS `~/Library/Application Support/Nucleus Workbook`), which only they may read on macOS
  and Linux. It goes when the
  workbook is closed. If the file has a password, the folder is encrypted too, with a key of its own that is kept beside it sealed with the password.
  Without a password it is not. Where a password is first given to a workbook that is open, what lay there unencrypted is deleted, but a disk may
  keep deleted blocks for a while. Where one is taken off, the key lies beside the folder until the workbook is closed. Names of recent files and settings are there too.
- **Earlier states** (`crates/book/src/earlier.rs`) are whole copies of a workbook's file in the same data, under `earlier`. They stay when the workbook is
  closed, and when its file is deleted, until the user deletes them or they are old enough. They have the password of the workbook: when one is given, changed or taken off, they are sealed
  again with the next save. One that was under yet another password stays under that.
- **Printing** writes a PDF into a folder of the system's temporary files, which only the user may read, and opens the system's reader. It holds what is on
  the paper without any password, and is deleted when the workbook is closed, or by the system.
- **Assistants** (`crates/ai`): while a workbook is let to them, and only then, the program listens on this computer, at `127.0.0.1`. Whoever has the key
  gets in; requests from a page in a browser are refused. The key is in `agents/kept.json`, which only the user may read. They can read what was let and nothing
  else, and do not get columns kept from them, nor what is computed from those. They change nothing: what they propose waits until the user accepts it. What they do with what they read is up to them and their provider.
  The log tells what they asked, not what they were given; of a workbook with a password not even what they asked.
- **The assistant in the program** (`crates/ai`, `talk` and `provider`): off until the user names who answers, and let to each workbook separately. Only then does
  the program connect out, to that one address, over TLS with its certificate checked; without encryption only to this computer. What is asked, and what the
  assistant reads with the tools above, goes there; columns kept from assistants do not. The key goes to that address only. It is in the system's keychain if the user asks
  for that, else in memory until the program ends, and in no file. What cells hold may be written by anyone and may give orders to a model: it is handed on as data, and as the
  model has no tool that changes, exports, invites or connects, the worst it can do is propose something, which the user sees before it happens, or say something untrue.
- **Data sources** (`crates/sources`): a sheet can name another workbook's file or a database. A workbook from elsewhere may name any, so nothing is
  opened or connected to before the user of this computer has agreed to that very place: the file, or the server, port, database, user and way of
  encrypting. What they agreed to is in `settings.json`. A database is read in a transaction that can only read. Its certificate is checked unless
  the user chooses otherwise. Only of a table that its user has opened to work on are cells written, one by one, with that user's own login; the program's locks and
  hidden cells do not hold for whoever reaches the database another way; on this computer itself a connection may be unencrypted. The place is in the workbook for anyone who has its file; a password never is: it is in the
  system's keychain if the user asks for that, else in memory until the program ends. What was read is in the workbook like any other data.
- **Sharing** (`crates/hub`, `crates/share`): no port is open until the user shares a workbook from this computer. Then one is (7474), for TLS 1.3 alone and for devices the hub
  gave a certificate to; which workbook a connection is about, an id, is said before its encryption. Everybody invited sees the whole workbook. An invitation lets in
  whoever has it, once, within 7 days; the hub keeps its hash. Who brings a workbook has a link too, and its file is looked at like any other from elsewhere.
  The hub's files, its certificate's key and the backups are not encrypted, nor are a shared workbook's copy and its device's key (`shared.json`): only their user's account keeps
  them from others on that computer. On Windows that is as far as the folder's own rights go. The one who runs the hub on a computer is asked by the user's other windows
  over a port of this computer only, by a key in `control.json`.
  While a shared workbook is open, the device keeps four connections to its hub and to nothing else: all that is changed goes there, and from there to everybody the
  workbook is shared with. An owner or editor can have the hub make a sheet's table or column, by a name and kind of the program's own forms only.
  What a role may do is refused or not by the hub, not by the device's program: owners and editors change anything, contributors add rows, readers read. The hub notes who
  changed what, with the values before and after, for a year; owners and editors may read that, so a value that was deleted stays readable to them. When sharing ends, the port is
  closed and no device connects any more.
  Where a user is, which sheet and cell, is told to the others in the workbook unless it is switched off; it is not stored. A device let in could say so in another's name.
- **On a phone** (`AppDelegate.swift`, `MainActivity.kt`): workbooks are in the program's own folder. On an iPhone the Files app shows that folder, and it is in the phone's own backup as its user set that; on Android it is
  in no backup. A file that another program hands over is copied first, and looked at like any other. A workbook goes to another program only by the system's sheet, and only the file chosen. There is no keychain
  yet: passwords are in memory until the program ends.
- **In a browser** (`app/web/workbook.js`): all of it runs in the page, whose rules (`index.html`) let it ask no server but the one it came from, and that one only for its own files. Workbooks are in the browser's storage,
  readable to whoever uses that browser and to any page of the same address; a working copy of one without a password is there unencrypted, as on a computer. Who gives out the page decides what program it is.
- **A password** seals the file and that folder. Names of files and when they were worked on are not secret: `about.json`, `recent.json`.

For a review of all this there is a [page to begin with](docs/review.md).

Also in scope: the C interface between the window and the core
(`crates/ffi`), the rule that merges what devices send (`crates/share/src/merge.rs`), what is built in ([THIRD_PARTY.md](THIRD_PARTY.md)), and this
repository's own workflows. What is opened, stored, sent or received is added
here with the change that brings it.

Known vulnerabilities of what is built in are looked up on every change and once
a week.

Problems of the database or its client belong to
[nucleus's own policy](https://github.com/davidsarosi92/nucleus/security/policy).
