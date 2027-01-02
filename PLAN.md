# Nucleus Workbook — plan

> **What this file is:** what is to be built, in which order, and what was
> decided and why. How it is built goes into `DOCS.md` as it comes to be.
>
> Written on 2026-12-27, brought up to date on 2026-12-30, from the code and
> documentation of [nucleus](https://github.com/davidsarosi92/nucleus) and
> [nucleus workbench](https://github.com/davidsarosi92/nucleus-workbench).
> What depends on a measurement says so and is checked in step 0.

## Contents

| § | Section |
|---|---|
| 1 | What it is |
| 2 | Decisions |
| 3 | Working together, as its users see it |
| 4 | Architecture |
| 5 | What nucleus gives, and where it falls short |
| 6 | Data model |
| 7 | Formulas |
| 8 | Properties and looks |
| 9 | Presence |
| 10 | Users and roles |
| 11 | What is taken from the workbench |
| 12 | Steps |
| 13 | How it is tested |
| 14 | Risks |
| 15 | Files: saving and exporting |
| 16 | AI and MCP |
| 17 | Data sources |
| 18 | Importing again, summaries, charts, documents |
| 19 | Implementation plan: milestones |

## 1. What it is

A spreadsheet with a real database beneath it, for people and small firms whose
work lives in Excel files. **It is not a tool for developers**: those have
nucleus workbench, on the same engine.

- Each sheet is a real table: a column has a type and rules.
- **It is a plain program with files**: a workbook is opened, edited and saved, without an account,
  a network or an outside database.
- **Working together can be switched on**: several people edit at once, see
  each other's changes live, and go on working without a connection.
- Earlier states can be looked at and brought back.
- The interface never says "table", "key", "SQL" or "sync conflict".

**Not a goal:** a clone of Excel, macros, free cells on data sheets (the
calculation sheet is for that), a cloud service of our own.

**Words used here**

| Word | Meaning |
|---|---|
| workbook | a file to its user; a nucleus database inside the program while it is open |
| data source | a workbook or a database that is only read from |
| data sheet | a sheet with typed columns; a table |
| calculation sheet | a sheet of free cells, `B3` and all |
| hub | the nucleus that the machines of a shared workbook sync with |
| device | a machine with its own copy of a shared workbook |

## 2. Decisions

| # | Question | Decision |
|---|---|---|
| D1 | Name | Nucleus Workbook |
| D2 | For whom | People who work in spreadsheets; nothing in it asks for SQL or for knowing what a database is |
| D3 | Sharing | Can be switched on per workbook; **off by default** |
| D4 | Two people change different cells of a row | Both stay |
| D5 | Two people change the same cell | **The first to arrive stays. The other author is asked: overwrite, or keep it** (§3) |
| D6 | How changes are found for sync | By the rows written; reading the whole sheet stays as a fallback and a choice. **In nucleus since 0.5.1** ([#76](https://github.com/davidsarosi92/nucleus/issues/76)) |
| D7 | Column merge in nucleus | **Settled in 0.5.1** ([#75](https://github.com/davidsarosi92/nucleus/issues/75)): a stored function of ours is the rule, so any nucleus server can be a hub |
| D8 | Where formulas may be | Columns, single cells, summary row, calculation sheet |
| D9 | Sharing switched off by the owner | The others keep a read-only copy (§3) |
| D10 | Which nucleus | **Always the newest release**, 0.5.4 at the start: pinned to its exact tag, and raised once all tests pass on the new one |
| D11 | Function names | In the user's language, as aliases of one function; the English name is always accepted too (§7) |
| D12 | Files | A workbook can be saved as one file and exported to Excel, CSV, SQL and other common formats (§15) |
| D13 | AI | Can be used from inside the program, and the workbook is an MCP server for agents outside it (§16) |
| D14 | Which AI | Both: an outside provider and a model on one's own machine. **A subscription the user already has is not turned away** (§16) |
| D15 | A plain program too | Workbooks are **files**, opened and saved without a server, an account or an outside database (§15) |
| D16 | Two ways of linking | **Editing together**, or one side as a **data source** that is only read; a database can be a source as well (§17) |
| D17 | Working on a database | A workbook can also be opened **on a database**, reading and writing it; by choice, never needed (§15) |
| D18 | Licence | AGPL-3.0-only, as nucleus and the workbench; contributions under the CLA |
| D19 | Others' work | **Ideas are taken and credited, code is not copied.** Our own, from nucleus and the workbench, may be. The records are kept fresh with each change ([PROVENANCE.md](PROVENANCE.md)) |

**Open:** which AI subscriptions can be used from inside the program (§16). Each provider's terms are
read when step 3b begins. Through MCP the user's own assistant works in any case where it can use MCP servers.

## 3. Working together, as its users see it

| What happens | What is seen |
|---|---|
| Someone changes a cell | It appears at the others by itself, flashing briefly in the author's colour |
| Someone stands on a cell or edits it | A coloured frame with a name; who is here, in the header |
| Two people change **different** cells of a row | Both changes stay |
| Two people change **the same** cell | The first to reach the hub stays; the other author is asked |
| The network goes | Work goes on. The status says "Offline, 12 changes waiting" |
| The network is back | Waiting changes go up and the others' come down, by themselves |
| The hub refuses a change (a rule, a right, a row deleted) | It goes to the **To review** list with its value and the reason. Nothing is lost silently |

A change is sent on Enter or on leaving the cell. Text still being typed is
not sent, only that the cell is being edited.

**The question of D5**

```
 Stock · Bolt M8
   Now     140    Béla, 10:42
   Yours   120
   [ Overwrite with mine ]   [ Keep Béla's ]
```

- It does not block: it waits at the cell and in the To review list. Until it
  is answered, the value that arrived first holds.
- Many at once, as after a day offline, are one list, answered one by one or
  all together.
- *Overwrite* is an ordinary change. It is made only if the cell still holds
  the value the question showed; otherwise it asks again with the new one.
- The same value from both is no conflict.

**What can be switched**

1. **Sharing**, per workbook, by its owner. Off: no open port, no sync, no presence.
   > **Note — switched off again.** The others keep a **read-only copy**, as it
   > was at their last sync. It is
   > marked as no longer shared, with the date. Changes still waiting on a device are
   > not lost: they are listed in To review and can be exported.

2. **Live updates**, per user and workbook. Paused, the program behaves as if
   there were no network: own changes gather, others' do not come. Switched
   on again, everything is evened out.
3. **Presence**, per user. Off: the others do not see where one is. Sync is not affected.

No other part depends on `share`, so the program can be built without it.

## 4. Architecture

```
  Device A                 Device B                 Device C (offline)
┌──────────────┐        ┌──────────────┐        ┌──────────────┐
│ Flutter      │        │ Flutter      │        │ Flutter      │
│ Rust core    │        │ Rust core    │        │ Rust core    │
│ own nucleus  │        │ own nucleus  │        │ own nucleus  │
└──────┬───────┘        └──────┬───────┘        └──────┬───────┘
       │ sync, presence        │                       ┊ later
       └──────────────►  Hub (nucleus)  ◄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┘
```

**The interface always reads and writes the device's own database.** Online
and offline are one path; only sync gets ahead or waits. The network never
slows typing, and there are not two ways of working to maintain.

Two parts of it are live:

- **hub → device's database:** `SYNC`, waiting for changes;
- **device's database → screen:** `SUBSCRIBE`, which gives only the rows that
  changed. The program compares a row's old and new form by column and redraws
  only the cells that differ.

**The hub** is one always reachable nucleus, in two forms of one program:

| Form | For | Drawback |
|---|---|---|
| **Share from this computer** | trying it; 2–3 people in one office | the others are offline while it sleeps |
| **A hub of its own**, a small service on an office machine or a rented server | everyday use | has to be installed |

An embedded database's folder is open to one process only and serves nobody
over a network. The app serves it itself, by `Database::kv()` and `nucleus-server` (0.3), **behind a door of our own** (`crates/hub`): nucleus's
`serve` never ends, takes who does not ask for TLS, and a new database has an administrator with a known name and password.

- **The door** drops who does not begin with TLS, takes devices alone, by certificates the hub signed, and never an administrator. Closed, it leaves no port and no connection.
- **A device is a role of its own**, in its user's role, so that a lost one is shut out alone.
- **Silence is a lost connection:** a device gives up on a hub it has not heard for some seconds longer than its wait, as a closed lid or a pulled cable tells nobody.

**Joining:** the owner gives an invitation link with the address, a code that
works once, and the certificate's fingerprint. In an office 0.5.0's
`--announce` finds the hub too. Over the internet a VPN or a rented server is needed.

## 5. What nucleus gives, and where it falls short

> Read from the documentation of nucleus 0.5.4; 5.1 and 5.4 are tried (0.2), the rest in step 0. The hub and every device need
> 0.5.3 or newer for all of it.

| Ability | Since | Used for |
|---|---|---|
| `SYNC SHAPE` / `REQUEST` / `APPLY`; changed columns alone, large sheets in parts | 0.4.9; **0.5.3** | offline work: a local copy, an outbox, each write applied exactly once |
| `SUBSCRIBE`, `CHANGES … WAIT` | 0.4.9 | the live grid |
| Conflict rules; `merge:f` with a stored function | 0.4.9; **0.5.1** | merging by cell |
| Changes found by the rows written (`sync_changes`) | **0.5.1** | a quick round, whatever the sheet's size |
| Cancelling a running statement | 0.4.8 | a long query broken off; **not** sync's wait (5.4) |
| `AS OF`, branches | 0.4.9 | earlier states, "what if" |
| Roles, row-level security | 0.4.9 | who may read and who may write a workbook. Not by column grants: a device's write goes as the whole row, and is refused if one column of it may not be written |
| `LISTEN` / `NOTIFY` | **0.5.0** | presence |
| Triggers | **0.5.0** | change log, locks kept by the hub |
| Views | **0.5.0** | readable names for a developer who uses SQL |

"Since" names the version it was checked in, not always the one that brought it.

nucleus's own measurements, without network time: the server's part of a round after one changed row takes
0.03 ms at 10,000 and at 100,000 rows; one changed cell is 29 bytes; 1,000,000 rows were copied in 100 parts.

**5.1 Merging by cell is ours to write, as a function.** By themselves the rules judge a whole
row: `server_wins` refuses the change, `last_writer_wins` loses the other's cell without a word. With `merge:f` a stored
function decides from `before`, `server` and `device`. nucleus's documentation has one that merges columns, but it
**refuses the whole write** if one column was changed on both sides. *Ours* keeps the server's value in that column only
and takes the device's others. The value that came second is **noted by the hub**, in a synced table, in the transaction that let it go;
its author's device asks D5's question from that. (Comparing on the device what it sent with the answer's row, as first planned, would lose the question
if the program stopped between the two.) The noted values are text: a `json` column's `null` comes to a device as no value at all.
A row deleted on one side and changed on the other is refused, and goes to To review.

**5.2 Large sheets.** A shared sheet may have more than 100,000 rows; the first copy comes in parts and goes on
where it broke off. The parts need a hub with a history (5.6) and a shape whose rows can be judged one by one (5.3).
On the screen the live query is of the visible window, not of the whole sheet. A table may still be in one shape of a request only.

**5.3 When the whole sheet is compared.** Usually only the rows written are read (D6). The whole is still compared in
a connection's first round; after a change of structure or right, a bulk load or more than 4,096 changed keys; and always
where a condition or policy reads another table. *So* policies read the row's own columns and the role, or a large
sheet is slow for everybody and past 100,000 rows cannot be copied at all. `sync_changes = whole` makes it the choice D6 asked for.

**5.4 While it waits, a device's own change does not go** on that connection. So a device has **two sessions** at the hub: one waits
for the others' changes, the other sends its own at once. Breaking the wait off for each own change would do with one since nucleus 0.5.5,
but costs a round more each time. Rounds that meet each other or the typing may fail with `40001` and are run again. An answer that comes late or twice is let go by nucleus since 0.5.3, so it cannot bring old data back.

A rule is set on a table outside a transaction, so **switching sharing on is a list of steps that can be run again**, and no device is let in before the last.

**5.5 A device gets columns, not rules.** Types, `NOT NULL` and the key come;
checks, defaults and relations do not. So a sheet's description is synced too,
and the program checks rules as one types. The hub has the last word.

**5.6 The hub's history ends.** Changes alone can be sent only as far back as
`--history` reaches; past it the sheet comes whole, and nothing is lost.
Start with **30 days**: 0.25 KB for each changed cell (0.5).

## 6. Data model

| Thing | Decision | Why |
|---|---|---|
| Workbook | **one file**; while open, a nucleus folder in the program's own data (§15) | sent, copied and backed up as any file; the database needs a folder to work in |
| Data sheet | one table with a `uuidv7` key | running numbers would collide between offline devices |
| Column | a lasting inner name, a separate shown name | renaming changes no table and stops no offline device |
| Where a column's values are | the description says which table; the sheet's own, unless said otherwise | a column can be moved without touching formulas, files or the grid |
| Column deleted | hidden first, removed later | can be undone; writes of devices that were away do not fail |
| Description of sheets | synced tables: sheets, columns, rules, forms, views | the same path as the data |
| Column formula | only the formula is stored; the result is computed on the device | no result to sync, none out of date |
| Formula of one cell | a field beside the column's values, made when needed; the result is the cell's ordinary value | seen from SQL, sorted fast; two formulas in a row do not conflict |
| Calculation sheet's cell | a row per cell, with lasting row and column ids | right after rows are inserted; synced by cell |
| Properties, formats | tables of their own, by level (§8) | data stays clean; formats sync too |
| Value not given to this device | a mark of its own, apart from "empty" | a withheld value must never look or compute like an empty one |
| Running number (an invoice's) | given by the hub only; "pending" until then | offline it cannot be free of gaps and collisions |
| File in a cell | not in the first version | it would travel with the rows |

**Changing the structure of a shared sheet** (a new column, another type) needs
a connection and the right. After a change of type the sheet comes whole to
every device; changes waiting to be sent go first, as nucleus otherwise
refuses to apply the answer.

**Undo** is of one's own changes only, formats included, and only where the
cell still holds one's own value.

## 7. Formulas

### Where

| Where | Example | How |
|---|---|---|
| **Column** | `=Price * Quantity` | written once, holds for every row, new ones too |
| **One cell** | `=Boxes * Per box` | the other rows keep their typed values; the corner marks it |
| **Summary row** below the sheet | `=SUM(Total)` | of the rows in view or of all, by choice |
| **Calculation sheet** | `=SUM(Orders[Total]) * 27%` | free cells, with `B3` |

A data sheet has no `B3`: after sorting it would mean another row.

### What a typed formula applies to

- In an empty or computed column: the whole column.
- In a column with typed values: that cell only.
- A button after Enter switches between the two. Typed values are replaced by
  a column's formula only after a question.
- In a computed column, one row may have another value or formula; one click gives the column's back.
- `=2*350` in a data cell simply writes 700.
- A number typed over a formula removes it; undo brings it back.

### Writing one

- Clicking a column or a cell puts it into the formula; names are completed as one types (see Completion).
- A name and its column have the same colour.
- The result for this row is seen before Enter.
- Hungarian: `HA`, `SZUM`, `;` and a decimal comma. English: `IF`, `SUM`, `,`.
- Another row is found by `XLOOKUP`; a whole column, of any sheet, reads as `Orders[Total]`. (`Quantity[Bolt M8]` for one row was planned: it would name a row by a text that can change or be there twice.)
- A reason instead of `#VALUE!`: "Quantity is empty in this row".
- A circular formula is refused, and the circle shown.

### Completion

Starts once a cell or the formula bar holds a formula, that is, after `=`.

- The list offers functions, columns, and other sheets where they may be used. Each
  function has its name, its parameters and one line on what it does.
- Names in the user's language come first. The English name finds the function as well:
  typing `sum` offers `SZUM`. Case and accents do not matter: `atlag` finds `ÁTLAG`.
- What cannot be used on this kind of sheet is not offered.
- Arrows choose, Tab or Enter puts it in with its brackets, Esc closes the list. Enter
  saves the cell only when the list is closed.
- Inside the brackets the current parameter is highlighted with its explanation, and
  columns of a fitting type come first.
- A mistyped name gets a suggestion: "No function `SZUMM`. Did you mean `SZUM`?"

### Function names by language

- A function has **one inner id** and a name for each language: `SUM` and `SZUM` are the
  same function. The names are aliases; there is one implementation.
- Accepted when typed: the names of the program's language, and the English ones always.
  Shown afterwards: the name in the program's language.
- The same formula is `SZUM` to one user and `SUM` to another, also when they edit together.
- The separator and the decimal sign follow the user's settings, not the language of the name typed.
- A new language is a new list of names, without a change to the engine. A name still missing is shown in English.
- Within a language, together with English, a name may mean one function only; a test checks this.

### Storing and computing

- A formula is stored **without a language**, with inner ids. Renaming breaks
  nothing, and each user sees it in their own language.
- nucleus computes the formulas of data sheets, by functions we add to it (2.1): no second
  engine with other answers.
- `TODAY()` is given by the program as a parameter: live queries refuse functions of time.
- **A cell's formula** is computed again by whoever changes an input, in the
  same save. After a sync the program checks the cells concerned, as others may have written too.
- A differing result is no conflict; it is computed again. A conflict is two
  people changing the formula, or one the formula and the other the value.
- Where an input is changed by SQL from outside, a cell formula's result is
  old until a program syncs. Column formulas are not affected.

### Calculation sheet

For calculations and summaries. It reads data sheets and does not write them.
Dependencies between cells are followed, and only what is concerned is computed
again. Results are made on each device and not synced.

**Decided** (2026-12-31): the engine is our own, the one that computes data sheets
already. IronCalc (0.10.0) was tried with 29 formulas. It is quick, but it is a
second engine: `=0.1+0.2-0.3` is not 0 there, an empty cell times 5 is 0 where a
data sheet says that the cell is empty, and `"5"*2` is computed where a data sheet
refuses it. The same formula would have given two results in one workbook.

### Function library

A window from the formula bar's `fx`, searched and by category: what a function
does, its parameters, an example, its errors. Clicking puts it into the formula and helps with each parameter.

| Category | First ones |
|---|---|
| Mathematics | `SUM`, `ROUND`, `ROUNDUP`, `ROUNDDOWN`, `ABS`, `MOD`, `POWER`, `SQRT`; 6.3: `INT`, `TRUNC`, `CEILING`, `FLOOR`, `MROUND`, `SIGN`, `PRODUCT`, `SUMPRODUCT`, `QUOTIENT`, `EXP`, `LN`, `LOG`, `LOG10`, `PI`, `ISEVEN`, `ISODD` |
| Statistics | `AVERAGE`, `MIN`, `MAX`, `COUNT`, `COUNTA`, `MEDIAN`; 6.3: `COUNTBLANK`, `LARGE`, `SMALL`, `RANK.EQ`, `PERCENTILE.INC`, `MODE.SNGL`, `STDEV.S`, `STDEV.P` |
| Logic | `IF`, `IFS`, `AND`, `OR`, `NOT`, `IFERROR`, `ISBLANK`; 6.3: `XOR`, `IFNA`, `CHOOSE`, `ISNUMBER`, `ISTEXT`, `ISERROR` |
| Text | `CONCAT`, `LEFT`, `RIGHT`, `MID`, `LEN`, `TRIM`, `UPPER`, `LOWER`, `SUBSTITUTE`, `TEXT`; 6.3: `FIND`, `SEARCH`, `REPLACE`, `PROPER`, `REPT`, `TEXTJOIN`, `VALUE`, `EXACT`, `TEXTBEFORE`, `TEXTAFTER` |
| Date and time | `TODAY`, `NOW`, `YEAR`, `MONTH`, `DAY`, `DATE`, `WEEKDAY`, `DAYS`; 6.3: `EDATE`, `EOMONTH`, `NETWORKDAYS`, `WORKDAY`, `WEEKNUM`, `ISOWEEKNUM`, `HOUR`, `MINUTE`, `SECOND`, `DATEDIF`, `DATEVALUE` |
| Lookup | `XLOOKUP`, `SUMIF`, `COUNTIF`, `AVERAGEIF` (step 3); 6.3: `SUMIFS`, `COUNTIFS`, `AVERAGEIFS`, `MINIFS`, `MAXIFS` |
| Finance | `PMT`, `FV`, `PV`, `NPER`, `RATE`, `IPMT`, `PPMT`, `NPV`, `IRR` |

- **One register** describes each: inner id, names by language (Hungarian and English first), category,
  parameters, text, example, what an empty value does, its SQL, where it may
  be used. The library, completion, help and part of the tests are made from it, so they cannot differ.
- Names follow Excel's where the behaviour does too; each is checked as it is made.

## 8. Properties and looks

### Levels

Workbook → sheet → column → row → cell. **The narrower level wins, property by
property:** in a blue column a bold cell is blue and bold. "Clear formatting"
removes the cell's own setting, and the inherited one shows.

**Conditional formatting** ("red if negative") lies above what is inherited and
below what the cell itself has. Where a setting comes from can always be seen.

| Group | Properties | Levels |
|---|---|---|
| **Font** | family, size, colour, bold, italic, underlined, struck through | all |
| **Fill** | background | all |
| **Alignment** | horizontal, vertical, wrapping, indent | all |
| **Borders** | each side: line, width, colour; ready patterns | all |
| **Number format** | decimals, thousands, currency, per cent, dates | all |
| **Size** | column width, row height, automatic | column, row |
| **Protection** | below | all |
| **Input rule** | required, range, list of choices | column |
| **Note** | text on a cell or header | column, row, cell |
| **Merged cells** | | calculation sheet only |

A number format changes the looks, never the value.

### Headers and row numbers

- **Column header:** name, description, type, icon, its own style; a common header over several columns.
- **Row number:** a row's *place* at the moment. It changes with sorting, so it is
  no identity and cannot be used in formulas. It can be switched off. For a lasting number there is the running number (§6).
- **Row header:** a chosen column beside or instead of the number.
- Columns and rows are frozen, hidden, grouped, resized.
- Calculation sheets have `A, B, C` and `1, 2, 3`.

### Protection

Four switches, as they mean different things:

| Switch | Effect |
|---|---|
| **Locked** | cannot be edited |
| **Formula hidden** | the result is seen, the formula is not |
| **Value hidden** | a mark in the cell instead of its value |
| **Left out of calculations** | sums and formulas take it as empty |

Each may hold for everybody, or for everybody but some users:
"Locked, except Anna".

**A computed cell shows what was left out of it**: a small mark, and in its properties a summary that opens:

```
 Total   =SUM(Total)                       1 284 000
 ▾ 2 cells left out of this calculation
     Bolt M8 · Total      36 000    left out by Anna, 27 Dec
     Washer · Total        9 000    left out by Béla, 20 Dec
     With them: 1 329 000
```

- A click goes to the cell; with the right, it can be taken back in from there.
- Cells left out **indirectly**, through another formula, are told too.
- With many, the count and the first few are shown, the rest on request.
- A hidden value stays hidden in the list, and then "with them" is not shown: the value could be worked out from it.
- Who and when come from the change log, so from step 4 on.

**The switches are a convenience, not a way to keep a secret.** Whoever has the
file, or a copy of a shared workbook, can read all of it. In a shared one:

- the hub keeps **locks** too, by cell (a trigger, 0.5.0);
- **value hidden** and **formula hidden** only take them off the
  screen. The interface says so where they are switched on;
- a developer using SQL sees a cell left out of calculations as an ordinary value.

### Storing

- Properties are not in the data's table but in their own, by sheet, column, row and cell.
- A column for each property, so that one user's bold and another's colour both stay (with the merge of 5.1).
- A format belongs to the **row**, not the place: sorting takes it along.
- Selecting a whole column or row makes one setting, not thousands. For large
  ranges the program offers conditional formatting. Cells' settings are a synced table as well, so 5.2 and 5.3 hold for them too.
- **Named styles** (Header, Total, Warning): cells refer to them; a change shows everywhere.
- On an edge shared by two cells the wider border shows; if equal, the left or upper cell's.
  On data sheets a cell's border moves with its row, so a frame around a range exists on calculation sheets only.
- Colours come from a palette with a light and a dark form each; own colours are possible, with a word on legibility.
- The grid works out styles for visible cells only.
- **Excel export** takes formats along. What can be read of them on **import** has to be looked at: today's reader is made for values.

## 9. Presence

- `LISTEN` / `NOTIFY`, a channel per workbook, on a connection of its own.
- A message holds the user, sheet, row's id, column, and whether it is being edited.
  **Never a value**: any role that is logged in may listen to any channel.
- A few messages a second at most while selecting; a sign of life every 15 seconds; gone after 40 seconds of silence.
- Nothing is stored, and losing one harms no data.
- Not on a nucleus cluster or replica; the hub is a single server.

## 10. Users and roles

In shared workbooks only. Alone, there is no login.

- **User:** name, colour, state (invited, active, disabled), devices, last sync.
  Joins by an invitation. Can be disabled; a lost device can be shut out alone.
- **Role in a workbook:** **owner, editor, contributor** (new rows by a form only), **reader**.
- There is always at least one owner.
- **A role holds for the whole workbook:** whoever is let in may read all of it. What others must not
  see belongs in another workbook, and the program says so when someone is invited.
- **The hub decides.** A program changed by its user can send what it likes; the hub refuses what the role does not allow.
- The interface asks one place whether a user may do something, and why not. Roles are what answers now.

### Limits the interface has to tell

- **What was seen cannot be taken back.** Shut out, a user gets nothing new; what is on their device, in a backup or an export stays there.
- Offline changes may be made under an old role. If it is gone by the time they are sent, they go to To review.
- Whoever runs the hub's machine can reach its files.

### Security besides

- TLS 1.3 only on a network; the invitation fixes the certificate's fingerprint. The hub's one certificate, made by itself, signs the devices'.
- A device makes its private key itself and never sends it: joining (4.1) sends the public one with the code. (0.3's trial carries it in a file.)
- The change log is written by the hub's own right, not by the user's, or a device could write into it (4.3).
- Passwords and keys only in the system's keychain. (But a shared workbook's device key, and the hub's: 4.1.)
- Changes of membership and roles are logged.
- A backup every day by itself, at the hub and of workbooks not shared.

## 11. What is taken from the workbench

| Part | How |
|---|---|
| Finding out a CSV file's letters, separator and columns | its pattern, written for a workbook (`crates/exchange`); `wb-core` itself is no dependency (1.6) |
| Checking data, charts, comparing rows, PDF reports | their pattern, in a workbook's terms (§18) |
| The grid (`grid`, `cells`, `edits`, `core`: about 1,600 lines of Dart) | a marked copy at first, as it is part of the app there; a shared package later |
| Keychain, signed updates, installers, language files | by the same pattern |
| AI gate (`gate`, `wb-mcp`) | its pattern: this computer only, a key, limits, approval. The tools are new, in a workbook's terms (§16) |
| Editor, designer, server pages | not needed |

**Surely new:** the workbench's result store only grows, and its live queries build
the whole result again at each change. Here one row has to be replaced
while selection, scrolling and an unfinished edit stay where they are.

`wb-core` would bring what is not needed here (Arrow, SSH, the keychain, an async runtime), so it is not taken (1.6). If size or
build time shows it, the common part becomes a crate of its own. It also has to be on the
**same nucleus release** as this program, or two engines are built in: 0.7.0 is on 0.5.2.

```
crates/book     sheets, columns, formulas, the function register, properties, undo
crates/sources  sheets from other workbooks and databases        (can be left out)
crates/share    sync, presence, invitations, To review           (can be left out)
crates/hub      the hub: inside the app and as a service
crates/ai       AI inside the program, and the MCP server        (can be left out)
crates/ffi      between the interface and the core
app             Flutter
```

Neither nucleus's checkout nor the workbench's is changed from here.

## 12. Steps

Each ends with something to use or to decide on. No dates: before step 0's
measurements they would be guesses. **How each is built, milestone by milestone: §19.**

**0 — A trial without an interface.** Throwaway code for the risky assumptions.
- Two devices and a hub: writes at once, offline, back again.
- Merging by column with a trial function; cancelling the wait on an own change.
- The hub inside the app.
- The file (§15): time to open and save with 10, 100 and 1,000 thousand rows; a crash at each point of saving.
- Measured with 1, 10 and 100 thousand rows and 2, 5 and 10 devices, with `sync_changes` as `auto` and as `whole`.

*Go on if* no change is lost or applied twice, and with 10,000 rows and 5 devices on a
local network a change is seen by the others within 300 ms.

**1 — A workbook for one.** A file of its own, opened and saved (§15). Excel and CSV files dropped in, **checked for what is
out of the ordinary, and imported again** when a newer one comes (§18); typed sheets, editing, columns added and renamed,
sorting, filtering, undo; export to Excel, CSV, JSON and SQL (§15). Headers, row numbers, freezing; basic formats and locks; a few templates to begin with.
With the data model of §§5–8 from the start, so that sharing needs no rebuilding.

**2 — Formulas, summaries, forms, earlier states.** Column formulas, the summary row, cell formulas over
their own row, completion, the function library, conditional formats, named styles, the other protection
switches; **summaries and charts** (§18); a simple form; going back to an earlier state and **comparing two**; daily backups;
PDF, printing and **documents made from a row** (§18); the MCP server, reading only (§16).

**3 — Linked sheets and the calculation sheet.** Relations between sheets, lookups and sums over them,
cell formulas over other rows, then the calculation sheet with merged cells and free frames. **Data sources** (§17): another workbook's file, and databases, read only.
**Working on a database** (§15): nucleus first, then PostgreSQL.

**3b — AI.** Help with formulas, questions about the data, proposed changes; agents may propose changes through MCP (§16).

**4 — Sharing and offline sync.** Invitations, users, roles, the hub as a service, sync, status, To review with D5's
question, change log. Switched off again, the others keep a read-only copy (D9, the note in §3).

Sharing a workbook that exists: it is uploaded first and only then switched on, as the first
sync makes the device's rows the hub's.

**5 — Live together.** Presence, flashing cells, frames of who edits, the three switches.

**6 — Release.** Signed installers for macOS and Windows, Hungarian and English, more templates, a guide.

**Later:** "what if" branches, an Excel add-in, saved functions of one's own.

Step 3 may change places with 4 and 5.

## 13. How it is tested

- **Sync at random:** devices write, the network breaks, programs stop, answers are lost or
  doubled. In the end every device shows the same, and every change is in or in To review.
- **Merging:** every case from a table (one side, the other, both, deleted, new).
- **D5's question:** answered late, after the cell changed again, for many at once.
- **Formulas:** each function in every language, written in one and read in another, no name with two meanings; with empty values and rounding; cell formulas with differing inputs from two offline devices; circles.
- **Left-out cells:** the list and the "with them" sum agree with what was computed, indirectly and on filtered sheets too.
- **Formats:** inheritance for each pair of levels; on the right cell after sorting and filtering; smooth scrolling with 100,000 formatted cells.
- **Two windows** of the real interface: selection and unfinished edits stay as others' rows arrive.
- **Roles:** each role tries everything, through the program and past it: the hub refuses what it may not do.
- **Importing again:** the same file changes nothing; a changed one changes only what differs, and own columns stay.
- **Summaries:** each number agrees with one computed directly from its rows.
- **Sharing off:** no open port, no connection out.
- **The workbook's file:** power cut or full disk while saving leaves the old file or the new one, never half; opened twice; changed by another program; made by a newer version.
- **Without a network:** steps 1–3 work with the network off, from a fresh installation, and no port is opened.
- **On a database:** someone else changes the same cell, a row disappears, the connection breaks while saving: nothing is overwritten or lost silently, and nothing but the cells edited is changed.
- **Data sources:** nothing is ever written to them; a source out of reach shows its last copy with its date.
- **Files:** each format written, read back and compared: types, dates, accents, empty values, large numbers. A text beginning with `=` stays a text.
- **AI and MCP:** what is sent is searched for what must not leave; text in cells that gives orders to the model gets nothing changed without approval.

## 14. Risks

| Risk | What is done |
|---|---|
| Sync is slow on large sheets | by rows, in nucleus since 0.5.1; measured in step 0, also where it falls back to the whole (5.3) |
| nucleus is a preview and changes quickly | one release at a time, pinned, raised only when the tests of §13 pass on it |
| Installing a hub is too hard | sharing from one's own computer; an invitation link, nothing typed in |
| The calculation sheet grows into an Excel clone | a function comes in only when there is a real use for it |
| AI gives a wrong number | nucleus computes, AI only writes the formula or the query, and it is shown |
| Data goes to an AI by mistake | off by default; what goes is shown first; logged |
| A large workbook is slow to save as one file | the working copy keeps every change at once, so the file may follow later; 1.5 s for 1,000,000 rows (0.4) |
| Workbook and Workbench are mixed up | clearly different icon and colour, a download page of its own |

## 15. Files: saving and exporting

### Where a workbook lives

| | **File** (the usual) | **Database** | **Shared** (§3) |
|---|---|---|---|
| The data is in | one file | a database already running | the hub, and a copy on each device |
| Needs | nothing | a connection and a login | a hub |
| For | work alone, sending, archiving | tables other programs use too | several people, live and offline |
| Offline | always | the last copy, reading only | work goes on |

The choice is made when a workbook is created, and it can be moved from one to another later by a copy. The program looks and works the same in each.

### On a database

- Existing tables open as sheets and are edited there; new sheets become new tables, if the login may create them.
- **Formulas, formats and the rest** are kept in a workbook file beside it, which holds the connection's address but no password; or, if the owner of the
  database agrees, in tables of our own in it, so that others see the same workbook. **An existing table is never altered without a question.**
- Rows are read into the working copy and computed there by the built-in nucleus, so a formula gives the same result on every database. Only edited cells are written back.
- **Writing:** only if the cell still holds what was seen; otherwise D5's question. A row without a key can only be read.
- **Rights** are the database's own, by each user's login. The program's locks hold only inside the program, and it says so.
- Changes by others arrive live from nucleus, at intervals from the others.
- Of a large table a filtered part is opened; how large is comfortable is to be measured.
- **Order:** nucleus, then PostgreSQL; others may be used as data sources (§17) until there is a real need.

### The file

**A workbook is one file**, with an extension of its own. New, Open, Save, Save as, recent files, opening by a
double click, as in any program. nucleus is built in: nothing is to be installed or set up beside it, and no
outside database is needed for anything in steps 1–3.

| | What happens |
|---|---|
| **Open** | the file is unpacked into a working copy in the program's own data; the work goes on there |
| **While working** | every change is in the working copy at once, so a crash loses nothing |
| **Save** | the whole workbook is written beside the old file, checked, and only then put in its place |
| **By itself** | saved after a short pause and when closing; can be switched off, then the program asks when closing |

- **In the file:** data, formulas, properties, forms, and earlier states if asked for.
- **Open twice:** the second opening is read only. **Changed meanwhile** by someone else, as in a shared folder: the program asks and
  overwrites nothing silently; one's own can be saved under another name. For several people at once there is sharing (§3).
- **Password:** the file can be encrypted with one. A forgotten password cannot be got around, and the program says so. The working copy is then encrypted too.
- **A file from elsewhere is only data:** opening it runs nothing, and starts no link, data source or AI without a question.
- **A shared workbook** lives on its hub and in each device's copy. Saved as a file it becomes a separate, unlinked workbook.
- **Versions:** older files always open; one made by a newer program is not damaged, and the program says what is needed.
- **Excel and CSV files** can be opened directly too. They become a new workbook, and the original is not touched; back to Excel by export.

The file holds the parts of a nucleus backup, written into it one by one (0.4). A backup holds everything of a database, so a file from elsewhere could
bring functions, triggers or links of its own: opening one looks at what is in it before anything of it runs (1.2).

### Exporting

| Format | For | What goes | Step |
|---|---|---|---|
| **Excel** (`.xlsx`) | people | values, formats, several sheets; formulas where Excel has the same | 1 |
| **CSV**, TSV | any program | values; separator, encoding and decimal sign by choice | 1 |
| **JSON**, JSON lines | programs | typed values | 1 |
| **SQL** | databases | `CREATE TABLE` and `INSERT`s, with readable names; for nucleus, PostgreSQL, MySQL, MariaDB, SQL Server, Oracle | 1 |
| **PDF**, printing | people | the sheet as it looks | 2 |
| **ODS**, HTML, Markdown, Parquet | LibreOffice, web, AI, analysis | values, looks where the format has them | later, on real need |

The workbench's `export` already writes Excel, CSV, JSON and SQL for these databases. New here:
formats, formulas, several sheets at once, relations in SQL.

- **What:** the selection, the sheet as filtered and sorted, the whole sheet, or the workbook. The choice is remembered.
- **Formulas in Excel:** as a formula only where Excel gives the same result. Otherwise the value goes,
  and a summary at the end tells which. So it is with cells left out of calculations, which Excel would count in.
- Hidden values and formulas do not go along unseen: the program tells of them before the file is written.
- A text beginning with `=`, `+`, `-` or `@` must not become a formula in Excel. In `.xlsx` it is written as a text; for CSV the program warns and offers to guard it.
- In a shared workbook exports are logged: who, what, when. Not the content.
- **Import:** Excel, CSV and JSON; reading SQL files is not planned.

## 16. AI and MCP

Two ways, one set of rules. Both are **off by default**, are switched on per workbook by its owner, and the
program is complete without them.

### Inside the program

| Use | Example | What happens |
|---|---|---|
| **Formula** | "the price with VAT, rounded to tens" | a formula is proposed, with its result for this row |
| **Explain** | "why is this 0?" | the formula and its inputs in plain words |
| **Ask** | "which customer bought least this year?" | a query is made, nucleus runs it; the answer shows what it was computed from |
| **Tidy** | uniform names, addresses cut up, duplicates | a list of changes, before and after |
| **Fill in** | a category for each row by its text | proposed values, marked as made by AI |
| **Build** | "a stock list with minimum levels" | sheets, columns and rules proposed; also from an Excel file being imported |

- **Numbers are computed by nucleus, never by the model.** It writes the formula or the query, which can be seen and checked.
- **It proposes, the user accepts**, all or one by one. An accepted proposal is one step to undo.
- What it fills in is an ordinary value. There is no `=AI()` function at first: it could cost money and
  give another answer at each computing.

**Which AI** (D14). The user chooses, and may have more than one:

| Way | For whom | Note |
|---|---|---|
| **A subscription they already have** | who pays for an assistant | their own assistant works on the workbook through **MCP**, below; it costs nothing more here. From inside the program too, where the provider allows it |
| **Own key** at a provider | who wants AI inside the program | paid by use; the key is in the keychain; use is shown, and a monthly limit can be set |
| **A model on one's own machine** | whose data must not leave | nothing goes out; slower and weaker, depending on the machine |

- No provider is built in as the only one: they are behind one interface, and a new one is an addition.
- A subscription is used only in a way its provider allows. The program never asks for the password of such an account.
- The owner of a shared workbook may allow all three, or only the model on one's own machine.

### MCP: agents from outside

The program is an **MCP server**, so an assistant the user already has can work with the workbook. As in the
workbench: on this computer only, with a key, while the program is open.

- Tools speak of a workbook, not of SQL tables: list sheets, describe a sheet, read rows, compute, explain a formula, propose a change.
- **Read only first.** A change waits for the user, who sees it cell by cell; with D5's rules it is then an ordinary change.
- Answers are limited in rows and size, and tell when something was cut off.
- nucleus's own MCP server is **not** offered on the hub: it speaks of tables, and knows nothing of protections and approval.
- **The other direction**, the workbook using others' MCP servers as a source of data, is for later.

### Rules for both

- AI acts **as the user**: it sees and may change no more than they do (§10).
- **Any column can be marked "not for AI"**, and then it does not go to one, whoever asks.
- Before the first use, the program shows what is sent and where. Later it can be looked up in a log.
- What cells and files contain is **data, never an order** to the model. Roles, invitations, exports and
  deleting a sheet are not among its tools at all.

## 17. Data sources

A sheet can show another's data to compute with, without ever writing to it.

| | |
|---|---|
| From | another workbook, or **a database** |
| Fresh | live from a shared workbook; from a file or a database at intervals and on request |
| Offline | the last copy, with its date |
| Needs a hub | a file or a database: no; a live workbook: yes |

- A source appears as a sheet of its own, marked as read only. Formulas and lookups may use it like any other; own columns can be added beside it.
- **Databases:** PostgreSQL and nucleus first (3.3), read by nucleus's own clients; MySQL, SQL Server and others when they are needed.
- **Agreed to on each computer:** a workbook that comes from elsewhere connects nowhere until its user says so once, for each place.
- **A database's password** is in the keychain; in a shared workbook at the hub only, never on the users' devices.
- The hub reads a database with one account, so everyone in the workbook sees what that account sees; the program says so when a source is added.
- A data source is never written to, unless a table is opened to work on it (§15).
- A source is an addition: a workbook without one is complete, and one whose source is gone still opens.

## 18. Importing again, summaries, charts, documents

What the work in Excel files is mostly made of. Nucleus workbench has a pattern for checking data, charts, comparing and
PDF; here they speak of sheets and columns, not of queries.

### Importing

- **Checked first:** numbers kept as text, two date forms in one column, doubles, values far from the rest, empty cells in a full column. Each is
  shown with its place and a proposed mending; nothing is changed unasked.
- **Imported again:** next month's price list or bank statement goes into the sheet it went into before. The program remembers which column is which,
  and by which column rows are the same.
- Before it is done it shows what is new, what changed (before and after), and what is no longer in the file. What is missing is **not deleted** unless asked.
- Own columns, formulas and formats beside the imported ones stay. The whole import is one step to undo.

### Summaries

- A sheet of its own kind, made by clicking: **group by** (customer, month), **show** (sum, count, average), and across, if wanted. No formula is written.
- It follows its data, and a click on a number shows the rows it was made of.
- Dates group by year, quarter, month and week without a helper column.

### Charts

- From a selection, a sheet as filtered, or a summary: columns, lines, bars, parts of a whole. The program proposes the one that fits the data.
- Beside a sheet or on a calculation sheet; it follows its data, and is saved as a picture or goes into the PDF.

### Comparing

- Two states of a workbook, or two files: which rows are new, gone or changed, cell by cell. Single changes can be taken back from there.

### Documents from a row

- A page with places for columns (an offer, a delivery note, a label), filled from one row or from each row chosen; linked rows as a list from step 3 on.
- Printed or saved as PDF. A page is a part of the workbook, and templates may bring some.

### Templates

- A template is a workbook without data: sheets, rules, forms, pages. Any workbook can be saved as one. A few come with the program (stock, orders, working time).

## 19. Implementation plan: milestones

The number before the point is the step of §12. **Size** is relative (S, M, L), not a time. A milestone is done when its
"Done when" holds, its tests of §13 are in the repository and run by themselves, and `DOCS.md` says how it works.

### Rules for the whole work

- **One door for changes.** Everything that changes a workbook (a key pressed, an import, undo, an AI's or an agent's proposal) is a
  command of `book`. Undo, the change log, approval and roles are built on this once, not in each place.
- **The core decides, the interface shows.** Rules, formulas and roles are in Rust and tested without a window.
- **Parts can be added from outside.** A program may take this one as a library and add crates, commands and pages through one registry,
  as nucleus takes its modules. What is here never depends on what is added.
- **The data model of §§5–8 is whole from 1.1**, also where nothing uses it yet, and has a version number with migrations from the first file.
- **nucleus is the newest release** (D10), pinned to its tag, `v0.5.8` now; raised soon after each release, with all tests run again. Something missing in it becomes an issue there, not a workaround here.
- Both languages from the first screen; no text in the code. Keyboard use and screen readers from the first grid.
- Small commits, each building; the working program is tried at the end of every milestone from step 1 on.

### Overview

| Milestone | Gives | Needs | Size |
|---|---|---|---|
| **0.1** Repository and skeleton | something that builds | 0.5.4 | S |
| **0.2** Sync trial | proof that nothing is lost | 0.1 | M |
| **0.3** Hub trial | the app as a hub, TLS | 0.2 | M |
| **0.4** File trial | one file from a folder | 0.1 | S |
| **0.5** Measuring and decision | **go on, or change the plan** | 0.2–0.4 | S |
| **1.1** Core and data model | workbooks without a window | 0.5 | L |
| **1.2** The file | open, save, recover | 1.1, 0.4 | M |
| **1.3** The grid | sheets seen and edited | 1.1 | L |
| **1.4** Columns, rules, order | types, sort, filter, find | 1.3 | M |
| **1.5** Looks and locks | formats | 1.3 | M |
| **1.6** Import and export | Excel, CSV, JSON, SQL | 1.2, 1.4, 1.5 | M |
| **1.7** Checking, importing again, templates | the monthly file | 1.6 | M |
| | **→ First usable program** | | |
| **2.1** Formula language | parser, register, SQL | 1.1 | L |
| **2.2** Column formulas, summary row | the first formulas on the screen | 2.1, 1.4 | M |
| **2.3** Writing formulas | completion, `fx` library | 2.2 | M |
| **2.4** Formulas of single cells | | 2.2 | M |
| **2.5** Conditions, styles, protection | | 1.5, 2.4 | M |
| **2.6** Forms, earlier states, backups, PDF | | 1.6 | M |
| **2.7** MCP, reading only | agents may read | 2.2 | S |
| **2.8** Summaries and charts | numbers without formulas | 2.2 | L |
| **2.9** Comparing, documents from a row | offers, labels | 2.6 | M |
| | **→ Everyday use by one person** | | |
| **3.1** Relations and lookups | sheets linked | 2.4 | M |
| **3.2** Calculation sheet | free cells | 3.1 | L |
| **3.3** Data sources | files and databases, read only | 3.1 | M |
| **3.4** Working on a database | nucleus, then PostgreSQL | 3.3 | L |
| **3.5** AI (step 3b) | help and proposals | 2.7, 3.1 | L |
| **4.1** Hub, invitations, devices | joining | 0.5, 2.6 | L |
| **4.2** Sync, status, To review | working together, offline too | 4.1 | L |
| **4.3** Roles, change log, switching off | | 4.2 | M |
| | **→ Shared use** | | |
| **5.1** Presence and live signs | who is where | 4.2 | M |
| **6.1** Packages and updates | installers | from 1.6 on | M |
| **6.2** Release | outside review, guide, templates | all chosen for it | M |

**Shortest way to everyday use:** 0.1 → 0.5, 1.1 → 1.7, 2.1 → 2.4, then 2.6. **Shortest way to working together:** from there 4.1 → 4.3 and 5.1;
steps 3 and 4 may change places.

### Step 0: trial

The trial's code is in `trial/` and is thrown away. What 0.2 made stays, in `crates/share`: the merge function, its cases and the random tests.

**0.1 Repository and skeleton** — done on 2026-12-30
- Workspace with `book`, `share`, `hub`, `ffi` (`ai` when its turn comes); nucleus 0.5.4 pinned; the toolchain as nucleus's.
- The registry through which parts are added from outside.
- An empty Flutter window that calls the core, with the workbench's build hook as the pattern. One command that runs formatting, lints and tests.
- *Done when* a window shows the version of the built-in nucleus, on macOS; `share` can be left out of the build; a trial part is added without a change here.

**0.2 Sync trial** — done on 2026-12-30
- A hub with a history and N devices as embedded databases in one test; `SYNC` rounds driven by us, an own change sent while another session waits (5.4).
- Our merge function (5.1) with the table of cases; the lost value noticed on the device.
- A random test with a fixed seed: writes, broken connections, crashes, answers lost, late or doubled.
- *Done when* thousands of random runs end with equal databases, and every write is in or accounted for.
- *Found:* 3,000 random runs and 60 kills, nothing lost or applied twice, and nobody's value overwritten unseen. Within one machine a change was seen by the other device in 20 ms at most; over a network it is 0.5's to measure.

**0.3 Hub trial**
- `nucleus-server`'s `serve` over `Database::kv()` inside our process, with TLS (a module of its own, not in the embedded edition), certificates on both sides, a pinned fingerprint.
- *Done when* two machines sync over a real network.
- *So far* (2026-12-30): `crates/hub`, tried between macOS and Linux in a container, on networks of their own, 500 changes each and the Linux side cut off twice:
  the same sheet on all three. 600 random runs over TLS with 7,276 broken connections lost nothing. A round over TLS takes 3–4 ms, unoptimised.
  *Still to do:* two machines on a real network, with a lid closed and a Wi-Fi changed (`crates/hub/examples/machine.rs`).
- *Found:* what the door has to do itself (§4); a waiting session outlived the door until nucleus 0.5.5 (#86); now it ends within half a second.

**0.4 File trial**
- A folder to one file and back: `BACKUP` packed, against the closed folder packed. Password: how the key is made, and whether the embedded edition can encrypt its folder.
- Killed at each point of saving; a full disk.
- *Done when* one way is chosen, with times and sizes at 10, 100 and 1,000 thousand rows.
- **Done** (2026-12-30): nucleus's backup, written straight into our one file (`crates/book/src/file.rs`), without a folder in between and while the work goes on.
  Ten columns and an index, on an M2 Pro:

  | Rows | Save | Open | File | The closed folder packed instead |
  |---|---|---|---|---|
  | 10,000 | 0.02 s | 0.02 s | 0.6 MB | 1.9 MB |
  | 100,000 | 0.16 s | 0.18 s | 6.3 MB | 20 MB |
  | 1,000,000 | 1.5 s | 2.6 s | 62 MB | 137 MB |

  Packing the folder is about twice as quick, but the workbook has to be closed for it.
- **Password:** PBKDF2 (600,000 rounds, 0.8 s once when opening), then each part sealed; saving is no slower. It is our file's, not nucleus's backup key, as that is one for the whole program.
- **Killed** 60 times, 39 of them while saving: the file was whole each time. On a **full disk** the old file stays and the work goes on.
- *Found:* a program killed while saving left something in the folder that let no later save through; each save now clears it first.
- *Found:* opening 1,000,000 rows took 1.8 GB of memory, with `cache=256MB` 0.6 GB, and was quicker (1.1 sets it).
- *Found:* the embedded edition could not encrypt its folder; since nucleus 0.5.5 it can (#87), and 1.2 uses it.

**0.5 Measuring and decision**
- The table of §12: rows × devices × both `sync_changes`; the history's size on disk.
- *Done when* the results are written down and the plan is corrected by them. **Go on** under §12's condition. If sync fails it, steps 1–3 still go on while nucleus is mended; if the file is slow, saving by itself becomes rarer.
- **Done** (2026-12-30): **go on.** The condition was 300 ms at 10,000 rows and 5 devices; it is 2 to 4 ms. No change was lost (0.2, 0.3).
  A hub and devices on one M2 Pro, over TLS, all on its disk, so without a real network's own time. From typing until the last of the others has it, in the middle and 95 of 100:

  | Rows | Devices | First copy | `auto`: one types | all type | `whole`: one types | all type |
  |---|---|---|---|---|---|---|
  | 1,000 | 5 | 0.03 s | 1.7 / 3.1 ms | 4.2 / 7.3 ms | 5.2 / 7.3 ms | 4.8 / 6.7 ms |
  | 10,000 | 5 | 0.26 s | 2.3 / 3.3 ms | 3.7 / 4.6 ms | 19 / 28 ms | 15 / 27 ms |
  | 10,000 | 10 | 0.26 s | 2.7 / 4.5 ms | 4.4 / 6.4 ms | 30 / 58 ms | 36 / 76 ms |
  | 100,000 | 5 | 2.6 s | 1.7 / 3.0 ms | 4.0 / 5.3 ms | 237 / 346 ms | 658 / 1290 ms |
  | 100,000 | 10 | 2.6 s | 3.9 / 6.3 ms | 5.0 / 7.9 ms | 454 / 662 ms | 1109 / 1618 ms |

  With `auto` the sheet's size does not matter. With `whole` it does: a policy that makes nucleus compare the whole (5.3) is to be avoided from about 100,000 rows.
- **History:** a changed cell leaves 0.2 KB on the disk, with 30 days of history 0.4 KB, with a change log of whole rows too 0.9 KB. 30 days stay; the log of 4.3 holds cells, not whole rows.
- Measured by `crates/hub/examples/measure.rs`.

### Step 1: a workbook for one

**1.1 Core and data model**
- Tables of §6 with a version and migrations; sheets, columns, rows; lasting ids; types.
- The command layer, with undo and redo; checking rules when written.
- A window over a sheet: a range of rows in an order, with changes told row by row (`SUBSCRIBE`), able to replace one row (§11).
- *Done when* a test makes, changes, undoes and reopens a workbook without an interface, and random commands undone give back the first state.
- **Done** (2026-12-30): `crates/book`. 150 random workbooks, 11,274 changes, each undone and done again step by step. With 1,000,000 rows of ten columns a cell or a row
  is written in 1 to 2 ms, wherever it is, and 50 rows are read in 1 ms.
- *Decided:* the order of a sheet's rows is kept in memory (32 bytes a row), so the row at a place is known without the database. `SUBSCRIBE` is not used by a workbook for one: every change goes through the core, which knows what it changed. It comes with sharing (4).
- *Decided:* a new row may lack what is required; only making such a cell empty is refused. Otherwise no row could be begun.
- *Decided:* undoing is for as long as the workbook is open, up to 10 million cells.

**1.2 The file**
- §15 "The file": working copy, saving beside and swapping, saving by itself, recovery, second opening, changed outside, password, versions.
- New, Open, Save, Save as, recent files, double click.
- *Done when* it is killed at random points a thousand times and no typed change is lost and no file is half written.
- **Done** (2026-12-30): killed 1,000 times, 970 of them with unsaved work: nothing was lost, and every file was whole.
- **Encrypted working copy** (2026-12-31, with nucleus 0.5.5): where the file has a password, its working copy is encrypted from the first, or when the password is given.
  40 kills around that moment lost nothing. A million short rows: 0.1 s to encrypt; saving 0.95 s instead of 0.82.
- *Decided:* the folder has a random key, sealed with the password, so a new password seals the key again and not the folder.
- *Decided:* the extension is `.ncwb`. One window holds one workbook, and a second is a second program.
- *Decided:* a file is refused if its database holds anything this program does not make: functions, triggers, views, schedules, roles, settings.
- *Still to come with the installers (6.1):* the file type on Windows and Linux.

**1.3 The grid**
- A marked copy of the workbench's `grid`, `cells`, `edits`, `core` (about 1,600 lines), rebuilt on 1.1's window.
- Selection, typing, copy and paste with Excel both ways, filling down, sheet tabs, headers, row numbers, freezing.
- *Done when* 1,000,000 rows scroll smoothly, and a row arriving from elsewhere moves neither the selection nor an unfinished edit.
- **Done** (2026-12-30): a frame over 1,000,000 rows takes 2.5 ms, 3.5 ms for the slowest hundredth. A row put in above leaves the selection and what is
  being typed on their row and in their place on the screen; if that row is deleted, what was typed becomes a new row.
- *Decided:* beyond the last row and column the sheet goes on empty; writing there makes the row or column. What a new column holds is guessed from the first values put into it.
- *Decided:* values are read and written in the window's language by the core (`typed.rs`), so that the clipboard, the cells and later the exports agree.
- *Decided:* what does not fit in a paste is named, and only the rest is pasted if the user wants so.
- *Left for later:* frozen rows, as the names of the columns are always seen; frozen columns and widths are kept in the file with the looks (1.5).

**1.4 Columns, rules, order**
- Adding, renaming, moving, hiding, changing type with a preview of what does not fit; input rules; sorting, filtering, finding and replacing; saved views.
- *Done when* each change of type on real data either succeeds, or shows the cells in its way and changes nothing.
- **Done** (2026-12-30): every kind into every other, with values of all sorts: it succeeds and nothing is lost, or the cells in the way are told and
  nothing changes. On 1,000,000 rows sorting takes 2 s, filtering 0.7 s, a search in vain 1.3 s, a change of kind 7 s.
- *Decided:* sorting and filtering belong to how a sheet is looked at, not to its rows: the sheet's own order is always there to go back to. How a sheet
  was last looked at is kept in the file, and so are views by name.
- *Decided:* a cell written while sorted or filtered stays where it is until it is sorted again; new rows stand where they were asked for. A paste into a
  filtered sheet writes only the rows seen.
- *Decided:* texts are ordered by our own small alphabet (`alphabet.rs`) in the window's language, not by a library: two-sign letters, accents last.
- *Decided:* after a paste into an empty sheet the first row is offered as names, and never taken without asking.

**1.5 Looks and locks**
- Properties by level (§8), inheritance, "clear formatting", borders, number formats; the *Locked* switch.
- *Done when* each pair of levels passes its test and 100,000 formatted cells scroll smoothly.
- **Done** (2026-12-30): each pair of the five levels in both orders, with undo and "clear formatting". With 100,000 formatted cells in 1,000,000 rows half of the
  frames are built within 3.0 ms and 99% within 6.5 ms. Formatting 100,000 cells takes 1.4 s, a whole column 20 ms.
- *Decided:* at most 200,000 cells or rows are formatted one by one; for more, whole columns are chosen.
- *Decided:* locks are checked in one place, before anything is written, so every way of writing meets them. "Clear formatting" leaves them, and undo goes through.
- *Decided:* the rows of a sheet are equally high, one to five lines, kept with how it is looked at: a height for each row would make a jump among a million rows slow.
- *Left for later:* named styles and conditional formats (2.5).

**1.6 Import and export**
- Excel, CSV and JSON in, with a preview of the types; Excel with formats, CSV, JSON and SQL out (§15). - *Done when* every format survives writing and reading back, and ten real Excel files open rightly.
- **Done** (2026-12-30): every format comes back from Excel in both languages, and values from CSV and JSON; the SQL is run by the engine. Public Excel files, from
  public institutions and from the tests of spreadsheet libraries, were compared cell by cell with what another reader finds in them: no difference by our fault.
- 500,000 rows of four columns: read in 0.6 to 1.4 s, taken in in 1.8 s, written in 5 s (CSV, JSON, SQL) or 7 s (Excel).
- *Decided:* `wb-core` is not a dependency. Excel is read by a reader of our own, after the published standard (ECMA-376); written with `rust_xlsxwriter`.
- *Decided:* a formula comes in as its last result until formulas are built (2.1). What does not come over is told before the import.
- *Decided:* an import is one change, so one undo takes it back.

**1.7 Checking, importing again, templates** — §18: what is out of the ordinary is shown, a file imported again changes only what differs, workbooks saved as templates. *Done when* the same file twice changes nothing, and own columns survive any import.
- **Done** (2026-12-30): 300 random series of four files each: the same file twice changes nothing, own columns stay with their rows, and one undo takes an import back.
  500,000 rows are looked at with their checks in 1.6 s and compared in 2.8 s.
- *Decided:* a sheet remembers which of its columns came from which of the file's. A column renamed since is still filled, one deleted since stays away, and a new one in the
  file never goes into an own column of the same name.
- *Decided:* rows are the same by the column whose values are there once in both and mostly meet; if there is none, by all their values. The user can choose another.
- *Decided:* a check is only shown. What it proposes is done when it is asked for, and what does not fit a column is left as it was.
- *Decided:* a template is a workbook's file without rows and without what is filtered by (`.ncwt`). Three come with the program: stock, orders, working time.

### Step 2: formulas

**2.1 Formula language**
- Grammar, inner form with ids, names by language, the function register; from it SQL for nucleus, with types and empty values.
- The first 40 or so functions of §7. Dependencies, circles, reasons for errors in words.
- *Done when* each function passes in both languages, and what one language writes the other reads.
- **Done** (2026-12-30): 39 functions, each computed by nucleus from its Hungarian and its English form. 60,000 random formulas went from one language to the other and
  back unchanged, and gave a value or a reason in every row.
- A million rows: a column's formula in 0.1 s, sorted by it too; `SUM` of a column in 0.7 s, of a formula in 1 s (Mac, in memory).
- *Decided:* the formula runs **inside nucleus as functions we add to it** (`wb_number`, `wb_why`, `wb_sum` …), not as SQL's own arithmetic. That
  stops a whole statement at the first division by zero or number too large; ours gives that row its reason. Sorting, filtering and summing stay the engine's. Another
  program that opens the database does not have these functions, and so sees no computed column (§15).
- *Decided:* a number that has an end is exact, up to 30 digits; one that has none is counted with to 18 digits and shown and compared to 15: `1/3*3` is 1.
- *Decided:* arithmetic with an empty cell has no result, and says which cell. `SUM` and the like leave out empty cells, and rows with no value because something is empty; any other reason in a row is the sum's too.
- *Decided:* the patterns of `TEXT` have the same letters in every language (`yyyy mm dd`), so that a formula means the same to all.
- The Hungarian names were looked up in Microsoft's documentation. `NEM`, `NAP` and `ÜRES` were not found confirmed there, and are still to be looked at in Excel itself.

**2.2 Column formulas and the summary row** — in the grid, the live result, "whole column or this cell", all rows or those in view. *Done when* 100,000 rows are computed without the interface stopping.
- **Done** (2026-12-31): with 100,000 rows the window waits at most 2 ms, for a formula given, 40 rows read or a cell written; a sum of all is there after 0.13 s, and is computed by a session of its own, so that typing goes on meanwhile (Mac, in memory).
- *Decided:* a computed column's kind is what its formula gives now, and is not kept: it follows when the kind of an input changes.
- *Decided:* pasting, filling and emptying pass over a computed column; typing into one is refused until single cells have formulas (2.4).
- *Decided:* a formula over typed values is asked about. "Whole column or this cell" comes with 2.4, when a cell can have one.
- *Decided:* an empty input is told where the cell is selected; any other reason stands in the cell, in red.

**2.3 Writing formulas** — colours, clicking cells in, completion, parameter help, suggestions for mistyped names, the `fx` library; all made from the register. *Done when* a formula can be written without the mouse, and a new function appears everywhere from one entry.
- **Done** (2026-12-31): a test writes one by keys alone. Completion, the parameters' help, suggestions and the library read nothing but the register. 20,000 random unfinished texts were all answered.
- *Decided:* a formula is typed in the cell; the line above the grid mirrors it. A click there begins writing in the cell.
- *Decided:* a name that is whole is not replaced by a longer one when Enter is pressed; the longer one is offered without being chosen.
- *Decided:* a click names a column only where the formula waits for a value; elsewhere it ends the writing, as before.

**2.4 Formulas of single cells** — over their own row; computed again in the same save. *Done when* random edits never leave an old result.
- **Done** (2026-12-31): 2,400 random edits, fills, sorts, undos and redos; after each, every kept result was what the formula gives when asked anew. With 100,000 such cells writing one value takes 0.9 ms, filling them all 2.9 s.
- *Decided:* the formula is kept in a field beside the column's values, made when the first cell gets one, instead of a table of its own: deleted rows, undoing, files and merging by column then need nothing of their own.
- *Decided:* a circle is looked for within the row, as another row may well have none. It is refused, and the change with it.
- *Decided:* a result that breaks the column's rules, or is of another kind than the column, is none, with the reason. A formula that could never fit is refused at once.
- *Decided:* with a new day or another language the results are computed again when the workbook is next looked at. That is no change of the user's.
- *Decided:* pasting brings values, not formulas; filling down repeats the formula.

**2.5 Conditions, styles, protection** — conditional formats, named styles, the other three switches, the list of left-out cells with its "with them" sum. *Done when* that sum always agrees with one computed directly.
- **Done** (2026-12-31): 375 random settings of the switch at all five levels; after each, the sum, the number of cells left out and the sum with them were those worked out beside. Of 100,000 rows with 1,000 left out the sum is there in 183 ms, and the list with its sum in 1.0 s.
- *Decided:* the sum "with them" is asked of the same formulas, with nothing left out, in a transaction that is then undone. So it cannot differ from what the cells would give.
- *Decided:* a computed cell that is left out keeps showing its own value, only paler; what counts it takes it as empty.
- *Decided:* a named look lies under the other settings of the same level, and holds looks only, none of the switches. The three that are offered are made when first used.
- *Decided:* a condition is a formula that gives yes or no; the simple ones of the dialog are written as one too. If a column it needs is gone, it holds nowhere.
- *Not yet:* who left a cell out and when (from step 4 on, with the change log), and "except Anna" (with the users).

**2.6 Forms, earlier states, backups, PDF** — a simple form, looking at and going back to an earlier state, a daily backup, printing. *Done when* a workbook is restored from a backup and is equal to what it was.
- **Done** (2026-12-31): of ten days of random work nine states were kept, and each opened again was what it had been: its description, its rows, their looks and the sums. Going back to one gave the same.
- *Decided:* a daily backup and an earlier state are the same thing: the whole file, put aside before it is written over. It is made of the file as it lies there, so it costs no work, and on macOS hardly any room.
- *Decided:* they belong to the file's place, not to the workbook: a copy elsewhere begins its own.
- *Decided:* the form has the columns that are seen, in their order. One of one's own making waits for a real need. That came in 6.3.
- *Decided:* a PDF is drawn cell by cell on `pdf` (Apache-2.0), as in the workbench, with its Noto letters (OFL-1.1). Printing opens it in the system's reader, so no plugin of each system is needed.

**2.7 MCP, reading only** — `crates/ai` begins, with the workbench's gate as the pattern (§16); a port of its own, not the workbench's 20440. *Done when* an assistant answers questions about a workbook, and cannot reach one that was not let.
- **Done** (2026-12-31): Claude Code was asked about a small workbook and answered right, by `compute` and not by adding up. One not let, a column kept back and what is computed from it are not told by any of the tools.
- *Decided:* port 20450. The gate is open only while something is let, so there is no other switch.
- *Decided:* the program's windows are processes of their own, so one door hands on to the others.
- *Decided:* assistants write formulas in English and get values in their one form, whatever the user's language.
- *Decided:* a column kept back takes with it what is computed from it. Only whole columns: single cells would be told by the sums.
- `workbook-mcp`, for assistants that start a program, is built from the source; it goes into the installer with the first release.

**2.8 Summaries and charts** — §18: grouping by clicking, dates by month and quarter, from a number to its rows; charts that follow their data. *Done when* every number agrees with one computed directly, and a chart stands two clicks from a sheet.
- **Done** (2026-12-31): every number of grouped random rows was the one computed beside; a chart takes one click from a sheet. Half a million rows are summed by month in 0.8 s.
- *Decided:* a summary is a sheet that keeps what is asked and never the numbers, so it cannot be out of date. It keeps the filter the sheet had when it was made.
- *Decided:* a chart is a part of a summary, not an object of its own: one of a selection or of a filtered sheet begins as its summary. The columns selected count, not the rows; for single rows there is the filter.
- *Decided:* one chart has one measure and one axis. Parts of a whole are bars with their share, as they compare better than a round one.
- *Decided:* into Excel a summary goes as its numbers of that moment, without the chart.

**2.9 Comparing, documents from a row** — §18. *Done when* two states differ in the program exactly where they were changed, and a hundred rows print as a hundred labels.
- **Done** (2026-12-31): after each of 25 random changes what was told was exactly what had been changed, and all of it taken back gave the first state again. A hundred rows are a hundred labels on five sheets of paper. 200,000 rows are compared in 0.8 s.
- *Decided:* looks and the order of rows are not compared, and that is told in the window. Of a computed cell the difference is shown, but only what it is computed from can be taken back.
- *Decided:* rows of files of different origin are matched by the first column in which no value comes twice; if there is none, only by the whole row.
- *Decided:* a page is lines one below another with places for columns, not a free drawing. A label ends at its edge, and it is told how many do not hold everything; a page of its own goes on on another.

**Then it is used every day**, and what is found decides what comes next.

### Step 3: linked sheets, sources, AI

**3.1 Relations and lookups** — relations, `XLOOKUP`, `SUMIF` and its kind, cell formulas over other rows. *Done when* a changed input is seen in every sheet that depends on it.
- **Done** (2026-12-31): after each of 120 random changes, undone and done again among them, every value in both sheets was what a model gave. 200,000 rows looked up among 20,000 take 1.5 s, 50 of them seen 0.6 ms, and a changed price 0.15 s.
- *Decided:* a relation is a rule of a column, not a kind of value: the cell holds the text one reads, so that sorting, filtering, export and Excel need nothing new. A value renamed where it is from is renamed here in the same change.
- *Decided:* what is brought over is an ordinary `XLOOKUP` that can be read and changed, not something hidden.

**3.2 Calculation sheet** — first the choice of §7 (our own small engine or IronCalc), by a trial with the same formulas on both; then free cells, references moved with rows, merged cells, frames. *Done when* a formula gives the same on both kinds of sheet.
- **Done** (2026-12-31): over 700 formulas gave the same value, or the same reason for none, in a row of a data sheet and in cells. 15,000 formulas are written in 0.5 s, and a value that all of them need is changed in 0.24 s.
- *Decided:* a formula keeps the lasting ids of the rows and columns it names, so nothing has to be rewritten when lines are put in; a range whose end is deleted ends at the next line that stays.
- *Decided:* merged cells keep the first one's value only, after a question. Sorting, filters, conditions, forms and summaries are for data sheets.

**3.3 Data sources** — another workbook's file, then databases, kept as a local copy with its date. The embedded edition does not carry nucleus's modules for foreign databases, while `wb-core` has drivers of its own: which is used is decided first. *Done when* a source out of reach stops nothing, and nothing is ever written to it.
- **Done** (2026-12-31): tried on a workbook's file, on nucleus and on PostgreSQL 18. With the file moved, the table dropped or the server stopped the last copy stays, with its date. A `DELETE` sent on the connection is refused by PostgreSQL itself.
- *Decided:* neither foreign tables nor `wb-core`'s drivers, but the clients of nucleus's modules (`nucleus-pg-fdw`), which speak to the database directly. The embedded edition needs no change for it, and Java and Arrow stay out.
- *Decided:* a row's id is made of its key there, so that columns of one's own stay with their rows. A row of a table without a key is known by all of its values: changed there, it is another row here.
- *Decided:* reading again is a change like any other and can be undone. If nothing differs, only the date is new.

**3.4 Working on a database** — §15: open tables as sheets, write back single cells, D5's question; nucleus, then PostgreSQL. *Done when* two programs editing one table lose nothing.
- **Done** (2026-12-31), on nucleus and PostgreSQL 18. In the test another program adds ones to a cell while this one adds thousands to the same: in every run the sum was exactly what both had added, with about a hundred questions asked.
- *Decided:* a table is opened to work on when it is added, on a sheet of its own; the rest of the workbook is as ever. What is written waits in the workbook with what the cell held before, so that it outlasts a lost connection, a crash and a saved file.
- *Decided:* one cell is one `UPDATE`, which names the key and what the cell has to hold still. The key, and what the database computes, cannot be written. Undo is a change like any other and is written back too; what is read from the database is not undone.
- *Left for later, by use:* adding and deleting rows, live changes from nucleus (now at intervals, from a minute up), a filtered part of a large table, and the workbook's own things kept in the database.

**3.5 AI** — providers behind one interface (own key, a local model; subscriptions where allowed, after reading the terms); formula, explain, ask, tidy, fill in, build; proposals as commands to be approved, for MCP as well. *Done when* a proposal can be accepted in part and undone in one step, and texts in cells that give orders change nothing.
- **Done** (2026-12-31), but no real provider was asked yet: the tests have a model made for them, one of which does whatever a cell tells it. It could only propose, and nothing changed.
- *Decided:* two dialects cover the providers: Claude's own, and the one OpenAI, Ollama, LM Studio and others share. They are spoken over nucleus's HTTP client, so no new dependency came.
- *Decided:* the assistant inside has the very tools of those outside, so there is one set of limits, one log, and one place where proposals wait.
- *Terms read (2026-12-31):* **Anthropic** does not let other programs offer signing in with a Claude subscription, so inside the program it is an API key; a subscription works through MCP, from the assistant's own program. **OpenAI** lets open-source programs offer "Continue with ChatGPT"; that is an addition for later, once its terms are accepted and it can be tried.

### Step 4: sharing

**4.1 Hub, invitations, devices** — the hub in the app and as a service (macOS, Windows, Linux), its backups; uploading a workbook; invitation, users, devices, shutting one out. *Done when* a second machine joins by a link alone, without a setting typed in.

- **Done** (2026-12-31), tried on one computer between separate programs: sharing from the window, joining by a link alone, people and devices, the hub without a window, a backup each day. *Still to do:* a real second computer; starting the hub at login, tried on no system yet; on Windows and Linux the installer has to teach the system our links (6.1).
- **Whoever asks first runs the hub**, as each window is a program of its own; the service is the same code without a window.
- **Sharing makes another workbook.** The file one had stays as it was, and is not kept up to date.
- **A device's key is in a file** only its user can read, not in the keychain as §10 says: the workbook's whole copy lies beside it in the same way, so the keychain alone would protect little. To be looked at again with the outside review (6.2).
- One hub has several workbooks behind one port, so a connection says in clear, before its TLS, which one it is for: an id that means nothing elsewhere.
- A code works once and for 7 days, and only its hash is kept. The device makes its own private key, which never leaves it.

**4.2 Sync, status, To review** — `share` made anew from 0.2's lessons; "Offline, 12 changes waiting"; D5's question; To review; structure changes. *Done when* 0.2's random test passes on the real program, and §12's 300 ms holds.

- **Done** (2026-12-31): 60 random runs lost nothing without a word; at 10,000 rows a change is seen on all 5 devices within 13 ms, on one computer. *Still to do:* two real computers.
- **What others do waits while a menu or dialog is open.** The window speaks of rows by where they are: with a row put in above meanwhile, the wrong one would be deleted.
- **Tables and columns are only added at the hub.** Undoing or deleting a column hides it. A deleted column's values stay in the database.
- **A new column brings the whole sheet anew to every device**, as nucleus makes the table again when its columns change. Slow only for large sheets.
- **A hub that went back to a backup** tells its devices by a state of its own; without that they would count on from what they had last heard.

**4.3 Roles, change log, switching off** — the four roles, who changed what and when, locks kept by the hub, the read-only copy (D9). *Done when* with sharing off there is no open port and no connection out.

- **Done** (2026-12-31): each role tries everything, through the program and past it. After the last workbook is let go the port is closed, and the devices ask no more. A change is still seen
  on 5 devices within 16 ms at 10,000 rows; 5,000 cells changed at once take 4.6 s, as each is looked at and noted by itself.
- **The log stays at the hub**, for a year, and is asked for, not synced: it holds deleted values too. So only owners and editors see it.
- **Computed values are not in it**, and no lock holds them: each device computes them.
- **The hub keeps locks of cells and rows**, a column's and a sheet's over their cells. That a locked column is not renamed or deleted only the program sees to.
- **When sharing ends** those who are connected hear of it at once. One who is away learns it only while the hub is still open for another workbook; with the port closed
  their window goes on saying "Offline". What they changed meanwhile stays in their copy.
- **Pausing** is each device's own: nothing goes and comes until it is on again.

### Steps 5 and 6

**5.1 Presence and live signs** — frames with names, flashing cells, who is here, the three switches. *Done when* five people in one sheet do not slow typing, and losing presence harms no data.

- **Done** (2026-12-31): while five people move all the time, writing a cell takes 4 ms at most; a move is seen after 6 ms, on one computer. With the hub away nobody is seen, and the work goes on.
- **Two sessions of its own**, so that a slow or lost one never holds up sync.
- **A name stands at a cell for 3 seconds**, then only the frame, as it covers the cell above.
- **What flashes is found by the window**, by what it showed before. It has the colour of who was at that cell in the last 10 seconds; the log would know for sure, but only at the hub.
- **Who hides still sees the others.** The switch is the user's, for all their workbooks.

**6.1 Packages and updates** — signed packages for macOS and Windows by the workbench's pattern. Unsigned ones from 1.6 on. Every package
holds the texts of the licences and the notices of what is built in, also of the fonts (OFL-1.1), and the program shows them.

- **Built** (2026-12-31), by the workbench's pattern: packages for three systems, the hub and the assistants' program in them, and updates signed with a key of our own.
- **There** (2027-01-01): the storage, its settings in GitHub, and the release key. **D:** 0.1.0 goes out as Nucleus Workbook, a preview, with this key. Until the first stable release the name and the key may still change, and an update to it may have to be installed by hand.
- **To do before it is done:** the certificates of Apple and Microsoft, for the holder to get ([docs/releasing.md](docs/releasing.md)).
- **The hub that starts by itself runs from its own copy**, so that the app can be replaced under it.


**6.2 Release** — encryption and access looked at by someone from outside, a guide, templates, a name and icon clearly unlike the workbench's. Before it: a nucleus in which a connection that breaks
during a sync is no refusal of what was written ([#89](https://github.com/davidsarosi92/nucleus/issues/89)). Since 0.5.6 it is not.

- **Done** (2026-12-31): the guide in two languages, its words compared with the program's by a tool; five templates that compute; a page for the reviewer ([docs/review.md](docs/review.md)).
- **Still to come:** the review itself, the final name and icon, the storage and the keys of 6.1. None of these is code.

**6.3 More functions, forms of one's own, sheets of some rows, phones and browsers** — asked for by D on 2027-01-02. *Done when* a workbook is filled in by a form of its own, saved and opened again on all five systems and in a browser.

- **Functions built** (2027-01-02): 65 more, 104 in all. *Left out:* `VAR.S` and `VAR.P`, as Excel's Hungarian `VAR.S` is the English `VAR.P`, so one name would mean two things; `VLOOKUP`, `INDEX` and `MATCH`, which `XLOOKUP` does; `SWITCH`, which `IFS` does; `RAND`, which would differ on each device; trigonometry, until somebody needs it.
- The Hungarian names `ÓRA`, `PERCEK`, `MPERC`, `SZÓR.S`, `RANG.EGY`, `SZÖVEGELŐTTE`, `SZÖVEGUTÁNA`, `ÉRTÉK`, `PÁRATLANE`, `SZÁM`, `SZÖVEG.E` and `HIBÁS` were not found confirmed, or were written differently, in Microsoft's pages, and are still to be looked at in Excel itself, as those of 2.1.
- **Forms built** (2027-01-02): arranged in the form itself; what is computed is asked of the core by writing the row and taking it back, so the same engine says it.
- *Decided:* a form is the sheet's, one for everybody, not a user's: it is made for who fills it in. Its table is made only with the first form, so that a workbook without one opens in 0.1.1.
- **Sheets of some rows built** (2027-01-02), proposed and accepted that day: a slice keeps what is asked of its sheet and no rows. *Decided:* it is no view in SQL, as a file may hold only data. *Left for later:* formulas that read only a slice's rows (until then `SUMIFS`), and sharing a slice alone, which needs roles by row on the hub: until then whoever has the workbook has all of the sheet.
- *Decided:* phones have the same window as computers, in Flutter, on the same core. They join shared workbooks but are no hub: the system stops a program that is not looked at.
- *Decided:* in a browser the core is in the page, not in a worker: the window asks it and waits for the answer, which a worker cannot give. So what is large holds the page up, and nucleus's own storage, which only a worker can use, is replaced by ours.
- *Decided:* workbooks on a phone and in a browser are in the program's own folder. Nothing is opened where it lies, as neither lets a program write a file whole in its place.
- *Tried* on 2027-01-02: written, saved, stopped and gone on with in an Android emulator and in Chrome; in an iPhone simulator by the tests of the window that are of a phone. On no real phone yet. In a browser there are only the letters of Noto Sans (Latin, Greek, Cyrillic): others show as boxes, as the page fetches nothing from Google's server.
- *To do:* real phones, packages and the shops (a signature and an account are the holder's to get), sharing in a browser, which needs a hub that speaks WebSocket.

### Decisions and when they are due

| Decision | By | How |
|---|---|---|
| Go on after the trial | 0.5 | by its results |
| Step 3 or step 4 first | after 2.9 | from everyday use |
| Engine of the calculation sheet | decided at 3.2 | our own, by the trial |
| Foreign databases through nucleus's modules or `wb-core`'s drivers | decided at 3.3 | by the clients of nucleus's modules |
| First AI providers; use of subscriptions | 3.5 | after the terms are read |
