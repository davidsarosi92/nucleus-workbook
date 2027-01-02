import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart' as intl;

import 'words_en.dart';
import 'words_hu.dart';

// ignore_for_file: type=lint

/// Callers can lookup localized strings with an instance of Words
/// returned by `Words.of(context)`.
///
/// Applications need to include `Words.delegate()` in their app's
/// `localizationDelegates` list, and the locales they support in the app's
/// `supportedLocales` list. For example:
///
/// ```dart
/// import 'l10n/words.dart';
///
/// return MaterialApp(
///   localizationsDelegates: Words.localizationsDelegates,
///   supportedLocales: Words.supportedLocales,
///   home: MyApplicationHome(),
/// );
/// ```
///
/// ## Update pubspec.yaml
///
/// Please make sure to update your pubspec.yaml to include the following
/// packages:
///
/// ```yaml
/// dependencies:
///   # Internationalization support.
///   flutter_localizations:
///     sdk: flutter
///   intl: any # Use the pinned version from flutter_localizations
///
///   # Rest of dependencies
/// ```
///
/// ## iOS Applications
///
/// iOS applications define key application metadata, including supported
/// locales, in an Info.plist file that is built into the application bundle.
/// To configure the locales supported by your app, you’ll need to edit this
/// file.
///
/// First, open your project’s ios/Runner.xcworkspace Xcode workspace file.
/// Then, in the Project Navigator, open the Info.plist file under the Runner
/// project’s Runner folder.
///
/// Next, select the Information Property List item, select Add Item from the
/// Editor menu, then select Localizations from the pop-up menu.
///
/// Select and expand the newly-created Localizations item then, for each
/// locale your application supports, add a new item and select the locale
/// you wish to add from the pop-up menu in the Value field. This list should
/// be consistent with the languages listed in the Words.supportedLocales
/// property.
abstract class Words {
  Words(String locale)
    : localeName = intl.Intl.canonicalizedLocale(locale.toString());

  final String localeName;

  static Words of(BuildContext context) {
    return Localizations.of<Words>(context, Words)!;
  }

  static const LocalizationsDelegate<Words> delegate = _WordsDelegate();

  /// A list of this localizations delegate along with the default localizations
  /// delegates.
  ///
  /// Returns a list of localizations delegates containing this delegate along with
  /// GlobalMaterialLocalizations.delegate, GlobalCupertinoLocalizations.delegate,
  /// and GlobalWidgetsLocalizations.delegate.
  ///
  /// Additional delegates can be added by appending to this list in
  /// MaterialApp. This list does not have to be used at all if a custom list
  /// of delegates is preferred or required.
  static const List<LocalizationsDelegate<dynamic>> localizationsDelegates =
      <LocalizationsDelegate<dynamic>>[
        delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
      ];

  /// A list of this localizations delegate's supported locales.
  static const List<Locale> supportedLocales = <Locale>[
    Locale('en'),
    Locale('hu'),
  ];

  /// No description provided for @appName.
  ///
  /// In en, this message translates to:
  /// **'Nucleus Workbook'**
  String get appName;

  /// No description provided for @engine.
  ///
  /// In en, this message translates to:
  /// **'Built-in nucleus: {version}'**
  String engine(String version);

  /// No description provided for @file.
  ///
  /// In en, this message translates to:
  /// **'File'**
  String get file;

  /// No description provided for @create.
  ///
  /// In en, this message translates to:
  /// **'New'**
  String get create;

  /// No description provided for @newWorkbook.
  ///
  /// In en, this message translates to:
  /// **'New workbook'**
  String get newWorkbook;

  /// No description provided for @open.
  ///
  /// In en, this message translates to:
  /// **'Open…'**
  String get open;

  /// No description provided for @save.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get save;

  /// No description provided for @saveAs.
  ///
  /// In en, this message translates to:
  /// **'Save as…'**
  String get saveAs;

  /// No description provided for @saveItself.
  ///
  /// In en, this message translates to:
  /// **'Save by itself'**
  String get saveItself;

  /// No description provided for @saveNow.
  ///
  /// In en, this message translates to:
  /// **'Save now'**
  String get saveNow;

  /// No description provided for @close.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get close;

  /// No description provided for @ok.
  ///
  /// In en, this message translates to:
  /// **'OK'**
  String get ok;

  /// No description provided for @cancel.
  ///
  /// In en, this message translates to:
  /// **'Cancel'**
  String get cancel;

  /// No description provided for @untitled.
  ///
  /// In en, this message translates to:
  /// **'Untitled'**
  String get untitled;

  /// No description provided for @sheetName.
  ///
  /// In en, this message translates to:
  /// **'Sheet {n}'**
  String sheetName(int n);

  /// No description provided for @workbookFiles.
  ///
  /// In en, this message translates to:
  /// **'Workbooks'**
  String get workbookFiles;

  /// No description provided for @recent.
  ///
  /// In en, this message translates to:
  /// **'Recent'**
  String get recent;

  /// No description provided for @saved.
  ///
  /// In en, this message translates to:
  /// **'Saved'**
  String get saved;

  /// No description provided for @notSaved.
  ///
  /// In en, this message translates to:
  /// **'Not saved'**
  String get notSaved;

  /// No description provided for @saving.
  ///
  /// In en, this message translates to:
  /// **'Saving…'**
  String get saving;

  /// No description provided for @readOnly.
  ///
  /// In en, this message translates to:
  /// **'Read only'**
  String get readOnly;

  /// No description provided for @leftTitle.
  ///
  /// In en, this message translates to:
  /// **'Not saved the last time'**
  String get leftTitle;

  /// No description provided for @leftText.
  ///
  /// In en, this message translates to:
  /// **'The program ended before these were saved. Nothing is lost from them.'**
  String get leftText;

  /// No description provided for @leftAt.
  ///
  /// In en, this message translates to:
  /// **'Last worked on {at}'**
  String leftAt(DateTime at);

  /// No description provided for @recover.
  ///
  /// In en, this message translates to:
  /// **'Go on'**
  String get recover;

  /// No description provided for @forget.
  ///
  /// In en, this message translates to:
  /// **'Throw away'**
  String get forget;

  /// No description provided for @forgetTitle.
  ///
  /// In en, this message translates to:
  /// **'Throw away what was not saved in “{name}”?'**
  String forgetTitle(String name);

  /// No description provided for @forgetText.
  ///
  /// In en, this message translates to:
  /// **'What the file has stays. What was not saved cannot be got back.'**
  String get forgetText;

  /// No description provided for @leaveTitle.
  ///
  /// In en, this message translates to:
  /// **'Save “{name}” before it is closed?'**
  String leaveTitle(String name);

  /// No description provided for @leaveText.
  ///
  /// In en, this message translates to:
  /// **'Without that, what was changed since the last save is lost.'**
  String get leaveText;

  /// No description provided for @dontSave.
  ///
  /// In en, this message translates to:
  /// **'Don\'t save'**
  String get dontSave;

  /// No description provided for @changedTitle.
  ///
  /// In en, this message translates to:
  /// **'“{name}” was changed by somebody else'**
  String changedTitle(String name);

  /// No description provided for @overwrite.
  ///
  /// In en, this message translates to:
  /// **'Overwrite'**
  String get overwrite;

  /// No description provided for @notSavedItself.
  ///
  /// In en, this message translates to:
  /// **'Not saved: {reason}'**
  String notSavedItself(String reason);

  /// No description provided for @password.
  ///
  /// In en, this message translates to:
  /// **'Password'**
  String get password;

  /// No description provided for @passwordAgain.
  ///
  /// In en, this message translates to:
  /// **'The same again'**
  String get passwordAgain;

  /// No description provided for @passwordsDiffer.
  ///
  /// In en, this message translates to:
  /// **'The two differ'**
  String get passwordsDiffer;

  /// No description provided for @passwordMenu.
  ///
  /// In en, this message translates to:
  /// **'Password…'**
  String get passwordMenu;

  /// No description provided for @passwordNew.
  ///
  /// In en, this message translates to:
  /// **'A password for the file'**
  String get passwordNew;

  /// No description provided for @passwordOf.
  ///
  /// In en, this message translates to:
  /// **'“{name}” has a password'**
  String passwordOf(String name);

  /// No description provided for @passwordWarning.
  ///
  /// In en, this message translates to:
  /// **'A forgotten password cannot be got around: without it nobody can open the file, and neither can we.'**
  String get passwordWarning;

  /// No description provided for @passwordHas.
  ///
  /// In en, this message translates to:
  /// **'The file has a password'**
  String get passwordHas;

  /// No description provided for @passwordHasText.
  ///
  /// In en, this message translates to:
  /// **'It can be changed or taken off. The file changes with the next save.'**
  String get passwordHasText;

  /// No description provided for @passwordOff.
  ///
  /// In en, this message translates to:
  /// **'Take off'**
  String get passwordOff;

  /// No description provided for @passwordChange.
  ///
  /// In en, this message translates to:
  /// **'Change'**
  String get passwordChange;

  /// No description provided for @errNotAWorkbook.
  ///
  /// In en, this message translates to:
  /// **'This file is not a workbook.'**
  String get errNotAWorkbook;

  /// No description provided for @errNewer.
  ///
  /// In en, this message translates to:
  /// **'This workbook was made by a newer version of the program. Update the program to open it; the file is not changed.'**
  String get errNewer;

  /// No description provided for @errWrongPassword.
  ///
  /// In en, this message translates to:
  /// **'That is not the password.'**
  String get errWrongPassword;

  /// No description provided for @errDamaged.
  ///
  /// In en, this message translates to:
  /// **'The file is damaged: it is cut short, or something changed in it.'**
  String get errDamaged;

  /// No description provided for @errNotFound.
  ///
  /// In en, this message translates to:
  /// **'The file is not there.'**
  String get errNotFound;

  /// No description provided for @errNotAllowed.
  ///
  /// In en, this message translates to:
  /// **'The system does not let this file or folder be read or written.'**
  String get errNotAllowed;

  /// No description provided for @errDiskFull.
  ///
  /// In en, this message translates to:
  /// **'The disk is full. The file is as it was before.'**
  String get errDiskFull;

  /// No description provided for @errDisk.
  ///
  /// In en, this message translates to:
  /// **'The file could not be read or written: {reason}'**
  String errDisk(String reason);

  /// No description provided for @errNotOnlyData.
  ///
  /// In en, this message translates to:
  /// **'There is more in this file than data, something this program would not put there. It is not opened, as it might do harm.'**
  String get errNotOnlyData;

  /// No description provided for @errChangedOutside.
  ///
  /// In en, this message translates to:
  /// **'Somebody else changed the file since it was opened here. If it is overwritten, what they did is lost.'**
  String get errChangedOutside;

  /// No description provided for @errOpenElsewhere.
  ///
  /// In en, this message translates to:
  /// **'That file is open in another window.'**
  String get errOpenElsewhere;

  /// No description provided for @errReadOnly.
  ///
  /// In en, this message translates to:
  /// **'This workbook is open in another window. Here it can only be looked at, as it was last saved.'**
  String get errReadOnly;

  /// No description provided for @errOther.
  ///
  /// In en, this message translates to:
  /// **'It could not be done: {reason}'**
  String errOther(String reason);

  /// No description provided for @undo.
  ///
  /// In en, this message translates to:
  /// **'Undo'**
  String get undo;

  /// No description provided for @redo.
  ///
  /// In en, this message translates to:
  /// **'Redo'**
  String get redo;

  /// No description provided for @rename.
  ///
  /// In en, this message translates to:
  /// **'Rename…'**
  String get rename;

  /// No description provided for @renameSheet.
  ///
  /// In en, this message translates to:
  /// **'Rename the sheet'**
  String get renameSheet;

  /// No description provided for @moveLeft.
  ///
  /// In en, this message translates to:
  /// **'Move left'**
  String get moveLeft;

  /// No description provided for @moveRight.
  ///
  /// In en, this message translates to:
  /// **'Move right'**
  String get moveRight;

  /// No description provided for @deleteSheet.
  ///
  /// In en, this message translates to:
  /// **'Delete the sheet'**
  String get deleteSheet;

  /// No description provided for @addSheet.
  ///
  /// In en, this message translates to:
  /// **'New sheet'**
  String get addSheet;

  /// No description provided for @rowCount.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =0{Empty} =1{1 row} other{{n} rows}}'**
  String rowCount(int n);

  /// No description provided for @columnName.
  ///
  /// In en, this message translates to:
  /// **'Column'**
  String get columnName;

  /// No description provided for @newColumn.
  ///
  /// In en, this message translates to:
  /// **'Name this column…'**
  String get newColumn;

  /// No description provided for @renameColumn.
  ///
  /// In en, this message translates to:
  /// **'Rename the column…'**
  String get renameColumn;

  /// No description provided for @deleteColumn.
  ///
  /// In en, this message translates to:
  /// **'Delete the column'**
  String get deleteColumn;

  /// No description provided for @freezeTo.
  ///
  /// In en, this message translates to:
  /// **'Keep in view up to here'**
  String get freezeTo;

  /// No description provided for @unfreeze.
  ///
  /// In en, this message translates to:
  /// **'Let all columns scroll'**
  String get unfreeze;

  /// No description provided for @cut.
  ///
  /// In en, this message translates to:
  /// **'Cut'**
  String get cut;

  /// No description provided for @copy.
  ///
  /// In en, this message translates to:
  /// **'Copy'**
  String get copy;

  /// No description provided for @paste.
  ///
  /// In en, this message translates to:
  /// **'Paste'**
  String get paste;

  /// No description provided for @empty.
  ///
  /// In en, this message translates to:
  /// **'Empty the cells'**
  String get empty;

  /// No description provided for @insertAbove.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Insert a row above} other{Insert {n} rows above}}'**
  String insertAbove(int n);

  /// No description provided for @insertBelow.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Insert a row below} other{Insert {n} rows below}}'**
  String insertBelow(int n);

  /// No description provided for @deleteRows.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Delete the row} other{Delete {n} rows}}'**
  String deleteRows(int n);

  /// No description provided for @pasteWrong.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 value does not fit} other{{n} values do not fit}}'**
  String pasteWrong(int n);

  /// No description provided for @pasteRest.
  ///
  /// In en, this message translates to:
  /// **'Paste the rest'**
  String get pasteRest;

  /// No description provided for @wrongAt.
  ///
  /// In en, this message translates to:
  /// **'Row {row}, {column}: {reason}'**
  String wrongAt(int row, String column, String reason);

  /// No description provided for @errNotANumber.
  ///
  /// In en, this message translates to:
  /// **'This column holds numbers.'**
  String get errNotANumber;

  /// No description provided for @errNotADate.
  ///
  /// In en, this message translates to:
  /// **'This column holds dates, such as 2026-12-30.'**
  String get errNotADate;

  /// No description provided for @errNotAMoment.
  ///
  /// In en, this message translates to:
  /// **'This column holds dates with a time, such as 2026-12-30 14:05.'**
  String get errNotAMoment;

  /// No description provided for @errNotATruth.
  ///
  /// In en, this message translates to:
  /// **'This column holds yes or no.'**
  String get errNotATruth;

  /// No description provided for @errRequired.
  ///
  /// In en, this message translates to:
  /// **'This may not be empty.'**
  String get errRequired;

  /// No description provided for @errTooSmall.
  ///
  /// In en, this message translates to:
  /// **'At least {limit}.'**
  String errTooSmall(String limit);

  /// No description provided for @errTooLarge.
  ///
  /// In en, this message translates to:
  /// **'At most {limit}.'**
  String errTooLarge(String limit);

  /// No description provided for @errNotInList.
  ///
  /// In en, this message translates to:
  /// **'This is not one of the choices.'**
  String get errNotInList;

  /// No description provided for @errNoName.
  ///
  /// In en, this message translates to:
  /// **'A name has to be given.'**
  String get errNoName;

  /// No description provided for @errLongName.
  ///
  /// In en, this message translates to:
  /// **'A name has at most {limit} characters.'**
  String errLongName(int limit);

  /// No description provided for @errNameTaken.
  ///
  /// In en, this message translates to:
  /// **'There is a “{name}” already.'**
  String errNameTaken(String name);

  /// No description provided for @errTooFar.
  ///
  /// In en, this message translates to:
  /// **'That is too far below the last row.'**
  String get errTooFar;

  /// No description provided for @errTooManyColumns.
  ///
  /// In en, this message translates to:
  /// **'A sheet has at most {limit} columns.'**
  String errTooManyColumns(int limit);

  /// No description provided for @sortUp.
  ///
  /// In en, this message translates to:
  /// **'Sort from the least'**
  String get sortUp;

  /// No description provided for @sortDown.
  ///
  /// In en, this message translates to:
  /// **'Sort from the greatest'**
  String get sortDown;

  /// No description provided for @sortThenUp.
  ///
  /// In en, this message translates to:
  /// **'Then by this, from the least'**
  String get sortThenUp;

  /// No description provided for @sortThenDown.
  ///
  /// In en, this message translates to:
  /// **'Then by this, from the greatest'**
  String get sortThenDown;

  /// No description provided for @sortNone.
  ///
  /// In en, this message translates to:
  /// **'No sorting'**
  String get sortNone;

  /// No description provided for @filter.
  ///
  /// In en, this message translates to:
  /// **'Filter…'**
  String get filter;

  /// No description provided for @filterOf.
  ///
  /// In en, this message translates to:
  /// **'Filter: {name}'**
  String filterOf(String name);

