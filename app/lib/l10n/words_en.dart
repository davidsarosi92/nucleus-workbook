// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'words.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class WordsEn extends Words {
  WordsEn([String locale = 'en']) : super(locale);

  @override
  String get appName => 'Nucleus Workbook';

  @override
  String engine(String version) {
    return 'Built-in nucleus: $version';
  }

  @override
  String get file => 'File';

  @override
  String get create => 'New';

  @override
  String get newWorkbook => 'New workbook';

  @override
  String get open => 'Open…';

  @override
  String get save => 'Save';

  @override
  String get saveAs => 'Save as…';

  @override
  String get saveItself => 'Save by itself';

  @override
  String get saveNow => 'Save now';

  @override
  String get close => 'Close';

  @override
  String get ok => 'OK';

  @override
  String get cancel => 'Cancel';

  @override
  String get untitled => 'Untitled';

  @override
  String sheetName(int n) {
    return 'Sheet $n';
  }

  @override
  String get workbookFiles => 'Workbooks';

  @override
  String get recent => 'Recent';

  @override
  String get saved => 'Saved';

  @override
  String get notSaved => 'Not saved';

  @override
  String get saving => 'Saving…';

  @override
  String get readOnly => 'Read only';

  @override
  String get leftTitle => 'Not saved the last time';

  @override
  String get leftText =>
      'The program ended before these were saved. Nothing is lost from them.';

  @override
  String leftAt(DateTime at) {
    final intl.DateFormat atDateFormat = intl.DateFormat.yMMMd(localeName);
    final String atString = atDateFormat.format(at);

    return 'Last worked on $atString';
  }

  @override
  String get recover => 'Go on';

  @override
  String get forget => 'Throw away';

  @override
  String forgetTitle(String name) {
    return 'Throw away what was not saved in “$name”?';
  }

  @override
  String get forgetText =>
      'What the file has stays. What was not saved cannot be got back.';

  @override
  String leaveTitle(String name) {
    return 'Save “$name” before it is closed?';
  }

  @override
  String get leaveText =>
      'Without that, what was changed since the last save is lost.';

  @override
  String get dontSave => 'Don\'t save';

  @override
  String changedTitle(String name) {
    return '“$name” was changed by somebody else';
  }

  @override
  String get overwrite => 'Overwrite';

  @override
  String notSavedItself(String reason) {
    return 'Not saved: $reason';
  }

  @override
  String get password => 'Password';

  @override
  String get passwordAgain => 'The same again';

  @override
  String get passwordsDiffer => 'The two differ';

  @override
  String get passwordMenu => 'Password…';

  @override
  String get passwordNew => 'A password for the file';

  @override
  String passwordOf(String name) {
    return '“$name” has a password';
  }

  @override
  String get passwordWarning =>
      'A forgotten password cannot be got around: without it nobody can open the file, and neither can we.';

  @override
  String get passwordHas => 'The file has a password';

  @override
  String get passwordHasText =>
      'It can be changed or taken off. The file changes with the next save.';

  @override
  String get passwordOff => 'Take off';

  @override
  String get passwordChange => 'Change';

  @override
  String get errNotAWorkbook => 'This file is not a workbook.';

  @override
  String get errNewer =>
      'This workbook was made by a newer version of the program. Update the program to open it; the file is not changed.';

  @override
  String get errWrongPassword => 'That is not the password.';

  @override
  String get errDamaged =>
      'The file is damaged: it is cut short, or something changed in it.';

  @override
  String get errNotFound => 'The file is not there.';

  @override
  String get errNotAllowed =>
      'The system does not let this file or folder be read or written.';

  @override
  String get errDiskFull => 'The disk is full. The file is as it was before.';

  @override
  String errDisk(String reason) {
    return 'The file could not be read or written: $reason';
  }

  @override
  String get errNotOnlyData =>
      'There is more in this file than data, something this program would not put there. It is not opened, as it might do harm.';

  @override
  String get errChangedOutside =>
      'Somebody else changed the file since it was opened here. If it is overwritten, what they did is lost.';

  @override
  String get errOpenElsewhere => 'That file is open in another window.';

  @override
  String get errReadOnly =>
      'This workbook is open in another window. Here it can only be looked at, as it was last saved.';

  @override
  String errOther(String reason) {
    return 'It could not be done: $reason';
  }

  @override
  String get undo => 'Undo';

  @override
  String get redo => 'Redo';

  @override
  String get rename => 'Rename…';

  @override
  String get renameSheet => 'Rename the sheet';

  @override
  String get moveLeft => 'Move left';

  @override
  String get moveRight => 'Move right';

  @override
  String get deleteSheet => 'Delete the sheet';

  @override
  String get addSheet => 'New sheet';

  @override
  String rowCount(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n rows',
      one: '1 row',
      zero: 'Empty',
    );
    return '$_temp0';
  }

  @override
  String get columnName => 'Column';

  @override
  String get newColumn => 'Name this column…';

  @override
  String get renameColumn => 'Rename the column…';

  @override
  String get deleteColumn => 'Delete the column';

  @override
  String get freezeTo => 'Keep in view up to here';

  @override
  String get unfreeze => 'Let all columns scroll';

  @override
  String get cut => 'Cut';

  @override
  String get copy => 'Copy';

  @override
  String get paste => 'Paste';

  @override
  String get empty => 'Empty the cells';

  @override
  String insertAbove(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Insert $n rows above',
      one: 'Insert a row above',
    );
    return '$_temp0';
  }

  @override
  String insertBelow(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Insert $n rows below',
      one: 'Insert a row below',
    );
    return '$_temp0';
  }

  @override
  String deleteRows(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Delete $n rows',
      one: 'Delete the row',
    );
    return '$_temp0';
  }

  @override
  String pasteWrong(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n values do not fit',
      one: '1 value does not fit',
    );
    return '$_temp0';
  }

  @override
  String get pasteRest => 'Paste the rest';

  @override
  String wrongAt(int row, String column, String reason) {
    return 'Row $row, $column: $reason';
  }

  @override
  String get errNotANumber => 'This column holds numbers.';

  @override
  String get errNotADate => 'This column holds dates, such as 2026-12-30.';

  @override
  String get errNotAMoment =>
      'This column holds dates with a time, such as 2026-12-30 14:05.';

  @override
  String get errNotATruth => 'This column holds yes or no.';

  @override
  String get errRequired => 'This may not be empty.';

  @override
  String errTooSmall(String limit) {
    return 'At least $limit.';
  }

  @override
  String errTooLarge(String limit) {
    return 'At most $limit.';
  }

  @override
  String get errNotInList => 'This is not one of the choices.';

  @override
  String get errNoName => 'A name has to be given.';

  @override
  String errLongName(int limit) {
    return 'A name has at most $limit characters.';
  }

  @override
  String errNameTaken(String name) {
    return 'There is a “$name” already.';
  }

  @override
  String get errTooFar => 'That is too far below the last row.';

  @override
  String errTooManyColumns(int limit) {
    return 'A sheet has at most $limit columns.';
  }

  @override
  String get sortUp => 'Sort from the least';

  @override
  String get sortDown => 'Sort from the greatest';

  @override
  String get sortThenUp => 'Then by this, from the least';

  @override
  String get sortThenDown => 'Then by this, from the greatest';

  @override
  String get sortNone => 'No sorting';

  @override
  String get filter => 'Filter…';

  @override
  String filterOf(String name) {
    return 'Filter: $name';
  }

  @override
  String get clearFilter => 'Clear the filter';

  @override
  String get containing => 'Containing';

  @override
  String get atLeast => 'At least';

  @override
  String get atMost => 'At most';

  @override
  String get allValues => 'All';

  @override
  String get emptyCells => '(empty)';

  @override
  String firstValues(int n) {
    return 'Only the first $n values are listed.';
  }

  @override
  String someRows(int n, int all) {
    return '$n of $all rows';
  }

  @override
  String get showAllRows => 'Show all rows';

  @override
  String get hideColumn => 'Hide the column';

  @override
  String showHidden(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Show $n hidden columns',
      one: 'Show the hidden column',
    );
    return '$_temp0';
  }

  @override
  String get insertColumn => 'Insert a column before…';

  @override
  String get kind => 'What it holds…';

  @override
  String kindOf(String name) {
    return 'What does “$name” hold?';
  }

  @override
  String get kindText => 'Text';

  @override
  String get kindNumber => 'Number';

  @override
  String get kindDate => 'Date';

  @override
  String get kindMoment => 'Date and time';

  @override
  String get kindTruth => 'Yes or no';

  @override
  String get kindChoice => 'One of a list';

  @override
  String get kindNothing => 'The column is empty.';

  @override
  String kindFine(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'All $n values fit:',
      one: 'The one value fits:',
    );
    return '$_temp0';
  }

  @override
  String kindWrong(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n values are in the way. Correct them first; nothing was changed.',
      one: '1 value is in the way. Correct it first; nothing was changed.',
    );
    return '$_temp0';
  }

  @override
  String rowHas(int row, String value) {
    return 'Row $row: “$value”';
  }

  @override
  String get goToFirst => 'Go to the first';

  @override
  String get rules => 'Rules…';

  @override
  String rulesOf(String name) {
    return 'Rules for “$name”';
  }

  @override
  String get ruleRequired => 'It may not be empty';

  @override
  String get ruleChoices => 'What can be chosen, one in each line';

  @override
  String get rulesFromNow => 'They hold for what is written from now on.';

  @override
  String get find => 'Find';

  @override
  String get findNext => 'Next';

  @override
  String get findBack => 'Previous';

  @override
  String get findExact => 'Exactly so';

  @override
  String get findWhole => 'Whole cell';

  @override
  String get notFound => 'Not found.';

  @override
  String get replaceWith => 'Replace with';

  @override
  String get replace => 'Replace';

  @override
  String get replaceAll => 'Replace all';

  @override
  String replaced(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Replaced in $n cells.',
      one: 'Replaced in 1 cell.',
      zero: 'Not found.',
    );
    return '$_temp0';
  }

  @override
  String get closeSearch => 'Close';

  @override
  String get views => 'Views';

  @override
  String get saveView => 'Save this view…';

  @override
  String get viewName => 'Name of the view';

  @override
  String get deleteView => 'Delete a view';

  @override
  String get plainView => 'Everything, as it is';

  @override
  String get namesLikely => 'The first row looks like names of columns.';

  @override
  String get useAsNames => 'Use as column names';

  @override
  String get leaveThem => 'Leave it';

  @override
  String errTooManyChoices(int limit) {
    return 'There are more than $limit different values: too many for a list.';
  }

  @override
  String get errRule => 'The least is more than the greatest.';

  @override
  String get bold => 'Bold';

  @override
  String get italic => 'Italic';

  @override
  String get underline => 'Underlined';

  @override
  String get strike => 'Struck through';

  @override
  String get font => 'Font';

  @override
  String get size => 'Size of the letters';

  @override
  String get textColor => 'Colour of the text';

  @override
  String get fill => 'Background';

  @override
  String get ownColor => 'Another colour';

  @override
  String get asAbove => 'Not set here';

  @override
  String lookFrom(String label, String level) {
    return '$label: from $level';
  }

  @override
  String get levelBook => 'the workbook';

  @override
  String get levelSheet => 'the sheet';

  @override
  String get levelColumn => 'the column';

  @override
  String get levelRow => 'the row';

  @override
  String get align => 'Across the cell';

  @override
  String get alignByKind => 'By what it holds';

  @override
  String get alignLeft => 'Left';

  @override
  String get alignCenter => 'Middle';

  @override
  String get alignRight => 'Right';

  @override
  String get valign => 'Up or down in the cell';

  @override
  String get valignTop => 'Top';

  @override
  String get valignMiddle => 'Middle';

  @override
  String get valignBottom => 'Bottom';

  @override
  String get wrap => 'In several lines';

  @override
  String get rowHeight => 'Height of the rows';

  @override
  String linesHigh(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n lines',
      one: '1 line',
    );
    return '$_temp0';
  }

  @override
  String get borders => 'Borders';

  @override
  String get borderNone => 'None';

  @override
  String get borderAll => 'On every side';

  @override
  String get borderTop => 'Above';

  @override
  String get borderBottom => 'Below';

  @override
  String get borderBottomThick => 'Below, thicker';

  @override
  String get borderBottomDouble => 'Below, double';

  @override
  String get borderLeft => 'Left';

  @override
  String get borderRight => 'Right';

  @override
  String get borderDashed => 'Dashed, on every side';

  @override
  String get fewerDecimals => 'Fewer decimals';

  @override
  String get moreDecimals => 'More decimals';

  @override
  String get grouped => 'Thousands apart';

  @override
  String get unit => 'Currency or per cent';

  @override
  String get dates => 'How dates are written';

  @override
  String get locked => 'Locked';

  @override
  String get clearLooks => 'Clear the formatting';

  @override
  String get gray => 'Grey';

  @override
  String get brown => 'Brown';

  @override
  String get red => 'Red';

  @override
  String get orange => 'Orange';

  @override
  String get yellow => 'Yellow';

  @override
  String get green => 'Green';

  @override
  String get teal => 'Teal';

  @override
  String get blue => 'Blue';

  @override
  String get purple => 'Purple';

  @override
  String get pink => 'Pink';

  @override
  String errLocked(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n of these cells are locked. The lock in the bar above opens them.',
      one: 'This is locked. The lock in the bar above opens it.',
    );
    return '$_temp0';
  }

  @override
  String errTooManyCells(int limit) {
    return 'That is more than $limit cells one by one. Choose whole columns or rows by their heads.';
  }

  @override
  String get importMenu => 'Import into this workbook…';

  @override
  String get exportMenu => 'Export…';

  @override
  String importTitle(String name) {
    return 'Import $name';
  }

  @override
  String get importDo => 'Import';

  @override
  String get importNames => 'Names of the columns';

  @override
  String get importNoNames => 'there are none';

  @override
  String importRow(int n) {
    return 'in row $n';
  }

  @override
  String importAbove(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'The $n rows above the names are left out.',
      one: 'The row above the names is left out.',
    );
    return '$_temp0';
  }

  @override
  String importMore(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'And $n more columns.',
      one: 'And 1 more column.',
    );
    return '$_temp0';
  }

  @override
  String importLeftOut(String what) {
    return 'Does not come over: $what.';
  }

  @override
  String outFormulas(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n formulas (their results do)',
      one: '1 formula (its result does)',
    );
    return '$_temp0';
  }

  @override
  String outMerged(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'the merging of $n groups of cells',
      one: 'the merging of 1 group of cells',
    );
    return '$_temp0';
  }

  @override
  String outConditions(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n conditional formats',
      one: '1 conditional format',
    );
    return '$_temp0';
  }

  @override
  String get outDrawings => 'charts, pictures and notes';

  @override
  String outErrors(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cells with errors (left empty)',
      one: '1 cell with an error (left empty)',
    );
    return '$_temp0';
  }

  @override
  String outHiddenRows(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'the hiding of $n rows',
      one: 'the hiding of 1 row',
    );
    return '$_temp0';
  }

  @override
  String get csvSeparator => 'Separator';

  @override
  String get csvWritten => 'Numbers are written';

  @override
  String get csvEncoding => 'Encoding';

  @override
  String get semicolon => 'semicolon';

  @override
  String get comma => 'comma';

  @override
  String get tabulator => 'tabulator';

  @override
  String get exportTitle => 'Export';

  @override
  String get exportDo => 'Export…';

  @override
  String get exportExcel => 'The whole workbook, with its formats';

  @override
  String exportCsv(String name) {
    return 'The sheet “$name”, for any program';
  }

  @override
  String exportJson(String name) {
    return 'The sheet “$name”, for programs';
  }

  @override
  String exportSql(String name) {
    return 'The sheet “$name”, for a database';
  }

  @override
  String get exportSeen => 'Only the rows and columns that are seen';

  @override
  String exportRounded(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n numbers have more than 15 digits, and Excel keeps only 15.',
      one: '1 number has more than 15 digits, and Excel keeps only 15.',
    );
    return '$_temp0';
  }

  @override
  String exportCut(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n texts are longer than Excel allows, and were cut.',
      one: '1 text is longer than Excel allows, and was cut.',
    );
    return '$_temp0';
  }

  @override
  String get errNotExcel => 'This is not an Excel file, or it is damaged.';

  @override
  String get errOldExcel =>
      'This is an old form of Excel files, or one with a password. Open it in Excel, and save it as .xlsx without a password first.';

  @override
  String errNotJson(int n) {
    return 'There are no rows to be read from this file (line $n).';
  }

  @override
  String errTooManyRows(String name, int limit) {
    return '“$name” has more rows than an Excel sheet can hold ($limit). Export it as CSV.';
  }

  @override
  String get otherFiles => 'Excel, CSV and JSON files';

  @override
  String get importInto => 'Goes into';

  @override
  String get importNewSheet => 'a new sheet';

  @override
  String get importKey => 'Rows are the same by';

  @override
  String get importKeyWhole => 'everything in them';

  @override
  String againNew(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n new rows',
      one: '1 new row',
    );
    return '$_temp0';
  }

  @override
  String againChanged(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n changed',
      one: '1 changed',
    );
    return '$_temp0';
  }

  @override
  String againSame(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n the same',
      one: '1 the same',
    );
    return '$_temp0';
  }

  @override
  String againGone(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n no longer in the file',
      one: '1 no longer in the file',
    );
    return '$_temp0';
  }

  @override
  String againCells(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cells change',
      one: '1 cell changes',
    );
    return '$_temp0';
  }

  @override
  String againColumns(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n new columns come after the others.',
      one: '1 new column comes after the others.',
    );
    return '$_temp0';
  }

  @override
  String againUnfit(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n values do not fit their columns, and are left out.',
      one: '1 value does not fit its column, and is left out.',
    );
    return '$_temp0';
  }

  @override
  String get againNothing => 'Nothing differs.';

  @override
  String againDelete(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Delete the $n rows that are no longer in the file',
      one: 'Delete the row that is no longer in the file',
    );
    return '$_temp0';
  }

  @override
  String columnNumber(int n) {
    return 'Column $n';
  }

  @override
  String checkDoubles(int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n rows are there more than once',
      one: '1 row is there more than once',
    );
    return '$_temp0 (row $rows).';
  }

  @override
  String checkDoublesOut(int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n repeated rows are left out',
      one: '1 repeated row is left out',
    );
    return '$_temp0 (row $rows).';
  }

  @override
  String get checkOnce => 'Take them once';

  @override
  String get checkKeep => 'Keep them';

  @override
  String checkTextNumbers(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n numbers are written as text',
      one: '1 number is written as text',
    );
    return '$name: $_temp0 (row $rows).';
  }

  @override
  String checkMostly(String name, String kind, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n values',
      one: '1 value',
    );
    return '$name: could be “$kind”, but for $_temp0 (row $rows).';
  }

  @override
  String checkEmptied(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n values do not fit, and will be empty',
      one: '1 value does not fit, and will be empty',
    );
    return '$name: $_temp0 (row $rows).';
  }

  @override
  String checkAs(String kind) {
    return 'Take as “$kind”';
  }

  @override
  String checkAsRest(String kind) {
    return 'Take as “$kind”, the rest empty';
  }

  @override
  String checkDateForms(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n dates are written in another way than the rest',
      one: '1 date is written in another way than the rest',
    );
    return '$name: $_temp0 (row $rows).';
  }

  @override
  String checkFar(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n values are far from the rest',
      one: '1 value is far from the rest',
    );
    return '$name: $_temp0 (row $rows).';
  }

  @override
  String checkEmpty(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cells are empty in a column that is otherwise full',
      one: '1 cell is empty in a column that is otherwise full',
    );
    return '$name: $_temp0 (row $rows).';
  }

  @override
  String get templates => 'Start from a template';

  @override
  String get templateStock => 'Stock';

  @override
  String get templateOrders => 'Orders';

  @override
  String get templateTime => 'Working time';

  @override
  String get templateSave => 'Save as template…';

  @override
  String get templateForget => 'Take it off this list';

  @override
  String get errNothingCommon => 'The file has none of this sheet’s columns.';

  @override
  String get errSameSheet =>
      'Two of the file’s sheets would go into the same sheet.';

  @override
  String get formulaOver => 'A formula for the whole column?';

  @override
  String formulaOverText(int n, String name) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n cells of “$name” hold values already. The formula takes their place. Undo brings them back.',
      one:
          '1 cell of “$name” holds a value already. The formula takes its place. Undo brings it back.',
    );
    return '$_temp0';
  }

  @override
  String get formulaReplace => 'Replace with the formula';

  @override
  String get keepValues => 'Its values instead of the formula';

  @override
  String get belowColumn => 'Sum below the column…';

  @override
  String get belowSum => 'Sum';

  @override
  String get belowAverage => 'Average';

  @override
  String get belowMin => 'Smallest';

  @override
  String get belowMax => 'Largest';

  @override
  String get belowMedian => 'Median';

  @override
  String get belowCount => 'Number of filled cells';

  @override
  String get belowOwn => 'A formula of your own…';

  @override
  String get belowOwnTitle => 'A formula below the column';

  @override
  String get belowSeen => 'Of the rows seen only';

  @override
  String get belowEvery => 'Of every row';

  @override
  String get belowNone => 'Nothing';

  @override
  String errComputed(String name) {
    return 'A formula computes this column: “$name”. Begin with = to change the formula.';
  }

  @override
  String errNoValue(String why) {
    return 'It has no result: $why';
  }

  @override
  String errCircle(String way) {
    return 'The formula would need itself: $way';
  }

  @override
  String errWrongType(String needs, String got) {
    return 'This has to be $needs, but it is $got.';
  }

  @override
  String errMixed(String one, String other) {
    return 'These do not go together: $one and $other.';
  }

  @override
  String get typeNothing => 'nothing';

  @override
  String get typeText => 'a text';

  @override
  String get typeNumber => 'a number';

  @override
  String get typeDate => 'a date';

  @override
  String get typeMoment => 'a date and time';

  @override
  String get typeTruth => 'yes or no';

  @override
  String get errColumnGone => 'A column the formula needs is gone.';

  @override
  String get errNeedsSum =>
      'There are many rows here: put it into a function such as SUM(…).';

  @override
  String get errRowsTwice => 'A sum cannot stand within another sum.';

  @override
  String get errOneColumn => 'The function takes a single column here.';

  @override
  String get errFormulaLong => 'The formula is too long.';

  @override
  String get errFormulaEnds => 'The formula ends too early.';

  @override
  String get errSemicolon => 'Values are separated by a comma ( , ).';

  @override
  String get errUnexpected => 'This cannot stand here.';

  @override
  String get errFormulaDeep => 'Too many parts stand within one another.';

  @override
  String get errOpenText => 'A text has no closing quotation mark.';

  @override
  String get errOpenName => 'A column’s name has no closing bracket.';

  @override
  String get errOpenBracket => 'A bracket is not closed.';

  @override
  String get errNumberLong => 'A number has too many digits.';

  @override
  String errNoSuchName(String name) {
    return 'There is no column “$name”.';
  }

  @override
  String get errElsewhere =>
      'There is no sheet of this name. A column of another sheet is written as Orders[Total].';

  @override
  String errNoSuchFunction(String name) {
    return 'There is no function “$name”.';
  }

  @override
  String get errArgumentsFew => 'The function needs more values.';

  @override
  String get errArgumentsMany => 'The function does not take so many values.';

  @override
  String didYouMean(String name) {
    return 'Did you mean “$name”?';
  }

  @override
  String formulaGives(String value) {
    return 'Here it gives: $value';
  }

  @override
  String get library => 'Functions';

  @override
  String get librarySearch => 'What would you like to compute?';

  @override
  String get libraryNone => 'There is no such function.';

  @override
  String get libraryInsert => 'Insert';

  @override
  String libraryEnglish(String name) {
    return 'In English: $name';
  }

  @override
  String get libraryOptional => '(can be left out)';

  @override
  String get libraryRows => 'Below a column it takes the whole column.';

  @override
  String libraryExample(String formula, String result) {
    return 'Example: $formula → $result';
  }

  @override
  String get catAll => 'All';

  @override
  String get catMathematics => 'Mathematics';

  @override
  String get catStatistics => 'Statistics';

  @override
  String get catLogic => 'Logic';

  @override
  String get catText => 'Text';

  @override
  String get catTime => 'Date and time';

  @override
  String get wholeColumn => 'Use for the whole column';

  @override
  String get onlyCell => 'Only this cell';

  @override
  String get columnsFormula => 'Back to the column’s formula';

  @override
  String errFormulaKind(String name) {
    return 'The formula gives another kind of value than the column “$name” holds.';
  }

  @override
  String get lookHeader => 'Header';

  @override
  String get lookTotal => 'Total';

  @override
  String get lookWarning => 'Warning';

  @override
  String get styles => 'Styles';

  @override
  String get styleNone => 'No style';

  @override
  String get styleNew => 'Save this look as a style…';

  @override
  String get styleName => 'Name of the style';

  @override
  String styleChange(String name) {
    return 'Make “$name” look like this';
  }

  @override
  String styleDelete(String name) {
    return 'Delete “$name”';
  }

  @override
  String get levelCondition => 'from a condition';

  @override
  String get protection => 'Protection and calculation';

  @override
  String get switchHidden => 'Value hidden';

  @override
  String get switchFormulaHidden => 'Formula hidden';

  @override
  String get switchLeftOut => 'Left out of calculations';

  @override
  String get switchNote =>
      'It only takes them off the screen: whoever has the file can read all of it.';

  @override
  String get conditions => 'Conditional formatting';

  @override
  String get condNone => 'There is no condition on this sheet yet.';

  @override
  String get condRow => 'The whole row';

  @override
  String get condEdit => 'Change';

  @override
  String get condDelete => 'Delete';

  @override
  String get condOrder => 'Where several hold, the one higher up wins.';

  @override
  String get condKeep => 'Keep';

  @override
  String get condNew => 'New condition';

  @override
  String get condWhere => 'Where it shows';

  @override
  String get condWhen => 'When';

  @override
  String get condLess => 'less than';

  @override
  String get condMore => 'greater than';

  @override
  String get condIs => 'equal to';

  @override
  String get condNot => 'not equal to';

  @override
  String get condEmpty => 'empty';

  @override
  String get condFormula => 'a formula holds';

  @override
  String get condFormulaIs => 'A formula that gives true or false';

  @override
  String get condValue => 'Value';

  @override
  String get condLook => 'What it looks like';

  @override
  String get condRedText => 'red text';

  @override
  String get condRed => 'red';

  @override
  String get condYellow => 'yellow';

  @override
  String get condGreen => 'green';

  @override
  String get condBlue => 'blue';

  @override
  String get condBold => 'bold';

  @override
  String get leftFar => 'Through another formula';

  @override
  String get leftEmpty => 'empty';

  @override
  String get leftIn => 'Count it in';

  @override
  String leftMore(int count) {
    return '…and $count more';
  }

  @override
  String leftWith(String value) {
    return 'With them: $value';
  }

  @override
  String get leftHidden =>
      'What it would be with them is not shown: a hidden value could be worked out from it.';

  @override
  String get errNoCondition =>
      'This is no condition: it has to give true or false.';

  @override
  String leftOut(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count cells left out of this calculation',
      one: '1 cell left out of this calculation',
    );
    return '$_temp0';
  }

  @override
  String get leftSome => 'Something is left out';

  @override
  String get formMenu => 'Form';

  @override
  String formRow(int row, int count) {
    return 'Row $row of $count';
  }

  @override
  String get formNew => 'New row';

  @override
  String get formPrevious => 'Previous row';

  @override
  String get formNext => 'Next row';

  @override
  String get formKeep => 'Save';

  @override
  String get formKeepNew => 'Save and new row';

  @override
  String get formRequired => 'required';

  @override
  String get formComputed => 'computed by a formula';

  @override
  String get formMore => 'More';

  @override
  String get formCopy => 'Copy into a new row';

  @override
  String get formDelete => 'Delete the row';

  @override
  String formDeleteText(int row) {
    return 'Row $row will be deleted. Undo brings it back.';
  }

  @override
  String get formDeleteIt => 'Delete';

  @override
  String get formLose => 'Leave without saving?';

  @override
  String get formLoseText => 'What you typed into this row will be lost.';

  @override
  String get formLoseIt => 'Leave';

  @override
  String get formPick => 'Choose a date';

  @override
  String formLeast(String least) {
    return 'at least $least';
  }

  @override
  String formMost(String most) {
    return 'at most $most';
  }

  @override
  String formBetween(String least, String most) {
    return 'from $least to $most';
  }

  @override
  String get formArrange => 'Arrange the form…';

  @override
  String get formArrangeText =>
      'Choose what is in the form, and put it in order. Everybody who uses this workbook sees it so.';

  @override
  String get formUp => 'Move up';

  @override
  String get formDown => 'Move down';

  @override
  String formWords(String name) {
    return 'Words of “$name”';
  }

  @override
  String get formLabel => 'Shown instead of the column’s name';

  @override
  String get formHelp => 'Help below the field';

  @override
  String get formHeading => 'Heading above the field';

  @override
  String get formUsual => 'As the columns stand';

  @override
  String get catFinance => 'Finance';

  @override
  String get statesMenu => 'Earlier states…';

  @override
  String get statesTitle => 'Earlier states';

  @override
  String get statesText =>
      'Before the file is written over it is put aside: at least once a day, and after each opening. One a day is kept for two weeks, and one a month for a year.';

  @override
  String get statesNone => 'There is no earlier state yet.';

  @override
  String get statesOn => 'Keep earlier states';

  @override
  String get statesKeep => 'Keep the present one by name…';

  @override
  String get statesKeepName => 'Name of the state';

  @override
  String get statesLook => 'Look at it';

  @override
  String get statesDrop => 'Delete';

  @override
  String get statesDropTitle => 'Delete this state?';

  @override
  String get statesDropText => 'It cannot be brought back.';

  @override
  String statesNotice(String when) {
    return 'This is an earlier state: $when. It can only be looked at.';
  }

  @override
  String get statesBack => 'Go back to this';

  @override
  String get statesNow => 'Back to the present';

  @override
  String get statesBackTitle => 'Go back to this state?';

  @override
  String get statesBackText =>
      'The file becomes what it was then. The present state is kept among the earlier ones.';

  @override
  String get paperPdf => 'Save as PDF…';

  @override
  String get paperPrint => 'Print…';

  @override
  String get paperTitle => 'The sheet on paper';

  @override
  String get paperName => 'Title';

  @override
  String get paperSize => 'Paper';

  @override
  String get paperLies => 'Orientation';

  @override
  String get paperAuto => 'as it fits better';

  @override
  String get paperStands => 'portrait';

  @override
  String get paperLying => 'landscape';

  @override
  String get paperFit => 'Fit all columns on one page';

  @override
  String get paperOnly => 'Only the selected rows and columns';

  @override
  String paperPage(String page, String all) {
    return '$page of $all';
  }

  @override
  String paperMore(int count) {
    return 'Only the first $count rows are on paper.';
  }

  @override
  String get paperNote => 'Hidden values are shown as •••.';

  @override
  String get paperOpens =>
      'The PDF opens in the system’s reader, and is printed from there.';

  @override
  String get aiMenu => 'Assistants…';

  @override
  String get aiTitle => 'Assistants';

  @override
  String get aiText =>
      'An assistant you already have, such as Claude, can read this workbook and answer questions about it. It can propose changes, which are made only if you accept them.';

  @override
  String get aiAllow => 'Let assistants read this workbook';

  @override
  String get aiSent =>
      'What an assistant asks for it gets, and may send to its provider: names of sheets and columns, rows, sums.';

  @override
  String aiWithheld(String columns, String sheet) {
    return 'Kept from them: $columns ($sheet)';
  }

  @override
  String get aiKeepFrom => 'Keep from assistants';

  @override
  String get aiHow =>
      'How they get here, from this computer, while the program is open:';

  @override
  String get aiClaude => 'Claude Code, in a terminal';

  @override
  String get aiOthers => 'Other assistants, in their MCP settings';

  @override
  String get aiCopied => 'Copied, with the key in it.';

  @override
  String get aiRenew => 'New key';

  @override
  String get aiRenewed =>
      'The old key does not work any more: assistants have to be set up again.';

  @override
  String get aiLog => 'What they did';

  @override
  String get aiLogNone => 'Nothing yet.';

  @override
  String get aiDidBooks => 'looked which workbooks are open';

  @override
  String get aiDidFunctions => 'looked at the functions';

  @override
  String get aiDidDescribe => 'looked at the names of sheets and columns';

  @override
  String aiDidRows(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n rows',
      one: '1 row',
    );
    return 'read $_temp0';
  }

  @override
  String aiDidCompute(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n lines',
      one: '1 line',
    );
    return 'computed $_temp0';
  }

  @override
  String get aiDidExplain => 'looked at a formula';

  @override
  String get aiDidNot => 'was given nothing';

  @override
  String get sumMake => 'Summary and chart';

  @override
  String sumName(String name) {
    return 'Summary of $name';
  }

  @override
  String sumOf(String name) {
    return 'From: $name';
  }

  @override
  String get sumBy => 'Group by:';

  @override
  String get sumAcross => 'Across:';

  @override
  String get sumShow => 'Show:';

  @override
  String get sumChart => 'Chart:';

  @override
  String get sumAdd => 'Add';

  @override
  String get sumNone => 'nothing';

  @override
  String get sumRemove => 'Remove';

  @override
  String get sumRows => 'Number of rows';

  @override
  String get sumFormula => 'A formula';

  @override
  String get sumTotal => 'Total';

  @override
  String get sumFiltered => 'Only the filtered rows';

  @override
  String get sumFilteredTip =>
      'By the filter of the sheet as it was when this summary was made';

  @override
  String get sumGone =>
      'The sheet this summary was made from was deleted. Undo brings it back.';

  @override
  String sumMore(int shown, int count) {
    return 'The first $shown of $count lines are shown.';
  }

  @override
  String get partYear => 'by year';

  @override
  String get partQuarter => 'by quarter';

  @override
  String get partMonth => 'by month';

  @override
  String get partWeek => 'by week';

  @override
  String get partDay => 'by day';

  @override
  String get chartBars => 'Bars: for longer names';

  @override
  String get chartColumns => 'Columns: side by side';

  @override
  String get chartLines => 'Line: how it went';

  @override
  String get chartShares => 'Parts: how much of the whole';

  @override
  String get chartSave => 'Save the chart as a picture…';

  @override
  String get chartOthers => 'Others';

  @override
  String chartRest(int n) {
    return 'The last $n groups are drawn together.';
  }

  @override
  String chartFirst(int n, int all) {
    return 'The chart shows the first $n of $all groups.';
  }

  @override
  String chartSeries(int n, int all) {
    return 'The chart shows the first $n of $all columns across.';
  }

  @override
  String chartUndated(int n) {
    return 'Groups without a date are not in the chart: $n.';
  }

  @override
  String get chartNothing =>
      'There is nothing to draw: a chart needs a number and at least one group.';

  @override
  String errTooManyGroups(int limit) {
    return 'There would be too many groups (at most $limit). Group by something that comes more than once.';
  }

  @override
  String errTooManyAcross(int count, int limit) {
    return 'There would be too many columns across ($count, at most $limit). Put it among the groups instead.';
  }

  @override
  String get errIsASummary => 'This sheet is itself a summary.';

  @override
  String get errNoColumnsYet => 'This sheet has no columns yet.';

  @override
  String get diffMenu => 'Compare with a file…';

  @override
  String get diffLook => 'What changed';

  @override
  String diffTitle(String then) {
    return 'Differences from $then';
  }

  @override
  String get diffNew => 'new';

  @override
  String get diffGone => 'gone';

  @override
  String get diffChanged => 'changed';

  @override
  String get diffSame => 'same';

  @override
  String diffColumn(String name) {
    return 'Column $name';
  }

  @override
  String diffNamed(String name) {
    return 'it was called $name';
  }

  @override
  String get diffTyped => 'typed values';

  @override
  String diffRow(int n) {
    return 'Row $n';
  }

  @override
  String get diffBack => 'Take back';

  @override
  String get diffBring => 'Bring back';

  @override
  String get diffRemove => 'Remove';

  @override
  String get diffComputed => 'computed';

  @override
  String get diffComputedTip =>
      'It changed with what it is computed from: that can be taken back.';

  @override
  String get diffSheetNew => 'This sheet was not there.';

  @override
  String diffSheetGone(String then) {
    return 'This sheet is only in $then.';
  }

  @override
  String get diffSummary => 'The summary shows something else than it did.';

  @override
  String diffCount(int fresh, int gone, int changed, int same) {
    return '$fresh new, $gone gone, $changed changed rows; $same are the same.';
  }

  @override
  String diffBy(String name) {
    return 'Rows are matched by the column $name.';
  }

  @override
  String get diffWhole =>
      'No column tells the rows apart, so only those that are wholly alike are matched.';

  @override
  String get diffNote =>
      'Undo reverses what is taken back. Formatting and the order of rows are not compared.';

  @override
  String get errCannotComeBack =>
      'This is not in the workbook any more, so it cannot come back.';

  @override
  String get pagesMenu => 'Labels and letters from rows';

  @override
  String get pageNew => 'New page';

  @override
  String get pageNewMenu => 'New label or letter…';

  @override
  String get pageName => 'Name';

  @override
  String get pageSize => 'Size';

  @override
  String get pageWhole => 'A whole page for each row';

  @override
  String pageLabels(int n, String mm) {
    return '$n labels on a sheet ($mm mm)';
  }

  @override
  String get pageOwn => 'A size of your own';

  @override
  String get pageAcross => 'Side by side';

  @override
  String get pageDown => 'One below another';

  @override
  String get pageMarginX => 'Margin at the sides, mm';

  @override
  String get pageMarginY => 'Margin at the top, mm';

  @override
  String get pageGapX => 'Gap at the sides, mm';

  @override
  String get pageGapY => 'Gap below, mm';

  @override
  String get pagePad => 'Within a label, mm';

  @override
  String get pageColumn => 'Column';

  @override
  String get pageToday => 'today';

  @override
  String get pageHint => 'Text; names of columns stand in braces';

  @override
  String get pageText => 'Text';

  @override
  String get pageLine => 'A line';

  @override
  String get pageSpace => 'An empty line';

  @override
  String get pageUp => 'Up';

  @override
  String get pageAll =>
      'From every row that is seen, not only the selected ones';

  @override
  String pageRows(int n) {
    return 'Rows: $n. Each begins on a page of its own.';
  }

  @override
  String pageSheets(int n, int sheets) {
    return 'Labels: $n, sheets of paper: $sheets.';
  }

  @override
  String pageCut(int n) {
    return 'Labels that do not hold everything: $n. Use smaller letters or fewer lines.';
  }

  @override
  String get pageDelete => 'Delete the page';

  @override
  String errOpenBrace(String example) {
    return 'A brace is not closed: write it as $example.';
  }

  @override
  String get errPageSize => 'Labels of that size do not fit on the paper.';

  @override
  String get errPageLong => 'This is too much for a page.';

  @override
  String get catLookup => 'Other sheets and rows';

  @override
  String errNotThere(String value, String sheet, String name) {
    return '“$value” is not in the column “$name” of $sheet.';
  }

  @override
  String errNeedsWhole(String example) {
    return 'A whole column is needed here, such as $example.';
  }

  @override
  String get errOtherSheet => 'These have to be columns of the same sheet.';

  @override
  String get ruleFrom => 'Only what is in this column';

  @override
  String get ruleFromNone => 'Anything';

  @override
  String get ruleFromHint =>
      'Where a value gets another name there, it gets it here too.';

  @override
  String get bringOver => 'Bring over another column…';

  @override
  String bringOverOf(String sheet) {
    return 'What to bring over from $sheet?';
  }

  @override
  String get choicesShow => 'What can be chosen';

  @override
  String get addCalculation => 'New calculation sheet';

  @override
  String calculationName(int n) {
    return 'Calculation $n';
  }

  @override
  String get mergeCells => 'Merge cells';

  @override
  String get unmergeCells => 'Unmerge cells';

  @override
  String get mergeLoses => 'Only the first cell keeps its value';

  @override
  String mergeLosesText(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n more of the cells to be merged hold something. They will be emptied. Undo brings them back.',
      one: '1 more of the cells to be merged holds something. It will be emptied. Undo brings it back.',
    );
    return '$_temp0';
  }

  @override
  String get mergeAnyway => 'Merge';

  @override
  String get borderAround => 'Around';

  @override
  String get borderAroundThick => 'Around, thick';

  @override
  String errNoCellsHere(String example) {
    return 'Here formulas use the names of columns, such as $example. Cell names (B3) are for calculation sheets.';
  }

  @override
  String get errNoCell => 'The formula names a cell that is no longer there.';

  @override
  String get errIsFree =>
      'This cannot be used on a calculation sheet, only on data sheets.';

  @override
  String get errOnlyFree => 'This can only be used on a calculation sheet.';

  @override
  String get srcAdd => 'Data source…';

  @override
  String get srcTitle => 'Data from elsewhere';

  @override
  String get srcText =>
      'A table of another workbook or a database is shown on a sheet of its own. It is only read, and nothing is written to the source, unless you open a table to work on it.';

  @override
  String get srcBook => 'Another workbook';

  @override
  String get srcHost => 'Server';

  @override
  String get srcPort => 'Port';

  @override
  String get srcDatabase => 'Database';

  @override
  String get srcUser => 'User';

  @override
  String get srcKeep => 'Keep the password in the system’s keychain';

  @override
  String get srcVerify => 'Encrypted, and the server is checked';

  @override
  String get srcUnverified => 'Encrypted, without checking the server';

  @override
  String get srcOff => 'Not encrypted';

  @override
  String get srcWeak =>
      'Somebody else could pose as the server. Only for a network you trust.';

  @override
  String get srcPlain =>
      'The password and the data cross the network readable.';

  @override
  String get srcChooseFile => 'Choose a file…';

  @override
  String get srcConnect => 'Connect';

  @override
  String get srcWhich => 'Which table?';

  @override
  String get srcWhichSheet => 'Which sheet?';

  @override
  String get srcNothing => 'There is nothing here that can be shown.';

  @override
  String get srcSearch => 'Search the names';

  @override
  String get srcEvery => 'Read again';

  @override
  String get srcNever => 'only when asked';

  @override
  String srcMinutes(int n) {
    return 'every $n minutes';
  }

  @override
  String get srcHour => 'every hour';

  @override
  String get srcDay => 'every day';

  @override
  String get srcShow => 'Show it';

  @override
  String srcRows(int n) {
    return '$n rows came.';
  }

  @override
  String srcLeftOut(String names) {
    return 'Left out, as it cannot be shown: $names.';
  }

  @override
  String srcUnfit(int n) {
    return '$n values did not fit their column, and are empty here.';
  }

  @override
  String srcFrom(String place, String when) {
    return 'From $place · as of $when · only read here';
  }

  @override
  String get srcRefresh => 'Refresh';

  @override
  String get srcReading => 'Reading…';

  @override
  String get srcMore => 'Settings of the source';

  @override
  String get srcMove => 'The file is elsewhere…';

  @override
  String get srcUnlink => 'Cut it from the source';

  @override
  String get srcSame => 'Nothing has changed.';

  @override
  String srcRenewed(int a, int b, int c) {
    return 'New: $a, changed: $b, gone: $c.';
  }

  @override
  String get srcNotAgreed =>
      'Nobody has connected there from this computer yet. Allow it only if you know the source.';

  @override
  String get srcAllow => 'Allow connecting';

  @override
  String srcStale(String why) {
    return 'It could not be refreshed: $why';
  }

  @override
  String srcPassword(String place) {
    return 'Password for $place';
  }

  @override
  String get errFromSource =>
      'This comes from a data source and cannot be changed here. You can add columns of your own beside it.';

  @override
  String get errUnreachable =>
      'The source cannot be reached now. The last copy is still here.';

  @override
  String get errNoFile =>
      'The file is not where it was. The last copy is still here.';

  @override
  String get errLoginRefused =>
      'The server did not accept the user or the password.';

  @override
  String get errNeedsPassword => 'It needs a password.';

  @override
  String get errNoDatabase => 'The server has no database of this name.';

  @override
  String get errNoTable => 'The table or sheet is no longer in the source.';

  @override
  String get errNoRight => 'This user has no right to read it.';

  @override
  String get errNotSecure =>
      'No secure connection could be made: the server does not encrypt, or does not prove who it is.';

  @override
  String errDatabaseSaid(String said) {
    return 'The database reported an error: $said';
  }

  @override
  String get errNoKeychain =>
      'The password could not be put into the keychain. It is remembered until the program ends.';

  @override
  String errSourceRows(int n) {
    return 'At most $n rows can be read. Ask whoever looks after the database for a narrower view.';
  }

  @override
  String get srcWork =>
      'Work on this table: what I write here goes into the database too';

  @override
  String get srcWorkText =>
      'Only the cells you change are written, and only if nobody else has changed them meanwhile. Rows cannot be added or deleted here.';

  @override
  String srcWorkFrom(String place, String when) {
    return 'Database: $place · as of $when · what you write goes there too';
  }

  @override
  String srcWaits(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cells wait to be sent',
      one: '1 cell waits to be sent',
    );
    return '$_temp0';
  }

  @override
  String srcReview(int n) {
    return 'To review: $n';
  }

  @override
  String get srcReviewTitle => 'Changes to review';

  @override
  String get srcReviewText =>
      'These changes of yours did not get into the database. The cells show what the database has now.';

  @override
  String get srcMine => 'Yours';

  @override
  String get srcTheirs => 'There now';

  @override
  String get srcOverwrite => 'Overwrite with mine';

  @override
  String get srcTryAgain => 'Try again';

  @override
  String get srcLetGo => 'Keep what is there';

  @override
  String get srcLetGoAll => 'Keep what is there for all';

  @override
  String get srcFirst => 'Somebody else changed it meanwhile.';

  @override
  String get srcRowGone => 'The row was deleted meanwhile.';

  @override
  String srcRefused(String why) {
    return 'The database did not take it: $why';
  }

  @override
  String get srcEmpty => '(empty)';

  @override
  String get errItsRows =>
      'This is a table of a database: rows cannot be added or deleted here.';

  @override
  String get errItsKey =>
      'The database does not let this column be changed: it identifies the row, or is computed there.';

  @override
  String get errNoKey =>
      'This table has no key, so it can only be opened for reading.';

  @override
  String get aiPanel => 'Assistant';

  @override
  String aiWaits(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n proposed changes wait',
      one: '1 proposed change waits',
    );
    return '$_temp0 for you. Nothing changes until you accept.';
  }

  @override
  String get aiReview => 'Review';

  @override
  String aiReviewCount(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n changes',
      one: '1 change',
    );
    return 'Review $_temp0';
  }

  @override
  String aiMade(String who) {
    return 'Filled in by $who: looked over';
  }

  @override
  String aiDidPropose(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n changes',
      one: '1 change',
    );
    return 'proposed $_temp0';
  }

  @override
  String get aiDidStatus => 'looked what became of its proposals';

  @override
  String get aiSetUpText =>
      'The assistant answers questions about the workbook, writes and explains formulas, tidies and fills in values. It is off until you choose who answers: a provider, with a key of your own, or a model on this computer.';

  @override
  String get aiSetUp => 'Set up…';

  @override
  String get aiLetHere =>
      'The model runs on this computer, and nothing leaves it. It can read the workbook, and changes it only if you accept what it proposes.';

  @override
  String aiLetThere(String who) {
    return 'What you ask, and what it reads for the answer, goes to the provider ($who): names of sheets and columns, rows, sums, formulas. Columns marked “Keep from assistants” never do. All it reads is logged (File, Assistants). It changes something only if you accept what it proposes.';
  }

  @override
  String get aiLet => 'Let it read this workbook';

  @override
  String get aiLetNot => 'Do not let it read this workbook any more';

  @override
  String get aiCan => 'Ask, or begin with one of these:';

  @override
  String get aiDoAsk => 'Ask about the data';

  @override
  String get aiSayAsk => 'How much is ';

  @override
  String get aiDoFormula => 'Write a formula';

  @override
  String get aiSayFormula => 'Write a formula that computes ';

  @override
  String get aiDoExplain => 'Explain a formula';

  @override
  String get aiSayExplain => 'Explain the formula of this column.';

  @override
  String get aiDoTidy => 'Tidy a column';

  @override
  String get aiSayTidy => 'Make the spelling in this column consistent.';

  @override
  String get aiDoFill => 'Fill in empty cells';

  @override
  String get aiSayFill =>
      'Fill in the empty cells of this column from the other columns.';

  @override
  String get aiDoBuild => 'Build a sheet';

  @override
  String get aiSayBuild => 'Make a sheet for ';

  @override
  String get aiAsk => 'Ask or tell it';

  @override
  String get aiSend => 'Send';

  @override
  String get aiStop => 'Stop';

  @override
  String get aiAnew => 'Begin anew';

  @override
  String get aiSettings => 'Who answers';

  @override
  String get aiHere => 'on this computer';

  @override
  String aiUsed(int used) {
    return '$used tokens this month';
  }

  @override
  String aiUsedOf(int used, int limit) {
    return '$used of $limit tokens this month';
  }

  @override
  String get aiWhoClaude => 'From Anthropic, with an API key of your own';

  @override
  String get aiWhoOpenai => 'With an API key of your own';

  @override
  String get aiWhoHere => 'A model on this computer';

  @override
  String get aiWhoHereText =>
      'Ollama, LM Studio or the like. Nothing leaves the computer.';

  @override
  String get aiWhoOther => 'Another provider';

  @override
  String get aiWhoOtherText =>
      'One that understands the interface of OpenAI, your company’s own server too.';

  @override
  String get aiAddress => 'Address';

  @override
  String get aiKey => 'API key';

  @override
  String get aiKeyHad => 'There is a key already. Leave it empty to keep that.';

  @override
  String get aiKeyKeep => 'Keep it in the system’s keychain';

  @override
  String get aiModel => 'Model';

  @override
  String get aiModels => 'Look up models';

  @override
  String get aiModelsPick => 'Choose';

  @override
  String get aiLimit => 'Monthly limit in tokens';

  @override
  String get aiLimitText =>
      'Once used up, it does not ask until next month. Empty: no limit. A token is about a short word; the provider sets its price.';

  @override
  String get aiOff => 'Turn off';

  @override
  String get propTitle => 'Proposed changes';

  @override
  String get propText =>
      'Only what you accept is done, and one Undo takes all of it back.';

  @override
  String propStaleLeft(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cells have',
      one: '1 cell has',
    );
    return '$_temp0 changed meanwhile and were left alone.';
  }

  @override
  String get propStale => 'It has changed or gone meanwhile.';

  @override
  String get propAll => 'Accept all';

  @override
  String propSome(int n) {
    return 'Accept $n';
  }

  @override
  String get propDecline => 'Decline all';

  @override
  String get propLater => 'Later';

  @override
  String get propSheet => 'New sheet';

  @override
  String propColumn(String kind) {
    return 'New column ($kind)';
  }

  @override
  String get propRename => 'Rename column';

  @override
  String propRules(String column) {
    return '$column: rules';
  }

  @override
  String propFormula(String column) {
    return '$column: formula';
  }

  @override
  String propBelow(String column) {
    return '$column: below the column';
  }

  @override
  String propCell(String column, int row) {
    return '$column, row $row';
  }

  @override
  String get propRow => 'New row';

  @override
  String propGone(int row) {
    return 'Delete row $row';
  }

  @override
  String get propRequired => 'required';

  @override
  String propGives(String values) {
    return 'In the first rows: $values';
  }

  @override
  String get propEmpty => '(empty)';

  @override
  String errAiKey(String why) {
    return 'The provider did not accept the key. $why';
  }

  @override
  String get errAiPaid =>
      'There is something to settle about payment at the provider.';

  @override
  String errAiNoModel(String why) {
    return 'The provider has no such model or address. $why';
  }

  @override
  String errAiBusy(String why) {
    return 'The provider is busy, or your allowance there is used up. Try again later. $why';
  }

  @override
  String get errAiLimit =>
      'The month’s limit is used up. It can be raised in the settings.';

  @override
  String errAiUnreachable(String why) {
    return 'It cannot be reached. $why';
  }

  @override
  String get errAiRefused =>
      'The model declined this. Try putting it another way.';

  @override
  String get errAiCut =>
      'The answer would have been too long. Ask for smaller parts.';

  @override
  String get errAiTurns =>
      'It went on for too long and was stopped. Ask for smaller parts.';

  @override
  String get errAiStopped => 'Stopped.';

  @override
  String get errAiAddress =>
      'The address has to begin with https://, or be a program on this computer.';

  @override
  String get errAiNobody => 'Nobody is chosen to answer.';

  @override
  String get errAiNotLet => 'The assistant is not let to this workbook.';

  @override
  String get errAiAnswering => 'It is still answering the last one.';

  @override
  String errAiFailed(String why) {
    return 'The provider reported an error. $why';
  }

  @override
  String get errNeedsAnother => 'It builds on one that is not accepted.';

  @override
  String get share => 'Share';

  @override
  String get shareMenu => 'Share…';

  @override
  String get peopleMenu => 'People and devices…';

  @override
  String get shareTitle => 'Share this workbook';

  @override
  String get shareText =>
      'Others can work in this workbook, each on their own computer. Whoever you invite sees all of it. Your file stays as it is; the shared workbook goes on separately from it.';

  @override
  String get shareName => 'Name of the workbook';

  @override
  String get sharePerson => 'Your name, as others see it';

  @override
  String get shareHere => 'From this computer';

  @override
  String get shareHereText =>
      'The others reach it while this computer is on and the program is open.';

  @override
  String get shareThere => 'From a computer that is always on';

  @override
  String get shareThereText =>
      'You need a link from whoever runs that computer.';

  @override
  String get shareLink => 'Link';

  @override
  String get sharedState => 'Shared';

  @override
  String get sharedTitle => 'Shared workbooks';

  @override
  String get sharedForget => 'Remove from this computer';

  @override
  String sharedForgetTitle(String name) {
    return 'Remove $name from this computer?';
  }

  @override
  String get sharedForgetText =>
      'The others keep it. Whatever has not reached them from here is lost. To come back you need a new invitation.';

  @override
  String get join => 'Join';

  @override
  String get joinMenu => 'Join by a link…';

  @override
  String get joinTitle => 'Join a shared workbook';

  @override
  String get joinText =>
      'Paste the link you were given. The workbook is copied to this computer.';

  @override
  String get peopleTitle => 'People and devices';

  @override
  String get roleOwner => 'Owner';

  @override
  String get roleEditor => 'Editor';

  @override
  String get personInvited => 'Invited, not here yet';

  @override
  String get invite => 'Invite';

  @override
  String get inviteWhom => 'Whom do you invite?';

  @override
  String get inviteText =>
      'Whoever is invited sees all of the workbook, whatever their role. What they have seen cannot be taken back later.';

  @override
  String get inviteDevice => 'A link for one more device';

  @override
  String inviteMade(String name) {
    return 'Send this link to $name. It works once, for 7 days, and lets in whoever has it.';
  }

  @override
  String get inviteCopy => 'Copy the link';

  @override
  String get drop => 'Shut out';

  @override
  String dropPerson(String name) {
    return 'Shut out $name?';
  }

  @override
  String get dropText =>
      'They get nothing more, and what they change does not arrive. What is on their device already stays there.';

  @override
  String hubHere(int port) {
    return 'This workbook is shared from this computer (port $port).';
  }

  @override
  String get end => 'Stop sharing';

  @override
  String get endTitle => 'Stop sharing?';

  @override
  String get endText =>
      'Nobody gets changes any more. The copies there are stay with everyone, and with you, only to be looked at. Anyone can save theirs as a workbook of their own.';

  @override
  String get errNotALink => 'That is not a link for this.';

  @override
  String get errInvitationUsed =>
      'This invitation was already used. Ask for another.';

  @override
  String get errInvitationLate =>
      'This invitation is too old. Ask for another.';

  @override
  String get errInvitationUnknown =>
      'This invitation is not valid. There may be a newer one in its place.';

  @override
  String get errHubUnreachable =>
      'The computer it is shared from cannot be reached. See that it is on, the program is open there, and both are on the same network.';

  @override
  String get errNotOwner => 'Only an owner of the workbook can do this.';

  @override
  String get errLastOwner => 'There has to be an owner.';

  @override
  String get errPort =>
      'Another program is using the port, so others cannot reach the workbook now.';

  @override
  String errHub(String why) {
    return 'The computer it is shared from had a problem: $why';
  }

  @override
  String get errHubDisk =>
      'The computer it is shared from has a problem with its disk; it may be full.';

  @override
  String get errShared =>
      'This cannot be done with a shared workbook. Save a copy of it.';

  @override
  String get inviteCopied => 'Copied';

  @override
  String get syncOffline => 'Offline';

  @override
  String syncOfflineWaits(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Offline, $n changes waiting',
      one: 'Offline, 1 change waiting',
    );
    return '$_temp0';
  }

  @override
  String get syncShutOut => 'The sharing computer does not let this device in';

  @override
  String unsentWaits(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n changes of yours did not get into the shared workbook.',
      one: 'One change of yours did not get into the shared workbook.',
    );
    return '$_temp0';
  }

  @override
  String get unsentText =>
      'These changes of yours did not get into the shared workbook. The sheets show what the others have too.';

  @override
  String get unsentGone =>
      'Somebody deleted the row meanwhile. With you it had:';

  @override
  String get unsentKept =>
      'You deleted the row, but somebody changed it meanwhile, so it stayed.';

  @override
  String get unsentLater =>
      'Somebody changed this sheet or column later than you, and theirs stayed.';

  @override
  String unsentRefused(String why) {
    return 'The shared workbook did not take it: $why';
  }

  @override
  String get unsentShow => 'Show it';

  @override
  String get unsentPutBack => 'Put the row back';

  @override
  String get unsentDelete => 'Delete it anyway';

  @override
  String get unsentOverAll => 'Mine for all';

  @override
  String get roleContributor => 'Contributor';

  @override
  String get roleReader => 'Reader';

  @override
  String get roleOwnerText => 'Changes anything, and decides who has access.';

  @override
  String get roleEditorText => 'Changes anything.';

  @override
  String get roleContributorText =>
      'Sees everything, and adds rows by the form.';

  @override
  String get roleReaderText => 'Sees everything, and changes nothing.';

  @override
  String get roleSet => 'Role';

  @override
  String get mayRead => 'You may look at this workbook, not change it.';

  @override
  String get mayAdd => 'You may add rows to this workbook, by the form.';

  @override
  String overEnded(String when) {
    return 'This workbook is not shared any more (since $when). This is your copy, and can only be looked at. To go on with it, save it as a workbook of your own.';
  }

  @override
  String overOut(String when) {
    return 'The sharing computer does not let this device in any more (since $when). This is your copy, and can only be looked at.';
  }

  @override
  String get overState => 'Not shared any more';

  @override
  String get pauseMenu => 'Pause live updates';

  @override
  String get syncPaused => 'Paused';

  @override
  String syncPausedWaits(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Paused, $n changes waiting',
      one: 'Paused, 1 change waiting',
    );
    return '$_temp0';
  }

  @override
  String get errRole => 'Your role does not let you do this.';

  @override
  String get errNotShared => 'This workbook is not shared any more.';

  @override
  String get changesMenu => 'Who changed what…';

  @override
  String get changesCell => 'Who changed it…';

  @override
  String get changesTitle => 'Who changed what';

  @override
  String changesOf(String name) {
    return 'Who changed it: $name';
  }

  @override
  String get changesNone => 'Nothing has changed since it is shared.';

  @override
  String get changesMore => 'Earlier ones';

  @override
  String get didSomebody => 'The sharing computer';

  @override
  String get didRowNew => 'new row';

  @override
  String get didRowGone => 'deleted the row';

  @override
  String get didCells => 'changed it';

  @override
  String didOwnFormula(String value) {
    return '$value (by a formula)';
  }

  @override
  String didSheetNew(String name) {
    return 'new sheet: $name';
  }

  @override
  String didSheetGone(String name) {
    return 'deleted the sheet $name';
  }

  @override
  String didSheetBack(String name) {
    return 'brought back the sheet $name';
  }

  @override
  String didSheetNamed(String was, String name) {
    return 'renamed the sheet $was → $name';
  }

  @override
  String didColumnNew(String name) {
    return 'new column: $name';
  }

  @override
  String didColumnGone(String name) {
    return 'deleted the column $name';
  }

  @override
  String didColumnBack(String name) {
    return 'brought back the column $name';
  }

  @override
  String didColumnNamed(String was, String name) {
    return 'renamed the column $was → $name';
  }

  @override
  String didFormula(String name) {
    return 'changed the formula of the column $name';
  }

  @override
  String didJoined(String name, String role) {
    return '$name joined ($role)';
  }

  @override
  String didInvited(String name, String role) {
    return 'invited $name ($role)';
  }

  @override
  String didShutOut(String name) {
    return 'shut out $name';
  }

  @override
  String didRole(String name, String was, String role) {
    return '$name from $was to $role';
  }

  @override
  String unsentFirstBy(String who, String when) {
    return '$who changed this cell before you ($when).';
  }

  @override
  String get unsentLocked => 'It was locked meanwhile, so it stayed as it was.';

  @override
  String get unsentRole => 'Your role does not let you change this any more.';

  @override
  String get presenceMenu => 'Show others where I am';

  @override
  String hereAt(String name, String sheet) {
    return '$name: $sheet';
  }

  @override
  String hereWrites(String name, String sheet) {
    return '$name is writing: $sheet';
  }

  @override
  String get liveMenu => 'Live updates';

  @override
  String get aboutThis => 'About and licences';

  @override
  String aboutVersion(String v) {
    return 'Version $v';
  }

  @override
  String get aboutFree =>
      'Free software under the GNU Affero General Public License 3.0, without any warranty.';

  @override
  String get aboutSource => 'Source code';

  @override
  String get aboutProblem => 'Report a problem';

  @override
  String get aboutLicences => 'Licences';

  @override
  String get updateOn => 'Look for new versions';

  @override
  String get updateOnText =>
      'Asks once a day, and sends nothing about you or your workbooks. Nothing is installed unasked.';

  @override
  String get updateLook => 'Look now';

  @override
  String get updateNewest => 'This is the newest version.';

  @override
  String updateOut(String v) {
    return 'Version $v is out.';
  }

  @override
  String updateComing(String v, int p) {
    return 'Downloading version $v: $p%';
  }

  @override
  String updateReady(String v) {
    return 'Version $v is ready. Close the other windows of the program first.';
  }

  @override
  String get updateNews => 'What is new';

  @override
  String get updateGet => 'Update';

  @override
  String get updateByHand => 'Download';

  @override
  String get updateStop => 'Stop';

  @override
  String get updateRestart => 'Restart';

  @override
  String get updateNotNow => 'Not now';

  @override
  String get errUpdateUnreachable => 'The download server cannot be reached.';

  @override
  String get errUpdateNone =>
      'For this system it has to be downloaded by hand.';

  @override
  String get errUpdateMoved =>
      'Move the program to the Applications folder first, and open it from there.';

  @override
  String errUpdate(String why) {
    return 'The update did not succeed: $why';
  }

  @override
  String get templateMoney => 'Money in and out';

  @override
  String get templateTasks => 'Tasks';

  @override
  String get guide => 'Guide';

  @override
  String get filesHere => 'On this device';

  @override
  String get filesInBrowser => 'In this browser';

  @override
  String get filesInBrowserText =>
      'These workbooks are in this browser, on this computer, and nowhere else. Download what you would not want to lose.';

  @override
  String get giveSend => 'Send or save a copy…';

  @override
  String get giveDownload => 'Download a copy';

  @override
  String get fileDelete => 'Delete the file';

  @override
  String fileDeleteTitle(String name) {
    return 'Delete “$name”?';
  }

  @override
  String get fileDeleteText =>
      'The workbook is deleted from here for good. Copies you have sent or saved elsewhere stay.';

  @override
  String get saveNameTitle => 'Save the workbook';

  @override
  String get saveNameLabel => 'Name';

  @override
  String get saveNameTaken => 'There is one with this name already.';

  @override
  String get errNotKnown => 'The program cannot read this kind of file.';

  @override
  String get errPageOver =>
      'The program has stopped because of an error. Load the page again: what you did until then is there.';

  @override
  String get beginBusy =>
      'Nucleus Workbook is open in another tab of this browser. Go on there, or close it and try again here.';

  @override
  String beginFailed(String why) {
    return 'The program could not start: $why';
  }

  @override
  String get beginAgain => 'Try again';

  @override
  String notKept(String why) {
    return 'The browser cannot keep what you do ($why). Download a copy before you close the page.';
  }

  @override
  String get sliceNew => 'New sheet from what is seen…';

  @override
  String get sliceNewTitle => 'A sheet of some rows';

  @override
  String get sliceName => 'Name of the sheet';

  @override
  String get sliceEdit => 'What this sheet shows…';

  @override
  String sliceText(String name) {
    return 'Its rows are those of “$name”: what is written in one is in both.';
  }

  @override
  String sliceRows(String name) {
    return 'Which rows, by “$name”';
  }

  @override
  String sliceOf(String name) {
    return 'Some rows of “$name”';
  }

  @override
  String sliceHas(String text) {
    return 'contains “$text”';
  }

  @override
  String get errSharedBefore =>
      'This workbook was shared by an older version, which cannot pass this on to the others. Stop sharing it, and share it again.';

  @override
  String get errShowsNothing => 'At least one column has to be shown.';
}
