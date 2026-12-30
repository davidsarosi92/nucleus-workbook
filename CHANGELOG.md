# Changelog

What a user or a program built on this one will notice. There is no release yet.

## Unreleased

- Workbooks are files (`.ncwb`): new, open, save, save as, recent files, a password, in English and Hungarian.
- Sheets with a grid: typing, selecting, copying and pasting with Excel both ways, filling down and along, rows and columns put in and deleted, columns kept in view, undo.
- Columns: moved, hidden, put in between, made to hold something else after a preview, with rules for what may be written into them, and lists to choose from.
- Rows sorted in the order of a Hungarian or English dictionary, and filtered; finding and replacing; ways of looking at a sheet kept by name.
- Cells, rows, columns and sheets formatted: letters, colours for the light and the dark window, borders, alignment, decimals, currencies, per cent, forms of dates. A narrower setting wins over a wider one, and the bar tells where each comes from.
- Cells can be locked against a slip.
- After a paste the first row can become the names of the columns.
- A column knows what it holds, guessed from its first values. What does not fit is told at the cell.
- A workbook saves itself after a short pause. What was not saved when the program ended by force is offered the next time.
- A file open in another window is read only; one changed by somebody else is not written over without a question; one that holds more than data is not opened.
- nucleus 0.5.4 is built in.
- For programs built on this one: `workbook_book::Workbook`, a workbook with sheets, typed columns, rules, and undo; and the commands to it. A command's error is a `Fault`, with a code.
- For programs built on this one: `workbook_book::file`, a workbook saved as one file and opened again, with a password if wanted.
- For programs built on this one: `workbook_hub::Door`, by which devices reach a hub over TLS 1.3 with certificates, and `workbook_share::reach`, their way there.
- For programs built on this one: `workbook_share::merge`, by which two people's changes of different cells of a row both stay.
- Programs built on this one add their parts to the core and to the window.
