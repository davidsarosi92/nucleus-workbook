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
  String get moveLeft => 'Mozgatás balra';

  @override
  String get moveRight => 'Mozgatás jobbra';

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

  @override
  String get sortUp => 'Rendezés növekvő sorrendbe';

  @override
  String get sortDown => 'Rendezés csökkenő sorrendbe';

  @override
  String get sortThenUp => 'Azon belül eszerint, növekvő';

  @override
  String get sortThenDown => 'Azon belül eszerint, csökkenő';

  @override
  String get sortNone => 'Rendezés megszüntetése';

  @override
  String get filter => 'Szűrés…';

  @override
  String filterOf(String name) {
    return 'Szűrés: $name';
  }

  @override
  String get clearFilter => 'Szűrő törlése';

  @override
  String get containing => 'Ezt tartalmazza';

  @override
  String get atLeast => 'Legalább';

  @override
  String get atMost => 'Legfeljebb';

  @override
  String get allValues => 'Mind';

  @override
  String get emptyCells => '(üres)';

  @override
  String firstValues(int n) {
    return 'Csak az első $n érték látszik.';
  }

  @override
  String someRows(int n, int all) {
    return '$all sorból $n';
  }

  @override
  String get showAllRows => 'Minden sor';

  @override
  String get hideColumn => 'Oszlop elrejtése';

  @override
  String showHidden(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n rejtett oszlop megjelenítése',
    );
    return '$_temp0';
  }

  @override
  String get insertColumn => 'Új oszlop elé…';

  @override
  String get kind => 'Mit tartalmaz…';

  @override
  String kindOf(String name) {
    return 'Mit tartalmaz: $name';
  }

  @override
  String get kindText => 'Szöveg';

  @override
  String get kindNumber => 'Szám';

  @override
  String get kindDate => 'Dátum';

  @override
  String get kindMoment => 'Dátum és idő';

  @override
  String get kindTruth => 'Igen vagy nem';

  @override
  String get kindChoice => 'Egy lista eleme';

  @override
  String get kindNothing => 'Az oszlop üres.';

  @override
  String kindFine(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'Mind megfelel, $n érték:',
      one: 'Az egyetlen érték megfelel:',
    );
    return '$_temp0';
  }

  @override
  String kindWrong(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n érték nem felel meg. Előbb ezeket kell javítani, semmi sem változott.',
      one: '1 érték nem felel meg. Előbb ezt kell javítani, semmi sem változott.',
    );
    return '$_temp0';
  }

  @override
  String rowHas(int row, String value) {
    return '$row. sor: „$value”';
  }

  @override
  String get goToFirst => 'Ugrás az elsőhöz';

  @override
  String get rules => 'Szabályok…';

  @override
  String rulesOf(String name) {
    return 'Szabályok: $name';
  }

  @override
  String get ruleRequired => 'Nem maradhat üresen';

  @override
  String get ruleChoices => 'Ezekből lehet választani, soronként egy';

  @override
  String get rulesFromNow => 'Arra érvényes, amit ezután írnak be.';

  @override
  String get find => 'Keresés';

  @override
  String get findNext => 'Következő';

  @override
  String get findBack => 'Előző';

  @override
  String get findExact => 'Pontosan így';

  @override
  String get findWhole => 'Teljes cella';

  @override
  String get notFound => 'Nincs találat.';

  @override
  String get replaceWith => 'Csere erre';

  @override
  String get replace => 'Csere';

  @override
  String get replaceAll => 'Mind cseréje';

  @override
  String replaced(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cellában cserélve.',
      zero: 'Nincs találat.',
    );
    return '$_temp0';
  }

  @override
  String get closeSearch => 'Bezárás';

  @override
  String get views => 'Nézetek';

  @override
  String get saveView => 'Nézet mentése…';

  @override
  String get viewName => 'A nézet neve';

  @override
  String get deleteView => 'Nézet törlése';

  @override
  String get plainView => 'Minden, eredeti sorrendben';

  @override
  String get namesLikely => 'Az első sor oszlopneveknek látszik.';

  @override
  String get useAsNames => 'Legyenek ezek az oszlopnevek';

  @override
  String get leaveThem => 'Maradjon így';

  @override
  String errTooManyChoices(int limit) {
    return 'Több mint $limit különböző érték van benne: ez listának túl sok.';
  }

  @override
  String get errRule => 'A legkisebb nagyobb a legnagyobbnál.';

  @override
  String get bold => 'Félkövér';

  @override
  String get italic => 'Dőlt';

  @override
  String get underline => 'Aláhúzott';

  @override
  String get strike => 'Áthúzott';

  @override
  String get font => 'Betűtípus';

  @override
  String get size => 'Betűméret';

  @override
  String get textColor => 'Betűszín';

  @override
  String get fill => 'Háttérszín';

  @override
  String get ownColor => 'Másik szín';

  @override
  String get asAbove => 'Itt nincs beállítva';

  @override
  String lookFrom(String label, String level) {
    return '$label: innen jön: $level';
  }

  @override
  String get levelBook => 'munkafüzet';

  @override
  String get levelSheet => 'munkalap';

  @override
  String get levelColumn => 'oszlop';

  @override
  String get levelRow => 'sor';

  @override
  String get align => 'Vízszintes igazítás';

  @override
  String get alignByKind => 'A tartalma szerint';

  @override
  String get alignLeft => 'Balra';

  @override
  String get alignCenter => 'Középre';

  @override
  String get alignRight => 'Jobbra';

  @override
  String get valign => 'Függőleges igazítás';

  @override
  String get valignTop => 'Felülre';

  @override
  String get valignMiddle => 'Középre';

  @override
  String get valignBottom => 'Alulra';

  @override
  String get wrap => 'Több sorba törve';

  @override
  String get rowHeight => 'Sorok magassága';

  @override
  String linesHigh(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n soros',
    );
    return '$_temp0';
  }

  @override
  String get borders => 'Szegélyek';

  @override
  String get borderNone => 'Nincs';

  @override
  String get borderAll => 'Minden oldalon';

  @override
  String get borderTop => 'Felül';

  @override
  String get borderBottom => 'Alul';

  @override
  String get borderBottomThick => 'Alul, vastagabb';

  @override
  String get borderBottomDouble => 'Alul, dupla';

  @override
  String get borderLeft => 'Balra';

  @override
  String get borderRight => 'Jobbra';

  @override
  String get borderDashed => 'Szaggatott, minden oldalon';

  @override
  String get fewerDecimals => 'Kevesebb tizedes';

  @override
  String get moreDecimals => 'Több tizedes';

  @override
  String get grouped => 'Ezres tagolás';

  @override
  String get unit => 'Pénznem vagy százalék';

  @override
  String get dates => 'Dátum alakja';

  @override
  String get locked => 'Zárolt';

  @override
  String get clearLooks => 'Formázás törlése';

  @override
  String get gray => 'Szürke';

  @override
  String get brown => 'Barna';

  @override
  String get red => 'Piros';

  @override
  String get orange => 'Narancs';

  @override
  String get yellow => 'Sárga';

  @override
  String get green => 'Zöld';

  @override
  String get teal => 'Türkiz';

  @override
  String get blue => 'Kék';

  @override
  String get purple => 'Lila';

  @override
  String get pink => 'Rózsaszín';

  @override
  String errLocked(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          'Ezek közül $n cella zárolva van. A fenti sáv lakatjával oldhatók fel.',
      one: 'Ez zárolva van. A fenti sáv lakatjával oldható fel.',
    );
    return '$_temp0';
  }

  @override
  String errTooManyCells(int limit) {
    return 'Ez több mint $limit külön cella. Inkább egész oszlopokat vagy sorokat jelölj ki a fejlécükkel.';
  }

  @override
  String get importMenu => 'Importálás ebbe a munkafüzetbe…';

  @override
  String get exportMenu => 'Exportálás…';

  @override
  String importTitle(String name) {
    return '$name importálása';
  }

  @override
  String get importDo => 'Importálás';

  @override
  String get importNames => 'Oszlopnevek';

  @override
  String get importNoNames => 'nincsenek';

  @override
  String importRow(int n) {
    return 'a(z) $n. sorban';
  }

  @override
  String importAbove(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'A nevek feletti $n sor kimarad.',
      one: 'A nevek feletti sor kimarad.',
    );
    return '$_temp0';
  }

  @override
  String importMore(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'És még $n oszlop.',
    );
    return '$_temp0';
  }

  @override
  String importLeftOut(String what) {
    return 'Nem jön át: $what.';
  }

  @override
  String outFormulas(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n képlet (az eredményük igen)',
    );
    return '$_temp0';
  }

  @override
  String outMerged(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cellaegyesítés',
    );
    return '$_temp0';
  }

  @override
  String outConditions(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n feltételes formázás',
    );
    return '$_temp0';
  }

  @override
  String get outDrawings => 'diagramok, képek és megjegyzések';

  @override
  String outErrors(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n hibás cella (üresen marad)',
    );
    return '$_temp0';
  }

  @override
  String outHiddenRows(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor elrejtése',
    );
    return '$_temp0';
  }

  @override
  String get csvSeparator => 'Elválasztó';

  @override
  String get csvWritten => 'A számok alakja';

  @override
  String get csvEncoding => 'Karakterkódolás';

  @override
  String get semicolon => 'pontosvessző';

  @override
  String get comma => 'vessző';

  @override
  String get tabulator => 'tabulátor';

  @override
  String get exportTitle => 'Exportálás';

  @override
  String get exportDo => 'Exportálás…';

  @override
  String get exportExcel => 'Az egész munkafüzet, a formázással';

  @override
  String exportCsv(String name) {
    return 'A(z) „$name” munkalap, bármilyen programnak';
  }

  @override
  String exportJson(String name) {
    return 'A(z) „$name” munkalap, programoknak';
  }

  @override
  String exportSql(String name) {
    return 'A(z) „$name” munkalap, adatbázisnak';
  }

  @override
  String get exportSeen => 'Csak a látható sorok és oszlopok';

  @override
  String exportRounded(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n szám 15 számjegynél hosszabb, és az Excel csak 15-öt őriz meg.',
    );
    return '$_temp0';
  }

  @override
  String exportCut(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          '$n szöveg hosszabb, mint amit az Excel enged, ezért rövidebb lett.',
    );
    return '$_temp0';
  }

  @override
  String get errNotExcel => 'Ez nem Excel-fájl, vagy megsérült.';

  @override
  String get errOldExcel =>
      'Ez régi Excel-formátum, vagy jelszó védi. Előbb nyisd meg Excelben, és mentsd .xlsx-ként, jelszó nélkül.';

  @override
  String errNotJson(int n) {
    return 'Ebből a fájlból nem olvashatók ki sorok ($n. sor).';
  }

  @override
  String errTooManyRows(String name, int limit) {
    return 'A(z) „$name” munkalapon több sor van, mint amennyi egy Excel-munkalapra fér ($limit). Exportáld CSV-be.';
  }

  @override
  String get otherFiles => 'Excel-, CSV- és JSON-fájlok';

  @override
  String get importInto => 'Ide kerül';

  @override
  String get importNewSheet => 'új munkalapra';

  @override
  String get importKey => 'Azonos sor, ha egyezik';

  @override
  String get importKeyWhole => 'minden értéke';

  @override
  String againNew(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n új sor',
    );
    return '$_temp0';
  }

  @override
  String againChanged(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n változott',
    );
    return '$_temp0';
  }

  @override
  String againSame(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n ugyanaz',
    );
    return '$_temp0';
  }

  @override
  String againGone(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n már nincs a fájlban',
    );
    return '$_temp0';
  }

  @override
  String againCells(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n cella változik',
    );
    return '$_temp0';
  }

  @override
  String againColumns(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n új oszlop kerül a többi után.',
    );
    return '$_temp0';
  }

  @override
  String againUnfit(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n érték nem illik az oszlopába, ezért kimarad.',
    );
    return '$_temp0';
  }

  @override
  String get againNothing => 'Nincs eltérés.';

  @override
  String againDelete(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: 'A fájlból hiányzó $n sor törlése',
    );
    return '$_temp0';
  }

  @override
  String columnNumber(int n) {
    return '$n. oszlop';
  }

  @override
  String checkDoubles(int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n sor többször szerepel',
    );
    return '$_temp0 ($rows. sor).';
  }

  @override
  String checkDoublesOut(int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n ismétlődő sor kimarad',
    );
    return '$_temp0 ($rows. sor).';
  }

  @override
  String get checkOnce => 'Csak egyszer kell';

  @override
  String get checkKeep => 'Maradjanak';

  @override
  String checkTextNumbers(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n szám szövegként szerepel',
    );
    return '$name: $_temp0 ($rows. sor).';
  }

  @override
  String checkMostly(String name, String kind, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n érték',
    );
    return '$name: „$kind” is lehetne, $_temp0 kivételével ($rows. sor).';
  }

  @override
  String checkEmptied(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n érték nem illik ide, üres lesz',
    );
    return '$name: $_temp0 ($rows. sor).';
  }

  @override
  String checkAs(String kind) {
    return 'Legyen „$kind”';
  }

  @override
  String checkAsRest(String kind) {
    return 'Legyen „$kind”, a többi üres';
  }

  @override
  String checkDateForms(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n dátum más alakban szerepel, mint a többi',
    );
    return '$name: $_temp0 ($rows. sor).';
  }

  @override
  String checkFar(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n érték messze esik a többitől',
    );
    return '$name: $_temp0 ($rows. sor).';
  }

  @override
  String checkEmpty(String name, int n, String rows) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other: '$n üres cella egy különben kitöltött oszlopban',
    );
    return '$name: $_temp0 ($rows. sor).';
  }

  @override
  String get templates => 'Kezdés sablonból';

  @override
  String get templateStock => 'Készlet';

  @override
  String get templateOrders => 'Rendelések';

  @override
  String get templateTime => 'Munkaidő';

  @override
  String get templateSave => 'Mentés sablonként…';

  @override
  String get templateForget => 'Levétel a listáról';

  @override
  String get errNothingCommon =>
      'A fájlban nincs meg ennek a munkalapnak egyetlen oszlopa sem.';

  @override
  String get errSameSheet =>
      'A fájl két munkalapja ugyanarra a munkalapra kerülne.';

  @override
  String get formulaOver => 'Képlet az egész oszlopra?';

  @override
  String formulaOverText(int n, String name) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          'A(z) „$name” oszlop $n cellájában már van érték. A képlet ezek helyére lép. Visszavonással visszajönnek.',
    );
    return '$_temp0';
  }

  @override
  String get formulaReplace => 'Lecserélés képletre';

  @override
  String get keepValues => 'Képlet helyett az értékei';

  @override
  String get belowColumn => 'Összegzés az oszlop alatt…';

  @override
  String get belowSum => 'Összeg';

  @override
  String get belowAverage => 'Átlag';

  @override
  String get belowMin => 'Legkisebb';

  @override
  String get belowMax => 'Legnagyobb';

  @override
  String get belowMedian => 'Középső érték';

  @override
  String get belowCount => 'Kitöltött cellák száma';

  @override
  String get belowOwn => 'Saját képlet…';

  @override
  String get belowOwnTitle => 'Képlet az oszlop alatt';

  @override
  String get belowSeen => 'Csak a látható sorokból';

  @override
  String get belowEvery => 'Minden sorból';

  @override
  String get belowNone => 'Semmi';

  @override
  String errComputed(String name) {
    return 'Ezt az oszlopot képlet számolja: „$name”. A képletet = jellel kezdve írhatod át.';
  }

  @override
  String errNoValue(String why) {
    return 'Nincs eredménye: $why';
  }

  @override
  String errCircle(String way) {
    return 'A képlet önmagára épülne: $way';
  }

  @override
  String errWrongType(String needs, String got) {
    return 'Ide $needs kell, de ez $got.';
  }

  @override
  String errMixed(String one, String other) {
    return 'Ezek nem lehetnek együtt: $one és $other.';
  }

  @override
  String get typeNothing => 'semmi';

  @override
  String get typeText => 'szöveg';

  @override
  String get typeNumber => 'szám';

  @override
  String get typeDate => 'dátum';

  @override
  String get typeMoment => 'dátum és idő';

  @override
  String get typeTruth => 'igen vagy nem';

  @override
  String get errColumnGone =>
      'Egy oszlop, amelyre a képlet épül, már nincs meg.';

  @override
  String get errNeedsSum =>
      'Itt sok sor van: tegye egy függvénybe, például SZUM(…).';

  @override
  String get errRowsTwice => 'Egy összegzésen belül nem lehet másik összegzés.';

  @override
  String get errOneColumn => 'Itt a függvény egyetlen oszlopot vár.';

  @override
  String get errFormulaLong => 'A képlet túl hosszú.';

  @override
  String get errFormulaEnds => 'A képlet túl korán ér véget.';

  @override
  String get errSemicolon => 'Az értékek között pontosvessző áll ( ; ).';

  @override
  String get errUnexpected => 'Ez itt nem állhat.';

  @override
  String get errFormulaDeep => 'Túl sok rész van egymásba ágyazva.';

  @override
  String get errOpenText => 'Egy szöveg végéről hiányzik az idézőjel.';

  @override
  String get errOpenName =>
      'Egy oszlopnév végéről hiányzik a szögletes zárójel.';

  @override
  String get errOpenBracket => 'Egy zárójel nincs bezárva.';

  @override
  String get errNumberLong => 'Egy számnak túl sok számjegye van.';

  @override
  String errNoSuchName(String name) {
    return 'Nincs „$name” nevű oszlop.';
  }

  @override
  String get errElsewhere =>
      'Nincs ilyen nevű lap. Egy másik lap oszlopa így írható: Rendelések[Összeg].';

  @override
  String errNoSuchFunction(String name) {
    return 'Nincs „$name” nevű függvény.';
  }

  @override
  String get errArgumentsFew => 'A függvénynek több értékre van szüksége.';

  @override
  String get errArgumentsMany => 'A függvény ennyi értéket nem fogad.';

  @override
  String didYouMean(String name) {
    return 'Erre gondolt: „$name”?';
  }

  @override
  String formulaGives(String value) {
    return 'Itt az eredmény: $value';
  }

  @override
  String get library => 'Függvények';

  @override
  String get librarySearch => 'Mit szeretne kiszámolni?';

  @override
  String get libraryNone => 'Nincs ilyen függvény.';

  @override
  String get libraryInsert => 'Beillesztés';

  @override
  String libraryEnglish(String name) {
    return 'Angolul: $name';
  }

  @override
  String get libraryOptional => '(elhagyható)';

  @override
  String get libraryRows => 'Az oszlop alatt egy teljes oszlopot is összegez.';

  @override
  String libraryExample(String formula, String result) {
    return 'Példa: $formula → $result';
  }

  @override
  String get catAll => 'Mind';

  @override
  String get catMathematics => 'Matematika';

  @override
  String get catStatistics => 'Statisztika';

  @override
  String get catLogic => 'Logika';

  @override
  String get catText => 'Szöveg';

  @override
  String get catTime => 'Dátum és idő';

  @override
  String get wholeColumn => 'Legyen az egész oszlopé';

  @override
  String get onlyCell => 'Csak ebbe a cellába';

  @override
  String get columnsFormula => 'Vissza az oszlop képletére';

  @override
  String errFormulaKind(String name) {
    return 'A képlet eredménye más fajta, mint amit a(z) „$name” oszlop tárol.';
  }

  @override
  String get lookHeader => 'Fejléc';

  @override
  String get lookTotal => 'Összesen';

  @override
  String get lookWarning => 'Figyelmeztetés';

  @override
  String get styles => 'Stílusok';

  @override
  String get styleNone => 'Nincs stílus';

  @override
  String get styleNew => 'A cella kinézete új stílusként…';

  @override
  String get styleName => 'A stílus neve';

  @override
  String styleChange(String name) {
    return '„$name” legyen ilyen';
  }

  @override
  String styleDelete(String name) {
    return '„$name” törlése';
  }

  @override
  String get levelCondition => 'feltételből';

  @override
  String get protection => 'Védelem és számítás';

  @override
  String get switchHidden => 'Az érték rejtve';

  @override
  String get switchFormulaHidden => 'A képlet rejtve';

  @override
  String get switchLeftOut => 'Kimarad a számításokból';

  @override
  String get switchNote =>
      'Csak a képernyőről tünteti el: aki a fájlt megkapja, mindent elolvashat benne.';

  @override
  String get conditions => 'Feltételes formázás';

  @override
  String get condNone => 'Még nincs feltétel ezen a lapon.';

  @override
  String get condRow => 'Az egész sor';

  @override
  String get condEdit => 'Módosítás';

  @override
  String get condDelete => 'Törlés';

  @override
  String get condOrder => 'Ha több is teljesül, a feljebb álló az erősebb.';

  @override
  String get condKeep => 'Mentés';

  @override
  String get condNew => 'Új feltétel';

  @override
  String get condWhere => 'Hol látsszon';

  @override
  String get condWhen => 'Mikor';

  @override
  String get condLess => 'kisebb, mint';

  @override
  String get condMore => 'nagyobb, mint';

  @override
  String get condIs => 'egyenlő ezzel';

  @override
  String get condNot => 'nem ez';

  @override
  String get condEmpty => 'üres';

  @override
  String get condFormula => 'egy képlet teljesül';

  @override
  String get condFormulaIs => 'Képlet, amely igazat vagy hamisat ad';

  @override
  String get condValue => 'Érték';

  @override
  String get condLook => 'Így nézzen ki';

  @override
  String get condRedText => 'piros betű';

  @override
  String get condRed => 'piros';

  @override
  String get condYellow => 'sárga';

  @override
  String get condGreen => 'zöld';

  @override
  String get condBlue => 'kék';

  @override
  String get condBold => 'félkövér';

  @override
  String get leftFar => 'Egy másik képleten keresztül';

  @override
  String get leftEmpty => 'üres';

  @override
  String get leftIn => 'Számoljon vele';

  @override
  String leftMore(int count) {
    return '…és még $count';
  }

  @override
  String leftWith(String value) {
    return 'Velük együtt: $value';
  }

  @override
  String get leftHidden =>
      'Hogy velük együtt mennyi lenne, nem látszik: az egyik rejtett érték kiszámolható volna belőle.';

  @override
  String get errNoCondition =>
      'Ez nem feltétel: igazat vagy hamisat kell adnia.';

  @override
  String leftOut(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count cella kimaradt ebből a számításból',
      one: '1 cella kimaradt ebből a számításból',
    );
    return '$_temp0';
  }

  @override
  String get leftSome => 'Kimaradt belőle valami';

  @override
  String get formMenu => 'Űrlap';

  @override
  String formRow(int row, int count) {
    return '$row. sor, összesen $count';
  }

  @override
  String get formNew => 'Új sor';

  @override
  String get formPrevious => 'Előző sor';

  @override
  String get formNext => 'Következő sor';

  @override
  String get formKeep => 'Mentés';

  @override
  String get formKeepNew => 'Mentés és új sor';

  @override
  String get formRequired => 'kötelező';

  @override
  String get formComputed => 'képlet számolja';

  @override
  String get formMore => 'Továbbiak';

  @override
  String get formCopy => 'Másolás új sorba';

  @override
  String get formDelete => 'Sor törlése';

  @override
  String formDeleteText(int row) {
    return 'A(z) $row. sor törlődik. Visszavonással visszajön.';
  }

  @override
  String get formDeleteIt => 'Törlés';

  @override
  String get formLose => 'Kilép mentés nélkül?';

  @override
  String get formLoseText => 'Elvész, amit ebbe a sorba írt.';

  @override
  String get formLoseIt => 'Kilépés';

  @override
  String get formPick => 'Dátum választása';

  @override
  String formLeast(String least) {
    return 'legalább $least';
  }

  @override
  String formMost(String most) {
    return 'legfeljebb $most';
  }

  @override
  String formBetween(String least, String most) {
    return '$least és $most között';
  }

  @override
  String get formArrange => 'Űrlap szerkesztése…';

  @override
  String get formArrangeText =>
      'Válassza ki, mi legyen az űrlapon, és milyen sorrendben. Aki ezt a munkafüzetet használja, mind így látja.';

  @override
  String get formUp => 'Feljebb';

  @override
  String get formDown => 'Lejjebb';

  @override
  String formWords(String name) {
    return '„$name” szövegei';
  }

  @override
  String get formLabel => 'Az oszlop neve helyett';

  @override
  String get formHelp => 'Segítség a mező alatt';

  @override
  String get formHeading => 'Cím a mező fölött';

  @override
  String get formUsual => 'Az oszlopok szerint';

  @override
  String get catFinance => 'Pénzügy';

  @override
  String get statesMenu => 'Korábbi állapotok…';

  @override
  String get statesTitle => 'Korábbi állapotok';

  @override
  String get statesText =>
      'Mielőtt a fájl felülíródna, a program félreteszi: minden nap legalább egyszer, és minden megnyitás után. Két hétig naponta egy, egy évig havonta egy marad meg.';

  @override
  String get statesNone => 'Még nincs korábbi állapot.';

  @override
  String get statesOn => 'Korábbi állapotok megőrzése';

  @override
  String get statesKeep => 'A mostani megőrzése névvel…';

  @override
  String get statesKeepName => 'Az állapot neve';

  @override
  String get statesLook => 'Megnézés';

  @override
  String get statesDrop => 'Törlés';

  @override
  String get statesDropTitle => 'Törli ezt az állapotot?';

  @override
  String get statesDropText => 'Nem hozható vissza.';

  @override
  String statesNotice(String when) {
    return 'Ez egy korábbi állapot: $when. Csak megnézni lehet.';
  }

  @override
  String get statesBack => 'Visszatérés erre';

  @override
  String get statesNow => 'Vissza a mostanihoz';

  @override
  String get statesBackTitle => 'Visszatér erre az állapotra?';

  @override
  String get statesBackText =>
      'A fájl olyan lesz, mint ekkor volt. A mostani állapot is megmarad a korábbiak között.';

  @override
  String get paperPdf => 'Mentés PDF-ként…';

  @override
  String get paperPrint => 'Nyomtatás…';

  @override
  String get paperTitle => 'A lap papíron';

  @override
  String get paperName => 'Cím';

  @override
  String get paperSize => 'Papír';

  @override
  String get paperLies => 'Tájolás';

  @override
  String get paperAuto => 'ahogy jobban elfér';

  @override
  String get paperStands => 'álló';

  @override
  String get paperLying => 'fekvő';

  @override
  String get paperFit => 'Minden oszlop férjen el egy oldalon';

  @override
  String get paperOnly => 'Csak a kijelölt sorok és oszlopok';

  @override
  String paperPage(String page, String all) {
    return '$page / $all';
  }

  @override
  String paperMore(int count) {
    return 'Az első $count sor került papírra.';
  }

  @override
  String get paperNote => 'A rejtett értékek helyén ••• áll.';

  @override
  String get paperOpens =>
      'A PDF a rendszer olvasójában nyílik meg, onnan nyomtatható.';

  @override
  String get aiMenu => 'Asszisztensek…';

  @override
  String get aiTitle => 'Asszisztensek';

  @override
  String get aiText =>
      'Egy asszisztens, amely már megvan, például a Claude, olvashatja ezt a munkafüzetet, és válaszolhat a kérdésekre. Módosítást javasolhat, de az csak akkor történik meg, ha Ön elfogadja.';

  @override
  String get aiAllow => 'Asszisztensek olvashatják ezt a munkafüzetet';

  @override
  String get aiSent =>
      'Amit az asszisztens kér, azt megkapja, és elküldheti a szolgáltatójának: lapok és oszlopok nevét, sorokat, összegeket.';

  @override
  String aiWithheld(String columns, String sheet) {
    return 'Nem kapják meg: $columns ($sheet)';
  }

  @override
  String get aiKeepFrom => 'Asszisztensek nem kapják meg';

  @override
  String get aiHow =>
      'Így találnak ide, erről a gépről, amíg a program nyitva van:';

  @override
  String get aiClaude => 'Claude Code, a terminálban';

  @override
  String get aiOthers => 'Más asszisztens, az MCP-beállításaiban';

  @override
  String get aiCopied => 'Kimásolva, a kulccsal együtt.';

  @override
  String get aiRenew => 'Új kulcs';

  @override
  String get aiRenewed =>
      'A régi kulcs már nem jó. Az asszisztenseket újra be kell állítani.';

  @override
  String get aiLog => 'Mit csináltak';

  @override
  String get aiLogNone => 'Még semmit.';

  @override
  String get aiDidBooks => 'megnézte, mely munkafüzetek vannak nyitva';

  @override
  String get aiDidFunctions => 'megnézte a függvényeket';

  @override
  String get aiDidDescribe => 'megnézte a lapok és oszlopok nevét';

  @override
  String aiDidRows(int n) {
    return '$n sort olvasott';
  }

  @override
  String aiDidCompute(int n) {
    return 'számolt: $n eredménysor';
  }

  @override
  String get aiDidExplain => 'megnézett egy képletet';

  @override
  String get aiDidNot => 'nem kapott semmit';

  @override
  String get sumMake => 'Összesítés és diagram';

  @override
  String sumName(String name) {
    return '$name összesítése';
  }

  @override
  String sumOf(String name) {
    return 'Ebből: $name';
  }

  @override
  String get sumBy => 'Csoportok:';

  @override
  String get sumAcross => 'Oszlopokban:';

  @override
  String get sumShow => 'Mutassa:';

  @override
  String get sumChart => 'Diagram:';

  @override
  String get sumAdd => 'Hozzáadás';

  @override
  String get sumNone => 'semmi';

  @override
  String get sumRemove => 'Eltávolítás';

  @override
  String get sumRows => 'Sorok száma';

  @override
  String get sumFormula => 'Képlet';

  @override
  String get sumTotal => 'Összesen';

  @override
  String get sumFiltered => 'Csak a szűrt sorok';

  @override
  String get sumFilteredTip =>
      'A lap szűrője szerint, ahogy az összesítés készítésekor volt';

  @override
  String get sumGone =>
      'A lapot, amelyből ez az összesítés készült, törölték. Visszavonással visszahozható.';

  @override
  String sumMore(int shown, int count) {
    return 'Az első $shown sor látszik, összesen $count van.';
  }

  @override
  String get partYear => 'évenként';

  @override
  String get partQuarter => 'negyedévenként';

  @override
  String get partMonth => 'havonként';

  @override
  String get partWeek => 'hetenként';

  @override
  String get partDay => 'naponként';

  @override
  String get chartBars => 'Sávok: hosszabb nevekhez';

  @override
  String get chartColumns => 'Oszlopok: egymás mellett';

  @override
  String get chartLines => 'Vonal: hogyan változott';

  @override
  String get chartShares => 'Részek: az egész mekkora része';

  @override
  String get chartSave => 'A diagram mentése képként…';

  @override
  String get chartOthers => 'A többi';

  @override
  String chartRest(int n) {
    return 'A legutolsó $n csoport együtt szerepel.';
  }

  @override
  String chartFirst(int n, int all) {
    return 'A diagramon az első $n csoport látszik a(z) $all közül.';
  }

  @override
  String chartSeries(int n, int all) {
    return 'A diagramon az első $n oszlop látszik a(z) $all közül.';
  }

  @override
  String chartUndated(int n) {
    return 'Dátum nélküli csoport nincs a diagramon: $n.';
  }

  @override
  String get chartNothing =>
      'Ebből nem rajzolható diagram: szám és legalább egy csoport kell hozzá.';

  @override
  String errTooManyGroups(int limit) {
    return 'Túl sok csoport lenne (legfeljebb $limit). Csoportosítson olyasmi szerint, ami többször fordul elő.';
  }

  @override
  String errTooManyAcross(int count, int limit) {
    return 'Oszlopokban túl sok lenne ($count, legfeljebb $limit). Tegye inkább a csoportok közé.';
  }

  @override
  String get errIsASummary => 'Ez a lap maga is összesítés.';

  @override
  String get errNoColumnsYet => 'Ezen a lapon még nincs oszlop.';

  @override
  String get diffMenu => 'Összehasonlítás egy fájllal…';

  @override
  String get diffLook => 'Mi változott';

  @override
  String diffTitle(String then) {
    return 'Eltérések ehhez képest: $then';
  }

  @override
  String get diffNew => 'új';

  @override
  String get diffGone => 'törölt';

  @override
  String get diffChanged => 'változott';

  @override
  String get diffSame => 'ugyanaz';

  @override
  String diffColumn(String name) {
    return '$name oszlop';
  }

  @override
  String diffNamed(String name) {
    return 'korábbi neve: $name';
  }

  @override
  String get diffTyped => 'beírt értékek';

  @override
  String diffRow(int n) {
    return '$n. sor';
  }

  @override
  String get diffBack => 'Visszaállítás';

  @override
  String get diffBring => 'Visszahozás';

  @override
  String get diffRemove => 'Eltávolítás';

  @override
  String get diffComputed => 'számított';

  @override
  String get diffComputedTip =>
      'Attól változott, amiből számolódik: azt lehet visszaállítani.';

  @override
  String get diffSheetNew => 'Ez a lap akkor még nem volt.';

  @override
  String diffSheetGone(String then) {
    return 'Ez a lap csak ebben van meg: $then.';
  }

  @override
  String get diffSummary => 'Az összesítés mást mutat, mint akkor.';

  @override
  String diffCount(int fresh, int gone, int changed, int same) {
    return '$fresh új, $gone törölt, $changed változott sor; $same ugyanaz.';
  }

  @override
  String diffBy(String name) {
    return 'A sorokat ez az oszlop párosítja: $name.';
  }

  @override
  String get diffWhole =>
      'Egyik oszlop sem különbözteti meg a sorokat, ezért csak a teljesen egyformák párosíthatók.';

  @override
  String get diffNote =>
      'Ami visszaáll, egy visszavonással megint a mostani lesz. A formázást és a sorok sorrendjét nem hasonlítja össze.';

  @override
  String get errCannotComeBack =>
      'Ez már nincs meg a munkafüzetben, ezért nem hozható vissza.';

  @override
  String get pagesMenu => 'Címkék és levelek a sorokból';

  @override
  String get pageNew => 'Új oldal';

  @override
  String get pageNewMenu => 'Új címke vagy levél…';

  @override
  String get pageName => 'Neve';

  @override
  String get pageSize => 'Méret';

  @override
  String get pageWhole => 'Minden sorból egy egész oldal';

  @override
  String pageLabels(int n, String mm) {
    return '$n címke egy lapon ($mm mm)';
  }

  @override
  String get pageOwn => 'Saját méret';

  @override
  String get pageAcross => 'Egymás mellett';

  @override
  String get pageDown => 'Egymás alatt';

  @override
  String get pageMarginX => 'Margó oldalt, mm';

  @override
  String get pageMarginY => 'Margó felül, mm';

  @override
  String get pageGapX => 'Köz oldalt, mm';

  @override
  String get pageGapY => 'Köz alul, mm';

  @override
  String get pagePad => 'Belső margó, mm';

  @override
  String get pageColumn => 'Oszlop';

  @override
  String get pageToday => 'ma';

  @override
  String get pageHint => 'Szöveg; az oszlopok nevei kapcsos zárójelben állnak';

  @override
  String get pageText => 'Szöveg';

  @override
  String get pageLine => 'Vonal';

  @override
  String get pageSpace => 'Üres sor';

  @override
  String get pageUp => 'Feljebb';

  @override
  String get pageAll => 'Minden látható sorból, nem csak a kijelöltekből';

  @override
  String pageRows(int n) {
    return '$n sor, mindegyik új oldalon kezdődik.';
  }

  @override
  String pageSheets(int n, int sheets) {
    return '$n címke $sheets lapon.';
  }

  @override
  String pageCut(int n) {
    return '$n címkére nem fér rá minden: legyen kisebb a betű vagy kevesebb a sor.';
  }

  @override
  String get pageDelete => 'Az oldal törlése';

  @override
  String errOpenBrace(String example) {
    return 'A kapcsos zárójel nincs bezárva: így kell írni: $example.';
  }

  @override
  String get errPageSize => 'Ekkora címkék nem férnek a papírra.';

  @override
  String get errPageLong => 'Ez túl sok egy oldalnak.';

  @override
  String get catLookup => 'Más lapok és sorok';

  @override
  String errNotThere(String value, String sheet, String name) {
    return '„$value” nincs a(z) $sheet lap „$name” oszlopában.';
  }

  @override
  String errNeedsWhole(String example) {
    return 'Itt egy teljes oszlop kell, például $example.';
  }

  @override
  String get errOtherSheet =>
      'Ezeknek ugyanannak a lapnak az oszlopai kell lenniük.';

  @override
  String get ruleFrom => 'Csak ami ebben az oszlopban szerepel';

  @override
  String get ruleFromNone => 'Bármi lehet';

  @override
  String get ruleFromHint => 'Ha ott egy érték új nevet kap, itt is azt kapja.';

  @override
  String get bringOver => 'Másik oszlop áthozása…';

  @override
  String bringOverOf(String sheet) {
    return 'Mit hozzunk át innen: $sheet?';
  }

  @override
  String get choicesShow => 'Választható értékek';

  @override
  String get addCalculation => 'Új számolólap';

  @override
  String calculationName(int n) {
    return 'Számolás $n';
  }

  @override
  String get mergeCells => 'Cellák egyesítése';

  @override
  String get unmergeCells => 'Egyesítés megszüntetése';

  @override
  String get mergeLoses => 'Csak az első cella értéke marad meg';

  @override
  String mergeLosesText(int n) {
    String _temp0 = intl.Intl.pluralLogic(
      n,
      locale: localeName,
      other:
          'Az egyesítendő cellák közül még $n cellában van valami. Ezek kiürülnek. A visszavonás visszahozza őket.',
    );
    return '$_temp0';
  }

  @override
  String get mergeAnyway => 'Egyesítés';

  @override
  String get borderAround => 'Körben';

  @override
  String get borderAroundThick => 'Körben, vastag';

  @override
  String errNoCellsHere(String example) {
    return 'Itt az oszlopok nevével lehet számolni, például így: $example. Cellanevek (B3) a számolólapon vannak.';
  }

  @override
  String get errNoCell =>
      'A képlet olyan cellát nevez meg, amely már nincs meg.';

  @override
  String get errIsFree =>
      'Ez a számolólapon nem használható, csak az adatlapokon.';

  @override
  String get errOnlyFree => 'Ez csak a számolólapon használható.';

  @override
  String get srcAdd => 'Adatforrás…';

  @override
  String get srcTitle => 'Adatok máshonnan';

  @override
  String get srcText =>
      'Egy másik munkafüzet vagy adatbázis táblája külön lapon jelenik meg. Csak olvasható, és a forrásba semmi nem kerül, hacsak nem munkára nyit meg egy táblát.';

  @override
  String get srcBook => 'Másik munkafüzet';

  @override
  String get srcHost => 'Szerver';

  @override
  String get srcPort => 'Port';

  @override
  String get srcDatabase => 'Adatbázis';

  @override
  String get srcUser => 'Felhasználó';

  @override
  String get srcKeep => 'A jelszó maradjon meg a rendszer kulcstárában';

  @override
  String get srcVerify => 'Titkosítva, ellenőrzött szerverrel';

  @override
  String get srcUnverified => 'Titkosítva, a szerver ellenőrzése nélkül';

  @override
  String get srcOff => 'Titkosítás nélkül';

  @override
  String get srcWeak =>
      'Így más is kiadhatja magát a szervernek. Csak megbízható hálózaton használja.';

  @override
  String get srcPlain =>
      'A jelszó és az adatok olvashatóan mennek át a hálózaton.';

  @override
  String get srcChooseFile => 'Fájl kiválasztása…';

  @override
  String get srcConnect => 'Csatlakozás';

  @override
  String get srcWhich => 'Melyik tábla?';

  @override
  String get srcWhichSheet => 'Melyik lap?';

  @override
  String get srcNothing => 'Nincs itt olyasmi, ami megjeleníthető.';

  @override
  String get srcSearch => 'Keresés a nevek között';

  @override
  String get srcEvery => 'Újraolvasás';

  @override
  String get srcNever => 'csak kérésre';

  @override
  String srcMinutes(int n) {
    return '$n percenként';
  }

  @override
  String get srcHour => 'óránként';

  @override
  String get srcDay => 'naponta';

  @override
  String get srcShow => 'Megjelenítés';

  @override
  String srcRows(int n) {
    return '$n sor érkezett.';
  }

  @override
  String srcLeftOut(String names) {
    return 'Nem jeleníthető meg, ezért kimaradt: $names.';
  }

  @override
  String srcUnfit(int n) {
    return '$n érték nem illett az oszlopába, ott üres a cella.';
  }

  @override
  String srcFrom(String place, String when) {
    return 'Forrás: $place · $when állapot · itt csak olvasható';
  }

  @override
  String get srcRefresh => 'Frissítés';

  @override
  String get srcReading => 'Olvasás…';

  @override
  String get srcMore => 'Az adatforrás beállításai';

  @override
  String get srcMove => 'A fájl máshol van…';

  @override
  String get srcUnlink => 'Leválasztás a forrásról';

  @override
  String get srcSame => 'Nem változott semmi.';

  @override
  String srcRenewed(int a, int b, int c) {
    return 'Új: $a, változott: $b, törölt: $c.';
  }

  @override
  String get srcNotAgreed =>
      'Erről a gépről még senki nem csatlakozott ide. Csak akkor engedélyezze, ha ismeri a forrást.';

  @override
  String get srcAllow => 'Csatlakozás engedélyezése';

  @override
  String srcStale(String why) {
    return 'Nem sikerült frissíteni: $why';
  }

  @override
  String srcPassword(String place) {
    return 'Jelszó ide: $place';
  }

  @override
  String get errFromSource =>
      'Ez adatforrásból jön, itt nem módosítható. Mellé felvehet saját oszlopot.';

  @override
  String get errUnreachable =>
      'A forrás most nem érhető el. Az utolsó másolat megmaradt.';

  @override
  String get errNoFile => 'A fájl nincs a helyén. Az utolsó másolat megmaradt.';

  @override
  String get errLoginRefused =>
      'A szerver nem fogadta el a felhasználónevet vagy a jelszót.';

  @override
  String get errNeedsPassword => 'Jelszó kell hozzá.';

  @override
  String get errNoDatabase => 'Nincs ilyen nevű adatbázis a szerveren.';

  @override
  String get errNoTable => 'A tábla vagy a lap már nincs a forrásban.';

  @override
  String get errNoRight => 'Ennek a felhasználónak nincs joga olvasni.';

  @override
  String get errNotSecure =>
      'Nem jött létre biztonságos kapcsolat: a szerver nem titkosít, vagy nem igazolja, hogy ő az.';

  @override
  String errDatabaseSaid(String said) {
    return 'Az adatbázis hibát jelzett: $said';
  }

  @override
  String get errNoKeychain =>
      'A jelszót nem sikerült a kulcstárba tenni. A program bezárásáig megjegyzem.';

  @override
  String errSourceRows(int n) {
    return 'Legfeljebb $n sor olvasható be. Kérjen az adatbázis gazdájától szűkebb nézetet.';
  }

  @override
  String get srcWork =>
      'Ezen a táblán dolgozom: amit itt beírok, az az adatbázisba is bekerül';

  @override
  String get srcWorkText =>
      'Csak a módosított cellák kerülnek át, és csak akkor, ha közben más nem írta át őket. Sorokat felvenni és törölni itt nem lehet.';

  @override
  String srcWorkFrom(String place, String when) {
    return 'Adatbázis: $place · $when állapot · amit beír, oda is bekerül';
  }

  @override
  String srcWaits(int n) {
    return '$n cella vár küldésre';
  }

  @override
  String srcReview(int n) {
    return 'Átnézendő: $n';
  }

  @override
  String get srcReviewTitle => 'Átnézendő módosítások';

  @override
  String get srcReviewText =>
      'Ezek a saját módosításai nem kerültek be az adatbázisba. A cellákban most az látszik, ami az adatbázisban van.';

  @override
  String get srcMine => 'Az öné';

  @override
  String get srcTheirs => 'Most ez van ott';

  @override
  String get srcOverwrite => 'Felülírás az enyémmel';

  @override
  String get srcTryAgain => 'Újra';

  @override
  String get srcLetGo => 'Maradjon, ami ott van';

  @override
  String get srcLetGoAll => 'Mindenhol maradjon, ami ott van';

  @override
  String get srcFirst => 'Közben más is módosította.';

  @override
  String get srcRowGone => 'A sort közben törölték.';

  @override
  String srcRefused(String why) {
    return 'Az adatbázis nem fogadta el: $why';
  }

  @override
  String get srcEmpty => '(üres)';

  @override
  String get errItsRows =>
      'Ez egy adatbázis táblája: sorokat felvenni és törölni itt nem lehet.';

  @override
  String get errItsKey =>
      'Ezt az oszlopot az adatbázis nem engedi módosítani, mert ez azonosítja a sort, vagy ott számítódik.';

  @override
  String get errNoKey =>
      'Ennek a táblának nincs kulcsa, ezért csak olvasásra nyitható meg.';

  @override
  String get aiPanel => 'Asszisztens';

  @override
  String aiWaits(int n) {
    return '$n javasolt változás vár Önre. Amíg el nem fogadja, semmi sem módosul.';
  }

  @override
  String get aiReview => 'Átnézem';

  @override
  String aiReviewCount(int n) {
    return '$n javaslat átnézése';
  }

  @override
  String aiMade(String who) {
    return '$who töltötte ki: átnéztem';
  }

  @override
  String aiDidPropose(int n) {
    return '$n változást javasolt';
  }

  @override
  String get aiDidStatus => 'megnézte, mi lett a javaslataival';

  @override
  String get aiSetUpText =>
      'Az asszisztens válaszol a munkafüzetről szóló kérdésekre, képletet ír és magyaráz, értékeket tesz rendbe és tölt ki. Ki van kapcsolva, amíg ki nem választja, ki válaszoljon: egy szolgáltató a saját kulcsával, vagy egy modell ezen a gépen.';

  @override
  String get aiSetUp => 'Beállítás…';

  @override
  String get aiLetHere =>
      'A modell ezen a gépen fut, semmi sem hagyja el. Olvashatja a munkafüzetet, módosítani csak az Ön jóváhagyásával tudja.';

  @override
  String aiLetThere(String who) {
    return 'Amit kérdez, és amit a válaszhoz elolvas, a szolgáltatóhoz kerül ($who): lapok és oszlopok neve, sorok, összegek, képletek. Az „Asszisztensek nem kapják meg” jelölésű oszlopok soha. Minden olvasás naplóba kerül (Fájl, Asszisztensek). Módosítani csak az Ön jóváhagyásával tud.';
  }

  @override
  String get aiLet => 'Olvashatja ezt a munkafüzetet';

  @override
  String get aiLetNot => 'Ne olvassa többé ezt a munkafüzetet';

  @override
  String get aiCan => 'Kérdezzen, vagy kezdje valamelyikkel:';

  @override
  String get aiDoAsk => 'Kérdés az adatokról';

  @override
  String get aiSayAsk => 'Mennyi összesen ';

  @override
  String get aiDoFormula => 'Képlet írása';

  @override
  String get aiSayFormula => 'Írj képletet, amely kiszámolja, hogy ';

  @override
  String get aiDoExplain => 'Képlet magyarázata';

  @override
  String get aiSayExplain => 'Magyarázd el ennek az oszlopnak a képletét.';

  @override
  String get aiDoTidy => 'Oszlop rendbetétele';

  @override
  String get aiSayTidy => 'Tedd egységessé az írásmódot ebben az oszlopban.';

  @override
  String get aiDoFill => 'Üres cellák kitöltése';

  @override
  String get aiSayFill =>
      'Töltsd ki az üres cellákat ebben az oszlopban a többi oszlop alapján.';

  @override
  String get aiDoBuild => 'Új lap felépítése';

  @override
  String get aiSayBuild => 'Készíts egy lapot ehhez: ';

  @override
  String get aiAsk => 'Kérdés vagy kérés';

  @override
  String get aiSend => 'Küldés';

  @override
  String get aiStop => 'Leállítás';

  @override
  String get aiAnew => 'Új beszélgetés';

  @override
  String get aiSettings => 'Ki válaszol';

  @override
  String get aiHere => 'ezen a gépen';

  @override
  String aiUsed(int used) {
    return '$used token ebben a hónapban';
  }

  @override
  String aiUsedOf(int used, int limit) {
    return '$used / $limit token ebben a hónapban';
  }

  @override
  String get aiWhoClaude => 'Az Anthropictól, saját API-kulccsal';

  @override
  String get aiWhoOpenai => 'Saját API-kulccsal';

  @override
  String get aiWhoHere => 'Modell ezen a gépen';

  @override
  String get aiWhoHereText =>
      'Ollama, LM Studio vagy hasonló program. Semmi sem hagyja el a gépet.';

  @override
  String get aiWhoOther => 'Más szolgáltató';

  @override
  String get aiWhoOtherText =>
      'Amelyik az OpenAI felületét érti: a cég saját szervere is lehet.';

  @override
  String get aiAddress => 'Cím';

  @override
  String get aiKey => 'API-kulcs';

  @override
  String get aiKeyHad => 'Van már kulcs. Üresen hagyva az marad.';

  @override
  String get aiKeyKeep => 'Megőrzés a rendszer kulcstárában';

  @override
  String get aiModel => 'Modell';

  @override
  String get aiModels => 'Modellek lekérése';

  @override
  String get aiModelsPick => 'Választás';

  @override
  String get aiLimit => 'Havi keret tokenben';

  @override
  String get aiLimitText =>
      'Ha elfogyott, a következő hónapig nem kérdez. Üresen: nincs keret. Egy token nagyjából egy rövid szó, az árát a szolgáltató szabja meg.';

  @override
  String get aiOff => 'Kikapcsolás';

  @override
  String get propTitle => 'Javasolt változások';

  @override
  String get propText =>
      'Csak az történik meg, amit elfogad. Egyetlen visszavonással az egész visszavonható.';

  @override
  String propStaleLeft(int n) {
    return '$n cella időközben megváltozott, ezek maradtak, ahogy voltak.';
  }

  @override
  String get propStale => 'Időközben megváltozott vagy eltűnt.';

  @override
  String get propAll => 'Mind elfogadása';

  @override
  String propSome(int n) {
    return '$n elfogadása';
  }

  @override
  String get propDecline => 'Mind elvetése';

  @override
  String get propLater => 'Később';

  @override
  String get propSheet => 'Új lap';

  @override
  String propColumn(String kind) {
    return 'Új oszlop ($kind)';
  }

  @override
  String get propRename => 'Oszlop átnevezése';

  @override
  String propRules(String column) {
    return '$column: szabályok';
  }

  @override
  String propFormula(String column) {
    return '$column: képlet';
  }

  @override
  String propBelow(String column) {
    return '$column: az oszlop alatt';
  }

  @override
  String propCell(String column, int row) {
    return '$column, $row. sor';
  }

  @override
  String get propRow => 'Új sor';

  @override
  String propGone(int row) {
    return '$row. sor törlése';
  }

  @override
  String get propRequired => 'kötelező';

  @override
  String propGives(String values) {
    return 'Az első sorokban: $values';
  }

  @override
  String get propEmpty => '(üres)';

  @override
  String errAiKey(String why) {
    return 'A szolgáltató nem fogadta el a kulcsot. $why';
  }

  @override
  String get errAiPaid => 'A szolgáltatónál rendezni kell a fizetést.';

  @override
  String errAiNoModel(String why) {
    return 'Nincs ilyen modell vagy cím a szolgáltatónál. $why';
  }

  @override
  String errAiBusy(String why) {
    return 'A szolgáltató most túlterhelt, vagy elfogyott nála a keret. Próbálja meg később. $why';
  }

  @override
  String get errAiLimit => 'Elfogyott a havi keret. A beállításoknál emelhető.';

  @override
  String errAiUnreachable(String why) {
    return 'Nem érhető el. $why';
  }

  @override
  String get errAiRefused =>
      'A modell ezt nem vállalta. Fogalmazza át a kérést.';

  @override
  String get errAiCut =>
      'A válasz túl hosszú lett volna. Kérje kisebb részletekben.';

  @override
  String get errAiTurns =>
      'Túl sokáig dolgozott rajta, ezért leállt. Kérje kisebb részletekben.';

  @override
  String get errAiStopped => 'Leállítva.';

  @override
  String get errAiAddress =>
      'A cím https:// kezdetű legyen, vagy egy program ezen a gépen.';

  @override
  String get errAiNobody => 'Nincs kiválasztva, ki válaszoljon.';

  @override
  String get errAiNotLet => 'Az asszisztens nem olvashatja ezt a munkafüzetet.';

  @override
  String get errAiAnswering => 'Még az előzőre válaszol.';

  @override
  String errAiFailed(String why) {
    return 'A szolgáltató hibát jelzett. $why';
  }

  @override
  String get errNeedsAnother => 'Olyanra épül, amelyet nem fogadott el.';

  @override
  String get share => 'Megosztás';

  @override
  String get shareMenu => 'Megosztás…';

  @override
  String get peopleMenu => 'Kik látják…';

  @override
  String get shareTitle => 'Munkafüzet megosztása';

  @override
  String get shareText =>
      'A többiek ugyanebben a munkafüzetben dolgozhatnak, mindenki a saját gépén. Akit meghív, az egész munkafüzetet látja. A mostani fájl megmarad, de a megosztott munkafüzet ettől külön él tovább.';

  @override
  String get shareName => 'A munkafüzet neve';

  @override
  String get sharePerson => 'Az Ön neve, ahogy a többiek látják';

  @override
  String get shareHere => 'Erről a gépről';

  @override
  String get shareHereText =>
      'A többiek akkor érik el, amikor ez a gép be van kapcsolva, és fut rajta a program.';

  @override
  String get shareThere => 'Egy mindig bekapcsolt gépről';

  @override
  String get shareThereText =>
      'Ahhoz a géphez hivatkozás kell attól, aki üzemelteti.';

  @override
  String get shareLink => 'Hivatkozás';

  @override
  String get sharedState => 'Megosztva';

  @override
  String get sharedTitle => 'Megosztott munkafüzetek';

  @override
  String get sharedForget => 'Eltávolítás erről a gépről';

  @override
  String sharedForgetTitle(String name) {
    return 'Eltávolítja erről a gépről: $name?';
  }

  @override
  String get sharedForgetText =>
      'A többieknél megmarad. Ami innen még nem jutott el hozzájuk, az elvész. Visszatérni új meghívóval lehet.';

  @override
  String get join => 'Csatlakozás';

  @override
  String get joinMenu => 'Csatlakozás hivatkozással…';

  @override
  String get joinTitle => 'Csatlakozás megosztott munkafüzethez';

  @override
  String get joinText =>
      'Illessze be a hivatkozást, amelyet kapott. A munkafüzet erre a gépre másolódik.';

  @override
  String get peopleTitle => 'Emberek és eszközök';

  @override
  String get roleOwner => 'Tulajdonos';

  @override
  String get roleEditor => 'Szerkesztő';

  @override
  String get personInvited => 'Meghívva, még nem csatlakozott';

  @override
  String get invite => 'Meghívás';

  @override
  String get inviteWhom => 'Kit hív meg?';

  @override
  String get inviteText =>
      'A meghívott az egész munkafüzetet látja, bármi a szerepköre. Amit egyszer látott, azt később nem lehet visszavenni.';

  @override
  String get inviteDevice => 'Hivatkozás még egy eszközhöz';

  @override
  String inviteMade(String name) {
    return 'Küldje el ezt a hivatkozást neki: $name. Egyszer használható, 7 napig, és aki megkapja, be tud lépni vele.';
  }

  @override
  String get inviteCopy => 'Hivatkozás másolása';

  @override
  String get drop => 'Kizárás';

  @override
  String dropPerson(String name) {
    return 'Kizárja: $name?';
  }

  @override
  String get dropText =>
      'Többé nem kap semmit, és amit módosít, az nem jut el ide. Ami már a gépén van, az ott marad.';

  @override
  String hubHere(int port) {
    return 'Ez a munkafüzet erről a gépről van megosztva ($port-es kapu).';
  }

  @override
  String get end => 'Megosztás befejezése';

  @override
  String get endTitle => 'Befejezi a megosztást?';

  @override
  String get endText =>
      'Senki sem kap többé módosítást. Az eddigi másolatok mindenkinél megmaradnak, az Öné is, de csak nézni lehet őket. Saját munkafüzetként bárki elmentheti.';

  @override
  String get errNotALink => 'Ez nem idevaló hivatkozás.';

  @override
  String get errInvitationUsed =>
      'Ezt a meghívót már felhasználták. Kérjen másikat.';

  @override
  String get errInvitationLate => 'Ez a meghívó lejárt. Kérjen másikat.';

  @override
  String get errInvitationUnknown =>
      'Ez a meghívó nem érvényes. Lehet, hogy azóta újat adtak helyette.';

  @override
  String get errHubUnreachable =>
      'A megosztó gép nem érhető el. Nézze meg, hogy be van-e kapcsolva, fut-e rajta a program, és egy hálózaton vannak-e.';

  @override
  String get errNotOwner => 'Ezt csak a munkafüzet tulajdonosa teheti meg.';

  @override
  String get errLastOwner => 'Egy tulajdonosnak maradnia kell.';

  @override
  String get errPort =>
      'A kaput egy másik program használja, ezért a többiek most nem érik el a munkafüzetet.';

  @override
  String errHub(String why) {
    return 'A megosztó gép hibát jelzett: $why';
  }

  @override
  String get errHubDisk =>
      'A megosztó gépen a lemezzel van baj, talán megtelt.';

  @override
  String get errShared =>
      'Megosztott munkafüzetnél ez nem lehetséges. Mentsen belőle másolatot.';

  @override
  String get inviteCopied => 'Másolva';

  @override
  String get syncOffline => 'Offline';

  @override
  String syncOfflineWaits(int n) {
    return 'Offline, $n módosítás vár';
  }

  @override
  String get syncShutOut =>
      'A megosztó számítógép nem engedi be ezt az eszközt';

  @override
  String unsentWaits(int n) {
    return '$n saját módosítása nem került be a közös munkafüzetbe.';
  }

  @override
  String get unsentText =>
      'Ezek a saját módosításai nem kerültek be a közös munkafüzetbe. A táblázatban az látszik, ami a többieknél is van.';

  @override
  String get unsentGone =>
      'A sort közben valaki törölte. Ez volt benne az önnél:';

  @override
  String get unsentKept =>
      'Ön törölte a sort, de közben valaki módosította, ezért megmaradt.';

  @override
  String get unsentLater =>
      'Ezt a lapot vagy oszlopot önnél később más is módosította, az övé maradt.';

  @override
  String unsentRefused(String why) {
    return 'A közös munkafüzet nem fogadta el: $why';
  }

  @override
  String get unsentShow => 'Megmutatás';

  @override
  String get unsentPutBack => 'Sor visszatétele';

  @override
  String get unsentDelete => 'Törlés mégis';

  @override
  String get unsentOverAll => 'Mind az enyém legyen';

  @override
  String get roleContributor => 'Beküldő';

  @override
  String get roleReader => 'Olvasó';

  @override
  String get roleOwnerText =>
      'Mindent módosíthat, és ő dönt arról, ki férhet hozzá.';

  @override
  String get roleEditorText => 'Mindent módosíthat.';

  @override
  String get roleContributorText =>
      'Mindent lát, és az űrlappal új sorokat vihet fel.';

  @override
  String get roleReaderText => 'Mindent lát, de semmit sem módosíthat.';

  @override
  String get roleSet => 'Szerepkör';

  @override
  String get mayRead => 'Ezt a munkafüzetet Ön csak olvashatja.';

  @override
  String get mayAdd =>
      'Ehhez a munkafüzethez Ön új sorokat adhat, az űrlappal.';

  @override
  String overEnded(String when) {
    return 'Ezt a munkafüzetet már nem osztják meg ($when óta). Ez az Ön másolata, csak nézni lehet. Ha folytatná, mentse saját munkafüzetként.';
  }

  @override
  String overOut(String when) {
    return 'A megosztó számítógép már nem engedi be ezt az eszközt ($when óta). Ez az Ön másolata, csak nézni lehet.';
  }

  @override
  String get overState => 'Már nem megosztott';

  @override
  String get pauseMenu => 'Élő frissítés szüneteltetése';

  @override
  String get syncPaused => 'Szünetel';

  @override
  String syncPausedWaits(int n) {
    return 'Szünetel, $n módosítás vár';
  }

  @override
  String get errRole => 'Az Ön szerepkörével ezt nem lehet.';

  @override
  String get errNotShared => 'Ezt a munkafüzetet már nem osztják meg.';

  @override
  String get changesMenu => 'Ki mit módosított…';

  @override
  String get changesCell => 'Ki módosította…';

  @override
  String get changesTitle => 'Ki mit módosított';

  @override
  String changesOf(String name) {
    return 'Ki módosította: $name';
  }

  @override
  String get changesNone => 'A megosztás óta nem módosult.';

  @override
  String get changesMore => 'Korábbiak';

  @override
  String get didSomebody => 'A megosztó számítógép';

  @override
  String get didRowNew => 'új sor';

  @override
  String get didRowGone => 'törölte a sort';

  @override
  String get didCells => 'módosította';

  @override
  String didOwnFormula(String value) {
    return '$value (képlettel)';
  }

  @override
  String didSheetNew(String name) {
    return 'új munkalap: $name';
  }

  @override
  String didSheetGone(String name) {
    return 'törölte a munkalapot: $name';
  }

  @override
  String didSheetBack(String name) {
    return 'visszahozta a munkalapot: $name';
  }

  @override
  String didSheetNamed(String was, String name) {
    return 'átnevezte a munkalapot: $was → $name';
  }

  @override
  String didColumnNew(String name) {
    return 'új oszlop: $name';
  }

  @override
  String didColumnGone(String name) {
    return 'törölte az oszlopot: $name';
  }

  @override
  String didColumnBack(String name) {
    return 'visszahozta az oszlopot: $name';
  }

  @override
  String didColumnNamed(String was, String name) {
    return 'átnevezte az oszlopot: $was → $name';
  }

  @override
  String didFormula(String name) {
    return 'módosította az oszlop képletét: $name';
  }

  @override
  String didJoined(String name, String role) {
    return '$name csatlakozott ($role)';
  }

  @override
  String didInvited(String name, String role) {
    return 'meghívta: $name ($role)';
  }

  @override
  String didShutOut(String name) {
    return 'kizárta: $name';
  }

  @override
  String didRole(String name, String was, String role) {
    return '$name szerepköre: $was → $role';
  }

  @override
  String unsentFirstBy(String who, String when) {
    return '$who előbb írta át ezt a cellát ($when).';
  }

  @override
  String get unsentLocked => 'Időközben zárolták, ezért nem módosult.';

  @override
  String get unsentRole => 'Ezt az Ön szerepkörével már nem lehet módosítani.';

  @override
  String get presenceMenu => 'A többiek lássák, hol vagyok';

  @override
  String hereAt(String name, String sheet) {
    return '$name: $sheet';
  }

  @override
  String hereWrites(String name, String sheet) {
    return '$name ír: $sheet';
  }

  @override
  String get liveMenu => 'Élő frissítés';

  @override
  String get aboutThis => 'Névjegy és licencek';

  @override
  String aboutVersion(String v) {
    return '$v verzió';
  }

  @override
  String get aboutFree =>
      'Szabad szoftver a GNU Affero General Public License 3.0 alatt, garancia nélkül.';

  @override
  String get aboutSource => 'Forráskód';

  @override
  String get aboutProblem => 'Hiba bejelentése';

  @override
  String get aboutLicences => 'Licencek';

  @override
  String get updateOn => 'Új verziók keresése';

  @override
  String get updateOnText =>
      'Naponta egyszer kérdezi meg, és semmit nem küld Önről vagy a munkafüzeteiről. Kérés nélkül semmit nem telepít.';

  @override
  String get updateLook => 'Keresés most';

  @override
  String get updateNewest => 'Ez a legújabb verzió.';

  @override
  String updateOut(String v) {
    return 'Megjelent a(z) $v verzió.';
  }

  @override
  String updateComing(String v, int p) {
    return 'A(z) $v verzió letöltése: $p%';
  }

  @override
  String updateReady(String v) {
    return 'A(z) $v verzió készen áll. A program többi ablakát előbb zárja be.';
  }

  @override
  String get updateNews => 'Újdonságok';

  @override
  String get updateGet => 'Frissítés';

  @override
  String get updateByHand => 'Letöltés';

  @override
  String get updateStop => 'Leállítás';

  @override
  String get updateRestart => 'Újraindítás';

  @override
  String get updateNotNow => 'Most nem';

  @override
  String get errUpdateUnreachable => 'A letöltési kiszolgáló nem érhető el.';

  @override
  String get errUpdateNone => 'Ehhez a rendszerhez kézzel kell letölteni.';

  @override
  String get errUpdateMoved =>
      'Előbb húzza a programot az Alkalmazások mappába, és onnan nyissa meg.';

  @override
  String errUpdate(String why) {
    return 'A frissítés nem sikerült: $why';
  }

  @override
  String get templateMoney => 'Bevétel és kiadás';

  @override
  String get templateTasks => 'Feladatok';

  @override
  String get guide => 'Útmutató';

  @override
  String get filesHere => 'Ezen az eszközön';

  @override
  String get filesInBrowser => 'Ebben a böngészőben';

  @override
  String get filesInBrowserText =>
      'Ezek a munkafüzetek ebben a böngészőben vannak, ezen a gépen, és sehol máshol. Töltse le, amit nem szeretne elveszíteni.';

  @override
  String get giveSend => 'Másolat küldése vagy mentése…';

  @override
  String get giveDownload => 'Másolat letöltése';

  @override
  String get fileDelete => 'Fájl törlése';

  @override
  String fileDeleteTitle(String name) {
    return 'Törli ezt: „$name”?';
  }

  @override
  String get fileDeleteText =>
      'A munkafüzet innen végleg törlődik. Amit máshová küldött vagy mentett belőle, megmarad.';

  @override
  String get saveNameTitle => 'Munkafüzet mentése';

  @override
  String get saveNameLabel => 'Név';

  @override
  String get saveNameTaken => 'Ilyen nevű már van.';

  @override
  String get errNotKnown => 'Az ilyen fájlt a program nem tudja olvasni.';

  @override
  String get errPageOver =>
      'A program egy hiba miatt leállt. Töltse be újra az oldalt: amit addig csinált, megvan.';

  @override
  String get beginBusy =>
      'A Nucleus Workbook már nyitva van a böngésző egy másik lapján. Folytassa ott, vagy zárja be, és próbálja újra itt.';

  @override
  String beginFailed(String why) {
    return 'A program nem tudott elindulni: $why';
  }

  @override
  String get beginAgain => 'Újra';

  @override
  String notKept(String why) {
    return 'A böngésző nem tudja megőrizni, amit csinál ($why). Töltsön le egy másolatot, mielőtt bezárja az oldalt.';
  }

  @override
  String get sliceNew => 'Új lap abból, ami látszik…';

  @override
  String get sliceNewTitle => 'Lap néhány sorból';

  @override
  String get sliceName => 'A lap neve';

  @override
  String get sliceEdit => 'Mit mutasson ez a lap…';

  @override
  String sliceText(String name) {
    return 'A sorai a(z) „$name” lap sorai: amit az egyikbe ír, a másikban is ott van.';
  }

  @override
  String sliceRows(String name) {
    return 'Melyik sorok, „$name” szerint';
  }

  @override
  String sliceOf(String name) {
    return 'A(z) „$name” lap néhány sora';
  }

  @override
  String sliceHas(String text) {
    return 'tartalmazza: „$text”';
  }

  @override
  String get errSharedBefore =>
      'Ezt a munkafüzetet egy régebbi változat osztotta meg, amely ezt nem tudja továbbadni a többieknek. Fejezze be a megosztást, majd ossza meg újra.';

  @override
  String get errShowsNothing => 'Legalább egy oszlopnak látszania kell.';
}
