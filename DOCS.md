# Nucleus Workbook — how it works

What is built. What is to be built is in `PLAN.md`.

## Parts

| | |
|---|---|
| `crates/book` | an open workbook (`Workbook`), what can be changed in it (`Change`), the engine beneath (`engine`), a workbook as one file (`file`), and the registry of commands (`Registry`, `Part`) |
| `crates/exchange` | files of other programs: Excel, CSV and JSON in (`excel`, `plain`), these and SQL out (`out`), what looks are called there (`looks`) |
| `crates/ai` | assistants: the gate those from outside come in by (`gate`), what any can ask (`tools`), what they propose (`propose`), the one in the program (`talk`) and who answers in it (`provider`), and `workbook-mcp`, for those that start a program |
| `crates/keys` | the system's keychain, for passwords and keys |
| `crates/sources` | sheets that show another workbook's or a database's table: where from (`place`), reading a database (`database`) |
| `crates/share` | working together: so far the rule by which two people's changes of one row meet (`merge`), a device's way to its hub (`reach`), invitations (`link`), and a device's copy of a workbook (`copy`) |
| `crates/hub` | the hub (`Host`): the workbooks shared, with whom, its port (`Door`), certificates (`Identity`) and backups; run by a window or as a service (`run`, the program `nucleus-workbook-hub`) |
| `crates/ffi` | the C interface, and `library!`, which makes a program's library |
| `crates/library` | this program's library: the parts above. `--no-default-features` leaves working together, assistants and data sources out |
| `app` | the window, in Flutter. `hook/build.dart` builds the library and puts it into the app; in a browser `web/workbook.js` holds the core instead (Phones and browsers) |

## Asking the core

A request and its answer are JSON. The command is in `do`; an answer is `ok`, or `error` with a text for programmers, a lasting `code` and,
in `with`, what the window needs besides to say it in the user's language.

