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
}
