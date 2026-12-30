// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'words.dart';

// ignore_for_file: type=lint

/// The translations for Hungarian (`hu`).
class WordsHu extends Words {
  WordsHu([String locale = 'hu']) : super(locale);

  @override
  String get appName => 'Nucleus Workbook';

  @override
  String engine(String version) {
    return 'Beépített nucleus: $version';
  }

  @override
  String get file => 'Fájl';

  @override
  String get create => 'Új';

  @override
  String get newWorkbook => 'Új munkafüzet';

  @override
  String get open => 'Megnyitás…';

  @override
  String get save => 'Mentés';

  @override
  String get saveAs => 'Mentés másként…';

  @override
  String get saveItself => 'Mentés magától';

  @override
  String get saveNow => 'Mentés most';

  @override
  String get close => 'Bezárás';

  @override
  String get ok => 'Rendben';

  @override
  String get cancel => 'Mégse';

  @override
  String get untitled => 'Névtelen';

  @override
  String sheetName(int n) {
    return 'Munkalap $n';
  }

  @override
  String get workbookFiles => 'Munkafüzetek';

  @override
  String get recent => 'Legutóbbiak';

  @override
  String get saved => 'Mentve';

  @override
  String get notSaved => 'Nincs mentve';

  @override
  String get saving => 'Mentés…';

  @override
  String get readOnly => 'Csak olvasható';

  @override
  String get leftTitle => 'Legutóbb nem mentett munka';

  @override
  String get leftText =>
      'A program azelőtt állt le, hogy ezeket mentette volna. Semmi nem veszett el belőlük.';

  @override
  String leftAt(DateTime at) {
    final intl.DateFormat atDateFormat = intl.DateFormat.yMMMd(localeName);
    final String atString = atDateFormat.format(at);

    return 'Utoljára módosítva: $atString';
  }

  @override
  String get recover => 'Folytatás';

  @override
  String get forget => 'Eldobás';

  @override
  String forgetTitle(String name) {
    return 'Eldobja „$name” nem mentett módosításait?';
  }

  @override
  String get forgetText =>
      'Ami a fájlban van, megmarad. Ami nem lett mentve, nem hozható vissza.';

  @override
  String leaveTitle(String name) {
    return 'Mentsük bezárás előtt: „$name”?';
  }

  @override
  String get leaveText =>
      'Mentés nélkül elvész, ami a legutóbbi mentés óta változott.';

  @override
  String get dontSave => 'Ne mentse';

  @override
  String changedTitle(String name) {
    return '„$name” fájlját közben más módosította';
  }

  @override
  String get overwrite => 'Felülírás';

  @override
  String notSavedItself(String reason) {
    return 'Nem sikerült menteni: $reason';
  }

  @override
  String get password => 'Jelszó';

  @override
  String get passwordAgain => 'Ugyanaz még egyszer';

  @override
  String get passwordsDiffer => 'A kettő nem egyezik';

  @override
  String get passwordMenu => 'Jelszó…';

  @override
  String get passwordNew => 'Jelszó a fájlhoz';

  @override
  String passwordOf(String name) {
    return '„$name” jelszóval védett';
  }

  @override
  String get passwordWarning =>
      'Az elfelejtett jelszó nem kerülhető meg: nélküle senki nem tudja megnyitni a fájlt, mi sem.';

  @override
  String get passwordHas => 'A fájlnak van jelszava';

  @override
  String get passwordHasText =>
      'Módosítható vagy levehető. A fájl a következő mentéskor változik.';

  @override
  String get passwordOff => 'Levétel';

  @override
  String get passwordChange => 'Módosítás';

  @override
  String get errNotAWorkbook => 'Ez a fájl nem munkafüzet.';

  @override
  String get errNewer =>
      'Ezt a munkafüzetet a program újabb változata készítette. Megnyitásához frissítse a programot; a fájl nem változott.';

  @override
  String get errWrongPassword => 'Nem ez a jelszó.';

  @override
  String get errDamaged =>
      'A fájl sérült: csonka, vagy megváltozott benne valami.';

  @override
  String get errNotFound => 'A fájl nincs a helyén.';