| Command | Answer |
|---|---|
| `parts` | the parts the core was put together from |
| `program.version`, `engine.version` | the version of the core, and of the nucleus built in |
| `book.new` | a new workbook's number, `book` in all below; with a first sheet if `sheet` names one, or as the file at a `path` begins, or as the program's own `template` in a `language` |
| `book.save_template` to a `path` | the workbook without its rows |
| `book.open` a `path`, with a `password` or null | the same: what a killed program left of it, or the file. Codes `locked` and `wrong_password` ask for a password |
| `book.recover` a `left`, with a `password` or null | the same, for one of `desk.left` |
| `book.save`, to another `path` or null, `over` or not | code `changed_outside`: the file is not as this workbook left it, and only `over` writes there |
| `book.password` | sets the `password`, or with null takes it off; the file has it after the next save |
| `earlier.list` of a `path` | the earlier states kept of that file: each when it was written (`at`, milliseconds since 1970), its `name` or null, its `size` |
| `earlier.keep` of a `path`, a `name` or null | puts the file aside as it is now |
| `earlier.open` of a `path`, `at`, a `password` or null, and the `book` itself if it is open | the state as a workbook that is only looked at; `book.describe` tells `earlier`, which file and when |
| `earlier.go_back` of a `path`, `at` | that state becomes the file, and the file is put aside. Nobody may have it open |
| `earlier.drop` of a `path`, `at` | deletes it |
| `book.describe` | its sheets and columns, what `undo` and `redo` would take back or do again, and in `file` its path and whether it is saved, read only, recovered |
| `book.change` with a `change` | the ids of what is `new`. A change is done whole or not at all |
| `book.undo`, `book.redo` | whether there was anything |
| `book.close` | code `unsaved` if something would be lost, unless `lose` |
| `desk.left` | what killed programs left unsaved; `desk.forget` a `left` throws one away |
| `desk.recent`, `desk.settings`, `desk.set` a `name` to a `value` | files opened lately; what the user set |
| `desk.at` a `folder` | the data is kept there: for tests, as is `NUCLEUS_WORKBOOK_DATA` in the environment |
| `desk.clock` with `ahead` | how many minutes the user's clock is before the world's, for `TODAY` and `NOW` |
| `formula.functions` in a `language` | the register: each function's `id`, `name`, `english` name, `category`, `text`, `params`, an `example`, and whether it takes many `rows` |
| `formula.read` of a `text` in a `language`, on a `sheet`, as the formula of a `column` or null, or as a `summary` | as it is `stored`, in no language, and what kind it `gives`; or a code with the place in the text, `at` and `length`. |
| `formula.show` of one `stored`, on a `sheet`, in a `language` | as its user reads it |
| `formula.help` for a `text` with the `caret` after so many letters, at a `row`, `column` | for one not finished too: `marks`, its parts for the colours; `offers` for the `word` at the caret, and whether the first is to be chosen (`choose`); the `call` the caret is in and which parameter is `now`; the `result` in this row |
| `view.formula` of a `text` at a `row`, `column`, `whole` or not, `over` or not | writes it. If it names no column, what it gives (answer `null`); else it is the column's (`true`) if that is empty or computed, and in any other the cell's (`false`); `whole` says which it is to be. Code `column_has_values`: only `over` puts a column's over what was typed |
| `view.below` in a `language` | for each column seen what stands below it, or `null`: as it is `shown`, or `why` there is nothing, the formula's `text`, whether it is of `every` row, and how many cells are `left` out of it. The workbook can be written into meanwhile |
| `view.left_out` of a `row` (none: what stands below) and a `column` | the cells its formula takes as empty: their `count`, the first of them as `some` (the `row` and place where it is `seen`, `null` if it is not; `of`, the row's first value; `column`, `value`, whether `hidden`, and `near`: named by the formula itself, not only through another), and what it would be `with` them, `null` if a hidden one is among them |
| `view.open` on a `sheet` | a `view`, and the `count` of its rows |
| `view.rows` of a `view`, `from`, `count` | the `count` of all rows, and the `rows` asked: each its id, then its values as texts in the order of the columns, `null` where empty |
| `view.find` a `row` | which one it is in the view |
| `view.close` | |
| `view.rows` with a `language` (`hu`, `en`) and a `limit` | the same as they are shown, cut after so many characters; `reasons` why formulas have no value, and `own`: the cells with something of their own, each row, column and formula, `null` for a value typed over a formula, and `left`: the cells whose formula something is left out of, each row and column. A hidden value is `•••` |
| the same | also `reasons`: which row and column of those asked has no result, a code, and why in words |
| `view.enter` of `cells` at a `top`, `left` | writes a block; rows and columns beyond the last are made |
| `view.try_row` of a `row` (null: a new one), `cells` by column, in a `language` | writes nothing: what each computed column would hold then, `shown`, or `why` it would have no value |
| `view.write_row` of a `row` (null: a new one), `cells` by column | writes them in one change; code `wrong_fields` with `fields`: what is wrong, by column |
| `view.paste` of a `text` at an area `at` | the area it went to |
| `view.fill` of an area `to` from one in it, `from` | numbers and days go on by their steps, the rest is repeated |
| `view.empty`, `view.copy` of an area `at`, `cut` or not | nothing; the text for the clipboard. Pasted into the same calculation sheet, that text brings its formulas |
| `view.merged` | on a calculation sheet the areas of merged cells |
| `view.merge` of an area `at`, or `apart` | code `merge_loses` with the `count` of cells whose values would go, unless `over` |
| `view.frame` around an area `at` with a `line` | on a calculation sheet; `null` takes it away |
| `view.repeat` of an area `from` over another, `to` | on a calculation sheet; formulas name what is as far from them |
| `view.insert_rows` `at` a row, `count`; `view.delete_rows` `from`, `to` | |

| `view.look` of a `look` | how many rows are seen; kept in the file as how the sheet was last looked at |
| `view.different` of a `column` | its different `values`, each with its `count`, and whether that is `all` within the `limit` |
| `view.search` for `sought` from a `row`, `column`, `back` or on | the next cell's row and column, round the end; or null |
| `view.replace` of `sought` by `with`, `at` one cell or in all | in how many cells |
| `view.preview_kind`, `view.set_kind` of a `column` to a `kind` | how many values, and the first `some` as they were and would be; or the error with the cells in the way |
| `view.names` from a `row` | the row is gone, and is the columns' names |
| `file.look` at a `path`, `how` | what it would become: its `sheets` with their `names` row, `columns`, a `sample`, what is `left_out` and the `checks`; of a CSV file also its `csv`. With a `book`, in `known` the sheet it came into before |
| `agents.tend` | opens the gate for assistants if a workbook was let; at the program's start |
| `agents.allow` of a `book`, `yes` or not | lets assistants read it; one with a file whenever that is open |
| `agents.status` of a `book` | whether it is `allowed`; the columns `withheld`; the `way` in while the gate is open (`url`, `key`); the `recent` things assistants did |
| `agents.renew` | a new key: whoever has the old one is out |
| `proposals.count`, `proposals.show` of a `book` | how many changes wait; each with its `id`, `who` proposed it, `what` it is, what it `was` and its `value`, which others it `needs`, and whether it is `gone` because the workbook has changed |
| `proposals.accept`, `proposals.decline` of `ids` | accepting is one step to undo; cells that have changed since are left, and told in `stale` |
| `ai.settings`, `ai.set`, `ai.limit`, `ai.models` | who answers (`provider`: `dialect`, `address`, `model`), whether there is a `key`, never the key itself; what was used this month and may be |
| `ai.allow` of a `book`, `yes` or not | lets the assistant in the program read it |
| `ai.say` of a `book`, a `text`, `at` what the user looks at | asks it; answers when it is ready, so it is called beside the window. `ai.talk` tells meanwhile what was said and done, `ai.stop` stops it, `ai.forget` begins anew |
| `view.looked_over` of a `view`, `at` cells | what an assistant filled in there counts as the user's |
| `summary.likely` of `columns` of a `view` | the summary one likely wants of what is seen: for `add_summary` |
| `summary.read` of a `sheet` that is a summary, `limit` | its numbers as they are now: `values`, the columns `across`, `lines` with their `keys` and `cells` (by the columns across, then of all), `total`, and the `count` of lines. Each key has the `filter` that lets its rows through |
| `states.compare` of a `book` `with` another open one, in a `language`, with a `limit` of rows | for each sheet its `state` (`new`, `gone`, `changed`, `same`), and in `of` how many rows are `new`, `gone`, `changed`, `same`, the `columns` that differ and the `rows`, with their `cells` as each `is` and `was`; `by` what rows were matched: `id`, a `column` (the `key`), or `whole` |
| `column.choices` of a `column` whose rules have a `from`, in a `language`, with `sought` in them | the `values` of the column it is from, each once, and whether that is `all` within 200 |
| `column.beside` of such a `column` | the other columns of that sheet |
| `column.bring_over` of such a `column`, the `other`, in a `language` | a new column after it, with an `XLOOKUP`; its id |
| `states.take_back` of a `book` `with` another, `what` | makes something of it as it is in the other, in one change: a `sheet`, a `column`, or `rows` (`changed` with the columns, `new`, `gone`). Code `cannot_come_back`: it is not there any more |
| `sources.look` at a place, `from`, with a `password` and whether to `keep` it | what can be shown there: a file's sheets (`id`, `name`), a database's tables (`schema`, `name`). It is what agrees to the place |
| `sources.add` to a `book`, `from`, maybe to `work` on it, with a `name`, `every` so many minutes or null | the new `sheet`; in `is` how many rows are `new` and values `unfit`; the columns `left_out` |
| `sources.renew` of a `sheet`, maybe `from` another place | in `is` how many rows are `new`, `changed`, `gone`, or null if a file is as it was. Codes `not_agreed` unless `agree`, `needs_password`, `unreachable`, `no_file`, `no_table` |
| `sources.send` of a `sheet` | writes into the database what waits; how many `waits` still, and how many `asks`. `sources.waits` only counts them |
| `sources.questions` of a `sheet` | one's own values that were not taken: `row`, `column`, `name` of the row, `was`, `mine`, `now`, `why` it was refused, or `gone`, the key of a row that is no longer there |
| `sources.answer` with `which`, a list of `[row, column, now]`, and `over` | writes one's own where the cell still holds `now`, or lets them go |
| `sources.every` of a `sheet`, `sources.unlink` | how often the window reads it again; the sheet becomes one like any other |
| `page.fill` of a `view` by a `form`, `from`, `count`, in a `language` | for each row the text of each block, `null` where a line has only empty places |
| `book.compare` of a `path`, `how`, its sheet `at` | how it differs from the sheet it goes `into`: how many are `new`, `changed`, `same`, `gone`, the first of them, and by which `key` |
| `file.forget` | lets go of what `file.look` read |
| `book.import` of a `path`, `how` | the ids of the `new` sheets, and of those that were `there`; one change |
| `book.export` to a `path` of `what` | `notes`: how many numbers were `rounded` and texts `cut`, as Excel holds no more |
| `value.read` of a `text`, `value.show` of a `value`, by `kind` and `language` | the one in the form of the other; shown by a `style` if one is given |
| `view.rows` with `styled` | also `styles`, the different ones, and `looks`: for each row which of them each cell has, or `null` if none |
| `view.style` of an area `at` a `level`, `set` | sets properties there; `null` takes one away |
| `view.clear_style` of an area `at` a `level` | takes away what is set there and within it, but no lock |
| `view.style_of` a `row`, `column` | the cell's `style`, and `from` which level each property of it is |

A `look` has, each of them if wanted, `sort` (`column`, `down`), `filters` (`column` and what its cells have to be, `is`: `one_of`, `containing`, `not_containing`,
`between`, `empty`, `not_empty`), `hidden` columns, how many are `frozen`, `widths`, and how many `lines` high the rows are. `book.change` keeps one by name with `save_view`, and `delete_view` drops it.

`set_condition` of a `sheet` gives `columns`, or whole rows if none is named, a `style` where the formula in `text` is
true; with an `id` it changes one. An earlier one wins over a later one, and the cell's own look over both.
`set_named` keeps a `style` under a `name`; a cell has it by the property `named`, the look's id. `delete_condition`
and `delete_named` drop them. `book.describe` lists `conditions` by sheet, and `named`. The switches `locked`,
`hidden`, `formula_hidden` and `left_out` are properties as well, at every level; `not_for_ai` is one of whole columns, sheets or the workbook.

`how` of a file has the `language` of the window, the name of a `column` without one, for CSV `separator`, `written` (the language of its numbers) and `encoding` if they are not
to be found out, and in `sheets`, by their numbers, what is to be otherwise: `leave`, the `names` row, `kinds` of columns, `loose` ones whose misfits become empty, `no_doubles`, and
`into`: a `sheet`, by which `key` rows are the same (`whole` or a `column`), and whether to `delete` what is gone. `what` is exported has a `kind`: `excel` with a `language` and maybe
`sheets`, or one `view` as `csv` (`separator`, `language`), `json` or `sql`, with `all` or only what is seen.

A summary is a sheet of its own kind (`add_summary` with a `shape`, `set_summary`; `crates/book/src/summary.rs`): `of` a sheet it `ask`s for `rows` (groups, one within another: a `column`, dates `by`
`year`, `quarter`, `month`, `week`, `day`), one group `across`, `values` (`"rows"`, `{"of": {"by": "sum", "column"}}`), `filters` as in a look, an `order` by a value; its `chart` has a `kind` (`bars`, `columns`, `lines`,
`shares`) and the `value` it shows. Only the shape is kept, never the numbers. Colours and drawing are in `app/lib/src/chart.dart`: eight colours in a fixed order, checked for the colour-blind;
what has no room is one together where it adds up, and is told where it does not.

A slice is a sheet of some rows and columns of another (`add_slice` `of` a sheet with a `look`, `set_slice`; `crates/book/src/slice.rs`). Only the look's `filters`, `sort` and `hidden` are kept, never rows:
a window over it is one over the other's rows, so whatever is done through a `view` is done there. `sheet_of` a window is the sheet that has the rows, `tab_of` the slice. What a user filters and hides in it comes
on top. A new row gets the value of a filter that lets through a single one. `columns`, `pages` and `conditions` of it in `book.describe` are the other's; its `form`, its views and its last look are its own. A
summary can be of a slice; formulas read the whole sheet. It is gone while its sheet is, and comes back with it.

Two states are compared by `crates/book/src/compare.rs`. Sheets, columns and rows are the same if their ids are; between files of different origin sheets and columns meet by name, and rows by the first
column in which no value comes twice. Looks and the order of rows are not compared.

A form (`set_form` of a `sheet`, `form` null for none; `crates/book/src/card.rs`) has `fields`, from top to bottom: each a `column`, and if there is any, a `heading` above it, a `label` instead of the column's name, and `help` below it. A
column that is not among them is not in the form. `book.describe` has it as the sheet's `form`. A device that joined a workbook before there were forms has no table kept in step for them: a form arranged there is not seen by others until it joins anew.

A page (`set_page` of a `sheet`, `delete_page`; `crates/book/src/page.rs`) has a `form`: the `paper`, `lying` or not, how many are `across` and `down`, `margin_x`, `margin_y`, `gap_x`, `gap_y` and `pad` in millimetres, and
`blocks`: a `text`, a `line` or a `space`, with a `size`, `bold`, `align`. In a text `{Price}` is the row's value and `{today}` the day; `{{` is a brace. They are kept by the column's id, so a renamed column stays in its place.
`app/lib/src/pages.dart` lays them out once, for the PDF and for what is seen while it is written.

A place, `from`, has a `kind`: `book` with a `path` and a `sheet`, or `postgres` or `nucleus` with `host`, `port`, `database`, `user`, `tls` (`verify`, `unverified`, `off`), `schema` and `table`.
A sheet's `link` in `book.describe` has it, with when it was read (`at`, seconds since 1970) and `every`; its columns that are from there are `drawn`, and to write them is refused with `from_source`
(`crates/book/src/link.rs`). A row's id is a hash of the sheet's and of the row's key there. Times with a zone are shown in this computer's.
A sheet that is worked on (`link.work`; `crates/book/src/work.rs`) keeps each row's key in a field of its table that no column shows. `wb_waits` has the cells that are not in the database yet, with what it had there, and the questions.
The test needs PostgreSQL's programs for its part and leaves it out without them; with `NEED_POSTGRES` set it fails instead.

An area is `top`, `left`, `bottom`, `right`, by numbers as seen, the last two not in it. `how` says how values are typed: the `language`, the name of a new `column`,
and with `lenient` that what does not fit is left out. Without that the error has `count` and the first `cells`, each with its row, column and code.

A change names itself in `what`: `add_sheet`, `add_calculation`, `add_summary`, `set_summary`, `add_slice`, `set_slice`, `set_page`, `delete_page`, `set_form`, `rename_sheet`, `move_sheet`, `delete_sheet`, `add_column`, `rename_column`, `move_column`, `delete_column`, `set_rules`,
`add_rows`, `delete_rows`, `set_cells`; what each takes is in `Change` (`crates/book/src/workbook.rs`). Values are texts in one form for every language: `-1234.5`, `2026-12-30`,
`2026-12-30 14:05:00`, `true`.

A `level` is `cells`, `rows`, `columns`, `sheet` or `book`; the narrower one wins, property by property. The properties are texts: `bold`, `italic`, `underline`,
`strike`, `wrap`, `grouped`, `locked` (`true`, `false`), `font`, `size` (6 to 72), `color` and `fill` (a name from the palette, `#rrggbb` or `none`), `align`, `valign`,
`indent`, `border_top` and the other three (`thin`, `medium`, `thick`, `dashed`, `dotted`, `double` or `none`, with a colour after it if wanted), `decimals`, `unit`,
`dates` (`numeric`, `long`, `weekday`, `month`). A look never changes a value: what is copied, sorted and searched is the value. What is locked cannot be written,
emptied, or deleted with its row, column or sheet (`locked_cells`); undoing goes through. A lock guards against a slip and is no secret: anyone can open it.

## Assistants

The gate (`crates/ai`) is an MCP server on `127.0.0.1`, port 20450 if that is free, open while the program is and a workbook is let. Its tools are `list_workbooks`,
`describe_workbook`, `read_rows`, `compute`, `explain_formula`, `list_functions`, `propose_changes` and `proposal_status`; none changes anything by itself. Each window is a process of its own: each has a door
of its own at any port, and the first one also the door assistants come to, which hands on what is about another's workbook. What they keep in common
is in `agents` within the program's data: `kept.json` (the key, the files let), `front.json` and `<process>.json` (ports, each with a lock beside it that
tells whether it is open), `log`.