  /// No description provided for @clearFilter.
  ///
  /// In en, this message translates to:
  /// **'Clear the filter'**
  String get clearFilter;

  /// No description provided for @containing.
  ///
  /// In en, this message translates to:
  /// **'Containing'**
  String get containing;

  /// No description provided for @atLeast.
  ///
  /// In en, this message translates to:
  /// **'At least'**
  String get atLeast;

  /// No description provided for @atMost.
  ///
  /// In en, this message translates to:
  /// **'At most'**
  String get atMost;

  /// No description provided for @allValues.
  ///
  /// In en, this message translates to:
  /// **'All'**
  String get allValues;

  /// No description provided for @emptyCells.
  ///
  /// In en, this message translates to:
  /// **'(empty)'**
  String get emptyCells;

  /// No description provided for @firstValues.
  ///
  /// In en, this message translates to:
  /// **'Only the first {n} values are listed.'**
  String firstValues(int n);

  /// No description provided for @someRows.
  ///
  /// In en, this message translates to:
  /// **'{n} of {all} rows'**
  String someRows(int n, int all);

  /// No description provided for @showAllRows.
  ///
  /// In en, this message translates to:
  /// **'Show all rows'**
  String get showAllRows;

  /// No description provided for @hideColumn.
  ///
  /// In en, this message translates to:
  /// **'Hide the column'**
  String get hideColumn;

  /// No description provided for @showHidden.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Show the hidden column} other{Show {n} hidden columns}}'**
  String showHidden(int n);

  /// No description provided for @insertColumn.
  ///
  /// In en, this message translates to:
  /// **'Insert a column before…'**
  String get insertColumn;

  /// No description provided for @kind.
  ///
  /// In en, this message translates to:
  /// **'What it holds…'**
  String get kind;

  /// No description provided for @kindOf.
  ///
  /// In en, this message translates to:
  /// **'What does “{name}” hold?'**
  String kindOf(String name);

  /// No description provided for @kindText.
  ///
  /// In en, this message translates to:
  /// **'Text'**
  String get kindText;

  /// No description provided for @kindNumber.
  ///
  /// In en, this message translates to:
  /// **'Number'**
  String get kindNumber;

  /// No description provided for @kindDate.
  ///
  /// In en, this message translates to:
  /// **'Date'**
  String get kindDate;

  /// No description provided for @kindMoment.
  ///
  /// In en, this message translates to:
  /// **'Date and time'**
  String get kindMoment;

  /// No description provided for @kindTruth.
  ///
  /// In en, this message translates to:
  /// **'Yes or no'**
  String get kindTruth;

  /// No description provided for @kindChoice.
  ///
  /// In en, this message translates to:
  /// **'One of a list'**
  String get kindChoice;

  /// No description provided for @kindNothing.
  ///
  /// In en, this message translates to:
  /// **'The column is empty.'**
  String get kindNothing;

  /// No description provided for @kindFine.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{The one value fits:} other{All {n} values fit:}}'**
  String kindFine(int n);

  /// No description provided for @kindWrong.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 value is in the way. Correct it first; nothing was changed.} other{{n} values are in the way. Correct them first; nothing was changed.}}'**
  String kindWrong(int n);

  /// No description provided for @rowHas.
  ///
  /// In en, this message translates to:
  /// **'Row {row}: “{value}”'**
  String rowHas(int row, String value);

  /// No description provided for @goToFirst.
  ///
  /// In en, this message translates to:
  /// **'Go to the first'**
  String get goToFirst;

  /// No description provided for @rules.
  ///
  /// In en, this message translates to:
  /// **'Rules…'**
  String get rules;

  /// No description provided for @rulesOf.
  ///
  /// In en, this message translates to:
  /// **'Rules for “{name}”'**
  String rulesOf(String name);

  /// No description provided for @ruleRequired.
  ///
  /// In en, this message translates to:
  /// **'It may not be empty'**
  String get ruleRequired;

  /// No description provided for @ruleChoices.
  ///
  /// In en, this message translates to:
  /// **'What can be chosen, one in each line'**
  String get ruleChoices;

  /// No description provided for @rulesFromNow.
  ///
  /// In en, this message translates to:
  /// **'They hold for what is written from now on.'**
  String get rulesFromNow;

  /// No description provided for @find.
  ///
  /// In en, this message translates to:
  /// **'Find'**
  String get find;

  /// No description provided for @findNext.
  ///
  /// In en, this message translates to:
  /// **'Next'**
  String get findNext;

  /// No description provided for @findBack.
  ///
  /// In en, this message translates to:
  /// **'Previous'**
  String get findBack;

  /// No description provided for @findExact.
  ///
  /// In en, this message translates to:
  /// **'Exactly so'**
  String get findExact;

  /// No description provided for @findWhole.
  ///
  /// In en, this message translates to:
  /// **'Whole cell'**
  String get findWhole;

  /// No description provided for @notFound.
  ///
  /// In en, this message translates to:
  /// **'Not found.'**
  String get notFound;

  /// No description provided for @replaceWith.
  ///
  /// In en, this message translates to:
  /// **'Replace with'**
  String get replaceWith;

  /// No description provided for @replace.
  ///
  /// In en, this message translates to:
  /// **'Replace'**
  String get replace;

  /// No description provided for @replaceAll.
  ///
  /// In en, this message translates to:
  /// **'Replace all'**
  String get replaceAll;

  /// No description provided for @replaced.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =0{Not found.} =1{Replaced in 1 cell.} other{Replaced in {n} cells.}}'**
  String replaced(int n);

  /// No description provided for @closeSearch.
  ///
  /// In en, this message translates to:
  /// **'Close'**
  String get closeSearch;

  /// No description provided for @views.
  ///
  /// In en, this message translates to:
  /// **'Views'**
  String get views;

  /// No description provided for @saveView.
  ///
  /// In en, this message translates to:
  /// **'Save this view…'**
  String get saveView;

  /// No description provided for @viewName.
  ///
  /// In en, this message translates to:
  /// **'Name of the view'**
  String get viewName;

  /// No description provided for @deleteView.
  ///
  /// In en, this message translates to:
  /// **'Delete a view'**
  String get deleteView;

  /// No description provided for @plainView.
  ///
  /// In en, this message translates to:
  /// **'Everything, as it is'**
  String get plainView;

  /// No description provided for @namesLikely.
  ///
  /// In en, this message translates to:
  /// **'The first row looks like names of columns.'**
  String get namesLikely;

  /// No description provided for @useAsNames.
  ///
  /// In en, this message translates to:
  /// **'Use as column names'**
  String get useAsNames;

  /// No description provided for @leaveThem.
  ///
  /// In en, this message translates to:
  /// **'Leave it'**
  String get leaveThem;

  /// No description provided for @errTooManyChoices.
  ///
  /// In en, this message translates to:
  /// **'There are more than {limit} different values: too many for a list.'**
  String errTooManyChoices(int limit);

  /// No description provided for @errRule.
  ///
  /// In en, this message translates to:
  /// **'The least is more than the greatest.'**
  String get errRule;

  /// No description provided for @bold.
  ///
  /// In en, this message translates to:
  /// **'Bold'**
  String get bold;

  /// No description provided for @italic.
  ///
  /// In en, this message translates to:
  /// **'Italic'**
  String get italic;

  /// No description provided for @underline.
  ///
  /// In en, this message translates to:
  /// **'Underlined'**
  String get underline;

  /// No description provided for @strike.
  ///
  /// In en, this message translates to:
  /// **'Struck through'**
  String get strike;

  /// No description provided for @font.
  ///
  /// In en, this message translates to:
  /// **'Font'**
  String get font;

  /// No description provided for @size.
  ///
  /// In en, this message translates to:
  /// **'Size of the letters'**
  String get size;

  /// No description provided for @textColor.
  ///
  /// In en, this message translates to:
  /// **'Colour of the text'**
  String get textColor;

  /// No description provided for @fill.
  ///
  /// In en, this message translates to:
  /// **'Background'**
  String get fill;

  /// No description provided for @ownColor.
  ///
  /// In en, this message translates to:
  /// **'Another colour'**
  String get ownColor;

  /// No description provided for @asAbove.
  ///
  /// In en, this message translates to:
  /// **'Not set here'**
  String get asAbove;

  /// No description provided for @lookFrom.
  ///
  /// In en, this message translates to:
  /// **'{label}: from {level}'**
  String lookFrom(String label, String level);

  /// No description provided for @levelBook.
  ///
  /// In en, this message translates to:
  /// **'the workbook'**
  String get levelBook;

  /// No description provided for @levelSheet.
  ///
  /// In en, this message translates to:
  /// **'the sheet'**
  String get levelSheet;

  /// No description provided for @levelColumn.
  ///
  /// In en, this message translates to:
  /// **'the column'**
  String get levelColumn;

  /// No description provided for @levelRow.
  ///
  /// In en, this message translates to:
  /// **'the row'**
  String get levelRow;

  /// No description provided for @align.
  ///
  /// In en, this message translates to:
  /// **'Across the cell'**
  String get align;

  /// No description provided for @alignByKind.
  ///
  /// In en, this message translates to:
  /// **'By what it holds'**
  String get alignByKind;

  /// No description provided for @alignLeft.
  ///
  /// In en, this message translates to:
  /// **'Left'**
  String get alignLeft;

  /// No description provided for @alignCenter.
  ///
  /// In en, this message translates to:
  /// **'Middle'**
  String get alignCenter;

  /// No description provided for @alignRight.
  ///
  /// In en, this message translates to:
  /// **'Right'**
  String get alignRight;

  /// No description provided for @valign.
  ///
  /// In en, this message translates to:
  /// **'Up or down in the cell'**
  String get valign;

  /// No description provided for @valignTop.
  ///
  /// In en, this message translates to:
  /// **'Top'**
  String get valignTop;

  /// No description provided for @valignMiddle.
  ///
  /// In en, this message translates to:
  /// **'Middle'**
  String get valignMiddle;

  /// No description provided for @valignBottom.
  ///
  /// In en, this message translates to:
  /// **'Bottom'**
  String get valignBottom;

  /// No description provided for @wrap.
  ///
  /// In en, this message translates to:
  /// **'In several lines'**
  String get wrap;

  /// No description provided for @rowHeight.
  ///
  /// In en, this message translates to:
  /// **'Height of the rows'**
  String get rowHeight;

  /// No description provided for @linesHigh.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 line} other{{n} lines}}'**
  String linesHigh(int n);

  /// No description provided for @borders.
  ///
  /// In en, this message translates to:
  /// **'Borders'**
  String get borders;

  /// No description provided for @borderNone.
  ///
  /// In en, this message translates to:
  /// **'None'**
  String get borderNone;

  /// No description provided for @borderAll.
  ///
  /// In en, this message translates to:
  /// **'On every side'**
  String get borderAll;

  /// No description provided for @borderTop.
  ///
  /// In en, this message translates to:
  /// **'Above'**
  String get borderTop;

  /// No description provided for @borderBottom.
  ///
  /// In en, this message translates to:
  /// **'Below'**
  String get borderBottom;

  /// No description provided for @borderBottomThick.
  ///
  /// In en, this message translates to:
  /// **'Below, thicker'**
  String get borderBottomThick;

  /// No description provided for @borderBottomDouble.
  ///
  /// In en, this message translates to:
  /// **'Below, double'**
  String get borderBottomDouble;

  /// No description provided for @borderLeft.
  ///
  /// In en, this message translates to:
  /// **'Left'**
  String get borderLeft;

  /// No description provided for @borderRight.
  ///
  /// In en, this message translates to:
  /// **'Right'**
  String get borderRight;

  /// No description provided for @borderDashed.
  ///
  /// In en, this message translates to:
  /// **'Dashed, on every side'**
  String get borderDashed;

  /// No description provided for @fewerDecimals.
  ///
  /// In en, this message translates to:
  /// **'Fewer decimals'**
  String get fewerDecimals;

  /// No description provided for @moreDecimals.
  ///
  /// In en, this message translates to:
  /// **'More decimals'**
  String get moreDecimals;

  /// No description provided for @grouped.
  ///
  /// In en, this message translates to:
  /// **'Thousands apart'**
  String get grouped;

  /// No description provided for @unit.
  ///
  /// In en, this message translates to:
  /// **'Currency or per cent'**
  String get unit;

  /// No description provided for @dates.
  ///
  /// In en, this message translates to:
  /// **'How dates are written'**
  String get dates;

  /// No description provided for @locked.
  ///
  /// In en, this message translates to:
  /// **'Locked'**
  String get locked;

  /// No description provided for @clearLooks.
  ///
  /// In en, this message translates to:
  /// **'Clear the formatting'**
  String get clearLooks;

  /// No description provided for @gray.
  ///
  /// In en, this message translates to:
  /// **'Grey'**
  String get gray;

  /// No description provided for @brown.
  ///
  /// In en, this message translates to:
  /// **'Brown'**
  String get brown;

  /// No description provided for @red.
  ///
  /// In en, this message translates to:
  /// **'Red'**
  String get red;

  /// No description provided for @orange.
  ///
  /// In en, this message translates to:
  /// **'Orange'**
  String get orange;

  /// No description provided for @yellow.
  ///
  /// In en, this message translates to:
  /// **'Yellow'**
  String get yellow;

  /// No description provided for @green.
  ///
  /// In en, this message translates to:
  /// **'Green'**
  String get green;

  /// No description provided for @teal.
  ///
  /// In en, this message translates to:
  /// **'Teal'**
  String get teal;

  /// No description provided for @blue.
  ///
  /// In en, this message translates to:
  /// **'Blue'**
  String get blue;

  /// No description provided for @purple.
  ///
  /// In en, this message translates to:
  /// **'Purple'**
  String get purple;

  /// No description provided for @pink.
  ///
  /// In en, this message translates to:
  /// **'Pink'**
  String get pink;

  /// No description provided for @errLocked.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{This is locked. The lock in the bar above opens it.} other{{n} of these cells are locked. The lock in the bar above opens them.}}'**
  String errLocked(int n);

  /// No description provided for @errTooManyCells.
  ///
  /// In en, this message translates to:
  /// **'That is more than {limit} cells one by one. Choose whole columns or rows by their heads.'**
  String errTooManyCells(int limit);

  /// No description provided for @importMenu.
  ///
  /// In en, this message translates to:
  /// **'Import into this workbook…'**
  String get importMenu;

  /// No description provided for @exportMenu.
  ///
  /// In en, this message translates to:
  /// **'Export…'**
  String get exportMenu;

  /// No description provided for @importTitle.
  ///
  /// In en, this message translates to:
  /// **'Import {name}'**
  String importTitle(String name);

  /// No description provided for @importDo.
  ///
  /// In en, this message translates to:
  /// **'Import'**
  String get importDo;

  /// No description provided for @importNames.
  ///
  /// In en, this message translates to:
  /// **'Names of the columns'**
  String get importNames;

  /// No description provided for @importNoNames.
  ///
  /// In en, this message translates to:
  /// **'there are none'**
  String get importNoNames;

  /// No description provided for @importRow.
  ///
  /// In en, this message translates to:
  /// **'in row {n}'**
  String importRow(int n);

  /// No description provided for @importAbove.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{The row above the names is left out.} other{The {n} rows above the names are left out.}}'**
  String importAbove(int n);

  /// No description provided for @importMore.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{And 1 more column.} other{And {n} more columns.}}'**
  String importMore(int n);

  /// No description provided for @importLeftOut.
  ///
  /// In en, this message translates to:
  /// **'Does not come over: {what}.'**
  String importLeftOut(String what);

  /// No description provided for @outFormulas.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 formula (its result does)} other{{n} formulas (their results do)}}'**
  String outFormulas(int n);

  /// No description provided for @outMerged.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{the merging of 1 group of cells} other{the merging of {n} groups of cells}}'**
  String outMerged(int n);

  /// No description provided for @outConditions.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 conditional format} other{{n} conditional formats}}'**
  String outConditions(int n);

  /// No description provided for @outDrawings.
  ///
  /// In en, this message translates to:
  /// **'charts, pictures and notes'**
  String get outDrawings;

  /// No description provided for @outErrors.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 cell with an error (left empty)} other{{n} cells with errors (left empty)}}'**
  String outErrors(int n);

  /// No description provided for @outHiddenRows.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{the hiding of 1 row} other{the hiding of {n} rows}}'**
  String outHiddenRows(int n);

  /// No description provided for @csvSeparator.
  ///
  /// In en, this message translates to:
  /// **'Separator'**
  String get csvSeparator;

  /// No description provided for @csvWritten.
  ///
  /// In en, this message translates to:
  /// **'Numbers are written'**
  String get csvWritten;

  /// No description provided for @csvEncoding.
  ///
  /// In en, this message translates to:
  /// **'Encoding'**
  String get csvEncoding;

  /// No description provided for @semicolon.
  ///
  /// In en, this message translates to:
  /// **'semicolon'**
  String get semicolon;

  /// No description provided for @comma.
  ///
  /// In en, this message translates to:
  /// **'comma'**
  String get comma;

  /// No description provided for @tabulator.
  ///
  /// In en, this message translates to:
  /// **'tabulator'**
  String get tabulator;

  /// No description provided for @exportTitle.
  ///
  /// In en, this message translates to:
  /// **'Export'**
  String get exportTitle;

  /// No description provided for @exportDo.
  ///
  /// In en, this message translates to:
  /// **'Export…'**
  String get exportDo;

