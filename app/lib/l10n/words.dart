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