An assistant that starts a program instead of connecting to an address is given `workbook-mcp`, which is beside the program in every package (macOS: `Contents/MacOS`).

The assistant in the program (`talk`) has the same tools and the same limits, and nothing else: the program asks the provider, runs the tools it answers with, and
asks again, at most 25 times for one question. There are two dialects, Claude's Messages and the Chat Completions that OpenAI, Ollama, LM Studio and
others speak, over nucleus's own HTTP client. The conversation is in memory only. `assistant.json` in the program's data holds who answers, the limit and what was used.

A proposal is checked when it is made, as if it were typed: what the workbook would refuse, the assistant is told at once. It is kept in memory until the user
decides, and checked again then. Cells that got their value from one are in `wb_made`, and marked for as long as they hold that value.

A column kept from assistants takes with it those computed from it, and those with a single cell computed from it (`withheld.rs`).

## In the database

| Table | |
|---|---|
| `wb_meta` | the format's number, and how many changes were made |
| `wb_sheet`, `wb_column` | names, places, kinds and rules; what is deleted stays, marked |
| `wb_field` | every column of the sheets' tables |
| `wb_view` | ways of looking at a sheet, by name, and how it was last looked at |
| `wb_summary` | for a sheet that is a summary, what it asks for |
| `wb_page` | pages filled by a sheet's rows |
| `wb_card` | the forms of sheets that have one of their own; made with the first of them, and in a shared workbook from the start |
| `wb_slice` | for a sheet that shows some rows of another, whose and which; made as `wb_card` is |
| `wb_source` | for a sheet that was imported or is from a data source, the columns there and which one of its own each became; and the place |
| `wb_formula` | the formula of a column, and the one below it, in no language. What they give is not kept. `marks` names the field of the sheet's table that tells which cells have something of their own: in it `reason`, a new line, `formula`; both empty for a typed value. What a cell's own formula gives is kept as the cell's value, and computed again in the same change as anything it needs |
| `wb_made` | cells an assistant filled in: with what, and which one |
| `wb_style` | how things look: a row for whatever has something set, a column for each property |
| `wb_named` | looks with a name |
| `wb_when` | the conditions of sheets: where, the formula, the look |
| `s_…` | a sheet: `id` (UUID, version 7), `place` (a number with room before and after it), and a `c_…` for each column |