  /// No description provided for @exportExcel.
  ///
  /// In en, this message translates to:
  /// **'The whole workbook, with its formats'**
  String get exportExcel;

  /// No description provided for @exportCsv.
  ///
  /// In en, this message translates to:
  /// **'The sheet “{name}”, for any program'**
  String exportCsv(String name);

  /// No description provided for @exportJson.
  ///
  /// In en, this message translates to:
  /// **'The sheet “{name}”, for programs'**
  String exportJson(String name);

  /// No description provided for @exportSql.
  ///
  /// In en, this message translates to:
  /// **'The sheet “{name}”, for a database'**
  String exportSql(String name);

  /// No description provided for @exportSeen.
  ///
  /// In en, this message translates to:
  /// **'Only the rows and columns that are seen'**
  String get exportSeen;

  /// No description provided for @exportRounded.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 number has more than 15 digits, and Excel keeps only 15.} other{{n} numbers have more than 15 digits, and Excel keeps only 15.}}'**
  String exportRounded(int n);

  /// No description provided for @exportCut.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 text is longer than Excel allows, and was cut.} other{{n} texts are longer than Excel allows, and were cut.}}'**
  String exportCut(int n);

  /// No description provided for @errNotExcel.
  ///
  /// In en, this message translates to:
  /// **'This is not an Excel file, or it is damaged.'**
  String get errNotExcel;

  /// No description provided for @errOldExcel.
  ///
  /// In en, this message translates to:
  /// **'This is an old form of Excel files, or one with a password. Open it in Excel, and save it as .xlsx without a password first.'**
  String get errOldExcel;

  /// No description provided for @errNotJson.
  ///
  /// In en, this message translates to:
  /// **'There are no rows to be read from this file (line {n}).'**
  String errNotJson(int n);

  /// No description provided for @errTooManyRows.
  ///
  /// In en, this message translates to:
  /// **'“{name}” has more rows than an Excel sheet can hold ({limit}). Export it as CSV.'**
  String errTooManyRows(String name, int limit);

  /// No description provided for @otherFiles.
  ///
  /// In en, this message translates to:
  /// **'Excel, CSV and JSON files'**
  String get otherFiles;

  /// No description provided for @importInto.
  ///
  /// In en, this message translates to:
  /// **'Goes into'**
  String get importInto;

  /// No description provided for @importNewSheet.
  ///
  /// In en, this message translates to:
  /// **'a new sheet'**
  String get importNewSheet;

  /// No description provided for @importKey.
  ///
  /// In en, this message translates to:
  /// **'Rows are the same by'**
  String get importKey;

  /// No description provided for @importKeyWhole.
  ///
  /// In en, this message translates to:
  /// **'everything in them'**
  String get importKeyWhole;

  /// No description provided for @againNew.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 new row} other{{n} new rows}}'**
  String againNew(int n);

  /// No description provided for @againChanged.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 changed} other{{n} changed}}'**
  String againChanged(int n);

  /// No description provided for @againSame.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 the same} other{{n} the same}}'**
  String againSame(int n);

  /// No description provided for @againGone.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 no longer in the file} other{{n} no longer in the file}}'**
  String againGone(int n);

  /// No description provided for @againCells.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 cell changes} other{{n} cells change}}'**
  String againCells(int n);

  /// No description provided for @againColumns.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 new column comes after the others.} other{{n} new columns come after the others.}}'**
  String againColumns(int n);

  /// No description provided for @againUnfit.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 value does not fit its column, and is left out.} other{{n} values do not fit their columns, and are left out.}}'**
  String againUnfit(int n);

  /// No description provided for @againNothing.
  ///
  /// In en, this message translates to:
  /// **'Nothing differs.'**
  String get againNothing;

  /// No description provided for @againDelete.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Delete the row that is no longer in the file} other{Delete the {n} rows that are no longer in the file}}'**
  String againDelete(int n);

  /// No description provided for @columnNumber.
  ///
  /// In en, this message translates to:
  /// **'Column {n}'**
  String columnNumber(int n);

  /// No description provided for @checkDoubles.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 row is there more than once} other{{n} rows are there more than once}} (row {rows}).'**
  String checkDoubles(int n, String rows);

  /// No description provided for @checkDoublesOut.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 repeated row is left out} other{{n} repeated rows are left out}} (row {rows}).'**
  String checkDoublesOut(int n, String rows);

  /// No description provided for @checkOnce.
  ///
  /// In en, this message translates to:
  /// **'Take them once'**
  String get checkOnce;

  /// No description provided for @checkKeep.
  ///
  /// In en, this message translates to:
  /// **'Keep them'**
  String get checkKeep;

  /// No description provided for @checkTextNumbers.
  ///
  /// In en, this message translates to:
  /// **'{name}: {n, plural, =1{1 number is written as text} other{{n} numbers are written as text}} (row {rows}).'**
  String checkTextNumbers(String name, int n, String rows);

  /// No description provided for @checkMostly.
  ///
  /// In en, this message translates to:
  /// **'{name}: could be “{kind}”, but for {n, plural, =1{1 value} other{{n} values}} (row {rows}).'**
  String checkMostly(String name, String kind, int n, String rows);

  /// No description provided for @checkEmptied.
  ///
  /// In en, this message translates to:
  /// **'{name}: {n, plural, =1{1 value does not fit, and will be empty} other{{n} values do not fit, and will be empty}} (row {rows}).'**
  String checkEmptied(String name, int n, String rows);

  /// No description provided for @checkAs.
  ///
  /// In en, this message translates to:
  /// **'Take as “{kind}”'**
  String checkAs(String kind);

  /// No description provided for @checkAsRest.
  ///
  /// In en, this message translates to:
  /// **'Take as “{kind}”, the rest empty'**
  String checkAsRest(String kind);

  /// No description provided for @checkDateForms.
  ///
  /// In en, this message translates to:
  /// **'{name}: {n, plural, =1{1 date is written in another way than the rest} other{{n} dates are written in another way than the rest}} (row {rows}).'**
  String checkDateForms(String name, int n, String rows);

  /// No description provided for @checkFar.
  ///
  /// In en, this message translates to:
  /// **'{name}: {n, plural, =1{1 value is far from the rest} other{{n} values are far from the rest}} (row {rows}).'**
  String checkFar(String name, int n, String rows);

  /// No description provided for @checkEmpty.
  ///
  /// In en, this message translates to:
  /// **'{name}: {n, plural, =1{1 cell is empty in a column that is otherwise full} other{{n} cells are empty in a column that is otherwise full}} (row {rows}).'**
  String checkEmpty(String name, int n, String rows);

  /// No description provided for @templates.
  ///
  /// In en, this message translates to:
  /// **'Start from a template'**
  String get templates;

  /// No description provided for @templateStock.
  ///
  /// In en, this message translates to:
  /// **'Stock'**
  String get templateStock;

  /// No description provided for @templateOrders.
  ///
  /// In en, this message translates to:
  /// **'Orders'**
  String get templateOrders;

  /// No description provided for @templateTime.
  ///
  /// In en, this message translates to:
  /// **'Working time'**
  String get templateTime;

  /// No description provided for @templateSave.
  ///
  /// In en, this message translates to:
  /// **'Save as template…'**
  String get templateSave;

  /// No description provided for @templateForget.
  ///
  /// In en, this message translates to:
  /// **'Take it off this list'**
  String get templateForget;

  /// No description provided for @errNothingCommon.
  ///
  /// In en, this message translates to:
  /// **'The file has none of this sheet’s columns.'**
  String get errNothingCommon;

  /// No description provided for @errSameSheet.
  ///
  /// In en, this message translates to:
  /// **'Two of the file’s sheets would go into the same sheet.'**
  String get errSameSheet;

  /// No description provided for @formulaOver.
  ///
  /// In en, this message translates to:
  /// **'A formula for the whole column?'**
  String get formulaOver;

  /// No description provided for @formulaOverText.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 cell of “{name}” holds a value already. The formula takes its place. Undo brings it back.} other{{n} cells of “{name}” hold values already. The formula takes their place. Undo brings them back.}}'**
  String formulaOverText(int n, String name);

  /// No description provided for @formulaReplace.
  ///
  /// In en, this message translates to:
  /// **'Replace with the formula'**
  String get formulaReplace;

  /// No description provided for @keepValues.
  ///
  /// In en, this message translates to:
  /// **'Its values instead of the formula'**
  String get keepValues;

  /// No description provided for @belowColumn.
  ///
  /// In en, this message translates to:
  /// **'Sum below the column…'**
  String get belowColumn;

  /// No description provided for @belowSum.
  ///
  /// In en, this message translates to:
  /// **'Sum'**
  String get belowSum;

  /// No description provided for @belowAverage.
  ///
  /// In en, this message translates to:
  /// **'Average'**
  String get belowAverage;

  /// No description provided for @belowMin.
  ///
  /// In en, this message translates to:
  /// **'Smallest'**
  String get belowMin;

  /// No description provided for @belowMax.
  ///
  /// In en, this message translates to:
  /// **'Largest'**
  String get belowMax;

  /// No description provided for @belowMedian.
  ///
  /// In en, this message translates to:
  /// **'Median'**
  String get belowMedian;

  /// No description provided for @belowCount.
  ///
  /// In en, this message translates to:
  /// **'Number of filled cells'**
  String get belowCount;

  /// No description provided for @belowOwn.
  ///
  /// In en, this message translates to:
  /// **'A formula of your own…'**
  String get belowOwn;

  /// No description provided for @belowOwnTitle.
  ///
  /// In en, this message translates to:
  /// **'A formula below the column'**
  String get belowOwnTitle;

  /// No description provided for @belowSeen.
  ///
  /// In en, this message translates to:
  /// **'Of the rows seen only'**
  String get belowSeen;

  /// No description provided for @belowEvery.
  ///
  /// In en, this message translates to:
  /// **'Of every row'**
  String get belowEvery;

  /// No description provided for @belowNone.
  ///
  /// In en, this message translates to:
  /// **'Nothing'**
  String get belowNone;

  /// No description provided for @errComputed.
  ///
  /// In en, this message translates to:
  /// **'A formula computes this column: “{name}”. Begin with = to change the formula.'**
  String errComputed(String name);

  /// No description provided for @errNoValue.
  ///
  /// In en, this message translates to:
  /// **'It has no result: {why}'**
  String errNoValue(String why);

  /// No description provided for @errCircle.
  ///
  /// In en, this message translates to:
  /// **'The formula would need itself: {way}'**
  String errCircle(String way);

  /// No description provided for @errWrongType.
  ///
  /// In en, this message translates to:
  /// **'This has to be {needs}, but it is {got}.'**
  String errWrongType(String needs, String got);

  /// No description provided for @errMixed.
  ///
  /// In en, this message translates to:
  /// **'These do not go together: {one} and {other}.'**
  String errMixed(String one, String other);

  /// No description provided for @typeNothing.
  ///
  /// In en, this message translates to:
  /// **'nothing'**
  String get typeNothing;

  /// No description provided for @typeText.
  ///
  /// In en, this message translates to:
  /// **'a text'**
  String get typeText;

  /// No description provided for @typeNumber.
  ///
  /// In en, this message translates to:
  /// **'a number'**
  String get typeNumber;

  /// No description provided for @typeDate.
  ///
  /// In en, this message translates to:
  /// **'a date'**
  String get typeDate;

  /// No description provided for @typeMoment.
  ///
  /// In en, this message translates to:
  /// **'a date and time'**
  String get typeMoment;

  /// No description provided for @typeTruth.
  ///
  /// In en, this message translates to:
  /// **'yes or no'**
  String get typeTruth;

  /// No description provided for @errColumnGone.
  ///
  /// In en, this message translates to:
  /// **'A column the formula needs is gone.'**
  String get errColumnGone;

  /// No description provided for @errNeedsSum.
  ///
  /// In en, this message translates to:
  /// **'There are many rows here: put it into a function such as SUM(…).'**
  String get errNeedsSum;

  /// No description provided for @errRowsTwice.
  ///
  /// In en, this message translates to:
  /// **'A sum cannot stand within another sum.'**
  String get errRowsTwice;

  /// No description provided for @errOneColumn.
  ///
  /// In en, this message translates to:
  /// **'The function takes a single column here.'**
  String get errOneColumn;

  /// No description provided for @errFormulaLong.
  ///
  /// In en, this message translates to:
  /// **'The formula is too long.'**
  String get errFormulaLong;

  /// No description provided for @errFormulaEnds.
  ///
  /// In en, this message translates to:
  /// **'The formula ends too early.'**
  String get errFormulaEnds;

  /// No description provided for @errSemicolon.
  ///
  /// In en, this message translates to:
  /// **'Values are separated by a comma ( , ).'**
  String get errSemicolon;

  /// No description provided for @errUnexpected.
  ///
  /// In en, this message translates to:
  /// **'This cannot stand here.'**
  String get errUnexpected;

  /// No description provided for @errFormulaDeep.
  ///
  /// In en, this message translates to:
  /// **'Too many parts stand within one another.'**
  String get errFormulaDeep;

  /// No description provided for @errOpenText.
  ///
  /// In en, this message translates to:
  /// **'A text has no closing quotation mark.'**
  String get errOpenText;

  /// No description provided for @errOpenName.
  ///
  /// In en, this message translates to:
  /// **'A column’s name has no closing bracket.'**
  String get errOpenName;

  /// No description provided for @errOpenBracket.
  ///
  /// In en, this message translates to:
  /// **'A bracket is not closed.'**
  String get errOpenBracket;

  /// No description provided for @errNumberLong.
  ///
  /// In en, this message translates to:
  /// **'A number has too many digits.'**
  String get errNumberLong;

  /// No description provided for @errNoSuchName.
  ///
  /// In en, this message translates to:
  /// **'There is no column “{name}”.'**
  String errNoSuchName(String name);

  /// No description provided for @errElsewhere.
  ///
  /// In en, this message translates to:
  /// **'There is no sheet of this name. A column of another sheet is written as Orders[Total].'**
  String get errElsewhere;

  /// No description provided for @errNoSuchFunction.
  ///
  /// In en, this message translates to:
  /// **'There is no function “{name}”.'**
  String errNoSuchFunction(String name);

  /// No description provided for @errArgumentsFew.
  ///
  /// In en, this message translates to:
  /// **'The function needs more values.'**
  String get errArgumentsFew;

  /// No description provided for @errArgumentsMany.
  ///
  /// In en, this message translates to:
  /// **'The function does not take so many values.'**
  String get errArgumentsMany;

  /// No description provided for @didYouMean.
  ///
  /// In en, this message translates to:
  /// **'Did you mean “{name}”?'**
  String didYouMean(String name);

  /// No description provided for @formulaGives.
  ///
  /// In en, this message translates to:
  /// **'Here it gives: {value}'**
  String formulaGives(String value);

  /// No description provided for @library.
  ///
  /// In en, this message translates to:
  /// **'Functions'**
  String get library;

  /// No description provided for @librarySearch.
  ///
  /// In en, this message translates to:
  /// **'What would you like to compute?'**
  String get librarySearch;

  /// No description provided for @libraryNone.
  ///
  /// In en, this message translates to:
  /// **'There is no such function.'**
  String get libraryNone;

  /// No description provided for @libraryInsert.
  ///
  /// In en, this message translates to:
  /// **'Insert'**
  String get libraryInsert;

  /// No description provided for @libraryEnglish.
  ///
  /// In en, this message translates to:
  /// **'In English: {name}'**
  String libraryEnglish(String name);

  /// No description provided for @libraryOptional.
  ///
  /// In en, this message translates to:
  /// **'(can be left out)'**
  String get libraryOptional;

  /// No description provided for @libraryRows.
  ///
  /// In en, this message translates to:
  /// **'Below a column it takes the whole column.'**
  String get libraryRows;

  /// No description provided for @libraryExample.
  ///
  /// In en, this message translates to:
  /// **'Example: {formula} → {result}'**
  String libraryExample(String formula, String result);

  /// No description provided for @catAll.
  ///
  /// In en, this message translates to:
  /// **'All'**
  String get catAll;

  /// No description provided for @catMathematics.
  ///
  /// In en, this message translates to:
  /// **'Mathematics'**
  String get catMathematics;

  /// No description provided for @catStatistics.
  ///
  /// In en, this message translates to:
  /// **'Statistics'**
  String get catStatistics;

  /// No description provided for @catLogic.
  ///
  /// In en, this message translates to:
  /// **'Logic'**
  String get catLogic;

  /// No description provided for @catText.
  ///
  /// In en, this message translates to:
  /// **'Text'**
  String get catText;

  /// No description provided for @catTime.
  ///
  /// In en, this message translates to:
  /// **'Date and time'**
  String get catTime;

  /// No description provided for @wholeColumn.
  ///
  /// In en, this message translates to:
  /// **'Use for the whole column'**
  String get wholeColumn;

  /// No description provided for @onlyCell.
  ///
  /// In en, this message translates to:
  /// **'Only this cell'**
  String get onlyCell;

  /// No description provided for @columnsFormula.
  ///
  /// In en, this message translates to:
  /// **'Back to the column’s formula'**
  String get columnsFormula;

  /// No description provided for @errFormulaKind.
  ///
  /// In en, this message translates to:
  /// **'The formula gives another kind of value than the column “{name}” holds.'**
  String errFormulaKind(String name);

