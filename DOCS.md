# Nucleus Workbook — how it works

What is built. What is to be built is in `PLAN.md`.

## Parts

| | |
|---|---|
| `crates/book` | the engine beneath (`engine`), and the registry of commands (`Registry`, `Part`) |
| `crates/share`, `crates/hub` | places for working together; nothing in them yet |
| `crates/ffi` | the C interface, and `library!`, which makes a program's library |
| `crates/library` | this program's library: the parts above. `--no-default-features` leaves working together out |
| `app` | the window, in Flutter. `hook/build.dart` builds the library and puts it into the app |

## Asking the core

A request and its answer are JSON. The command is in `do`; an answer is `ok` or `error`.

| Command | Answer |
|---|---|
| `parts` | the parts the core was put together from |
| `engine.version` | the version of the nucleus built in |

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

## The nucleus built in

`Cargo.toml` names the release by its tag. To raise it: change the tag there, `cargo update`, run the checks,
`python3 tools/third_party.py`. A test compares the tag with what the engine says of itself.