A change becomes steps (`step.rs`), and each step gives the one that undoes it. `BOOK_RUNS=150 cargo test --release -p workbook-book --test workbook` makes random changes and
undoes them; a failure names its `BOOK_SEED`. How quick it is: `cargo run --release -p workbook-book --example book -- 1000000`.

### Whole columns

nucleus computes row by row, so a column that a formula reads whole, `{column}[]` as it is stored, is held in memory (`held.rs`, `formula/far.rs`) with an
index by value. A program names it by a number, as it does with what is left out. After a change the columns it touches, and all computed from them, are let
go and read again if anything needs them; then single cells' formulas that read them are computed, until nothing changes. A formula that would need itself
round another sheet is refused when it is written.

A rule's `from` names the column that has every value of this one. What is written is checked against it in `relation.rs`, whichever way it comes, and the
steps that follow a renamed value are part of the same change, so that one undo takes back both.

### Free cells

A calculation sheet is a table like the others, of columns whose kind is `free`: a value has a letter before it that tells its own kind (`n12.5`, `tBolt`, `d2026-12-31`, `m…`,
`btrue`). A cell's formula stands in the marks, and names cells by the ids of their column and row, `@$c.$r`; `Lines` in `free.rs` makes numbers of these to compute with, and letters
to be read. After a change the sheet's formulas are computed in the order they need each other, and only cells that differ are written. A range's end that is deleted moves to the
next line that stays, by steps of the same change (`mended`). Merged cells are a property, `merged`, of the first one: the ids of the last row and column (`merge.rs`).
What only data sheets have is refused there with `is_free`, what only these have elsewhere with `only_free`.