  /// No description provided for @lookHeader.
  ///
  /// In en, this message translates to:
  /// **'Header'**
  String get lookHeader;

  /// No description provided for @lookTotal.
  ///
  /// In en, this message translates to:
  /// **'Total'**
  String get lookTotal;

  /// No description provided for @lookWarning.
  ///
  /// In en, this message translates to:
  /// **'Warning'**
  String get lookWarning;

  /// No description provided for @styles.
  ///
  /// In en, this message translates to:
  /// **'Styles'**
  String get styles;

  /// No description provided for @styleNone.
  ///
  /// In en, this message translates to:
  /// **'No style'**
  String get styleNone;

  /// No description provided for @styleNew.
  ///
  /// In en, this message translates to:
  /// **'Save this look as a style…'**
  String get styleNew;

  /// No description provided for @styleName.
  ///
  /// In en, this message translates to:
  /// **'Name of the style'**
  String get styleName;

  /// No description provided for @styleChange.
  ///
  /// In en, this message translates to:
  /// **'Make “{name}” look like this'**
  String styleChange(String name);

  /// No description provided for @styleDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete “{name}”'**
  String styleDelete(String name);

  /// No description provided for @levelCondition.
  ///
  /// In en, this message translates to:
  /// **'from a condition'**
  String get levelCondition;

  /// No description provided for @protection.
  ///
  /// In en, this message translates to:
  /// **'Protection and calculation'**
  String get protection;

  /// No description provided for @switchHidden.
  ///
  /// In en, this message translates to:
  /// **'Value hidden'**
  String get switchHidden;

  /// No description provided for @switchFormulaHidden.
  ///
  /// In en, this message translates to:
  /// **'Formula hidden'**
  String get switchFormulaHidden;

  /// No description provided for @switchLeftOut.
  ///
  /// In en, this message translates to:
  /// **'Left out of calculations'**
  String get switchLeftOut;

  /// No description provided for @switchNote.
  ///
  /// In en, this message translates to:
  /// **'It only takes them off the screen: whoever has the file can read all of it.'**
  String get switchNote;

  /// No description provided for @conditions.
  ///
  /// In en, this message translates to:
  /// **'Conditional formatting'**
  String get conditions;

  /// No description provided for @condNone.
  ///
  /// In en, this message translates to:
  /// **'There is no condition on this sheet yet.'**
  String get condNone;

  /// No description provided for @condRow.
  ///
  /// In en, this message translates to:
  /// **'The whole row'**
  String get condRow;

  /// No description provided for @condEdit.
  ///
  /// In en, this message translates to:
  /// **'Change'**
  String get condEdit;

  /// No description provided for @condDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get condDelete;

  /// No description provided for @condOrder.
  ///
  /// In en, this message translates to:
  /// **'Where several hold, the one higher up wins.'**
  String get condOrder;

  /// No description provided for @condKeep.
  ///
  /// In en, this message translates to:
  /// **'Keep'**
  String get condKeep;

  /// No description provided for @condNew.
  ///
  /// In en, this message translates to:
  /// **'New condition'**
  String get condNew;

  /// No description provided for @condWhere.
  ///
  /// In en, this message translates to:
  /// **'Where it shows'**
  String get condWhere;

  /// No description provided for @condWhen.
  ///
  /// In en, this message translates to:
  /// **'When'**
  String get condWhen;

  /// No description provided for @condLess.
  ///
  /// In en, this message translates to:
  /// **'less than'**
  String get condLess;

  /// No description provided for @condMore.
  ///
  /// In en, this message translates to:
  /// **'greater than'**
  String get condMore;

  /// No description provided for @condIs.
  ///
  /// In en, this message translates to:
  /// **'equal to'**
  String get condIs;

  /// No description provided for @condNot.
  ///
  /// In en, this message translates to:
  /// **'not equal to'**
  String get condNot;

  /// No description provided for @condEmpty.
  ///
  /// In en, this message translates to:
  /// **'empty'**
  String get condEmpty;

  /// No description provided for @condFormula.
  ///
  /// In en, this message translates to:
  /// **'a formula holds'**
  String get condFormula;

  /// No description provided for @condFormulaIs.
  ///
  /// In en, this message translates to:
  /// **'A formula that gives true or false'**
  String get condFormulaIs;

  /// No description provided for @condValue.
  ///
  /// In en, this message translates to:
  /// **'Value'**
  String get condValue;

  /// No description provided for @condLook.
  ///
  /// In en, this message translates to:
  /// **'What it looks like'**
  String get condLook;

  /// No description provided for @condRedText.
  ///
  /// In en, this message translates to:
  /// **'red text'**
  String get condRedText;

  /// No description provided for @condRed.
  ///
  /// In en, this message translates to:
  /// **'red'**
  String get condRed;

  /// No description provided for @condYellow.
  ///
  /// In en, this message translates to:
  /// **'yellow'**
  String get condYellow;

  /// No description provided for @condGreen.
  ///
  /// In en, this message translates to:
  /// **'green'**
  String get condGreen;

  /// No description provided for @condBlue.
  ///
  /// In en, this message translates to:
  /// **'blue'**
  String get condBlue;

  /// No description provided for @condBold.
  ///
  /// In en, this message translates to:
  /// **'bold'**
  String get condBold;

  /// No description provided for @leftFar.
  ///
  /// In en, this message translates to:
  /// **'Through another formula'**
  String get leftFar;

  /// No description provided for @leftEmpty.
  ///
  /// In en, this message translates to:
  /// **'empty'**
  String get leftEmpty;

  /// No description provided for @leftIn.
  ///
  /// In en, this message translates to:
  /// **'Count it in'**
  String get leftIn;

  /// No description provided for @leftMore.
  ///
  /// In en, this message translates to:
  /// **'…and {count} more'**
  String leftMore(int count);

  /// No description provided for @leftWith.
  ///
  /// In en, this message translates to:
  /// **'With them: {value}'**
  String leftWith(String value);

  /// No description provided for @leftHidden.
  ///
  /// In en, this message translates to:
  /// **'What it would be with them is not shown: a hidden value could be worked out from it.'**
  String get leftHidden;

  /// No description provided for @errNoCondition.
  ///
  /// In en, this message translates to:
  /// **'This is no condition: it has to give true or false.'**
  String get errNoCondition;

  /// No description provided for @leftOut.
  ///
  /// In en, this message translates to:
  /// **'{count, plural, =1{1 cell left out of this calculation} other{{count} cells left out of this calculation}}'**
  String leftOut(int count);

  /// No description provided for @leftSome.
  ///
  /// In en, this message translates to:
  /// **'Something is left out'**
  String get leftSome;

  /// No description provided for @formMenu.
  ///
  /// In en, this message translates to:
  /// **'Form'**
  String get formMenu;

  /// No description provided for @formRow.
  ///
  /// In en, this message translates to:
  /// **'Row {row} of {count}'**
  String formRow(int row, int count);

  /// No description provided for @formNew.
  ///
  /// In en, this message translates to:
  /// **'New row'**
  String get formNew;

  /// No description provided for @formPrevious.
  ///
  /// In en, this message translates to:
  /// **'Previous row'**
  String get formPrevious;

  /// No description provided for @formNext.
  ///
  /// In en, this message translates to:
  /// **'Next row'**
  String get formNext;

  /// No description provided for @formKeep.
  ///
  /// In en, this message translates to:
  /// **'Save'**
  String get formKeep;

  /// No description provided for @formKeepNew.
  ///
  /// In en, this message translates to:
  /// **'Save and new row'**
  String get formKeepNew;

  /// No description provided for @formRequired.
  ///
  /// In en, this message translates to:
  /// **'required'**
  String get formRequired;

  /// No description provided for @formComputed.
  ///
  /// In en, this message translates to:
  /// **'computed by a formula'**
  String get formComputed;

  /// No description provided for @formMore.
  ///
  /// In en, this message translates to:
  /// **'More'**
  String get formMore;

  /// No description provided for @formCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy into a new row'**
  String get formCopy;

  /// No description provided for @formDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete the row'**
  String get formDelete;

  /// No description provided for @formDeleteText.
  ///
  /// In en, this message translates to:
  /// **'Row {row} will be deleted. Undo brings it back.'**
  String formDeleteText(int row);

  /// No description provided for @formDeleteIt.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get formDeleteIt;

  /// No description provided for @formLose.
  ///
  /// In en, this message translates to:
  /// **'Leave without saving?'**
  String get formLose;

  /// No description provided for @formLoseText.
  ///
  /// In en, this message translates to:
  /// **'What you typed into this row will be lost.'**
  String get formLoseText;

  /// No description provided for @formLoseIt.
  ///
  /// In en, this message translates to:
  /// **'Leave'**
  String get formLoseIt;

  /// No description provided for @formPick.
  ///
  /// In en, this message translates to:
  /// **'Choose a date'**
  String get formPick;

  /// No description provided for @formLeast.
  ///
  /// In en, this message translates to:
  /// **'at least {least}'**
  String formLeast(String least);

  /// No description provided for @formMost.
  ///
  /// In en, this message translates to:
  /// **'at most {most}'**
  String formMost(String most);

  /// No description provided for @formBetween.
  ///
  /// In en, this message translates to:
  /// **'from {least} to {most}'**
  String formBetween(String least, String most);

  /// No description provided for @formArrange.
  ///
  /// In en, this message translates to:
  /// **'Arrange the form…'**
  String get formArrange;

  /// No description provided for @formArrangeText.
  ///
  /// In en, this message translates to:
  /// **'Choose what is in the form, and put it in order. Everybody who uses this workbook sees it so.'**
  String get formArrangeText;

  /// No description provided for @formUp.
  ///
  /// In en, this message translates to:
  /// **'Move up'**
  String get formUp;

  /// No description provided for @formDown.
  ///
  /// In en, this message translates to:
  /// **'Move down'**
  String get formDown;

  /// No description provided for @formWords.
  ///
  /// In en, this message translates to:
  /// **'Words of “{name}”'**
  String formWords(String name);

  /// No description provided for @formLabel.
  ///
  /// In en, this message translates to:
  /// **'Shown instead of the column’s name'**
  String get formLabel;

  /// No description provided for @formHelp.
  ///
  /// In en, this message translates to:
  /// **'Help below the field'**
  String get formHelp;

  /// No description provided for @formHeading.
  ///
  /// In en, this message translates to:
  /// **'Heading above the field'**
  String get formHeading;

  /// No description provided for @formUsual.
  ///
  /// In en, this message translates to:
  /// **'As the columns stand'**
  String get formUsual;

  /// No description provided for @catFinance.
  ///
  /// In en, this message translates to:
  /// **'Finance'**
  String get catFinance;

  /// No description provided for @statesMenu.
  ///
  /// In en, this message translates to:
  /// **'Earlier states…'**
  String get statesMenu;

  /// No description provided for @statesTitle.
  ///
  /// In en, this message translates to:
  /// **'Earlier states'**
  String get statesTitle;

  /// No description provided for @statesText.
  ///
  /// In en, this message translates to:
  /// **'Before the file is written over it is put aside: at least once a day, and after each opening. One a day is kept for two weeks, and one a month for a year.'**
  String get statesText;

  /// No description provided for @statesNone.
  ///
  /// In en, this message translates to:
  /// **'There is no earlier state yet.'**
  String get statesNone;

  /// No description provided for @statesOn.
  ///
  /// In en, this message translates to:
  /// **'Keep earlier states'**
  String get statesOn;

  /// No description provided for @statesKeep.
  ///
  /// In en, this message translates to:
  /// **'Keep the present one by name…'**
  String get statesKeep;

  /// No description provided for @statesKeepName.
  ///
  /// In en, this message translates to:
  /// **'Name of the state'**
  String get statesKeepName;

  /// No description provided for @statesLook.
  ///
  /// In en, this message translates to:
  /// **'Look at it'**
  String get statesLook;

  /// No description provided for @statesDrop.
  ///
  /// In en, this message translates to:
  /// **'Delete'**
  String get statesDrop;

  /// No description provided for @statesDropTitle.
  ///
  /// In en, this message translates to:
  /// **'Delete this state?'**
  String get statesDropTitle;

  /// No description provided for @statesDropText.
  ///
  /// In en, this message translates to:
  /// **'It cannot be brought back.'**
  String get statesDropText;

  /// No description provided for @statesNotice.
  ///
  /// In en, this message translates to:
  /// **'This is an earlier state: {when}. It can only be looked at.'**
  String statesNotice(String when);

  /// No description provided for @statesBack.
  ///
  /// In en, this message translates to:
  /// **'Go back to this'**
  String get statesBack;

  /// No description provided for @statesNow.
  ///
  /// In en, this message translates to:
  /// **'Back to the present'**
  String get statesNow;

  /// No description provided for @statesBackTitle.
  ///
  /// In en, this message translates to:
  /// **'Go back to this state?'**
  String get statesBackTitle;

  /// No description provided for @statesBackText.
  ///
  /// In en, this message translates to:
  /// **'The file becomes what it was then. The present state is kept among the earlier ones.'**
  String get statesBackText;

  /// No description provided for @paperPdf.
  ///
  /// In en, this message translates to:
  /// **'Save as PDF…'**
  String get paperPdf;

  /// No description provided for @paperPrint.
  ///
  /// In en, this message translates to:
  /// **'Print…'**
  String get paperPrint;

  /// No description provided for @paperTitle.
  ///
  /// In en, this message translates to:
  /// **'The sheet on paper'**
  String get paperTitle;

  /// No description provided for @paperName.
  ///
  /// In en, this message translates to:
  /// **'Title'**
  String get paperName;

  /// No description provided for @paperSize.
  ///
  /// In en, this message translates to:
  /// **'Paper'**
  String get paperSize;

  /// No description provided for @paperLies.
  ///
  /// In en, this message translates to:
  /// **'Orientation'**
  String get paperLies;

  /// No description provided for @paperAuto.
  ///
  /// In en, this message translates to:
  /// **'as it fits better'**
  String get paperAuto;

  /// No description provided for @paperStands.
  ///
  /// In en, this message translates to:
  /// **'portrait'**
  String get paperStands;

  /// No description provided for @paperLying.
  ///
  /// In en, this message translates to:
  /// **'landscape'**
  String get paperLying;

  /// No description provided for @paperFit.
  ///
  /// In en, this message translates to:
  /// **'Fit all columns on one page'**
  String get paperFit;

  /// No description provided for @paperOnly.
  ///
  /// In en, this message translates to:
  /// **'Only the selected rows and columns'**
  String get paperOnly;

  /// No description provided for @paperPage.
  ///
  /// In en, this message translates to:
  /// **'{page} of {all}'**
  String paperPage(String page, String all);

  /// No description provided for @paperMore.
  ///
  /// In en, this message translates to:
  /// **'Only the first {count} rows are on paper.'**
  String paperMore(int count);

  /// No description provided for @paperNote.
  ///
  /// In en, this message translates to:
  /// **'Hidden values are shown as •••.'**
  String get paperNote;

  /// No description provided for @paperOpens.
  ///
  /// In en, this message translates to:
  /// **'The PDF opens in the system’s reader, and is printed from there.'**
  String get paperOpens;

  /// No description provided for @aiMenu.
  ///
  /// In en, this message translates to:
  /// **'Assistants…'**
  String get aiMenu;

  /// No description provided for @aiTitle.
  ///
  /// In en, this message translates to:
  /// **'Assistants'**
  String get aiTitle;

  /// No description provided for @aiText.
  ///
  /// In en, this message translates to:
  /// **'An assistant you already have, such as Claude, can read this workbook and answer questions about it. It can propose changes, which are made only if you accept them.'**
  String get aiText;

  /// No description provided for @aiAllow.
  ///
  /// In en, this message translates to:
  /// **'Let assistants read this workbook'**
  String get aiAllow;

  /// No description provided for @aiSent.
  ///
  /// In en, this message translates to:
  /// **'What an assistant asks for it gets, and may send to its provider: names of sheets and columns, rows, sums.'**
  String get aiSent;

  /// No description provided for @aiWithheld.
  ///
  /// In en, this message translates to:
  /// **'Kept from them: {columns} ({sheet})'**
  String aiWithheld(String columns, String sheet);

  /// No description provided for @aiKeepFrom.
  ///
  /// In en, this message translates to:
  /// **'Keep from assistants'**
  String get aiKeepFrom;

  /// No description provided for @aiHow.
  ///
  /// In en, this message translates to:
  /// **'How they get here, from this computer, while the program is open:'**
  String get aiHow;

  /// No description provided for @aiClaude.
  ///
  /// In en, this message translates to:
  /// **'Claude Code, in a terminal'**
  String get aiClaude;

  /// No description provided for @aiOthers.
  ///
  /// In en, this message translates to:
  /// **'Other assistants, in their MCP settings'**
  String get aiOthers;

  /// No description provided for @aiCopied.
  ///
  /// In en, this message translates to:
  /// **'Copied, with the key in it.'**
  String get aiCopied;

  /// No description provided for @aiRenew.
  ///
  /// In en, this message translates to:
  /// **'New key'**
  String get aiRenew;

  /// No description provided for @aiRenewed.
  ///
  /// In en, this message translates to:
  /// **'The old key does not work any more: assistants have to be set up again.'**
  String get aiRenewed;

  /// No description provided for @aiLog.
  ///
  /// In en, this message translates to:
  /// **'What they did'**
  String get aiLog;

