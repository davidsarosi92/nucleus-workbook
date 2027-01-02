# Changelog

What a user or a program built on this one will notice.

## 0.2.0 — 2027-01-02

- 65 more functions, by the names Excel has for them in English and Hungarian: several conditions at once (`SUMIFS`, `COUNTIFS`, `AVERAGEIFS`, `MINIFS`, `MAXIFS`), loans and savings (`PMT`, `FV`, `PV`, `NPER`, `RATE`, `NPV`, `IRR`), working days and ends of months, searching in texts, rounding, ranks, percentiles and deviations. The library has a category for finance.
- A form of a sheet's own: which columns are in it, in what order, under which headings, with other names and a line of help at the fields. It is arranged from the form, is kept in the workbook and in templates, and is the same for everybody who uses the workbook.
- A sheet of some rows and columns of another, such as the orders not paid yet: Views, New sheet from what is seen. Its rows are the other's, so what is written in one is in both; a new row written there belongs to it. It can have a form, a summary with a chart, and views of its own, and is exported like any sheet.
- In a form, what formulas compute is seen while the values are typed, before anything is saved. Dates are chosen from a calendar, limits are told at the field, a row can be copied into a new one or deleted, and nothing typed is lost without a question.
- The program runs on iPhone, iPad and Android, and in a browser: there are no packages of these yet. Workbooks are then in the program's own folder, and are sent, saved elsewhere or downloaded from there. On a phone a shared workbook can be joined; sharing from it, assistants and updating by itself are for computers. In a browser there is no working together and there are no data sources.
- With a finger: one tap more on a selected cell writes in it; held, it selects cells or opens the menu.
- On a phone the sheets have a line of their own below the tools.
- In a workbook shared by an older version, a form of its own or a sheet of some rows can be made only after it is shared again; the program says so.
- A workbook with a form of its own, or with a sheet of some rows of another, is refused by 0.1.1 and older, as holding something they do not know. Others open there as before.

## 0.1.1 — 2027-01-01

- A window that is closed while its workbook is being shared no longer runs into an error.
- nucleus 0.5.8 is built in. What it mends is in clusters, which a workbook does not use.

## 0.1.0 — 2027-01-01

The first one, a preview.