## A workbook as one file

An open workbook is a database in a folder. `file::save(&db, path, lock)` writes it as it is at one moment, while others go on writing, and
`file::load(path, password, &db)` fills a new database from it.

- **Saving** writes beside the old file, puts it on the disk, reads it back, and only then takes the old one's place. A program killed can leave `.<name>.saving-…` there.
- **In it** are the parts of a full nucleus backup, with hashes of each, so a file cut short or changed by accident is told. `file.rs` describes the format. Its extension is `ncwb`.
- **A password** is made into a `Lock` once, which takes most of a second; `load` gives it back for the savings after. All but the head is sealed then. The working copy's folder is encrypted then too, with a key of its own (`Workbook::open_with`), which `about.json` keeps sealed with the lock.
- Without a password anyone can change a file so that it seems whole: what is loaded is not to be trusted by that.

| In `crates/book` | What it does |
|---|---|
| `tests/file.rs` | there and back, a password, damaged files, saving during work, killed while saving (`FILE_KILLS`), a full disk (`FILE_SMALL_DISK` names one of a few MB) |
| `tests/earlier.rs` | ten days of work, each day's state opened again and compared with what it was; gone back to; sealed with the workbook's password |
| `tests/slice.rs` | sheets of some rows of another: written into, new rows, sums, undone, in a template, in a file |
| `tests/summary.rs` | rows in groups, across, by parts of dates: each number against one computed by the test |
| `ai/tests/gate.rs`, `ai/tests/bridge.rs` | the gate as an assistant speaks to it; a workbook not let, a column kept back, a second window |
| `tests/desk.rs` | a workbook's life, two at one file, changed outside, left by a killed program, files that hold more than data; killed at any moment: `DESK_KILLS=1000 cargo test --release -p workbook-book --test desk killed` |
| `examples/file.rs` | times, sizes and memory: `cargo run --release -p workbook-book --example file -- <new folder> <rows>` |