  /// No description provided for @aiLogNone.
  ///
  /// In en, this message translates to:
  /// **'Nothing yet.'**
  String get aiLogNone;

  /// No description provided for @aiDidBooks.
  ///
  /// In en, this message translates to:
  /// **'looked which workbooks are open'**
  String get aiDidBooks;

  /// No description provided for @aiDidFunctions.
  ///
  /// In en, this message translates to:
  /// **'looked at the functions'**
  String get aiDidFunctions;

  /// No description provided for @aiDidDescribe.
  ///
  /// In en, this message translates to:
  /// **'looked at the names of sheets and columns'**
  String get aiDidDescribe;

  /// No description provided for @aiDidRows.
  ///
  /// In en, this message translates to:
  /// **'read {n, plural, =1{1 row} other{{n} rows}}'**
  String aiDidRows(int n);

  /// No description provided for @aiDidCompute.
  ///
  /// In en, this message translates to:
  /// **'computed {n, plural, =1{1 line} other{{n} lines}}'**
  String aiDidCompute(int n);

  /// No description provided for @aiDidExplain.
  ///
  /// In en, this message translates to:
  /// **'looked at a formula'**
  String get aiDidExplain;

  /// No description provided for @aiDidNot.
  ///
  /// In en, this message translates to:
  /// **'was given nothing'**
  String get aiDidNot;

  /// No description provided for @sumMake.
  ///
  /// In en, this message translates to:
  /// **'Summary and chart'**
  String get sumMake;

  /// No description provided for @sumName.
  ///
  /// In en, this message translates to:
  /// **'Summary of {name}'**
  String sumName(String name);

  /// No description provided for @sumOf.
  ///
  /// In en, this message translates to:
  /// **'From: {name}'**
  String sumOf(String name);

  /// No description provided for @sumBy.
  ///
  /// In en, this message translates to:
  /// **'Group by:'**
  String get sumBy;

  /// No description provided for @sumAcross.
  ///
  /// In en, this message translates to:
  /// **'Across:'**
  String get sumAcross;

  /// No description provided for @sumShow.
  ///
  /// In en, this message translates to:
  /// **'Show:'**
  String get sumShow;

  /// No description provided for @sumChart.
  ///
  /// In en, this message translates to:
  /// **'Chart:'**
  String get sumChart;

  /// No description provided for @sumAdd.
  ///
  /// In en, this message translates to:
  /// **'Add'**
  String get sumAdd;

  /// No description provided for @sumNone.
  ///
  /// In en, this message translates to:
  /// **'nothing'**
  String get sumNone;

  /// No description provided for @sumRemove.
  ///
  /// In en, this message translates to:
  /// **'Remove'**
  String get sumRemove;

  /// No description provided for @sumRows.
  ///
  /// In en, this message translates to:
  /// **'Number of rows'**
  String get sumRows;

  /// No description provided for @sumFormula.
  ///
  /// In en, this message translates to:
  /// **'A formula'**
  String get sumFormula;

  /// No description provided for @sumTotal.
  ///
  /// In en, this message translates to:
  /// **'Total'**
  String get sumTotal;

  /// No description provided for @sumFiltered.
  ///
  /// In en, this message translates to:
  /// **'Only the filtered rows'**
  String get sumFiltered;

  /// No description provided for @sumFilteredTip.
  ///
  /// In en, this message translates to:
  /// **'By the filter of the sheet as it was when this summary was made'**
  String get sumFilteredTip;

  /// No description provided for @sumGone.
  ///
  /// In en, this message translates to:
  /// **'The sheet this summary was made from was deleted. Undo brings it back.'**
  String get sumGone;

  /// No description provided for @sumMore.
  ///
  /// In en, this message translates to:
  /// **'The first {shown} of {count} lines are shown.'**
  String sumMore(int shown, int count);

  /// No description provided for @partYear.
  ///
  /// In en, this message translates to:
  /// **'by year'**
  String get partYear;

  /// No description provided for @partQuarter.
  ///
  /// In en, this message translates to:
  /// **'by quarter'**
  String get partQuarter;

  /// No description provided for @partMonth.
  ///
  /// In en, this message translates to:
  /// **'by month'**
  String get partMonth;

  /// No description provided for @partWeek.
  ///
  /// In en, this message translates to:
  /// **'by week'**
  String get partWeek;

  /// No description provided for @partDay.
  ///
  /// In en, this message translates to:
  /// **'by day'**
  String get partDay;

  /// No description provided for @chartBars.
  ///
  /// In en, this message translates to:
  /// **'Bars: for longer names'**
  String get chartBars;

  /// No description provided for @chartColumns.
  ///
  /// In en, this message translates to:
  /// **'Columns: side by side'**
  String get chartColumns;

  /// No description provided for @chartLines.
  ///
  /// In en, this message translates to:
  /// **'Line: how it went'**
  String get chartLines;

  /// No description provided for @chartShares.
  ///
  /// In en, this message translates to:
  /// **'Parts: how much of the whole'**
  String get chartShares;

  /// No description provided for @chartSave.
  ///
  /// In en, this message translates to:
  /// **'Save the chart as a picture…'**
  String get chartSave;

  /// No description provided for @chartOthers.
  ///
  /// In en, this message translates to:
  /// **'Others'**
  String get chartOthers;

  /// No description provided for @chartRest.
  ///
  /// In en, this message translates to:
  /// **'The last {n} groups are drawn together.'**
  String chartRest(int n);

  /// No description provided for @chartFirst.
  ///
  /// In en, this message translates to:
  /// **'The chart shows the first {n} of {all} groups.'**
  String chartFirst(int n, int all);

  /// No description provided for @chartSeries.
  ///
  /// In en, this message translates to:
  /// **'The chart shows the first {n} of {all} columns across.'**
  String chartSeries(int n, int all);

  /// No description provided for @chartUndated.
  ///
  /// In en, this message translates to:
  /// **'Groups without a date are not in the chart: {n}.'**
  String chartUndated(int n);

  /// No description provided for @chartNothing.
  ///
  /// In en, this message translates to:
  /// **'There is nothing to draw: a chart needs a number and at least one group.'**
  String get chartNothing;

  /// No description provided for @errTooManyGroups.
  ///
  /// In en, this message translates to:
  /// **'There would be too many groups (at most {limit}). Group by something that comes more than once.'**
  String errTooManyGroups(int limit);

  /// No description provided for @errTooManyAcross.
  ///
  /// In en, this message translates to:
  /// **'There would be too many columns across ({count}, at most {limit}). Put it among the groups instead.'**
  String errTooManyAcross(int count, int limit);

  /// No description provided for @errIsASummary.
  ///
  /// In en, this message translates to:
  /// **'This sheet is itself a summary.'**
  String get errIsASummary;

  /// No description provided for @errNoColumnsYet.
  ///
  /// In en, this message translates to:
  /// **'This sheet has no columns yet.'**
  String get errNoColumnsYet;

  /// No description provided for @diffMenu.
  ///
  /// In en, this message translates to:
  /// **'Compare with a file…'**
  String get diffMenu;

  /// No description provided for @diffLook.
  ///
  /// In en, this message translates to:
  /// **'What changed'**
  String get diffLook;

  /// No description provided for @diffTitle.
  ///
  /// In en, this message translates to:
  /// **'Differences from {then}'**
  String diffTitle(String then);

  /// No description provided for @diffNew.
  ///
  /// In en, this message translates to:
  /// **'new'**
  String get diffNew;

  /// No description provided for @diffGone.
  ///
  /// In en, this message translates to:
  /// **'gone'**
  String get diffGone;

  /// No description provided for @diffChanged.
  ///
  /// In en, this message translates to:
  /// **'changed'**
  String get diffChanged;

  /// No description provided for @diffSame.
  ///
  /// In en, this message translates to:
  /// **'same'**
  String get diffSame;

  /// No description provided for @diffColumn.
  ///
  /// In en, this message translates to:
  /// **'Column {name}'**
  String diffColumn(String name);

  /// No description provided for @diffNamed.
  ///
  /// In en, this message translates to:
  /// **'it was called {name}'**
  String diffNamed(String name);

  /// No description provided for @diffTyped.
  ///
  /// In en, this message translates to:
  /// **'typed values'**
  String get diffTyped;

  /// No description provided for @diffRow.
  ///
  /// In en, this message translates to:
  /// **'Row {n}'**
  String diffRow(int n);

  /// No description provided for @diffBack.
  ///
  /// In en, this message translates to:
  /// **'Take back'**
  String get diffBack;

  /// No description provided for @diffBring.
  ///
  /// In en, this message translates to:
  /// **'Bring back'**
  String get diffBring;

  /// No description provided for @diffRemove.
  ///
  /// In en, this message translates to:
  /// **'Remove'**
  String get diffRemove;

  /// No description provided for @diffComputed.
  ///
  /// In en, this message translates to:
  /// **'computed'**
  String get diffComputed;

  /// No description provided for @diffComputedTip.
  ///
  /// In en, this message translates to:
  /// **'It changed with what it is computed from: that can be taken back.'**
  String get diffComputedTip;

  /// No description provided for @diffSheetNew.
  ///
  /// In en, this message translates to:
  /// **'This sheet was not there.'**
  String get diffSheetNew;

  /// No description provided for @diffSheetGone.
  ///
  /// In en, this message translates to:
  /// **'This sheet is only in {then}.'**
  String diffSheetGone(String then);

  /// No description provided for @diffSummary.
  ///
  /// In en, this message translates to:
  /// **'The summary shows something else than it did.'**
  String get diffSummary;

  /// No description provided for @diffCount.
  ///
  /// In en, this message translates to:
  /// **'{fresh} new, {gone} gone, {changed} changed rows; {same} are the same.'**
  String diffCount(int fresh, int gone, int changed, int same);

  /// No description provided for @diffBy.
  ///
  /// In en, this message translates to:
  /// **'Rows are matched by the column {name}.'**
  String diffBy(String name);

  /// No description provided for @diffWhole.
  ///
  /// In en, this message translates to:
  /// **'No column tells the rows apart, so only those that are wholly alike are matched.'**
  String get diffWhole;

  /// No description provided for @diffNote.
  ///
  /// In en, this message translates to:
  /// **'Undo reverses what is taken back. Formatting and the order of rows are not compared.'**
  String get diffNote;

  /// No description provided for @errCannotComeBack.
  ///
  /// In en, this message translates to:
  /// **'This is not in the workbook any more, so it cannot come back.'**
  String get errCannotComeBack;

  /// No description provided for @pagesMenu.
  ///
  /// In en, this message translates to:
  /// **'Labels and letters from rows'**
  String get pagesMenu;

  /// No description provided for @pageNew.
  ///
  /// In en, this message translates to:
  /// **'New page'**
  String get pageNew;

  /// No description provided for @pageNewMenu.
  ///
  /// In en, this message translates to:
  /// **'New label or letter…'**
  String get pageNewMenu;

  /// No description provided for @pageName.
  ///
  /// In en, this message translates to:
  /// **'Name'**
  String get pageName;

  /// No description provided for @pageSize.
  ///
  /// In en, this message translates to:
  /// **'Size'**
  String get pageSize;

  /// No description provided for @pageWhole.
  ///
  /// In en, this message translates to:
  /// **'A whole page for each row'**
  String get pageWhole;

  /// No description provided for @pageLabels.
  ///
  /// In en, this message translates to:
  /// **'{n} labels on a sheet ({mm} mm)'**
  String pageLabels(int n, String mm);

  /// No description provided for @pageOwn.
  ///
  /// In en, this message translates to:
  /// **'A size of your own'**
  String get pageOwn;

  /// No description provided for @pageAcross.
  ///
  /// In en, this message translates to:
  /// **'Side by side'**
  String get pageAcross;

  /// No description provided for @pageDown.
  ///
  /// In en, this message translates to:
  /// **'One below another'**
  String get pageDown;

  /// No description provided for @pageMarginX.
  ///
  /// In en, this message translates to:
  /// **'Margin at the sides, mm'**
  String get pageMarginX;

  /// No description provided for @pageMarginY.
  ///
  /// In en, this message translates to:
  /// **'Margin at the top, mm'**
  String get pageMarginY;

  /// No description provided for @pageGapX.
  ///
  /// In en, this message translates to:
  /// **'Gap at the sides, mm'**
  String get pageGapX;

  /// No description provided for @pageGapY.
  ///
  /// In en, this message translates to:
  /// **'Gap below, mm'**
  String get pageGapY;

  /// No description provided for @pagePad.
  ///
  /// In en, this message translates to:
  /// **'Within a label, mm'**
  String get pagePad;

  /// No description provided for @pageColumn.
  ///
  /// In en, this message translates to:
  /// **'Column'**
  String get pageColumn;

  /// No description provided for @pageToday.
  ///
  /// In en, this message translates to:
  /// **'today'**
  String get pageToday;

  /// No description provided for @pageHint.
  ///
  /// In en, this message translates to:
  /// **'Text; names of columns stand in braces'**
  String get pageHint;

  /// No description provided for @pageText.
  ///
  /// In en, this message translates to:
  /// **'Text'**
  String get pageText;

  /// No description provided for @pageLine.
  ///
  /// In en, this message translates to:
  /// **'A line'**
  String get pageLine;

  /// No description provided for @pageSpace.
  ///
  /// In en, this message translates to:
  /// **'An empty line'**
  String get pageSpace;

  /// No description provided for @pageUp.
  ///
  /// In en, this message translates to:
  /// **'Up'**
  String get pageUp;

  /// No description provided for @pageAll.
  ///
  /// In en, this message translates to:
  /// **'From every row that is seen, not only the selected ones'**
  String get pageAll;

  /// No description provided for @pageRows.
  ///
  /// In en, this message translates to:
  /// **'Rows: {n}. Each begins on a page of its own.'**
  String pageRows(int n);

  /// No description provided for @pageSheets.
  ///
  /// In en, this message translates to:
  /// **'Labels: {n}, sheets of paper: {sheets}.'**
  String pageSheets(int n, int sheets);

  /// No description provided for @pageCut.
  ///
  /// In en, this message translates to:
  /// **'Labels that do not hold everything: {n}. Use smaller letters or fewer lines.'**
  String pageCut(int n);

  /// No description provided for @pageDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete the page'**
  String get pageDelete;

  /// No description provided for @errOpenBrace.
  ///
  /// In en, this message translates to:
  /// **'A brace is not closed: write it as {example}.'**
  String errOpenBrace(String example);

  /// No description provided for @errPageSize.
  ///
  /// In en, this message translates to:
  /// **'Labels of that size do not fit on the paper.'**
  String get errPageSize;

  /// No description provided for @errPageLong.
  ///
  /// In en, this message translates to:
  /// **'This is too much for a page.'**
  String get errPageLong;

  /// No description provided for @catLookup.
  ///
  /// In en, this message translates to:
  /// **'Other sheets and rows'**
  String get catLookup;

  /// No description provided for @errNotThere.
  ///
  /// In en, this message translates to:
  /// **'“{value}” is not in the column “{name}” of {sheet}.'**
  String errNotThere(String value, String sheet, String name);

  /// No description provided for @errNeedsWhole.
  ///
  /// In en, this message translates to:
  /// **'A whole column is needed here, such as {example}.'**
  String errNeedsWhole(String example);

  /// No description provided for @errOtherSheet.
  ///
  /// In en, this message translates to:
  /// **'These have to be columns of the same sheet.'**
  String get errOtherSheet;

  /// No description provided for @ruleFrom.
  ///
  /// In en, this message translates to:
  /// **'Only what is in this column'**
  String get ruleFrom;

  /// No description provided for @ruleFromNone.
  ///
  /// In en, this message translates to:
  /// **'Anything'**
  String get ruleFromNone;

  /// No description provided for @ruleFromHint.
  ///
  /// In en, this message translates to:
  /// **'Where a value gets another name there, it gets it here too.'**
  String get ruleFromHint;

  /// No description provided for @bringOver.
  ///
  /// In en, this message translates to:
  /// **'Bring over another column…'**
  String get bringOver;

  /// No description provided for @bringOverOf.
  ///
  /// In en, this message translates to:
  /// **'What to bring over from {sheet}?'**
  String bringOverOf(String sheet);

  /// No description provided for @choicesShow.
  ///
  /// In en, this message translates to:
  /// **'What can be chosen'**
  String get choicesShow;

  /// No description provided for @addCalculation.
  ///
  /// In en, this message translates to:
  /// **'New calculation sheet'**
  String get addCalculation;

  /// No description provided for @calculationName.
  ///
  /// In en, this message translates to:
  /// **'Calculation {n}'**
  String calculationName(int n);

  /// No description provided for @mergeCells.
  ///
  /// In en, this message translates to:
  /// **'Merge cells'**
  String get mergeCells;

  /// No description provided for @unmergeCells.
  ///
  /// In en, this message translates to:
  /// **'Unmerge cells'**
  String get unmergeCells;

  /// No description provided for @mergeLoses.
  ///
  /// In en, this message translates to:
  /// **'Only the first cell keeps its value'**
  String get mergeLoses;

  /// No description provided for @mergeLosesText.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 more of the cells to be merged holds something. It will be emptied. Undo brings it back.} other{{n} more of the cells to be merged hold something. They will be emptied. Undo brings them back.}}'**
  String mergeLosesText(int n);

  /// No description provided for @mergeAnyway.
  ///
  /// In en, this message translates to:
  /// **'Merge'**
  String get mergeAnyway;

