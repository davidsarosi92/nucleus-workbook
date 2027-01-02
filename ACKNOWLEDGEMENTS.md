# Acknowledgements

Ideas taken from others, written here in our own code. Files that came from elsewhere are in
[THIRD_PARTY.md](THIRD_PARTY.md). A line is added when an idea is built in; § and milestone numbers are `PLAN.md`'s.

## Built

- **nucleus** — modules added through a registry, the core knowing nothing of them. `crates/book/src/registry.rs`; 0.1.
- **nucleus workbench** — a Rust core asked in JSON through two C functions, built by the app's own hook. `crates/ffi`, `app/hook`; 0.1.
- **nucleus workbench** — the window's pictures taken by its own test. `app/integration_test`; 0.2.
- **nucleus workbench** 0.8.0 — how charts are drawn once for the screen, a picture and paper, and their colours. `app/lib/src/chart.dart`; 2.8.
- **nucleus's documentation** — merging a row by its columns with a stored function; ours keeps the rest of the write and notes what came second. `crates/share/src/merge.rs`; 0.2.
- **nucleus's own sync tests** — random exchanges with answers lost, late and doubled, from their description. `crates/share/tests`; 0.2.

- **Microsoft Excel** — the names of functions and what they mean, in English and Hungarian, and which sign binds stronger. From its documentation. `crates/book/src/formula`; 2.1.
- **Microsoft Excel** and **Google Sheets** — names completed while a formula is typed, the parameter one is at, a colour for each thing it refers to, a click that names it. From using them. `crates/book/src/formula/help.rs`, `app/lib/src/formula.dart`; 2.3.

- **Microsoft Excel** — what each of the 65 functions of 6.3 does, and their names. From its documentation. `crates/book/src/formula/more.rs`; 6.3.
- **nucleus** 0.5.8, `drivers/js/src/wasm.ts` — our own work: how a page carries a request to WebAssembly, its clock and console. `app/web/workbook.js`; 6.3.

## In the plan

Nothing at the moment.
