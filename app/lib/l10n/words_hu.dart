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
  String get notYet => 'A munkalapok még nem láthatók: a program készül.';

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
}