## A file imported again

`again.rs` finds where a file's columns go (`columns_for`), which rows are the same (`differ`), and writes only what differs, as one change with whatever else the file brings
(`bring_all`). Where a value cannot be in its column, the cell stays as it was, and is counted. `AGAIN_RUNS=300 cargo test --release -p workbook-exchange --test again` makes files at random, one after another;
a failure names its seed.

## The workbooks being worked on

`desk.rs` keeps them, and its head shows the folders. A workbook's folder is held by a lock as long as it is open, so one that nobody holds was left by a
program that was killed: opening its file goes on from there. Saving runs beside the work; what is changed meanwhile counts as not saved.
Every file has a mark of the working copy it was saved from and after how many changes, so a file somebody else wrote is noticed.

A window holds one workbook. A second one is a second program (`files.dart`); macOS hands a double-clicked file to the one that runs. The
file type and the invitations' links are registered by the package (macOS: `Info.plist`; Windows: `workbook.wxs`; Linux: `packaging/linux`).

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

## The hub

`Host::at(folder)` is a hub: its certificate (`identity.json`, for this user's eyes only), each shared workbook as a database of its own (`books/<id>/db`,
with 30 days of history), and backups (`backups/<id>/<day>.ncwb`, the last 14). One program at a time has it.

- **`to_share`** gives a link by which somebody brings one workbook here and becomes its owner (`share::reach::bring`): its file is sent over the same port, and refused if it
  is more than a workbook's data. What was not finished is thrown away at the next start.
- **An owner manages it from their own device** (`Way::manage`), wherever the hub is: `people`, `add`, `invite`, `role`, `drop_person`, `drop_device`, `end`.
  The last owner's last device stays, and there is always an owner. `log` is for editors too.
- **`add`, `invite`, `people`, `drop_device`, `drop_person`** are who it is shared with. `invite` gives a link for one more device of a person's; it works once, for 7 days,
  and an earlier one not used yet stops working. The hub keeps only the SHA-256 of its code.
- **`share::reach::join`** uses a link. The device makes its private key itself and sends only the public half; the hub's answer is a certificate for it. If the answer is
  lost, the same device gets it again; another device does not.
- **Roles** are rights in the database, so they hold whatever program a device runs: owners and editors write everywhere, a contributor only adds to the sheets, a reader reads.
  `role` holds at once, in a session that is open too.
- **The hub sees to two things by triggers** (`share::guard`), which run with its own rights. `wb_log` holds who changed what and when: what was typed, not what was computed, texts
  cut at 1000 letters, for a year (`shorten`). It is not synced; a device asks for a part of it (`share.log`). And a cell or row that is locked is not changed or deleted (`WB001`).
  Locks of whole columns and sheets guard their cells; that a column itself is not renamed or deleted, the program sees to.
- **`let_go`** ends sharing a workbook: devices that are connected are told, and get a second and a half to hear it; those that are not find out when they next ask,
  as long as the hub is open for another workbook: after the last one the port is closed, and to them it is only out of reach.
- **`back_up`, `go_back`**: a backup is a workbook's file with its users in it, so their devices come in after it is put back.

### Its door

`Door::open(rooms, &identity, address)` lets devices in to the hub's workbooks, all by one port; `close` ends it: the port, and every connection.
A connection begins with a line in clear and goes on with TLS: `NCWB1 <workbook>` for a session, `NCWB1 join`, `NCWB1 new` or `NCWB1 manage <workbook>` for one question in JSON.

### Who runs it