  /// No description provided for @borderAround.
  ///
  /// In en, this message translates to:
  /// **'Around'**
  String get borderAround;

  /// No description provided for @borderAroundThick.
  ///
  /// In en, this message translates to:
  /// **'Around, thick'**
  String get borderAroundThick;

  /// No description provided for @errNoCellsHere.
  ///
  /// In en, this message translates to:
  /// **'Here formulas use the names of columns, such as {example}. Cell names (B3) are for calculation sheets.'**
  String errNoCellsHere(String example);

  /// No description provided for @errNoCell.
  ///
  /// In en, this message translates to:
  /// **'The formula names a cell that is no longer there.'**
  String get errNoCell;

  /// No description provided for @errIsFree.
  ///
  /// In en, this message translates to:
  /// **'This cannot be used on a calculation sheet, only on data sheets.'**
  String get errIsFree;

  /// No description provided for @errOnlyFree.
  ///
  /// In en, this message translates to:
  /// **'This can only be used on a calculation sheet.'**
  String get errOnlyFree;

  /// No description provided for @srcAdd.
  ///
  /// In en, this message translates to:
  /// **'Data source…'**
  String get srcAdd;

  /// No description provided for @srcTitle.
  ///
  /// In en, this message translates to:
  /// **'Data from elsewhere'**
  String get srcTitle;

  /// No description provided for @srcText.
  ///
  /// In en, this message translates to:
  /// **'A table of another workbook or a database is shown on a sheet of its own. It is only read, and nothing is written to the source, unless you open a table to work on it.'**
  String get srcText;

  /// No description provided for @srcBook.
  ///
  /// In en, this message translates to:
  /// **'Another workbook'**
  String get srcBook;

  /// No description provided for @srcHost.
  ///
  /// In en, this message translates to:
  /// **'Server'**
  String get srcHost;

  /// No description provided for @srcPort.
  ///
  /// In en, this message translates to:
  /// **'Port'**
  String get srcPort;

  /// No description provided for @srcDatabase.
  ///
  /// In en, this message translates to:
  /// **'Database'**
  String get srcDatabase;

  /// No description provided for @srcUser.
  ///
  /// In en, this message translates to:
  /// **'User'**
  String get srcUser;

  /// No description provided for @srcKeep.
  ///
  /// In en, this message translates to:
  /// **'Keep the password in the system’s keychain'**
  String get srcKeep;

  /// No description provided for @srcVerify.
  ///
  /// In en, this message translates to:
  /// **'Encrypted, and the server is checked'**
  String get srcVerify;

  /// No description provided for @srcUnverified.
  ///
  /// In en, this message translates to:
  /// **'Encrypted, without checking the server'**
  String get srcUnverified;

  /// No description provided for @srcOff.
  ///
  /// In en, this message translates to:
  /// **'Not encrypted'**
  String get srcOff;

  /// No description provided for @srcWeak.
  ///
  /// In en, this message translates to:
  /// **'Somebody else could pose as the server. Only for a network you trust.'**
  String get srcWeak;

  /// No description provided for @srcPlain.
  ///
  /// In en, this message translates to:
  /// **'The password and the data cross the network readable.'**
  String get srcPlain;

  /// No description provided for @srcChooseFile.
  ///
  /// In en, this message translates to:
  /// **'Choose a file…'**
  String get srcChooseFile;

  /// No description provided for @srcConnect.
  ///
  /// In en, this message translates to:
  /// **'Connect'**
  String get srcConnect;

  /// No description provided for @srcWhich.
  ///
  /// In en, this message translates to:
  /// **'Which table?'**
  String get srcWhich;

  /// No description provided for @srcWhichSheet.
  ///
  /// In en, this message translates to:
  /// **'Which sheet?'**
  String get srcWhichSheet;

  /// No description provided for @srcNothing.
  ///
  /// In en, this message translates to:
  /// **'There is nothing here that can be shown.'**
  String get srcNothing;

  /// No description provided for @srcSearch.
  ///
  /// In en, this message translates to:
  /// **'Search the names'**
  String get srcSearch;

  /// No description provided for @srcEvery.
  ///
  /// In en, this message translates to:
  /// **'Read again'**
  String get srcEvery;

  /// No description provided for @srcNever.
  ///
  /// In en, this message translates to:
  /// **'only when asked'**
  String get srcNever;

  /// No description provided for @srcMinutes.
  ///
  /// In en, this message translates to:
  /// **'every {n} minutes'**
  String srcMinutes(int n);

  /// No description provided for @srcHour.
  ///
  /// In en, this message translates to:
  /// **'every hour'**
  String get srcHour;

  /// No description provided for @srcDay.
  ///
  /// In en, this message translates to:
  /// **'every day'**
  String get srcDay;

  /// No description provided for @srcShow.
  ///
  /// In en, this message translates to:
  /// **'Show it'**
  String get srcShow;

  /// No description provided for @srcRows.
  ///
  /// In en, this message translates to:
  /// **'{n} rows came.'**
  String srcRows(int n);

  /// No description provided for @srcLeftOut.
  ///
  /// In en, this message translates to:
  /// **'Left out, as it cannot be shown: {names}.'**
  String srcLeftOut(String names);

  /// No description provided for @srcUnfit.
  ///
  /// In en, this message translates to:
  /// **'{n} values did not fit their column, and are empty here.'**
  String srcUnfit(int n);

  /// No description provided for @srcFrom.
  ///
  /// In en, this message translates to:
  /// **'From {place} · as of {when} · only read here'**
  String srcFrom(String place, String when);

  /// No description provided for @srcRefresh.
  ///
  /// In en, this message translates to:
  /// **'Refresh'**
  String get srcRefresh;

  /// No description provided for @srcReading.
  ///
  /// In en, this message translates to:
  /// **'Reading…'**
  String get srcReading;

  /// No description provided for @srcMore.
  ///
  /// In en, this message translates to:
  /// **'Settings of the source'**
  String get srcMore;

  /// No description provided for @srcMove.
  ///
  /// In en, this message translates to:
  /// **'The file is elsewhere…'**
  String get srcMove;

  /// No description provided for @srcUnlink.
  ///
  /// In en, this message translates to:
  /// **'Cut it from the source'**
  String get srcUnlink;

  /// No description provided for @srcSame.
  ///
  /// In en, this message translates to:
  /// **'Nothing has changed.'**
  String get srcSame;

  /// No description provided for @srcRenewed.
  ///
  /// In en, this message translates to:
  /// **'New: {a}, changed: {b}, gone: {c}.'**
  String srcRenewed(int a, int b, int c);

  /// No description provided for @srcNotAgreed.
  ///
  /// In en, this message translates to:
  /// **'Nobody has connected there from this computer yet. Allow it only if you know the source.'**
  String get srcNotAgreed;

  /// No description provided for @srcAllow.
  ///
  /// In en, this message translates to:
  /// **'Allow connecting'**
  String get srcAllow;

  /// No description provided for @srcStale.
  ///
  /// In en, this message translates to:
  /// **'It could not be refreshed: {why}'**
  String srcStale(String why);

  /// No description provided for @srcPassword.
  ///
  /// In en, this message translates to:
  /// **'Password for {place}'**
  String srcPassword(String place);

  /// No description provided for @errFromSource.
  ///
  /// In en, this message translates to:
  /// **'This comes from a data source and cannot be changed here. You can add columns of your own beside it.'**
  String get errFromSource;

  /// No description provided for @errUnreachable.
  ///
  /// In en, this message translates to:
  /// **'The source cannot be reached now. The last copy is still here.'**
  String get errUnreachable;

  /// No description provided for @errNoFile.
  ///
  /// In en, this message translates to:
  /// **'The file is not where it was. The last copy is still here.'**
  String get errNoFile;

  /// No description provided for @errLoginRefused.
  ///
  /// In en, this message translates to:
  /// **'The server did not accept the user or the password.'**
  String get errLoginRefused;

  /// No description provided for @errNeedsPassword.
  ///
  /// In en, this message translates to:
  /// **'It needs a password.'**
  String get errNeedsPassword;

  /// No description provided for @errNoDatabase.
  ///
  /// In en, this message translates to:
  /// **'The server has no database of this name.'**
  String get errNoDatabase;

  /// No description provided for @errNoTable.
  ///
  /// In en, this message translates to:
  /// **'The table or sheet is no longer in the source.'**
  String get errNoTable;

  /// No description provided for @errNoRight.
  ///
  /// In en, this message translates to:
  /// **'This user has no right to read it.'**
  String get errNoRight;

  /// No description provided for @errNotSecure.
  ///
  /// In en, this message translates to:
  /// **'No secure connection could be made: the server does not encrypt, or does not prove who it is.'**
  String get errNotSecure;

  /// No description provided for @errDatabaseSaid.
  ///
  /// In en, this message translates to:
  /// **'The database reported an error: {said}'**
  String errDatabaseSaid(String said);

  /// No description provided for @errNoKeychain.
  ///
  /// In en, this message translates to:
  /// **'The password could not be put into the keychain. It is remembered until the program ends.'**
  String get errNoKeychain;

  /// No description provided for @errSourceRows.
  ///
  /// In en, this message translates to:
  /// **'At most {n} rows can be read. Ask whoever looks after the database for a narrower view.'**
  String errSourceRows(int n);

  /// No description provided for @srcWork.
  ///
  /// In en, this message translates to:
  /// **'Work on this table: what I write here goes into the database too'**
  String get srcWork;

  /// No description provided for @srcWorkText.
  ///
  /// In en, this message translates to:
  /// **'Only the cells you change are written, and only if nobody else has changed them meanwhile. Rows cannot be added or deleted here.'**
  String get srcWorkText;

  /// No description provided for @srcWorkFrom.
  ///
  /// In en, this message translates to:
  /// **'Database: {place} · as of {when} · what you write goes there too'**
  String srcWorkFrom(String place, String when);

  /// No description provided for @srcWaits.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 cell waits to be sent} other{{n} cells wait to be sent}}'**
  String srcWaits(int n);

  /// No description provided for @srcReview.
  ///
  /// In en, this message translates to:
  /// **'To review: {n}'**
  String srcReview(int n);

  /// No description provided for @srcReviewTitle.
  ///
  /// In en, this message translates to:
  /// **'Changes to review'**
  String get srcReviewTitle;

  /// No description provided for @srcReviewText.
  ///
  /// In en, this message translates to:
  /// **'These changes of yours did not get into the database. The cells show what the database has now.'**
  String get srcReviewText;

  /// No description provided for @srcMine.
  ///
  /// In en, this message translates to:
  /// **'Yours'**
  String get srcMine;

  /// No description provided for @srcTheirs.
  ///
  /// In en, this message translates to:
  /// **'There now'**
  String get srcTheirs;

  /// No description provided for @srcOverwrite.
  ///
  /// In en, this message translates to:
  /// **'Overwrite with mine'**
  String get srcOverwrite;

  /// No description provided for @srcTryAgain.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get srcTryAgain;

  /// No description provided for @srcLetGo.
  ///
  /// In en, this message translates to:
  /// **'Keep what is there'**
  String get srcLetGo;

  /// No description provided for @srcLetGoAll.
  ///
  /// In en, this message translates to:
  /// **'Keep what is there for all'**
  String get srcLetGoAll;

  /// No description provided for @srcFirst.
  ///
  /// In en, this message translates to:
  /// **'Somebody else changed it meanwhile.'**
  String get srcFirst;

  /// No description provided for @srcRowGone.
  ///
  /// In en, this message translates to:
  /// **'The row was deleted meanwhile.'**
  String get srcRowGone;

  /// No description provided for @srcRefused.
  ///
  /// In en, this message translates to:
  /// **'The database did not take it: {why}'**
  String srcRefused(String why);

  /// No description provided for @srcEmpty.
  ///
  /// In en, this message translates to:
  /// **'(empty)'**
  String get srcEmpty;

  /// No description provided for @errItsRows.
  ///
  /// In en, this message translates to:
  /// **'This is a table of a database: rows cannot be added or deleted here.'**
  String get errItsRows;

  /// No description provided for @errItsKey.
  ///
  /// In en, this message translates to:
  /// **'The database does not let this column be changed: it identifies the row, or is computed there.'**
  String get errItsKey;

  /// No description provided for @errNoKey.
  ///
  /// In en, this message translates to:
  /// **'This table has no key, so it can only be opened for reading.'**
  String get errNoKey;

  /// No description provided for @aiPanel.
  ///
  /// In en, this message translates to:
  /// **'Assistant'**
  String get aiPanel;

  /// No description provided for @aiWaits.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 proposed change waits} other{{n} proposed changes wait}} for you. Nothing changes until you accept.'**
  String aiWaits(int n);

  /// No description provided for @aiReview.
  ///
  /// In en, this message translates to:
  /// **'Review'**
  String get aiReview;

  /// No description provided for @aiReviewCount.
  ///
  /// In en, this message translates to:
  /// **'Review {n, plural, =1{1 change} other{{n} changes}}'**
  String aiReviewCount(int n);

  /// No description provided for @aiMade.
  ///
  /// In en, this message translates to:
  /// **'Filled in by {who}: looked over'**
  String aiMade(String who);

  /// No description provided for @aiDidPropose.
  ///
  /// In en, this message translates to:
  /// **'proposed {n, plural, =1{1 change} other{{n} changes}}'**
  String aiDidPropose(int n);

  /// No description provided for @aiDidStatus.
  ///
  /// In en, this message translates to:
  /// **'looked what became of its proposals'**
  String get aiDidStatus;

  /// No description provided for @aiSetUpText.
  ///
  /// In en, this message translates to:
  /// **'The assistant answers questions about the workbook, writes and explains formulas, tidies and fills in values. It is off until you choose who answers: a provider, with a key of your own, or a model on this computer.'**
  String get aiSetUpText;

  /// No description provided for @aiSetUp.
  ///
  /// In en, this message translates to:
  /// **'Set up…'**
  String get aiSetUp;

  /// No description provided for @aiLetHere.
  ///
  /// In en, this message translates to:
  /// **'The model runs on this computer, and nothing leaves it. It can read the workbook, and changes it only if you accept what it proposes.'**
  String get aiLetHere;

  /// No description provided for @aiLetThere.
  ///
  /// In en, this message translates to:
  /// **'What you ask, and what it reads for the answer, goes to the provider ({who}): names of sheets and columns, rows, sums, formulas. Columns marked “Keep from assistants” never do. All it reads is logged (File, Assistants). It changes something only if you accept what it proposes.'**
  String aiLetThere(String who);

  /// No description provided for @aiLet.
  ///
  /// In en, this message translates to:
  /// **'Let it read this workbook'**
  String get aiLet;

  /// No description provided for @aiLetNot.
  ///
  /// In en, this message translates to:
  /// **'Do not let it read this workbook any more'**
  String get aiLetNot;

  /// No description provided for @aiCan.
  ///
  /// In en, this message translates to:
  /// **'Ask, or begin with one of these:'**
  String get aiCan;

  /// No description provided for @aiDoAsk.
  ///
  /// In en, this message translates to:
  /// **'Ask about the data'**
  String get aiDoAsk;

  /// No description provided for @aiSayAsk.
  ///
  /// In en, this message translates to:
  /// **'How much is '**
  String get aiSayAsk;

  /// No description provided for @aiDoFormula.
  ///
  /// In en, this message translates to:
  /// **'Write a formula'**
  String get aiDoFormula;

  /// No description provided for @aiSayFormula.
  ///
  /// In en, this message translates to:
  /// **'Write a formula that computes '**
  String get aiSayFormula;

  /// No description provided for @aiDoExplain.
  ///
  /// In en, this message translates to:
  /// **'Explain a formula'**
  String get aiDoExplain;

  /// No description provided for @aiSayExplain.
  ///
  /// In en, this message translates to:
  /// **'Explain the formula of this column.'**
  String get aiSayExplain;

  /// No description provided for @aiDoTidy.
  ///
  /// In en, this message translates to:
  /// **'Tidy a column'**
  String get aiDoTidy;

  /// No description provided for @aiSayTidy.
  ///
  /// In en, this message translates to:
  /// **'Make the spelling in this column consistent.'**
  String get aiSayTidy;

  /// No description provided for @aiDoFill.
  ///
  /// In en, this message translates to:
  /// **'Fill in empty cells'**
  String get aiDoFill;

  /// No description provided for @aiSayFill.
  ///
  /// In en, this message translates to:
  /// **'Fill in the empty cells of this column from the other columns.'**
  String get aiSayFill;

  /// No description provided for @aiDoBuild.
  ///
  /// In en, this message translates to:
  /// **'Build a sheet'**
  String get aiDoBuild;

  /// No description provided for @aiSayBuild.
  ///
  /// In en, this message translates to:
  /// **'Make a sheet for '**
  String get aiSayBuild;

  /// No description provided for @aiAsk.
  ///
  /// In en, this message translates to:
  /// **'Ask or tell it'**
  String get aiAsk;

  /// No description provided for @aiSend.
  ///
  /// In en, this message translates to:
  /// **'Send'**
  String get aiSend;

  /// No description provided for @aiStop.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get aiStop;

  /// No description provided for @aiAnew.
  ///
  /// In en, this message translates to:
  /// **'Begin anew'**
  String get aiAnew;

  /// No description provided for @aiSettings.
  ///
  /// In en, this message translates to:
  /// **'Who answers'**
  String get aiSettings;