  @override
  String get errNotAllowed =>
      'A rendszer nem engedi ennek a fájlnak vagy mappának az olvasását vagy írását.';

  @override
  String get errDiskFull =>
      'Betelt a lemez. A fájl a korábbi állapotában megmaradt.';

  @override
  String errDisk(String reason) {
    return 'A fájl nem olvasható vagy nem írható: $reason';
  }

  @override
  String get errNotOnlyData =>
      'Ebben a fájlban az adatokon kívül más is van, amit ez a program nem tenne bele. Nem nyitjuk meg, mert kárt okozhatna.';

  @override
  String get errChangedOutside =>
      'A fájlt más is módosította, mióta itt megnyílt. Ha felülírja, az ő módosításai elvesznek.';

  @override
  String get errOpenElsewhere => 'Az a fájl egy másik ablakban nyitva van.';

  @override
  String get errReadOnly =>
      'Ez a munkafüzet egy másik ablakban nyitva van. Itt csak nézni lehet, a legutóbb mentett állapotában.';

  @override
  String errOther(String reason) {
    return 'Nem sikerült: $reason';
  }

  @override
  String get undo => 'Visszavonás';

  @override
  String get redo => 'Mégis';

  @override
  String get rename => 'Átnevezés…';

  @override
  String get renameSheet => 'Munkalap átnevezése';

  @override
  String get moveLeft => 'Balra';

  @override
  String get moveRight => 'Jobbra';

  @override
  String get deleteSheet => 'Munkalap törlése';

  @override
  String get addSheet => 'Új munkalap';

  @override
  String rowCount(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor',
      zero: 'Üres',
    );
    return '$_temp0';
  }

  @override
  String get columnName => 'Oszlop';

  @override
  String get newColumn => 'Oszlop elnevezése…';

  @override
  String get renameColumn => 'Oszlop átnevezése…';

  @override
  String get deleteColumn => 'Oszlop törlése';

  @override
  String get freezeTo => 'Rögzítés eddig';

  @override
  String get unfreeze => 'Rögzítés megszüntetése';

  @override
  String get cut => 'Kivágás';

  @override
  String get copy => 'Másolás';

  @override
  String get paste => 'Beillesztés';

  @override
  String get empty => 'Cellák kiürítése';

  @override
  String insertAbove(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor beszúrása fölé',
      one: 'Sor beszúrása fölé',
    );
    return '$_temp0';
  }

  @override
  String insertBelow(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor beszúrása alá',
      one: 'Sor beszúrása alá',
    );
    return '$_temp0';
  }

  @override
  String deleteRows(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor törlése',
      one: 'Sor törlése',
    );
    return '$_temp0';
  }

  @override
  String pasteWrong(int n) {
    return '$n érték nem illik az oszlopába';
  }

  @override
  String get pasteRest => 'A többi beillesztése';

  @override
  String wrongAt(int row, String column, String reason) {
    return '$row. sor, $column: $reason';
  }

  @override
  String get errNotANumber => 'Ebben az oszlopban számok vannak.';

  @override
  String get errNotADate =>
      'Ebben az oszlopban dátumok vannak, például 2026. 12. 30.';

  @override
  String get errNotAMoment =>
      'Ebben az oszlopban időpontok vannak, például 2026. 12. 30. 14:05';

  @override
  String get errNotATruth => 'Ebben az oszlopban igen vagy nem állhat.';

  @override
  String get errRequired => 'Ez nem maradhat üresen.';

  @override
  String errTooSmall(String limit) {
    return 'Legalább $limit.';
  }

  @override
  String errTooLarge(String limit) {
    return 'Legfeljebb $limit.';
  }

  @override
  String get errNotInList => 'Ez nincs a választhatók között.';

  @override
  String get errNoName => 'Nevet kell adni.';

  @override
  String errLongName(int limit) {
    return 'Egy név legfeljebb $limit karakter.';
  }

  @override
  String errNameTaken(String name) {
    return 'Már van ilyen: „$name”.';
  }

  @override
  String get errTooFar => 'Ez túl messze van az utolsó sor alatt.';

  @override
  String errTooManyColumns(int limit) {
    return 'Egy munkalapon legfeljebb $limit oszlop lehet.';
  }
}