Each window is a program of its own, and only one can be the hub. Whoever asks first runs it (`run::ask`); the others ask that one over a connection within this computer, by
the key in `control.json`. When the one that ran it ends, another window takes over within 10 seconds. `hub.json` says whether the port is to be open, which one (7474), and by
what other addresses the hub is reached. A backup is made each day while it runs.

On a computer that is always on, `nucleus-workbook-hub` does it without a window: `open`, then `install` to start at login, then `link` for whoever wants to share a workbook there.
`nucleus-workbook-hub help` tells the rest. It is beside the program in every package, and in one of its own. `install` puts a copy into
`hub/program` and starts that; the copy ends when there is another in its place, and what started it starts the new one. The app sees to that after an update (`hub.renew`).

### On a device

A shared workbook has no file: it is in `shared/<id>` of the program's folder, with `shared.json`, which holds the device's private key. All tables are kept by sync but
`wb_meta`, `wb_waits` and `wb_made`, which are each device's own. Save as writes a copy that has nothing to do with the shared one.

While it is open, `share::live::Live` keeps it even with the hub, by two sessions there: one waits for what others change, one sends what is changed here. The questions and
answers go through the workbook's own session (`Workbook::sync_request`, `sync_take`), so an answer is never taken in the middle of a change.

- **The window takes what has come**, when it says so (`share.take`): it speaks of rows by where they are, so they do not move under an open menu or dialog.
- **A new sheet or column** is made at the hub first (`make`, for owners and editors), then its rows are sent. A sheet's table is made, and given to sync, before the
  transaction that makes the sheet: `SYNC SHAPE` cannot be in one, and what was written earlier would not be sent. Tables and columns are only added, never taken away.
- **What is only computed** is computed by each device; only where what a formula reads has changed, not where its result has, or two devices would answer each other for ever.
- **Who is where** (`share::here`) goes through the hub's `NOTIFY` on the channel `wb_here`, by two more sessions, so that nothing of it holds up sync: the device, the sheet, the
  row's and column's ids, and whether it is written into. Never a value, and nothing is kept. Five a second at most, a sign of life every 15 seconds; who is silent for 40 is gone.
  Names and colours come from `wb_who`, not from the message. The window finds what flashes itself, by what it showed before; whose colour it has, by who was at that cell in the last
  10 seconds, else a colour that is nobody's.
- **A hub that went back to a backup** is another state (`wb_state`): devices ask for everything anew, and what they have not sent yet goes there.
- **What was not taken** (`Workbook::unsent`) is read from `wb_lost`, the values that came second, and from nucleus's `nc_sync_refused`. What nobody has to be asked about is let
  go: the order of rows, looks, and computed values. `by` says who was first and when (`wb_who`); what was refused is `locked` or `role`.
- **`Paper`** knows the role as the hub last told it, and refuses at once what the hub would. Shut out (`out`) or not shared any more (`ended`), it is a copy to be looked at.

| Command | |
|---|---|
| `share.link` | what a `link` is for: `join` or `share`; code `not_a_link` |
| `share.join` | by a `link`, as `person` on `machine`: the number of the workbook opened |
| `share.bring` | shares a copy of `book` at the hub of `link`, called `name`; the number of the shared one |
| `share.list`, `share.open`, `share.forget` | those on this computer, by `id` |
| `share.state` | how it stands with the hub, once that is not version `seen`: `online`, `waiting`, `asks`, `arrived`, `role`, `trouble` (`paused`, `out`, `ended`, or why it failed) |
| `share.take` | takes in what has `arrived`; whether anything changed |
| `share.unsent`, `share.answer` | what of one's own is not in it; answers `which` of them, each with the value shown, `over` or not |
| `share.here` | where the user is, for the others: the `sheet`, the row `at` in its `view`, the `column`, `edits`; without a sheet nobody is told. The others are in `share.state`, `here` |
| `share.pause` | `on`: nothing goes and comes until it is off again |
| `share.log` | who changed what, 100 at once, the newest first: of all, or of a `sheet`, `row`, `column`; `next` is the `before` of the ones before |
| `share.manage` | an owner's question, `ask`, as above; an invitation comes back as a link |
| `hub.ask` | this computer's hub: `state`, `set` (`open`, `port`, `also`), `link`, `end`, `backups`, `go_back` |
| `hub.wake` | runs it here if it is to be open and nobody does |

- **`Identity`** is a certificate the hub makes for itself. It signs one for each device, whose name (CN) is the device's role at the hub.
- Only a device's certificate opens the door: not a password, not an administrator's certificate. Without TLS nothing is answered.
- **`share::reach::Way`** is what a device needs: where the hub is, the fingerprint of its certificate, and its own certificate and key.
- `shut_out` takes one device away: its sessions end and it cannot log in.
- A session that waits in `SYNC` when the door closes loses its connection at once, and ends within half a second.