  /// No description provided for @aiHere.
  ///
  /// In en, this message translates to:
  /// **'on this computer'**
  String get aiHere;

  /// No description provided for @aiUsed.
  ///
  /// In en, this message translates to:
  /// **'{used} tokens this month'**
  String aiUsed(int used);

  /// No description provided for @aiUsedOf.
  ///
  /// In en, this message translates to:
  /// **'{used} of {limit} tokens this month'**
  String aiUsedOf(int used, int limit);

  /// No description provided for @aiWhoClaude.
  ///
  /// In en, this message translates to:
  /// **'From Anthropic, with an API key of your own'**
  String get aiWhoClaude;

  /// No description provided for @aiWhoOpenai.
  ///
  /// In en, this message translates to:
  /// **'With an API key of your own'**
  String get aiWhoOpenai;

  /// No description provided for @aiWhoHere.
  ///
  /// In en, this message translates to:
  /// **'A model on this computer'**
  String get aiWhoHere;

  /// No description provided for @aiWhoHereText.
  ///
  /// In en, this message translates to:
  /// **'Ollama, LM Studio or the like. Nothing leaves the computer.'**
  String get aiWhoHereText;

  /// No description provided for @aiWhoOther.
  ///
  /// In en, this message translates to:
  /// **'Another provider'**
  String get aiWhoOther;

  /// No description provided for @aiWhoOtherText.
  ///
  /// In en, this message translates to:
  /// **'One that understands the interface of OpenAI, your company’s own server too.'**
  String get aiWhoOtherText;

  /// No description provided for @aiAddress.
  ///
  /// In en, this message translates to:
  /// **'Address'**
  String get aiAddress;

  /// No description provided for @aiKey.
  ///
  /// In en, this message translates to:
  /// **'API key'**
  String get aiKey;

  /// No description provided for @aiKeyHad.
  ///
  /// In en, this message translates to:
  /// **'There is a key already. Leave it empty to keep that.'**
  String get aiKeyHad;

  /// No description provided for @aiKeyKeep.
  ///
  /// In en, this message translates to:
  /// **'Keep it in the system’s keychain'**
  String get aiKeyKeep;

  /// No description provided for @aiModel.
  ///
  /// In en, this message translates to:
  /// **'Model'**
  String get aiModel;

  /// No description provided for @aiModels.
  ///
  /// In en, this message translates to:
  /// **'Look up models'**
  String get aiModels;

  /// No description provided for @aiModelsPick.
  ///
  /// In en, this message translates to:
  /// **'Choose'**
  String get aiModelsPick;

  /// No description provided for @aiLimit.
  ///
  /// In en, this message translates to:
  /// **'Monthly limit in tokens'**
  String get aiLimit;

  /// No description provided for @aiLimitText.
  ///
  /// In en, this message translates to:
  /// **'Once used up, it does not ask until next month. Empty: no limit. A token is about a short word; the provider sets its price.'**
  String get aiLimitText;

  /// No description provided for @aiOff.
  ///
  /// In en, this message translates to:
  /// **'Turn off'**
  String get aiOff;

  /// No description provided for @propTitle.
  ///
  /// In en, this message translates to:
  /// **'Proposed changes'**
  String get propTitle;

  /// No description provided for @propText.
  ///
  /// In en, this message translates to:
  /// **'Only what you accept is done, and one Undo takes all of it back.'**
  String get propText;

  /// No description provided for @propStaleLeft.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{1 cell has} other{{n} cells have}} changed meanwhile and were left alone.'**
  String propStaleLeft(int n);

  /// No description provided for @propStale.
  ///
  /// In en, this message translates to:
  /// **'It has changed or gone meanwhile.'**
  String get propStale;

  /// No description provided for @propAll.
  ///
  /// In en, this message translates to:
  /// **'Accept all'**
  String get propAll;

  /// No description provided for @propSome.
  ///
  /// In en, this message translates to:
  /// **'Accept {n}'**
  String propSome(int n);

  /// No description provided for @propDecline.
  ///
  /// In en, this message translates to:
  /// **'Decline all'**
  String get propDecline;

  /// No description provided for @propLater.
  ///
  /// In en, this message translates to:
  /// **'Later'**
  String get propLater;

  /// No description provided for @propSheet.
  ///
  /// In en, this message translates to:
  /// **'New sheet'**
  String get propSheet;

  /// No description provided for @propColumn.
  ///
  /// In en, this message translates to:
  /// **'New column ({kind})'**
  String propColumn(String kind);

  /// No description provided for @propRename.
  ///
  /// In en, this message translates to:
  /// **'Rename column'**
  String get propRename;

  /// No description provided for @propRules.
  ///
  /// In en, this message translates to:
  /// **'{column}: rules'**
  String propRules(String column);

  /// No description provided for @propFormula.
  ///
  /// In en, this message translates to:
  /// **'{column}: formula'**
  String propFormula(String column);

  /// No description provided for @propBelow.
  ///
  /// In en, this message translates to:
  /// **'{column}: below the column'**
  String propBelow(String column);

  /// No description provided for @propCell.
  ///
  /// In en, this message translates to:
  /// **'{column}, row {row}'**
  String propCell(String column, int row);

  /// No description provided for @propRow.
  ///
  /// In en, this message translates to:
  /// **'New row'**
  String get propRow;

  /// No description provided for @propGone.
  ///
  /// In en, this message translates to:
  /// **'Delete row {row}'**
  String propGone(int row);

  /// No description provided for @propRequired.
  ///
  /// In en, this message translates to:
  /// **'required'**
  String get propRequired;

  /// No description provided for @propGives.
  ///
  /// In en, this message translates to:
  /// **'In the first rows: {values}'**
  String propGives(String values);

  /// No description provided for @propEmpty.
  ///
  /// In en, this message translates to:
  /// **'(empty)'**
  String get propEmpty;

  /// No description provided for @errAiKey.
  ///
  /// In en, this message translates to:
  /// **'The provider did not accept the key. {why}'**
  String errAiKey(String why);

  /// No description provided for @errAiPaid.
  ///
  /// In en, this message translates to:
  /// **'There is something to settle about payment at the provider.'**
  String get errAiPaid;

  /// No description provided for @errAiNoModel.
  ///
  /// In en, this message translates to:
  /// **'The provider has no such model or address. {why}'**
  String errAiNoModel(String why);

  /// No description provided for @errAiBusy.
  ///
  /// In en, this message translates to:
  /// **'The provider is busy, or your allowance there is used up. Try again later. {why}'**
  String errAiBusy(String why);

  /// No description provided for @errAiLimit.
  ///
  /// In en, this message translates to:
  /// **'The month’s limit is used up. It can be raised in the settings.'**
  String get errAiLimit;

  /// No description provided for @errAiUnreachable.
  ///
  /// In en, this message translates to:
  /// **'It cannot be reached. {why}'**
  String errAiUnreachable(String why);

  /// No description provided for @errAiRefused.
  ///
  /// In en, this message translates to:
  /// **'The model declined this. Try putting it another way.'**
  String get errAiRefused;

  /// No description provided for @errAiCut.
  ///
  /// In en, this message translates to:
  /// **'The answer would have been too long. Ask for smaller parts.'**
  String get errAiCut;

  /// No description provided for @errAiTurns.
  ///
  /// In en, this message translates to:
  /// **'It went on for too long and was stopped. Ask for smaller parts.'**
  String get errAiTurns;

  /// No description provided for @errAiStopped.
  ///
  /// In en, this message translates to:
  /// **'Stopped.'**
  String get errAiStopped;

  /// No description provided for @errAiAddress.
  ///
  /// In en, this message translates to:
  /// **'The address has to begin with https://, or be a program on this computer.'**
  String get errAiAddress;

  /// No description provided for @errAiNobody.
  ///
  /// In en, this message translates to:
  /// **'Nobody is chosen to answer.'**
  String get errAiNobody;

  /// No description provided for @errAiNotLet.
  ///
  /// In en, this message translates to:
  /// **'The assistant is not let to this workbook.'**
  String get errAiNotLet;

  /// No description provided for @errAiAnswering.
  ///
  /// In en, this message translates to:
  /// **'It is still answering the last one.'**
  String get errAiAnswering;

  /// No description provided for @errAiFailed.
  ///
  /// In en, this message translates to:
  /// **'The provider reported an error. {why}'**
  String errAiFailed(String why);

  /// No description provided for @errNeedsAnother.
  ///
  /// In en, this message translates to:
  /// **'It builds on one that is not accepted.'**
  String get errNeedsAnother;

  /// No description provided for @share.
  ///
  /// In en, this message translates to:
  /// **'Share'**
  String get share;

  /// No description provided for @shareMenu.
  ///
  /// In en, this message translates to:
  /// **'Share…'**
  String get shareMenu;

  /// No description provided for @peopleMenu.
  ///
  /// In en, this message translates to:
  /// **'People and devices…'**
  String get peopleMenu;

  /// No description provided for @shareTitle.
  ///
  /// In en, this message translates to:
  /// **'Share this workbook'**
  String get shareTitle;

  /// No description provided for @shareText.
  ///
  /// In en, this message translates to:
  /// **'Others can work in this workbook, each on their own computer. Whoever you invite sees all of it. Your file stays as it is; the shared workbook goes on separately from it.'**
  String get shareText;

  /// No description provided for @shareName.
  ///
  /// In en, this message translates to:
  /// **'Name of the workbook'**
  String get shareName;

  /// No description provided for @sharePerson.
  ///
  /// In en, this message translates to:
  /// **'Your name, as others see it'**
  String get sharePerson;

  /// No description provided for @shareHere.
  ///
  /// In en, this message translates to:
  /// **'From this computer'**
  String get shareHere;

  /// No description provided for @shareHereText.
  ///
  /// In en, this message translates to:
  /// **'The others reach it while this computer is on and the program is open.'**
  String get shareHereText;

  /// No description provided for @shareThere.
  ///
  /// In en, this message translates to:
  /// **'From a computer that is always on'**
  String get shareThere;

  /// No description provided for @shareThereText.
  ///
  /// In en, this message translates to:
  /// **'You need a link from whoever runs that computer.'**
  String get shareThereText;

  /// No description provided for @shareLink.
  ///
  /// In en, this message translates to:
  /// **'Link'**
  String get shareLink;

  /// No description provided for @sharedState.
  ///
  /// In en, this message translates to:
  /// **'Shared'**
  String get sharedState;

  /// No description provided for @sharedTitle.
  ///
  /// In en, this message translates to:
  /// **'Shared workbooks'**
  String get sharedTitle;

  /// No description provided for @sharedForget.
  ///
  /// In en, this message translates to:
  /// **'Remove from this computer'**
  String get sharedForget;

  /// No description provided for @sharedForgetTitle.
  ///
  /// In en, this message translates to:
  /// **'Remove {name} from this computer?'**
  String sharedForgetTitle(String name);

  /// No description provided for @sharedForgetText.
  ///
  /// In en, this message translates to:
  /// **'The others keep it. Whatever has not reached them from here is lost. To come back you need a new invitation.'**
  String get sharedForgetText;

  /// No description provided for @join.
  ///
  /// In en, this message translates to:
  /// **'Join'**
  String get join;

  /// No description provided for @joinMenu.
  ///
  /// In en, this message translates to:
  /// **'Join by a link…'**
  String get joinMenu;

  /// No description provided for @joinTitle.
  ///
  /// In en, this message translates to:
  /// **'Join a shared workbook'**
  String get joinTitle;

  /// No description provided for @joinText.
  ///
  /// In en, this message translates to:
  /// **'Paste the link you were given. The workbook is copied to this computer.'**
  String get joinText;

  /// No description provided for @peopleTitle.
  ///
  /// In en, this message translates to:
  /// **'People and devices'**
  String get peopleTitle;

  /// No description provided for @roleOwner.
  ///
  /// In en, this message translates to:
  /// **'Owner'**
  String get roleOwner;

  /// No description provided for @roleEditor.
  ///
  /// In en, this message translates to:
  /// **'Editor'**
  String get roleEditor;

  /// No description provided for @personInvited.
  ///
  /// In en, this message translates to:
  /// **'Invited, not here yet'**
  String get personInvited;

  /// No description provided for @invite.
  ///
  /// In en, this message translates to:
  /// **'Invite'**
  String get invite;

  /// No description provided for @inviteWhom.
  ///
  /// In en, this message translates to:
  /// **'Whom do you invite?'**
  String get inviteWhom;

  /// No description provided for @inviteText.
  ///
  /// In en, this message translates to:
  /// **'Whoever is invited sees all of the workbook, whatever their role. What they have seen cannot be taken back later.'**
  String get inviteText;

  /// No description provided for @inviteDevice.
  ///
  /// In en, this message translates to:
  /// **'A link for one more device'**
  String get inviteDevice;

  /// No description provided for @inviteMade.
  ///
  /// In en, this message translates to:
  /// **'Send this link to {name}. It works once, for 7 days, and lets in whoever has it.'**
  String inviteMade(String name);

  /// No description provided for @inviteCopy.
  ///
  /// In en, this message translates to:
  /// **'Copy the link'**
  String get inviteCopy;

  /// No description provided for @drop.
  ///
  /// In en, this message translates to:
  /// **'Shut out'**
  String get drop;

  /// No description provided for @dropPerson.
  ///
  /// In en, this message translates to:
  /// **'Shut out {name}?'**
  String dropPerson(String name);

  /// No description provided for @dropText.
  ///
  /// In en, this message translates to:
  /// **'They get nothing more, and what they change does not arrive. What is on their device already stays there.'**
  String get dropText;

  /// No description provided for @hubHere.
  ///
  /// In en, this message translates to:
  /// **'This workbook is shared from this computer (port {port}).'**
  String hubHere(int port);

  /// No description provided for @end.
  ///
  /// In en, this message translates to:
  /// **'Stop sharing'**
  String get end;

  /// No description provided for @endTitle.
  ///
  /// In en, this message translates to:
  /// **'Stop sharing?'**
  String get endTitle;

  /// No description provided for @endText.
  ///
  /// In en, this message translates to:
  /// **'Nobody gets changes any more. The copies there are stay with everyone, and with you, only to be looked at. Anyone can save theirs as a workbook of their own.'**
  String get endText;

  /// No description provided for @errNotALink.
  ///
  /// In en, this message translates to:
  /// **'That is not a link for this.'**
  String get errNotALink;

  /// No description provided for @errInvitationUsed.
  ///
  /// In en, this message translates to:
  /// **'This invitation was already used. Ask for another.'**
  String get errInvitationUsed;

  /// No description provided for @errInvitationLate.
  ///
  /// In en, this message translates to:
  /// **'This invitation is too old. Ask for another.'**
  String get errInvitationLate;

  /// No description provided for @errInvitationUnknown.
  ///
  /// In en, this message translates to:
  /// **'This invitation is not valid. There may be a newer one in its place.'**
  String get errInvitationUnknown;

  /// No description provided for @errHubUnreachable.
  ///
  /// In en, this message translates to:
  /// **'The computer it is shared from cannot be reached. See that it is on, the program is open there, and both are on the same network.'**
  String get errHubUnreachable;

  /// No description provided for @errNotOwner.
  ///
  /// In en, this message translates to:
  /// **'Only an owner of the workbook can do this.'**
  String get errNotOwner;

  /// No description provided for @errLastOwner.
  ///
  /// In en, this message translates to:
  /// **'There has to be an owner.'**
  String get errLastOwner;

  /// No description provided for @errPort.
  ///
  /// In en, this message translates to:
  /// **'Another program is using the port, so others cannot reach the workbook now.'**
  String get errPort;

  /// No description provided for @errHub.
  ///
  /// In en, this message translates to:
  /// **'The computer it is shared from had a problem: {why}'**
  String errHub(String why);

  /// No description provided for @errHubDisk.
  ///
  /// In en, this message translates to:
  /// **'The computer it is shared from has a problem with its disk; it may be full.'**
  String get errHubDisk;

  /// No description provided for @errShared.
  ///
  /// In en, this message translates to:
  /// **'This cannot be done with a shared workbook. Save a copy of it.'**
  String get errShared;

  /// No description provided for @inviteCopied.
  ///
  /// In en, this message translates to:
  /// **'Copied'**
  String get inviteCopied;

  /// No description provided for @syncOffline.
  ///
  /// In en, this message translates to:
  /// **'Offline'**
  String get syncOffline;

  /// No description provided for @syncOfflineWaits.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Offline, 1 change waiting} other{Offline, {n} changes waiting}}'**
  String syncOfflineWaits(int n);

  /// No description provided for @syncShutOut.
  ///
  /// In en, this message translates to:
  /// **'The sharing computer does not let this device in'**
  String get syncShutOut;

  /// No description provided for @unsentWaits.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{One change of yours did not get into the shared workbook.} other{{n} changes of yours did not get into the shared workbook.}}'**
  String unsentWaits(int n);

  /// No description provided for @unsentText.
  ///
  /// In en, this message translates to:
  /// **'These changes of yours did not get into the shared workbook. The sheets show what the others have too.'**
  String get unsentText;

  /// No description provided for @unsentGone.
  ///
  /// In en, this message translates to:
  /// **'Somebody deleted the row meanwhile. With you it had:'**
  String get unsentGone;

  /// No description provided for @unsentKept.
  ///
  /// In en, this message translates to:
  /// **'You deleted the row, but somebody changed it meanwhile, so it stayed.'**
  String get unsentKept;