- A workbook can be shared from this computer, or from one that is always on, and others join it by a link: nothing else has to be typed in. Its owner sees who has it on which devices, and can shut out any of them.
- In a shared workbook everybody sees at once what the others change: values, rows, columns, sheets and looks. Without the network the work goes on, and the window tells how many changes wait; they go when it is back.
- Where two people changed the same cell, the first to arrive stays, and the other is asked: the cell has a red frame, and Review shows both values, to overwrite or to keep. The same for a row that one deleted and the other changed. Nothing is lost without a word.
- Everybody in a shared workbook has a role: an owner decides who has access, an editor changes anything, a contributor adds rows by the form, a reader looks. A role can be changed at any time, and holds at once.
- Who changed what: owners and editors see who changed which value, row, column or sheet and when, what it was before, and who was let in or shut out. A cell's own changes are in its menu. Where two changed the same cell, the question tells who was first.
- Locked cells of a shared workbook stay as they are whoever tries to change them.
- Packages for macOS, Windows and Linux, with the hub in them. Double-clicked workbooks and invitations open in the program on all three.
- The program can replace itself with a newer version, which it takes only with our signature, and never unasked. It looks for one once a day, which can be switched off.
- On the first page, About and licences: which version this is, and the licences of what is built in.
- The program has an icon of its own.
- A guide in English and Hungarian, opened from the first page.
- The templates compute: stock counts itself from what came and went, orders and working time add up, what is late or running out is coloured, and names are chosen from their own sheet. Two more: money in and out, and tasks.
- A hub that starts by itself goes on from its own copy, so that the app can be moved and updated meanwhile, and becomes the newer one after an update.
- Who else is in a shared workbook is seen in the header, and at the cell they are at: a frame in their colour, thicker while they write. A click on their letters goes there. What they change flashes. File, Live updates, Show others where I am switches off that one is seen.
- Going back to a backup of a shared workbook waits until nobody holds it, and if the computer stops meanwhile, the workbook is there afterwards.
- Live updates can be paused, and sharing ended: the others keep a copy that can be looked at and saved as a workbook of their own, and this computer's port is closed.
- Workbooks are files (`.ncwb`): new, open, save, save as, recent files, a password, in English and Hungarian.
- Sheets with a grid: typing, selecting, copying and pasting with Excel both ways, filling down and along, rows and columns put in and deleted, columns kept in view, undo.
- Columns: moved, hidden, put in between, made to hold something else after a preview, with rules for what may be written into them, and lists to choose from.
- A form shows one row at a time, with a field for each column, and tells at each field what is wrong with it.
- Earlier states: before a file is written over it is put aside, each day and after each opening. They can be looked at, named, and gone back to; one a day stays for two weeks and one a month for a year. They have the workbook's password.
- A sheet as PDF, or printed: as it looks, on A4 or Letter, all columns on one page if they can still be read.
- Two states of a workbook side by side, or a workbook and another file: which rows are new, gone or changed, cell by cell. A single value, a row, a column or a sheet can be taken back from there.
- Labels and letters from rows: a page with places for the columns, one for each row or many labels on a sheet of paper, seen as it will be printed, then printed or saved as PDF. Pages are kept in the workbook and in templates.
- A summary of a sheet with a chart, by one click: grouped by a column, dates by year, quarter, month or week, with sums, averages and counts, and another column across. A click on a number shows the rows it was made of. Both follow the rows; the chart is saved as a picture, and goes into the PDF.
- An assistant you already have, such as Claude, can read a workbook you let it to, and answer questions about it: File, Assistants. Any column can be kept from it, and what it did can be looked up. It can propose changes, which are made only if you accept them.
- An assistant in the program, beside the sheet: it answers questions about the workbook, writes and explains formulas, tidies and fills in values, and builds sheets. It is off until you choose who answers: Claude or OpenAI with a key of your own, another provider, or a model on your own computer. What it uses in a month is shown and has a limit.
- What an assistant proposes is seen before and after, and accepted all at once or one by one; one Undo takes back what was accepted. Values it filled in have a corner until you have looked them over.
- Rows sorted in the order of a Hungarian or English dictionary, and filtered; finding and replacing; ways of looking at a sheet kept by name.
- Cells, rows, columns and sheets formatted: letters, colours for the light and the dark window, borders, alignment, decimals, currencies, per cent, forms of dates. A narrower setting wins over a wider one, and the bar tells where each comes from.
- Looks by condition: a column or a whole row looks different where a value is less, greater, equal or empty, or where a formula holds. Looks with a name, such as Header, Total and Warning: a change of one shows wherever it is used.
- Cells can be locked against a slip, left out of calculations, or have their value or formula hidden. A sum or a formula that something is left out of has a red corner, and tells which cells those are and what it would be with them. Hiding only takes a value off the screen: whoever has the file can read it.
- A formula begins with `=` and is the whole column's, for new rows too: `=Price*Quantity`, in Hungarian or English. A row that cannot be computed says why, and the others have their values. Where values were typed already it is asked first; `=2*350` only writes 700.
- One cell can have a formula of its own among typed values, and a computed cell another value or formula than its column; the corner marks it. A button makes it the whole column's, or gives the column's formula back. Filling repeats the formula.
- While a formula is written its names are completed, the parameter one is at is explained, each column has its colour, a click on a column names it, and the result for this row is seen. A mistyped name gets a suggestion. `fx` opens the library of functions.
- Formulas read other sheets: `Orders[Total]` is a whole column, for `SUM` and its kind, `XLOOKUP`, `SUMIF`, `COUNTIF` and `AVERAGEIF`. A changed value is seen in every sheet that depends on it.
- A column can take its values from a column of another sheet: they are offered while one types, others are refused, and where one gets another name there, it gets it here too. What else is known there is brought over by one click.
- Calculation sheets: free cells named `B3`, each holding anything, with the formulas and functions of data sheets, `SUM(B2:B9)`, and columns of other sheets. A click or a drag names cells in a formula, `$` keeps a row or column when it is copied or filled, and formulas go on naming the same cells when rows and columns are put in or deleted. Cells can be merged, and framed all around.
- Data sources: a sheet can show a sheet of another workbook, or a table of PostgreSQL or nucleus. It is only read, and columns of one's own can stand beside it. It is read again when asked, or by itself every few minutes to every day; if the source is out of reach, the last copy stays with its date. A workbook from somebody else connects nowhere until you allow it.
- Working on a table of PostgreSQL or nucleus: what is written into its cells goes into the database, by itself, and only if nobody else has changed the cell meanwhile. Otherwise theirs is shown and yours is kept to review: write it over, or let it go. Without a connection the changes wait. Rows cannot be added or deleted there yet.
- Below the rows a line sums the columns: of the rows seen or of every one, by a menu or a formula of one's own.
- Excel, CSV and JSON files opened as a new workbook or imported into one, after a preview: which sheets, which row has the names, what each column holds, and what does not come over.
- Before an import it is shown what is out of the ordinary: numbers written as text, dates in two forms, repeated rows, values far from the rest, gaps in a full column.
- A file imported again goes into the sheet it went into before, after a look at what is new, what changed and what is no longer in it. Own columns stay.
- Templates: stock, orders and working time come with the program, and any workbook can be saved as one, without its data.
- A workbook exported to Excel with its formats, a sheet to CSV, JSON or SQL, whole or only what is seen.
- After a paste the first row can become the names of the columns.
- A column knows what it holds, guessed from its first values. What does not fit is told at the cell.
- A workbook saves itself after a short pause. What was not saved when the program ended by force is offered the next time.
- A file can have a password. What is kept of it while it is open is then encrypted as well.
- A file open in another window is read only; one changed by somebody else is not written over without a question; one that holds more than data is not opened.
- nucleus 0.5.7 is built in.
- For programs built on this one: `workbook_book::Workbook`, a workbook with sheets, typed columns, rules, and undo; and the commands to it. A command's error is a `Fault`, with a code.
- For programs built on this one: `workbook_book::file`, a workbook saved as one file and opened again, with a password if wanted.
- For programs built on this one: `workbook_hub::Host`, a hub with several workbooks behind one port, their users, devices, invitations and backups; `workbook_share::reach::join`, joining by a link.
- For programs built on this one: `workbook_hub::Door`, by which devices reach a hub over TLS 1.3 with certificates, and `workbook_share::reach`, their way there.
- For programs built on this one: `workbook_share::merge`, by which two people's changes of different cells of a row both stay.
- For programs built on this one: `workbook_exchange`, files of other programs in and out, `Workbook::bring`, whole sheets put in as one change, and `Workbook::bring_all`, also into sheets that are there.
- For programs built on this one: `workbook_book::formula`, formulas read and written in English and Hungarian and computed by nucleus, with 39 functions.
- Programs built on this one add their parts to the core and to the window.