| Test in `crates/hub/tests` | What it does |
|---|---|
| `join` | joining by a link alone, once; a lost answer; another workbook, another hub; shutting out a device and a person; the hub opened again, its backups |
| `live` | three people at random, sheets, columns, rows and values, the hub away now and then, the workbook closed and opened: all have the same, and each value is in it, or was, or is asked about; a hub that goes back; four roles through the program, a pause, and the end; five who see where the others are, and type meanwhile; a change seen by five devices with 10,000 rows |
| `run` | the service and a window on one computer: sharing, joining, one taking over from the other, a day's backup, and no port after the end |
| `roles` | each role tries everything past the program, by SQL: what it may not do is refused, and nothing changes; locks; the log |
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

## Newer versions

`crates/update` knows a release for ours (`update.offer`), unpacks it beside the program (`update.prepare`) and starts `workbook-update`, which waits until the program has ended,
puts the new files in the place of the old ones and starts the new one; if a part cannot be put in place, all are put back, and the next start tells why (`update.finish`).
The window looks, tells and downloads (`updates.dart`): once a day, unless it is switched off, and never in a developer's build. While `update.pub` is empty there is nothing to look for.
A program built on this one gives a `Channel` of its own, with its own server and key, to `WorkbookApp(updates: …)`; the `update` feature of `workbook-library` leaves it out.
Taken over from nucleus workbench 0.8.0. How a release is made: [docs/releasing.md](docs/releasing.md).

## Texts

In `app/lib/l10n/*.arb`. `flutter gen-l10n` makes `words*.dart` of them, which are in the repository too: a program
built on this one takes the app as a package, and there nothing makes them. The checks tell if they are out of date.

## Checking

`python3 tools/check.py` runs what CI runs: what can run beside each other does.

## The grid

`app/lib/src/grid.dart` paints the rows in view and holds two screens around them. It asks a `GridSource` for rows and does everything through it; `sheets.dart` is
that over the core. More than 3,000 cells are changed beside the window, which shows what it has until then. How it scrolls:
`flutter test integration_test/app_test.dart -d macos --plain-name 'a million rows' --dart-define=MILLION=true`.

A formula is typed in the cell only; the line above the grid shows the same text, so that there are never two of it. What is offered, explained and coloured is
the core's answer to `formula.help` after each letter (`formula.dart` shows it): a function added to the register is in all of it.

How a cell looks comes with its row. The names of the palette have a light and a dark form in `looks.dart`; a colour of one's own is the same in both, and the text on it is
black or white, whichever can be read. On an edge of two cells the wider border is drawn, of equals that of the left or upper cell.

## Phones and browsers

`lib/src/carrier_native.dart` and `carrier_web.dart` have the same functions: one asks the library through C, the other the page. What else differs is in `files.dart`:
`Files` is a computer's, with the system's dialogs and a window for each workbook; `Pocket` has one window, keeps workbooks in the program's own folder and hands copies over. `Ground.begin`
gets it ready before the first page.

| | Computer | Phone | Browser |
|---|---|---|---|
| Parts of the core (`crates/library`) | all | exchange, sources, share without the hub | exchange |
| Workbooks | anywhere | the program's folder; on an iPhone the Files app shows it | the browser's storage, of one page at a time |
| A copy for elsewhere | save as | the system's sheet (`workbook/files`, in `AppDelegate.swift` and `MainActivity.kt`) | download |

**In a browser** the core is WebAssembly (`wasm32-wasip1`), in the page itself. Its files are in the page's memory (`web/workbook.js`: as much of WASI as the core calls); after each request what
changed goes into IndexedDB in one transaction, so what is kept is always as it was between two requests. If the core fails midway, nothing of that is kept, and the page is loaded anew. There are no
threads and no locks of files there: `crates/book/src/base.rs` and `session.rs`. What takes long holds the page up meanwhile.

```sh
python3 tools/web.py                         # app/build/web, for any web server; `core`: only the core, for `flutter run -d chrome`
cd app && flutter build ios                  # a Mac with Xcode, rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cd app && flutter build apk                  # the Android NDK, rustup target add aarch64-linux-android x86_64-linux-android
```

A package for these has no files beside the program: `python3 tools/notices.py app/assets/notices/NOTICES.txt` puts the notices into it (`tools/web.py` does so by itself). A web server
has to give out `.wasm` as `application/wasm`, and is best set to compress it. The page's own rules (`index.html`) let it ask no other server for anything.

## Pictures

`docs/screenshots` shows the window as it is, light and dark, in English, the default language. The window's test makes them, all of them with every full `tools/check.py` on a Mac, so that none shows the window of long ago; it fails on one that no test makes any more. By themselves:

```sh
cd app
flutter test integration_test/app_test.dart -d macos --dart-define=SHOTS=$PWD/../docs/screenshots
```

A new page or dialog gets its picture in that test. Only made-up data is in them.

## The guide

`docs/guide.md` and `docs/guide.hu.md` are for who uses the program, and are changed together; the first page opens the one in its language. What is in bold there is what the program says, letter for letter:
`tools/guide.py` compares them with the window's texts, and fails if one was renamed.

## The nucleus built in

`Cargo.toml` names the release by its tag. To raise it: change the tag there, `cargo update`, run the checks,
`python3 tools/third_party.py`. A test compares the tag with what the engine says of itself.