  /// No description provided for @unsentLater.
  ///
  /// In en, this message translates to:
  /// **'Somebody changed this sheet or column later than you, and theirs stayed.'**
  String get unsentLater;

  /// No description provided for @unsentRefused.
  ///
  /// In en, this message translates to:
  /// **'The shared workbook did not take it: {why}'**
  String unsentRefused(String why);

  /// No description provided for @unsentShow.
  ///
  /// In en, this message translates to:
  /// **'Show it'**
  String get unsentShow;

  /// No description provided for @unsentPutBack.
  ///
  /// In en, this message translates to:
  /// **'Put the row back'**
  String get unsentPutBack;

  /// No description provided for @unsentDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete it anyway'**
  String get unsentDelete;

  /// No description provided for @unsentOverAll.
  ///
  /// In en, this message translates to:
  /// **'Mine for all'**
  String get unsentOverAll;

  /// No description provided for @roleContributor.
  ///
  /// In en, this message translates to:
  /// **'Contributor'**
  String get roleContributor;

  /// No description provided for @roleReader.
  ///
  /// In en, this message translates to:
  /// **'Reader'**
  String get roleReader;

  /// No description provided for @roleOwnerText.
  ///
  /// In en, this message translates to:
  /// **'Changes anything, and decides who has access.'**
  String get roleOwnerText;

  /// No description provided for @roleEditorText.
  ///
  /// In en, this message translates to:
  /// **'Changes anything.'**
  String get roleEditorText;

  /// No description provided for @roleContributorText.
  ///
  /// In en, this message translates to:
  /// **'Sees everything, and adds rows by the form.'**
  String get roleContributorText;

  /// No description provided for @roleReaderText.
  ///
  /// In en, this message translates to:
  /// **'Sees everything, and changes nothing.'**
  String get roleReaderText;

  /// No description provided for @roleSet.
  ///
  /// In en, this message translates to:
  /// **'Role'**
  String get roleSet;

  /// No description provided for @mayRead.
  ///
  /// In en, this message translates to:
  /// **'You may look at this workbook, not change it.'**
  String get mayRead;

  /// No description provided for @mayAdd.
  ///
  /// In en, this message translates to:
  /// **'You may add rows to this workbook, by the form.'**
  String get mayAdd;

  /// No description provided for @overEnded.
  ///
  /// In en, this message translates to:
  /// **'This workbook is not shared any more (since {when}). This is your copy, and can only be looked at. To go on with it, save it as a workbook of your own.'**
  String overEnded(String when);

  /// No description provided for @overOut.
  ///
  /// In en, this message translates to:
  /// **'The sharing computer does not let this device in any more (since {when}). This is your copy, and can only be looked at.'**
  String overOut(String when);

  /// No description provided for @overState.
  ///
  /// In en, this message translates to:
  /// **'Not shared any more'**
  String get overState;

  /// No description provided for @pauseMenu.
  ///
  /// In en, this message translates to:
  /// **'Pause live updates'**
  String get pauseMenu;

  /// No description provided for @syncPaused.
  ///
  /// In en, this message translates to:
  /// **'Paused'**
  String get syncPaused;

  /// No description provided for @syncPausedWaits.
  ///
  /// In en, this message translates to:
  /// **'{n, plural, =1{Paused, 1 change waiting} other{Paused, {n} changes waiting}}'**
  String syncPausedWaits(int n);

  /// No description provided for @errRole.
  ///
  /// In en, this message translates to:
  /// **'Your role does not let you do this.'**
  String get errRole;

  /// No description provided for @errNotShared.
  ///
  /// In en, this message translates to:
  /// **'This workbook is not shared any more.'**
  String get errNotShared;

  /// No description provided for @changesMenu.
  ///
  /// In en, this message translates to:
  /// **'Who changed what…'**
  String get changesMenu;

  /// No description provided for @changesCell.
  ///
  /// In en, this message translates to:
  /// **'Who changed it…'**
  String get changesCell;

  /// No description provided for @changesTitle.
  ///
  /// In en, this message translates to:
  /// **'Who changed what'**
  String get changesTitle;

  /// No description provided for @changesOf.
  ///
  /// In en, this message translates to:
  /// **'Who changed it: {name}'**
  String changesOf(String name);

  /// No description provided for @changesNone.
  ///
  /// In en, this message translates to:
  /// **'Nothing has changed since it is shared.'**
  String get changesNone;

  /// No description provided for @changesMore.
  ///
  /// In en, this message translates to:
  /// **'Earlier ones'**
  String get changesMore;

  /// No description provided for @didSomebody.
  ///
  /// In en, this message translates to:
  /// **'The sharing computer'**
  String get didSomebody;

  /// No description provided for @didRowNew.
  ///
  /// In en, this message translates to:
  /// **'new row'**
  String get didRowNew;

  /// No description provided for @didRowGone.
  ///
  /// In en, this message translates to:
  /// **'deleted the row'**
  String get didRowGone;

  /// No description provided for @didCells.
  ///
  /// In en, this message translates to:
  /// **'changed it'**
  String get didCells;

  /// No description provided for @didOwnFormula.
  ///
  /// In en, this message translates to:
  /// **'{value} (by a formula)'**
  String didOwnFormula(String value);

  /// No description provided for @didSheetNew.
  ///
  /// In en, this message translates to:
  /// **'new sheet: {name}'**
  String didSheetNew(String name);

  /// No description provided for @didSheetGone.
  ///
  /// In en, this message translates to:
  /// **'deleted the sheet {name}'**
  String didSheetGone(String name);

  /// No description provided for @didSheetBack.
  ///
  /// In en, this message translates to:
  /// **'brought back the sheet {name}'**
  String didSheetBack(String name);

  /// No description provided for @didSheetNamed.
  ///
  /// In en, this message translates to:
  /// **'renamed the sheet {was} → {name}'**
  String didSheetNamed(String was, String name);

  /// No description provided for @didColumnNew.
  ///
  /// In en, this message translates to:
  /// **'new column: {name}'**
  String didColumnNew(String name);

  /// No description provided for @didColumnGone.
  ///
  /// In en, this message translates to:
  /// **'deleted the column {name}'**
  String didColumnGone(String name);

  /// No description provided for @didColumnBack.
  ///
  /// In en, this message translates to:
  /// **'brought back the column {name}'**
  String didColumnBack(String name);

  /// No description provided for @didColumnNamed.
  ///
  /// In en, this message translates to:
  /// **'renamed the column {was} → {name}'**
  String didColumnNamed(String was, String name);

  /// No description provided for @didFormula.
  ///
  /// In en, this message translates to:
  /// **'changed the formula of the column {name}'**
  String didFormula(String name);

  /// No description provided for @didJoined.
  ///
  /// In en, this message translates to:
  /// **'{name} joined ({role})'**
  String didJoined(String name, String role);

  /// No description provided for @didInvited.
  ///
  /// In en, this message translates to:
  /// **'invited {name} ({role})'**
  String didInvited(String name, String role);

  /// No description provided for @didShutOut.
  ///
  /// In en, this message translates to:
  /// **'shut out {name}'**
  String didShutOut(String name);

  /// No description provided for @didRole.
  ///
  /// In en, this message translates to:
  /// **'{name} from {was} to {role}'**
  String didRole(String name, String was, String role);

  /// No description provided for @unsentFirstBy.
  ///
  /// In en, this message translates to:
  /// **'{who} changed this cell before you ({when}).'**
  String unsentFirstBy(String who, String when);

  /// No description provided for @unsentLocked.
  ///
  /// In en, this message translates to:
  /// **'It was locked meanwhile, so it stayed as it was.'**
  String get unsentLocked;

  /// No description provided for @unsentRole.
  ///
  /// In en, this message translates to:
  /// **'Your role does not let you change this any more.'**
  String get unsentRole;

  /// No description provided for @presenceMenu.
  ///
  /// In en, this message translates to:
  /// **'Show others where I am'**
  String get presenceMenu;

  /// No description provided for @hereAt.
  ///
  /// In en, this message translates to:
  /// **'{name}: {sheet}'**
  String hereAt(String name, String sheet);

  /// No description provided for @hereWrites.
  ///
  /// In en, this message translates to:
  /// **'{name} is writing: {sheet}'**
  String hereWrites(String name, String sheet);

  /// No description provided for @liveMenu.
  ///
  /// In en, this message translates to:
  /// **'Live updates'**
  String get liveMenu;

  /// No description provided for @aboutThis.
  ///
  /// In en, this message translates to:
  /// **'About and licences'**
  String get aboutThis;

  /// No description provided for @aboutVersion.
  ///
  /// In en, this message translates to:
  /// **'Version {v}'**
  String aboutVersion(String v);

  /// No description provided for @aboutFree.
  ///
  /// In en, this message translates to:
  /// **'Free software under the GNU Affero General Public License 3.0, without any warranty.'**
  String get aboutFree;

  /// No description provided for @aboutSource.
  ///
  /// In en, this message translates to:
  /// **'Source code'**
  String get aboutSource;

  /// No description provided for @aboutProblem.
  ///
  /// In en, this message translates to:
  /// **'Report a problem'**
  String get aboutProblem;

  /// No description provided for @aboutLicences.
  ///
  /// In en, this message translates to:
  /// **'Licences'**
  String get aboutLicences;

  /// No description provided for @updateOn.
  ///
  /// In en, this message translates to:
  /// **'Look for new versions'**
  String get updateOn;

  /// No description provided for @updateOnText.
  ///
  /// In en, this message translates to:
  /// **'Asks once a day, and sends nothing about you or your workbooks. Nothing is installed unasked.'**
  String get updateOnText;

  /// No description provided for @updateLook.
  ///
  /// In en, this message translates to:
  /// **'Look now'**
  String get updateLook;

  /// No description provided for @updateNewest.
  ///
  /// In en, this message translates to:
  /// **'This is the newest version.'**
  String get updateNewest;

  /// No description provided for @updateOut.
  ///
  /// In en, this message translates to:
  /// **'Version {v} is out.'**
  String updateOut(String v);

  /// No description provided for @updateComing.
  ///
  /// In en, this message translates to:
  /// **'Downloading version {v}: {p}%'**
  String updateComing(String v, int p);

  /// No description provided for @updateReady.
  ///
  /// In en, this message translates to:
  /// **'Version {v} is ready. Close the other windows of the program first.'**
  String updateReady(String v);

  /// No description provided for @updateNews.
  ///
  /// In en, this message translates to:
  /// **'What is new'**
  String get updateNews;

  /// No description provided for @updateGet.
  ///
  /// In en, this message translates to:
  /// **'Update'**
  String get updateGet;

  /// No description provided for @updateByHand.
  ///
  /// In en, this message translates to:
  /// **'Download'**
  String get updateByHand;

  /// No description provided for @updateStop.
  ///
  /// In en, this message translates to:
  /// **'Stop'**
  String get updateStop;

  /// No description provided for @updateRestart.
  ///
  /// In en, this message translates to:
  /// **'Restart'**
  String get updateRestart;

  /// No description provided for @updateNotNow.
  ///
  /// In en, this message translates to:
  /// **'Not now'**
  String get updateNotNow;

  /// No description provided for @errUpdateUnreachable.
  ///
  /// In en, this message translates to:
  /// **'The download server cannot be reached.'**
  String get errUpdateUnreachable;

  /// No description provided for @errUpdateNone.
  ///
  /// In en, this message translates to:
  /// **'For this system it has to be downloaded by hand.'**
  String get errUpdateNone;

  /// No description provided for @errUpdateMoved.
  ///
  /// In en, this message translates to:
  /// **'Move the program to the Applications folder first, and open it from there.'**
  String get errUpdateMoved;

  /// No description provided for @errUpdate.
  ///
  /// In en, this message translates to:
  /// **'The update did not succeed: {why}'**
  String errUpdate(String why);

  /// No description provided for @templateMoney.
  ///
  /// In en, this message translates to:
  /// **'Money in and out'**
  String get templateMoney;

  /// No description provided for @templateTasks.
  ///
  /// In en, this message translates to:
  /// **'Tasks'**
  String get templateTasks;

  /// No description provided for @guide.
  ///
  /// In en, this message translates to:
  /// **'Guide'**
  String get guide;

  /// No description provided for @filesHere.
  ///
  /// In en, this message translates to:
  /// **'On this device'**
  String get filesHere;

  /// No description provided for @filesInBrowser.
  ///
  /// In en, this message translates to:
  /// **'In this browser'**
  String get filesInBrowser;

  /// No description provided for @filesInBrowserText.
  ///
  /// In en, this message translates to:
  /// **'These workbooks are in this browser, on this computer, and nowhere else. Download what you would not want to lose.'**
  String get filesInBrowserText;

  /// No description provided for @giveSend.
  ///
  /// In en, this message translates to:
  /// **'Send or save a copy…'**
  String get giveSend;

  /// No description provided for @giveDownload.
  ///
  /// In en, this message translates to:
  /// **'Download a copy'**
  String get giveDownload;

  /// No description provided for @fileDelete.
  ///
  /// In en, this message translates to:
  /// **'Delete the file'**
  String get fileDelete;

  /// No description provided for @fileDeleteTitle.
  ///
  /// In en, this message translates to:
  /// **'Delete “{name}”?'**
  String fileDeleteTitle(String name);

  /// No description provided for @fileDeleteText.
  ///
  /// In en, this message translates to:
  /// **'The workbook is deleted from here for good. Copies you have sent or saved elsewhere stay.'**
  String get fileDeleteText;

  /// No description provided for @saveNameTitle.
  ///
  /// In en, this message translates to:
  /// **'Save the workbook'**
  String get saveNameTitle;

  /// No description provided for @saveNameLabel.
  ///
  /// In en, this message translates to:
  /// **'Name'**
  String get saveNameLabel;

  /// No description provided for @saveNameTaken.
  ///
  /// In en, this message translates to:
  /// **'There is one with this name already.'**
  String get saveNameTaken;

  /// No description provided for @errNotKnown.
  ///
  /// In en, this message translates to:
  /// **'The program cannot read this kind of file.'**
  String get errNotKnown;

  /// No description provided for @errPageOver.
  ///
  /// In en, this message translates to:
  /// **'The program has stopped because of an error. Load the page again: what you did until then is there.'**
  String get errPageOver;

  /// No description provided for @beginBusy.
  ///
  /// In en, this message translates to:
  /// **'Nucleus Workbook is open in another tab of this browser. Go on there, or close it and try again here.'**
  String get beginBusy;

  /// No description provided for @beginFailed.
  ///
  /// In en, this message translates to:
  /// **'The program could not start: {why}'**
  String beginFailed(String why);

  /// No description provided for @beginAgain.
  ///
  /// In en, this message translates to:
  /// **'Try again'**
  String get beginAgain;

  /// No description provided for @notKept.
  ///
  /// In en, this message translates to:
  /// **'The browser cannot keep what you do ({why}). Download a copy before you close the page.'**
  String notKept(String why);

  /// No description provided for @sliceNew.
  ///
  /// In en, this message translates to:
  /// **'New sheet from what is seen…'**
  String get sliceNew;

  /// No description provided for @sliceNewTitle.
  ///
  /// In en, this message translates to:
  /// **'A sheet of some rows'**
  String get sliceNewTitle;

  /// No description provided for @sliceName.
  ///
  /// In en, this message translates to:
  /// **'Name of the sheet'**
  String get sliceName;

  /// No description provided for @sliceEdit.
  ///
  /// In en, this message translates to:
  /// **'What this sheet shows…'**
  String get sliceEdit;

  /// No description provided for @sliceText.
  ///
  /// In en, this message translates to:
  /// **'Its rows are those of “{name}”: what is written in one is in both.'**
  String sliceText(String name);

  /// No description provided for @sliceRows.
  ///
  /// In en, this message translates to:
  /// **'Which rows, by “{name}”'**
  String sliceRows(String name);

  /// No description provided for @sliceOf.
  ///
  /// In en, this message translates to:
  /// **'Some rows of “{name}”'**
  String sliceOf(String name);

  /// No description provided for @sliceHas.
  ///
  /// In en, this message translates to:
  /// **'contains “{text}”'**
  String sliceHas(String text);

  /// No description provided for @errSharedBefore.
  ///
  /// In en, this message translates to:
  /// **'This workbook was shared by an older version, which cannot pass this on to the others. Stop sharing it, and share it again.'**
  String get errSharedBefore;

  /// No description provided for @errShowsNothing.
  ///
  /// In en, this message translates to:
  /// **'At least one column has to be shown.'**
  String get errShowsNothing;
}

class _WordsDelegate extends LocalizationsDelegate<Words> {
  const _WordsDelegate();

  @override
  Future<Words> load(Locale locale) {
    return SynchronousFuture<Words>(lookupWords(locale));
  }

  @override
  bool isSupported(Locale locale) =>
      <String>['en', 'hu'].contains(locale.languageCode);

  @override
  bool shouldReload(_WordsDelegate old) => false;
}

Words lookupWords(Locale locale) {
  // Lookup logic when only language code is specified.
  switch (locale.languageCode) {
    case 'en':
      return WordsEn();
    case 'hu':
      return WordsHu();
  }

  throw FlutterError(
    'Words.delegate failed to load unsupported locale "$locale". This is likely '
    'an issue with the localizations generation tool. Please file an issue '
    'on GitHub with a reproducible sample app and the gen-l10n configuration '
    'that was used.',
  );
}
