# Nucleus Workbook — how it works

What is built. What is to be built is in `PLAN.md`.

## Parts

| | |
|---|---|
| `crates/book` | the engine beneath (`engine`), a workbook as one file (`file`; nothing in the window uses it yet), and the registry of commands (`Registry`, `Part`) |
| `crates/share` | working together: so far the rule by which two people's changes of one row meet (`merge`), and a device's way to its hub (`reach`) |
| `crates/hub` | the hub's port (`Door`) and certificates (`Identity`); nothing in the program opens it yet |
| `crates/ffi` | the C interface, and `library!`, which makes a program's library |
| `crates/library` | this program's library: the parts above. `--no-default-features` leaves working together out |
| `app` | the window, in Flutter. `hook/build.dart` builds the library and puts it into the app |

## Asking the core

A request and its answer are JSON. The command is in `do`; an answer is `ok` or `error`.

| Command | Answer |
|---|---|
| `parts` | the parts the core was put together from |
| `engine.version` | the version of the nucleus built in |

## A workbook as one file

An open workbook is a database in a folder. `file::save(&db, path, lock)` writes it as it is at one moment, while others go on writing, and
`file::load(path, password, &db)` fills a new database from it.

- **Saving** writes beside the old file, puts it on the disk, reads it back, and only then takes the old one's place. A program killed can leave `.<name>.saving-…` there.
- **In it** are the parts of a full nucleus backup, with hashes of each, so a file cut short or changed by accident is told. `file.rs` describes the format. Its extension is not decided.
- **A password** is made into a `Lock` once, which takes most of a second; `load` gives it back for the savings after. All but the head is sealed then. The database's folder is **not** encrypted.
- Without a password anyone can change a file so that it seems whole: what is loaded is not to be trusted by that.

| In `crates/book` | What it does |
|---|---|
| `tests/file.rs` | there and back, a password, damaged files, saving during work, killed while saving (`FILE_KILLS`), a full disk (`FILE_SMALL_DISK` names one of a few MB) |
| `examples/file.rs` | times, sizes and memory: `cargo run --release -p workbook-book --example file -- <new folder> <rows>` |

## Two people's changes of one row

`share::merge::by_cell(sheet)` gives the statements that set the rule on a sheet's table at the hub. Changes of
different cells both stay. Of two changes of one cell the first to arrive stays, and the hub notes the other in `wb_lost`:
author, sheet, row, column, and both values. A row deleted on one side and changed on the other: the later write is refused, and is in the
device's `nc_sync_refused`. Nothing in the window uses this yet.

| Test in `crates/share/tests` | What it does |
|---|---|
| `merge` | the rule, case by case |
| `random` | devices write while requests and answers are lost, late or doubled. `SYNC_RUNS=3000 cargo test --release -p workbook-share --test random`; a failure names its `SYNC_SEED` |
| `crash` | hub and devices killed while they work (not on Windows); `SYNC_KILLS` |
| `wait` | an own change goes while another session waits |

At the end all have the same rows, and each change is in once and over the value its author saw, or noted, or refused.

## The hub's door

`Door::open(&db, &identity, address)` lets devices in to a database of this process; `close` ends it: the port, and every connection.

- **`Identity`** is a certificate the hub makes for itself. It signs one for each device, whose name (CN) is the device's role at the hub.
- Only a device's certificate opens the door: not a password, not an administrator's certificate. Without TLS nothing is answered.
- **`share::reach::Way`** is what a device needs: where the hub is, the fingerprint of its certificate, and its own certificate and key.
- `shut_out` takes one device away: its sessions end and it cannot log in.
- A session that waits in `SYNC` when the door closes loses its connection at once, but its thread ends with the wait
  ([nucleus #86](https://github.com/davidsarosi92/nucleus/issues/86)).

| Test in `crates/hub/tests` | What it does |
|---|---|
| `door` | who is let in and who is not; closing; a lost device; silence |
| `bad_network` | devices sync over TLS through connections that break after some bytes, and a hub closed now and then. `NET_RUNS=300 cargo test --release -p workbook-hub --test bad_network`; a failure names its `NET_SEED` |

Two machines: `crates/hub/examples/machine.rs` says how. How quick it is, and what a history takes: `crates/hub/examples/measure.rs`.

## A program built on this one

Without a change here, another program can add to the core and to the window:

1. In Rust, a `Part` with its commands, and a library crate named `workbook` in `[lib]` that puts the parts
   together: `workbook_ffi::library!(parts)`. A name taken twice stops the program at its start, with the name.
2. In Flutter, `WorkbookApp(parts: [WorkbookPart(…)])` from `package:workbook/workbook.dart`.
3. In its `pubspec.yaml`, which library to build:

   ```yaml
   hooks:
     user_defines:
       workbook:
         workspace: ../        # where its Cargo.toml is
         crate: my-library
   ```

`crates/ffi/tests/another_program.rs` does the first of these in the tests.

## Texts

In `app/lib/l10n/*.arb`. `flutter gen-l10n` makes `words*.dart` of them, which are in the repository too: a program
built on this one takes the app as a package, and there nothing makes them. The checks tell if they are out of date.

## Checking

`python3 tools/check.py` runs what CI runs: what can run beside each other does.

## Pictures

`docs/screenshots` shows the window as it is, light, dark and in Hungarian. The window's test makes them, on macOS:

```sh
cd app
flutter test integration_test/app_test.dart -d macos --dart-define=SHOTS=$PWD/../docs/screenshots
```

A new page or dialog gets its picture in that test; a changed one is made again with the change. Only made-up data is in them.

## The nucleus built in

`Cargo.toml` names the release by its tag. To raise it: change the tag there, `cargo update`, run the checks,
`python3 tools/third_party.py`. A test compares the tag with what the engine says of itself.
