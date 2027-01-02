// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart' show PointerDeviceKind, kSecondaryButton;
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:pdf/pdf.dart' show PdfDocument;
import 'package:workbook/src/book.dart';
import 'package:workbook/src/chart.dart';
import 'package:workbook/src/desk.dart';
import 'package:workbook/src/files.dart';
import 'package:workbook/src/grid.dart';
import 'package:workbook/src/pages.dart';
import 'package:workbook/src/paper.dart';
import 'package:workbook/src/print.dart';
import 'package:workbook/src/share.dart';
import 'package:workbook/src/sheets.dart';
import 'package:workbook/src/updates.dart';
import 'package:workbook/workbook.dart';

/// The folder the pictures go to; empty: none are made (`DOCS.md`, Pictures).
const shots = String.fromEnvironment('SHOTS');

/// The dialogs of the system, answered before they are asked.
class Answers extends Files {
  String? open, save;
  final windows = <String?>[];
  @override
  Future<String?> toOpen(String kind, {bool own = true}) async => open;
  @override
  Future<String?> toSave(String name, [String as = extension]) async => save;
  @override
  Future<void> window([String? path]) async => windows.add(path);

  /// What would have gone to the system's reader.
  Uint8List? printed;
  @override
  Future<void> print(String name, Uint8List pdf) async => printed = pdf;
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  late Directory dir, data;
  late Answers answers;

  setUp(() {
    // A window that is covered or hidden gets no frames, and a test would wait
    // for one: it is not told that it is.
    SystemChannels.lifecycle.setMessageHandler(null);
    WidgetsBinding.instance.handleAppLifecycleStateChanged(AppLifecycleState.resumed);
    // Its path is seen in some pictures: there it is the same each time.
    dir = shots.isEmpty
        ? Directory(Directory.systemTemp.createTempSync('workbook').resolveSymbolicLinksSync())
        : (Directory('/private/tmp/nucleus-workbook-pictures/Files')..createSync(recursive: true));
    // The program's own is another for each test: a hub may still be running in the last one's.
    data = Directory.systemTemp.createTempSync('workbook');
    Core.ask('desk.at', {'folder': '${data.path}/data'});
    Files.of = answers = Answers();
    pause = const Duration(milliseconds: 100);
    // A clipboard of the test's own: the user's is left alone.
    Object? clipboard;
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') clipboard = (call.arguments as Map)['text'];
        return call.method == 'Clipboard.getData' ? {'text': clipboard} : null;
      },
    );
  });
  tearDown(() {
    dir.deleteSync(recursive: true);
    data.deleteSync(recursive: true);
  });

  final key = GlobalKey();

  /// Until nothing moves, or half a second: a bar that shows work goes on.
  Future<void> settle(WidgetTester t) async {
    for (var i = 0; i < 20; i++) {
      await t.pump(const Duration(milliseconds: 25));
      if (!t.binding.hasScheduledFrame) return;
    }
  }

  /// The window at a size of its own, not the screen's.
  Future<void> show(
    WidgetTester t, {
    String language = 'en',
    Brightness brightness = Brightness.light,
    List<WorkbookPart> parts = const [],
    List<String> args = const [],
    Size size = const Size(1200, 760),
  }) async {
    await t.binding.setSurfaceSize(size);
    addTearDown(() => t.binding.setSurfaceSize(null));
    await t.pumpWidget(
      RepaintBoundary(
        key: key,
        child: MediaQuery(
          key: UniqueKey(),
          data: MediaQueryData(size: size, platformBrightness: brightness),
          child: WorkbookApp(locale: Locale(language), parts: parts, args: args),
        ),
      ),
    );
    await settle(t);
  }

  Future<void> picture(WidgetTester t, String name) async {
    if (shots.isEmpty) return;
    await settle(t);
    final image = await (key.currentContext!.findRenderObject()! as RenderRepaintBoundary).toImage(pixelRatio: 1.5);
    final png = await image.toByteData(format: ui.ImageByteFormat.png);
    File('$shots/$name.png').writeAsBytesSync(png!.buffer.asUint8List());
  }

  /// Until it is there: the core works beside the window.
  Future<void> until(WidgetTester t, bool Function() is_, String what) async {
    // Long enough for a machine that compiles meanwhile.
    for (final start = Stopwatch()..start(); start.elapsed < const Duration(seconds: 40);) {
      if (is_()) {
        await settle(t);
        return;
      }
      await t.pump(const Duration(milliseconds: 25));
    }
    fail('waited in vain for $what');
  }

  Future<void> see(WidgetTester t, String text) => until(t, () => find.text(text).evaluate().isNotEmpty, text);

  Future<void> tap(WidgetTester t, String text) async {
    await see(t, text);
    await t.tap(find.text(text).last);
    await t.pump(const Duration(milliseconds: 50));
  }

  /// Taps what is not found by its text, once it is there.
  Future<void> touch(WidgetTester t, Finder what) async {
    await until(t, () => what.evaluate().isNotEmpty, '$what');
    await t.tap(what);
    await t.pump(const Duration(milliseconds: 50));
  }

  /// Writes into a field of a dialog, once it is there.
  Future<void> fill(WidgetTester t, String label, String text) async {
    final field = find.widgetWithText(TextField, label);
    await until(t, () => field.evaluate().isNotEmpty, label);
    await t.enterText(field, text);
    await settle(t);
  }

  /// A file with one sheet, by the core alone.
  Future<String> made(String name, {String? password}) async {
    final b = Book.create('Sheet 1');
    if (password != null) await b.setPassword(password);
    await b.save(to: '${dir.path}/$name');
    await b.close();
    return '${dir.path}/$name';
  }

  testWidgets('the first page speaks the language, and shows what another program adds', (t) async {
    expect(Core.engineVersion(), matches(r'^\d+\.\d+\.\d+$'));
    await show(
      t,
      language: 'hu',
      parts: [WorkbookPart(onStart: (_) => const Text('a part of its own'))],
    );
    expect(find.text('Névjegy és licencek'), findsOneWidget);
    expect(find.text('a part of its own'), findsOneWidget);
    expect(find.text('Új munkafüzet'), findsOneWidget);
  });

  testWidgets('a workbook is made, saved, saves itself, and is opened again', (t) async {
    await show(t);
    await tap(t, 'New workbook');
    await see(t, 'Not saved');
    answers.save = '${dir.path}/Orders.ncwb';
    await tap(t, 'File');
    await tap(t, 'Save');
    await see(t, 'Saved');
    expect(find.text('Orders'), findsOneWidget);
    final file = File('${dir.path}/Orders.ncwb');
    final before = file.readAsBytesSync();
    // By itself, after a change.
    final book = (t.state(find.byType(DeskPage)) as dynamic).book as Book;
    book.change({'what': 'add_sheet', 'name': 'Second'});
    // The word is there for two seconds only: a slow machine may miss it.
    expect(book.unsaved, isTrue);
    await until(t, () => !book.unsaved, 'it saves itself');
    await see(t, 'Saved');
    expect(file.readAsBytesSync(), isNot(before));
    // Another goes into another window.
    await tap(t, 'File');
    await tap(t, 'New');
    expect(answers.windows, [null]);
    await tap(t, 'File');
    await tap(t, 'Close');
    await see(t, 'Recent');
    await tap(t, 'Orders');
    await see(t, 'Second');
  });

  testWidgets('what is not saved is asked about', (t) async {
    await show(t);
    await tap(t, 'New workbook');
    await see(t, 'Not saved');
    final book = (t.state(find.byType(DeskPage)) as dynamic).book as Book;
    book.change({'what': 'add_sheet', 'name': 'Second'});
    await tap(t, 'File');
    await tap(t, 'Close');
    await see(t, 'Save “Untitled” before it is closed?');
    await picture(t, 'close');
    await tap(t, 'Cancel');
    await see(t, 'Second');
    await tap(t, 'File');
    await tap(t, 'Close');
    await tap(t, "Don't save");
    await see(t, 'New workbook');
    expect(Core.ask('desk.left'), isEmpty);
  });

  testWidgets('a password is asked for until it is right', (t) async {
    final path = await made('Secret.ncwb', password: 'right');
    await show(t, args: [path]);
    await see(t, '“Secret” has a password');
    await t.enterText(find.byType(TextField), 'wrong');
    await tap(t, 'OK');
    await see(t, 'That is not the password.');
    await picture(t, 'password');
    await t.enterText(find.byType(TextField), 'right');
    await tap(t, 'OK');
    await see(t, 'Saved');
  });

  testWidgets('changed by somebody else: nothing is written over silently', (t) async {
    final path = await made('Shared.ncwb');
    final other = await made('Other.ncwb');
    await show(t, args: [path]);
    await see(t, 'Saved');
    File(other).copySync(path);
    final book = (t.state(find.byType(DeskPage)) as dynamic).book as Book;
    book.change({'what': 'add_sheet', 'name': 'Second'});
    await see(t, 'Save now');
    await picture(t, 'not-saved');
    await tap(t, 'Save now');
    await see(t, '“Shared” was changed by somebody else');
    await tap(t, 'Overwrite');
    await see(t, 'Saved');
    expect(find.text('Save now'), findsNothing);
  });

  testWidgets('open twice: the second only looks', (t) async {
    final path = await made('Twice.ncwb');
    final first = await Book.open(path);
    await show(t, args: [path]);
    await see(t, 'Read only');
    await picture(t, 'read-only');
    await first.close();
  });

  testWidgets('what is no workbook is said', (t) async {
    File('${dir.path}/text.ncwb').writeAsStringSync('text');
    await show(t, args: ['${dir.path}/text.ncwb']);
    await see(t, 'This file is not a workbook.');
    await tap(t, 'OK');
    await see(t, 'New workbook');
  });

  for (final (name, language, brightness) in [
    ('start', 'en', Brightness.light),
    ('start-dark', 'en', Brightness.dark),
    ('start-hungarian', 'hu', Brightness.light),
  ]) {
    testWidgets('how it looks: $name', (t) async {
      final hu = language == 'hu';
      // The folder is seen in the picture: there it is the same each time.
      final base = shots.isEmpty ? dir.path : '/tmp/nucleus-workbook-pictures';
      final shown = Directory('$base/${hu ? 'Munka' : 'Work'}')..createSync(recursive: true);
      try {
        final list = [
          for (final n in hu ? ['Rendelések', 'Leltár'] : ['Orders', 'Stock']) File('${shown.path}/$n.ncwb'),
        ];
        for (final f in list) {
          f.writeAsStringSync('');
        }
        File('${data.path}/data/recent.json')
          ..createSync(recursive: true)
          ..writeAsStringSync(jsonEncode([for (final f in list) f.path]));
        await show(t, language: language, brightness: brightness);
        expect(Theme.of(t.element(find.byType(Scaffold))).brightness, brightness);
        await see(t, hu ? 'Leltár' : 'Stock');
        // They are in the default language.
        if (!hu) await picture(t, name);
      } finally {
        shown.deleteSync(recursive: true);
      }
    });
  }

  // ------------------------------------------------------------- the grid

  Future<SheetViewState> sheet(
    WidgetTester t, {
    String language = 'en',
    Brightness brightness = Brightness.light,
  }) async {
    await show(t, language: language, brightness: brightness);
    await tap(t, language == 'hu' ? 'Új munkafüzet' : 'New workbook');
    await until(t, () => find.byType(DataGrid).evaluate().isNotEmpty, 'the grid');
    return t.state(find.byType(SheetView).first);
  }

  /// All of a sheet, as it would be copied.
  String all(SheetViewState s) => s.book.ask('view.copy', {
    'view': s.view,
    'at': {'top': 0, 'left': 0, 'bottom': 1000, 'right': 100},
    'language': s.book.language,
  }) as String;

  Future<void> press(WidgetTester t, LogicalKeyboardKey k, {bool command = false, bool shift = false}) async {
    final c = Platform.isMacOS ? LogicalKeyboardKey.metaLeft : LogicalKeyboardKey.controlLeft;
    if (command) await t.sendKeyDownEvent(c);
    if (shift) await t.sendKeyDownEvent(LogicalKeyboardKey.shiftLeft);
    await t.sendKeyEvent(k);
    if (shift) await t.sendKeyUpEvent(LogicalKeyboardKey.shiftLeft);
    if (command) await t.sendKeyUpEvent(c);
    await settle(t);
  }

  Future<void> type(WidgetTester t, String text, [LogicalKeyboardKey then = LogicalKeyboardKey.enter]) async {
    if (find.descendant(of: find.byType(DataGrid), matching: find.byType(TextField)).evaluate().isEmpty) {
      await press(t, LogicalKeyboardKey.f2);
    }
    await t.enterText(find.descendant(of: find.byType(DataGrid), matching: find.byType(TextField)), text);
    await press(t, then);
  }

  testWidgets('cells are typed into, and what is wrong is told at the cell', (t) async {
    final s = await sheet(t, language: 'hu');
    await type(t, 'csavar', LogicalKeyboardKey.tab);
    await type(t, '1 200,5');
    expect(all(s), 'csavar\t1200,5');
    expect(s.grid.range, CellRange((1, 1), (1, 1)));
    // A letter begins to type over.
    await t.sendKeyEvent(LogicalKeyboardKey.keyA, character: 'a');
    await settle(t);
    await press(t, LogicalKeyboardKey.enter);
    expect(find.text('Ebben az oszlopban számok vannak.'), findsOneWidget);
    expect(s.grid.editing, isTrue, reason: 'it can be corrected');
    await type(t, '7');
    expect(all(s), 'csavar\t1200,5\n\t7');
    await press(t, LogicalKeyboardKey.keyZ, command: true);
    expect(all(s), 'csavar\t1200,5');
    await press(t, LogicalKeyboardKey.keyZ, command: true, shift: true);
    expect(all(s), 'csavar\t1200,5\n\t7');
    // Escape leaves it as it was.
    s.grid.go(0, 0);
    await press(t, LogicalKeyboardKey.f2);
    await t.enterText(find.descendant(of: find.byType(DataGrid), matching: find.byType(TextField)), 'x');
    await press(t, LogicalKeyboardKey.escape);
    await press(t, LogicalKeyboardKey.delete);
    expect(all(s), '\t1200,5\n\t7');
    // The keys go on by themselves.
    await press(t, LogicalKeyboardKey.arrowDown, shift: true);
    await press(t, LogicalKeyboardKey.arrowRight, shift: true);
    expect(s.grid.range, CellRange((0, 0), (1, 1)));
  });

  testWidgets('cells go through the clipboard, and are filled down', (t) async {
    final s = await sheet(t);
    await Clipboard.setData(const ClipboardData(text: 'bolt\t1\t2026-12-30\nnut\t3\t2027-01-06\n'));
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => s.rows == 2, 'two rows');
    expect(s.grid.range, CellRange((0, 0), (1, 2)));
    expect(await s.fill(CellRange((0, 1), (1, 2)), CellRange((0, 1), (3, 2))), isTrue);
    await settle(t);
    expect(all(s), 'bolt\t1\t2026-12-30\nnut\t3\t2027-01-06\n\t5\t2027-01-13\n\t7\t2027-01-20');
    s.grid.select(CellRange((1, 0), (2, 1)));
    await press(t, LogicalKeyboardKey.keyC, command: true);
    expect((await Clipboard.getData('text/plain'))!.text, 'nut\t3\n\t5');
    // What does not fit is named, and the rest can be pasted.
    await Clipboard.setData(const ClipboardData(text: '10\nmany\n30'));
    s.grid.select(CellRange((0, 1), (0, 1)));
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await see(t, '1 value does not fit');
    await picture(t, 'paste');
    await tap(t, 'Paste the rest');
    await until(t, () => all(s).startsWith('bolt\t10'), 'the rest');
    expect(all(s), contains('nut\t3\t'));
    expect(all(s), contains('\t30\t'));
  });

  testWidgets('a row from elsewhere moves neither the selection nor what is being typed', (t) async {
    final s = await sheet(t);
    await Clipboard.setData(ClipboardData(text: [for (var i = 1; i <= 60; i++) 'row $i'].join('\n')));
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => s.rows == 60, 'the rows');
    s.grid.go(40, 0);
    await settle(t);
    await press(t, LogicalKeyboardKey.f2);
    final field = find.descendant(of: find.byType(DataGrid), matching: find.byType(TextField));
    await t.enterText(field, 'half done');
    await settle(t);
    final at = t.getTopLeft(field);
    s.book.act('view.insert_rows', {'view': 1, 'at': 3, 'count': 5});
    await settle(t);
    expect(s.rows, 65);
    expect(s.grid.range, CellRange((45, 0), (45, 0)));
    expect(t.getTopLeft(field), at, reason: 'it stays where it is on the screen');
    expect(t.widget<TextField>(field).controller!.text, 'half done');
    await press(t, LogicalKeyboardKey.enter);
    expect(all(s).split('\n')[45], 'half done');
    // Its row is deleted: what was typed is still not lost.
    s.grid.go(10, 0);
    await press(t, LogicalKeyboardKey.f2);
    await t.enterText(field, 'kept');
    s.book.act('view.delete_rows', {'view': 1, 'from': 10, 'to': 11});
    await settle(t);
    await press(t, LogicalKeyboardKey.enter);
    expect(all(s).split('\n').last, 'kept');
    expect(all(s).split('\n')[10], isNot('kept'));
  });

  testWidgets('sheets and columns are made, named and deleted', (t) async {
    final s = await sheet(t);
    await t.tap(find.byTooltip('New sheet'));
    await see(t, 'Sheet 2');
    expect(s.book.sheets.length, 2);
    await t.tap(find.text('Sheet 1'), buttons: kSecondaryButton);
    await tap(t, 'Rename…');
    await see(t, 'Rename the sheet');
    await t.enterText(find.byType(TextField).last, 'Sheet 2');
    await tap(t, 'OK');
    await see(t, 'There is a “Sheet 2” already.');
    await t.enterText(find.byType(TextField).last, 'Orders');
    await tap(t, 'OK');
    await see(t, 'Orders');
    await t.tap(find.text('Sheet 2'), buttons: kSecondaryButton);
    await tap(t, 'Delete the sheet');
    await until(t, () => find.text('Sheet 2').evaluate().isEmpty, 'the sheet to go');
    // A column by its head, which is not there yet.
    final grid = t.getTopLeft(find.byType(DataGrid));
    await t.tapAt(grid + const Offset(80, 12), buttons: kSecondaryButton);
    await tap(t, 'Name this column…');
    await t.enterText(find.byType(TextField).last, 'Price');
    await tap(t, 'OK');
    await until(t, () => s.columns.isNotEmpty, 'the column');
    expect(s.columns.single['name'], 'Price');
    await t.tapAt(grid + const Offset(80, 12), buttons: kSecondaryButton);
    await tap(t, 'Delete the column');
    await until(t, () => s.columns.isEmpty, 'the column to go');
    s.book.undo();
    expect(s.columns.single['name'], 'Price', reason: 'also before it is built again');
    await settle(t);
    expect(s.columns.single['name'], 'Price');
  });

  for (final (name, language, brightness) in [
    ('sheet', 'en', Brightness.light),
    ('sheet-dark', 'en', Brightness.dark),
    ('sheet-hungarian', 'hu', Brightness.light),
  ]) {
    testWidgets('how it looks: $name', (t) async {
      final s = await sheet(t, language: language, brightness: brightness);
      final hu = language == 'hu';
      final names = hu
          ? ['Termék', 'Mennyiség', 'Ár', 'Szállítás', 'Kész']
          : ['Product', 'Quantity', 'Price', 'Delivery', 'Done'];
      final goods = hu
          ? ['Csavar M8', 'Anya M8', 'Alátét', 'Szegecs', 'Zsanér', 'Kilincs', 'Zár', 'Lakat']
          : ['Bolt M8', 'Nut M8', 'Washer', 'Rivet', 'Hinge', 'Handle', 'Lock', 'Padlock'];
      final text = [
        for (var i = 0; i < 24; i++)
          [
            '${goods[i % 8]}${i < 8 ? '' : ' ${'ABC'[i ~/ 8 - 1]}'}',
            '${(i * 37) % 90 + 10}',
            hu ? '${(i * 731) % 4000 + 90},5' : '${(i * 731) % 4000 + 90}.5',
            hu ? '2027. 01. ${'${i % 28 + 1}'.padLeft(2, '0')}.' : '2027-01-${'${i % 28 + 1}'.padLeft(2, '0')}',
            i % 3 == 0 ? (hu ? 'igen' : 'yes') : (hu ? 'nem' : 'no'),
          ].join('\t'),
      ].join('\n');
      await Clipboard.setData(ClipboardData(text: text));
      await press(t, LogicalKeyboardKey.keyV, command: true);
      await until(t, () => s.rows == 24, 'the rows');
      for (final (i, n) in names.indexed) {
        s.book.change({'what': 'rename_column', 'column': s.columns[i]['id'], 'name': n});
      }
      s.book.change({'what': 'add_sheet', 'name': hu ? 'Vevők' : 'Customers'});
      await settle(t);
      s.grid.select(CellRange((3, 1), (7, 2)));
      if (!hu) await picture(t, name);
    });
  }

  /// The menu of a column, by the arrow in its head.
  Future<void> head(WidgetTester t, SheetViewState s, int column) async {
    s.grid.focus();
    final at = t.getTopLeft(find.byType(DataGrid));
    await t.tapAt(at + Offset(s.grid.headRight(column) - 10, 12));
    await settle(t);
  }

  const list = 'Product\tQuantity\tState\nlock\t3\tnew\nhinge\t10\tdone\nscrew\t2\tnew\nrivet\t\tnew\nbolt\t10\tdone';

  Future<SheetViewState> listed(WidgetTester t, {String language = 'en'}) async {
    final s = await sheet(t, language: language);
    await Clipboard.setData(const ClipboardData(text: list));
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => s.rows == 6, 'the rows');
    return s;
  }

  testWidgets('names are offered, and columns sorted, filtered and hidden', (t) async {
    final s = await listed(t);
    await see(t, 'The first row looks like names of columns.');
    await picture(t, 'names');
    await tap(t, 'Use as column names');
    await until(t, () => s.rows == 5, 'the names');
    expect([for (final c in s.columns) c['name']], ['Product', 'Quantity', 'State']);
    expect(s.columns[1]['kind'], 'number');
    await head(t, s, 0);
    await tap(t, 'Sort from the least');
    await settle(t);
    expect(all(s), 'bolt\t10\tdone\nhinge\t10\tdone\nlock\t3\tnew\nrivet\t\tnew\nscrew\t2\tnew');
    await head(t, s, 2);
    await tap(t, 'Filter…');
    await see(t, 'Filter: State');
    await tap(t, 'done');
    await picture(t, 'filter');
    await tap(t, 'OK');
    await until(t, () => s.rows == 3, 'the filter');
    await see(t, '3 of 5 rows');
    await head(t, s, 1);
    await picture(t, 'column-menu');
    await tap(t, 'Hide the column');
    await settle(t);
    expect(all(s), 'lock\tnew\nrivet\tnew\nscrew\tnew');
    // Kept as a view, and come back to.
    await tap(t, 'Views');
    await tap(t, 'Save this view…');
    await see(t, 'Name of the view');
    await t.enterText(find.byType(TextField).last, 'New ones');
    await tap(t, 'OK');
    await settle(t);
    await tap(t, 'Views');
    await tap(t, 'Everything, as it is');
    await until(t, () => s.rows == 5, 'all rows');
    expect(all(s).split('\n').first, 'lock\t3\tnew');
    await tap(t, 'Views');
    await tap(t, 'New ones');
    await until(t, () => s.rows == 3, 'the view');
    expect(s.columns.length, 2);
    await tap(t, 'Show all rows');
    await until(t, () => s.rows == 5, 'all rows again');
  });

  testWidgets('a sheet shows some rows of another, and writes into it', (t) async {
    final s = await listed(t);
    await tap(t, 'Use as column names');
    await until(t, () => s.rows == 5, 'the names');
    final product = s.columns[0]['id'];
    await tap(t, 'Views');
    await tap(t, 'New sheet from what is seen…');
    await fill(t, 'Name of the sheet', 'To do');
    await touch(t, find.byTooltip('Which rows, by “State”'));
    await see(t, 'Filter: State');
    await tap(t, 'done');
    await tap(t, 'OK');
    await see(t, 'new');
    await picture(t, 'slice');
    await tap(t, 'OK');
    await until(t, () => find.text('To do').evaluate().isNotEmpty, 'the new sheet');
    SheetViewState now() => t.state<SheetsPageState>(find.byType(SheetsPage)).sheet!;
    await until(t, () => now().name == 'To do' && now().rows == 3, 'its rows');
    await picture(t, 'slice-sheet');
    // A new row is one of its own.
    now().grid.go(3, 0);
    await type(t, 'nail');
    expect(all(now()).split('\n').last, 'nail\t\tnew');
    now().grid.go(0, 2);
    await type(t, 'done');
    expect(now().rows, 4);
    await tap(t, s.name);
    await until(t, () => now().name == s.name && now().rows == 6, 'the whole');
    expect(all(now()), contains('nail\t\tnew'));
    await tap(t, 'To do');
    await until(t, () => now().name == 'To do' && now().rows == 3, 'without what is done');
    // It shows fewer columns, and all rows.
    await tap(t, 'Views');
    await tap(t, 'What this sheet shows…');
    await see(t, 'Its rows are those of “${s.name}”: what is written in one is in both.');
    await touch(t, find.byType(Checkbox).first);
    await t.pump();
    await touch(t, find.byTooltip('Which rows, by “State”'));
    await see(t, 'Filter: State');
    await tap(t, 'Clear the filter');
    await tap(t, 'OK');
    await until(t, () => now().rows == 6, 'every row');
    expect([for (final c in now().columns) c['id']], isNot(contains(product)));
  });

  testWidgets('a column holds something else, or what is in the way is shown', (t) async {
    final s = await listed(t);
    await tap(t, 'Use as column names');
    await until(t, () => s.rows == 5, 'the names');
    await head(t, s, 2);
    await tap(t, 'What it holds…');
    await tap(t, 'Number');
    await see(t, '5 values are in the way. Correct them first; nothing was changed.');
    await see(t, 'Row 1: “new”');
    await picture(t, 'kind-wrong');
    expect(t.widget<FilledButton>(find.widgetWithText(FilledButton, 'OK')).onPressed, isNull);
    await tap(t, 'One of a list');
    await see(t, 'All 5 values fit:');
    await picture(t, 'kind');
    await tap(t, 'OK');
    await until(t, () => s.columns[2]['kind'] == 'choice', 'the kind');
    // Chosen from the list in the cell.
    s.grid.go(0, 2);
    await press(t, LogicalKeyboardKey.f2);
    await picture(t, 'choice');
    await tap(t, 'done');
    await settle(t);
    expect(all(s).split('\n').first, 'lock\t3\tdone');
    // A rule, with its limit told in the user's language.
    await head(t, s, 1);
    await tap(t, 'Rules…');
    await see(t, 'Rules for “Quantity”');
    await fill(t, 'At least', '1.5');
    await fill(t, 'At most', '1');
    await tap(t, 'OK');
    await see(t, 'The least is more than the greatest.');
    await t.tap(find.widgetWithText(TextField, 'At most'));
    await settle(t);
    await fill(t, 'At most', '100');
    await settle(t);
    expect(find.text('The least is more than the greatest.'), findsNothing);
    await picture(t, 'rules');
    await tap(t, 'OK');
    await settle(t);
    s.grid.go(0, 1);
    await type(t, '1');
    await see(t, 'At least 1.5.');
    await picture(t, 'wrong-value');
    await press(t, LogicalKeyboardKey.escape);
  });

  for (final (name, brightness) in [('looks', Brightness.light), ('looks-dark', Brightness.dark)]) {
    testWidgets('cells are formatted, by the level that is selected: $name', (t) async {
      final s = await sheet(t, brightness: brightness);
      await Clipboard.setData(
        const ClipboardData(
          text:
              'Item\tAmount\tShare\tDue\nRent\t1250.5\t0.4\t2027-01-05\nSalaries\t18400\t0.35\t2027-01-10\n'
              'Tools\t-319.99\t0.125\t2027-01-17\nTravel, with the hotels of both trips\t2070\t0.125\t2027-02-01',
        ),
      );
      await press(t, LogicalKeyboardKey.keyV, command: true);
      await until(t, () => s.rows == 5, 'the rows');
      await tap(t, 'Use as column names');
      await until(t, () => s.rows == 4, 'the names');
      final grid = t.getTopLeft(find.byType(DataGrid));
      Future<void> column(int c) async {
        await t.tapAt(grid + Offset(s.grid.headRight(c) - 40, 12));
        await settle(t);
      }

      Future<void> press_(String tip) async {
        await t.tap(find.byTooltip(tip));
        await settle(t);
      }

      Future<void> choose(String tip, String item) async {
        await press_(tip);
        await tap(t, item);
        await settle(t);
      }

      // Of a column, by its head.
      await column(1);
      expect(s.grid.part, GridPart.column);
      await choose('Currency or per cent', r'$');
      await press_('Thousands apart');
      await press_('More decimals');
      expect(s.selected.value.$1, {'unit': r'$', 'grouped': 'true', 'decimals': '2'});
      expect(s.selected.value.$2['unit'], 'column');
      await column(2);
      await choose('Currency or per cent', '%');
      await column(3);
      await choose('How dates are written', 'December 30, 2026');
      // Of a row, by its number.
      await t.tapAt(grid + const Offset(10, 30 + 26 * 2.5));
      await settle(t);
      expect(s.grid.part, GridPart.rows);
      await press_('Background');
      await picture(t, brightness == Brightness.light ? 'colors' : 'colors-dark');
      await press_('Yellow');
      // Of cells: by the keys too.
      s.grid.select(CellRange((3, 0), (3, 3)));
      await settle(t);
      await press(t, LogicalKeyboardKey.keyB, command: true);
      await choose('Borders', 'Below, double');
      s.grid.select(CellRange((3, 0), (3, 0)));
      await settle(t);
      await press_('In several lines');
      await choose('Height of the rows', '2 lines');
      s.grid.go(2, 1);
      await settle(t);
      await press_('Colour of the text');
      await press_('Red');
      expect(s.selected.value.$1['color'], 'red');
      expect(all(s).split('\n')[2], startsWith('Tools\t-319.99\t0.125'), reason: 'the value is as it was');
      expect(find.byTooltip('Background: from the row'), findsOneWidget);
      await picture(t, name);
      await press(t, LogicalKeyboardKey.keyZ, command: true);
      expect(s.selected.value.$1['color'], isNull);
      await press_('Clear the formatting');
      expect(s.selected.value.$2['fill'], 'row', reason: 'only what the cell has of its own');
      expect(t.takeException(), isNull);
    });
  }

  for (final (name, brightness) in const [('formula', Brightness.light), ('formula-dark', Brightness.dark)]) {
    testWidgets('a column is computed, and summed below: $name', (t) async {
      final s = await sheet(t, brightness: brightness);
      const list =
          'Product\tPrice\tQuantity\nBolt M8\t2.5\t100\nNut M8\t1.2\t250\nWasher\t0.4\t\nHinge\t18\t12\nLock\t42.9\t0';
      await Clipboard.setData(const ClipboardData(text: list));
      await press(t, LogicalKeyboardKey.keyV, command: true);
      await until(t, () => s.rows == 6, 'the rows');
      await tap(t, 'Use as column names');
      await until(t, () => s.rows == 5, 'the names');
      s.grid.go(0, 3);
      await type(t, '=Price*Quantity');
      expect(all(s), contains('Bolt M8\t2.5\t100\t250'));
      s.book.change({'what': 'rename_column', 'column': s.columns[3]['id'], 'name': 'Total'});
      // A mistake is told at the cell, in words.
      s.grid.go(0, 4);
      await type(t, '=Totl*2');
      expect(find.text('There is no column “Totl”. Did you mean “Total”?'), findsOneWidget);
      await press(t, LogicalKeyboardKey.escape);
      await type(t, '=Total/Quantity');
      s.book.change({'what': 'rename_column', 'column': s.columns[4]['id'], 'name': 'Each'});
      // For the whole column values that are there are asked about.
      s.grid.go(0, 1);
      await type(t, '=Quantity*2');
      expect(all(s), contains('Bolt M8\t200\t100'));
      await tap(t, 'Use for the whole column');
      await see(t, 'A formula for the whole column?');
      await tap(t, 'Cancel');
      await settle(t);
      expect(s.columns[1]['formula'], isNull);
      for (final (at, by) in const [(0, 'count_all'), (1, 'average'), (3, 'sum')]) {
        s.book.change({'what': 'set_below', 'column': s.columns[at]['id'], 'by': by, 'language': 'en'});
      }
      s.book.change({'what': 'set_below', 'column': s.columns[4]['id'], 'by': 'max', 'language': 'en'});
      await settle(t);
      expect([for (final b in s.below) b?['shown']].take(5), ['5', '13', null, '766', null]);
      expect(s.below[4]?['why'], 'Nothing can be divided by zero.');
      await picture(t, name);
      // Clicked, it is changed.
      final grid = t.getRect(find.byType(DataGrid));
      await t.tapAt(Offset(grid.left + s.grid.headRight(3) - 20, grid.bottom - 26));
      await settle(t);
      await tap(t, 'Largest');
      await settle(t);
      expect(s.below[3]?['shown'], '300');
      await press(t, LogicalKeyboardKey.keyZ, command: true);
      expect(s.below[3]?['shown'], '766');
    });
  }

  /// Three columns with names and four rows, and the first empty column selected.
  Future<SheetViewState> goods(WidgetTester t, {String language = 'en', Brightness brightness = .light}) async {
    final s = await sheet(t, language: language, brightness: brightness);
    final hu = language == 'hu';
    final names = hu ? 'Termék\tEgységár\tMennyiség' : 'Product\tPrice\tQuantity';
    final list = '$names\nBolt M8\t25\t100\nNut M8\t12\t250\nWasher\t4\t\nHinge\t180\t12';
    await Clipboard.setData(ClipboardData(text: list));
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => s.rows == 5, 'the rows');
    await tap(t, hu ? 'Legyenek ezek az oszlopnevek' : 'Use as column names');
    await until(t, () => s.rows == 4, 'the names');
    s.grid.go(0, 3);
    await settle(t);
    return s;
  }

  final cell = find.descendant(of: find.byType(DataGrid), matching: find.byType(TextField));
  Future<void> write(WidgetTester t, String text) async {
    await t.enterText(cell, text);
    await settle(t);
  }

  String written(WidgetTester t) => t.widget<TextField>(cell).controller!.text;

  testWidgets('a calculation sheet has free cells, named, merged and framed', (t) async {
    final first = await goods(t);
    final book = first.book;
    book.change({'what': 'rename_sheet', 'sheet': first.now['id'], 'name': 'Goods'});
    await t.tap(find.byTooltip('New calculation sheet'));
    await see(t, 'Calculation 1');
    SheetViewState now() =>
        t.stateList<SheetViewState>(find.byType(SheetView, skipOffstage: false)).firstWhere((s) => s.free);
    final s = now();
    expect((s.columns.length, s.columns[1]['name'], s.rows), (26, 'B', 0));
    expect(find.byTooltip('Form'), findsNothing);
    final offer = ['Offer', '', 'Bolts\t100', 'Nuts\t250', '', 'Discount\t0.1', 'Valid until\t2027-01-31'].join('\n');
    await Clipboard.setData(ClipboardData(text: offer));
    s.grid.go(0, 0);
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => s.rows == 7, 'the rows');
    String at(int r, int c) => s.read(r, 1)!.first.$2[c] ?? '';
    // A formula with another sheet's column, by a cell's name, and repeated.
    s.grid.go(2, 2);
    await type(t, '=XLOOKUP(LEFT(A3, 3)&" M8", Goods[Product], Goods[Price])*0+25*B3');
    s.grid.go(2, 2);
    await type(t, '=B3*25');
    expect(at(2, 2), '2500');
    // Drawn over cells, they are named.
    s.grid.go(4, 2);
    s.grid.edit(typed: '=');
    await settle(t);
    await write(t, '=SUM(');
    final corner = t.getTopLeft(find.byType(DataGrid));
    final left = s.grid.headRight(1), one = s.grid.widthOf(2);
    Offset middle(int r) => corner + Offset(left + one / 2, 30 + (r + 0.5) * 26);
    final mouse = await t.startGesture(middle(2), kind: PointerDeviceKind.mouse);
    await t.pump();
    await mouse.moveTo(middle(3) - const Offset(0, 4));
    await t.pump();
    await mouse.moveTo(middle(3));
    await t.pump();
    await mouse.up();
    await settle(t);
    expect(written(t), '=SUM(C3:C4');
    await write(t, '=SUM(C3:C4)*(1-B6)');
    await until(t, () => find.textContaining('2250').evaluate().isNotEmpty, 'what it gives');
    await picture(t, 'calculation-formula');
    expect(s.grid.finish(), true);
    s.grid.focus();
    // Copied down it names the next row.
    s.grid.go(2, 2);
    await press(t, LogicalKeyboardKey.keyC, command: true);
    s.grid.go(3, 2);
    await press(t, LogicalKeyboardKey.keyV, command: true);
    await until(t, () => at(3, 2) == '6250', 'the second');
    expect((s.whole(3, 2), at(4, 2)), ('=B4 * 25', '7875'));
    // Merged: what others hold is asked about.
    s.grid.go(0, 1);
    await type(t, 'x');
    s.grid.select(CellRange((0, 0), (0, 2)));
    await settle(t);
    await t.tap(find.byTooltip('Merge cells'));
    await see(t, 'Only the first cell keeps its value');
    await tap(t, 'Merge');
    await until(t, () => s.merged.length == 1, 'the merged cells');
    s.grid.go(0, 0);
    expect(s.grid.range, CellRange((0, 0), (0, 2)));
    await press(t, LogicalKeyboardKey.arrowRight);
    expect(s.grid.range.left, 3, reason: 'on after the last of them');
    s.grid.go(0, 0);
    await s.format({'size': '16', 'bold': 'true', 'align': 'center', 'fill': 'blue'});
    s.grid.select(CellRange((2, 0), (4, 2)));
    await s.frame('medium');
    s.grid.select(CellRange((4, 0), (4, 2)));
    await s.format({'bold': 'true'});
    s.grid.go(4, 0);
    await type(t, 'Total, with the discount');
    s.setLook({
      ...s.look,
      'widths': {s.columns[0]['id'] as String: 190.0},
    });
    await settle(t);
    s.grid.go(4, 2);
    await settle(t);
    await picture(t, 'calculation');
    // On paper only what is used, with its merged cells.
    final paper = await paperOf(
      t.element(find.byType(DataGrid).last),
      s,
      PaperPlan(title: 'Offer', only: false, letter: false, lying: null, fit: true, print: false),
      'Offer',
    );
    expect(paper.length, greaterThan(1000));
    book.undo();
    s.grid.go(0, 0);
    await settle(t);
    await t.tap(find.byTooltip('Unmerge cells'));
    await until(t, () => s.merged.isEmpty, 'the cells to be apart');
  });

  testWidgets('a column has its values from another sheet, and brings others over', (t) async {
    var s = await goods(t);
    final book = s.book;
    book.change({'what': 'rename_sheet', 'sheet': s.now['id'], 'name': 'Goods'});
    final orders = book.change({'what': 'add_sheet', 'name': 'Orders'}).first;
    final ids = [
      for (final (name, kind) in const [('Customer', 'text'), ('Item', 'text'), ('Pieces', 'number')])
        book.change({'what': 'add_column', 'sheet': orders, 'name': name, 'kind': kind}).first,
    ];
    book.change({
      'what': 'add_rows',
      'sheet': orders,
      'rows': [
        for (final (who, what, n) in const [
          ('Anna', 'Bolt M8', '40'),
          ('Béla', 'Hinge', '2'),
          ('Anna', 'Nut M8', '60'),
        ])
          {ids[0]: who, ids[1]: what, ids[2]: n},
        {ids[0]: 'Cili', ids[2]: '5'},
      ],
    });
    await settle(t);
    await tap(t, 'Orders');
    await until(t, () {
      s = t.state(find.byType(SheetView).first);
      return s.columns.length == 3 && s.rows == 4;
    }, 'the orders');
    await head(t, s, 1);
    await tap(t, 'Rules…');
    await see(t, 'Rules for “Item”');
    await tap(t, 'Anything');
    await tap(t, 'Goods: Product');
    await picture(t, 'relation-rule');
    await tap(t, 'OK');
    await until(t, () => (s.columns[1]['rules'] as Map)['from'] != null, 'the rule');
    // Chosen from what is there; what is not there is refused.
    s.grid.go(3, 1);
    await press(t, LogicalKeyboardKey.f2);
    await see(t, 'Washer');
    await write(t, 'was');
    expect(find.text('Hinge'), findsNothing);
    await picture(t, 'relation-choice');
    await write(t, 'Hammer');
    await press(t, LogicalKeyboardKey.enter);
    await see(t, '“Hammer” is not in the column “Product” of Goods.');
    await write(t, 'washer');
    await press(t, LogicalKeyboardKey.enter);
    expect(s.grid.editing, isFalse);
    // Its price comes with it, by a formula that is seen.
    await head(t, s, 1);
    await tap(t, 'Bring over another column…');
    await see(t, 'What to bring over from Goods?');
    await tap(t, 'Price');
    await until(t, () => s.columns.length == 4, 'the price');
    expect(s.columns[2]['formula'], '=XLOOKUP(Item, Goods[Product], Goods[Price])');
    s.grid.go(0, 4);
    await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
    await settle(t);
    await write(t, '=SUMIF(Orders[Customer], Customer, pie');
    await see(t, 'Orders[Pieces]');
    await picture(t, 'relation-formula');
    await write(t, '=SUMIF(Orders[Customer], Customer, Orders[Pieces])');
    await press(t, LogicalKeyboardKey.enter);
    expect(s.grid.editing, isFalse);
    book.change({'what': 'rename_column', 'column': s.columns[4]['id'], 'name': 'All of theirs'});
    await settle(t);
    await picture(t, 'relation');
    expect(t.takeException(), isNull);
  });

  for (final (name, brightness) in const [('writing', Brightness.light), ('writing-dark', Brightness.dark)]) {
    testWidgets('a formula is written without the mouse: $name', (t) async {
      final s = await goods(t, brightness: brightness);
      await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
      await settle(t);
      await write(t, '=ro');
      // The one on top is chosen; an arrow goes on, Tab takes it.
      expect(find.text('ROUND'), findsWidgets);
      if (name == 'writing') await picture(t, 'completion');
      await press(t, LogicalKeyboardKey.tab);
      expect(written(t), '=ROUND()');
      await write(t, '=ROUND(pri');
      await press(t, LogicalKeyboardKey.enter);
      expect(written(t), '=ROUND(Price');
      await write(t, '=ROUND(Price/Quantity, ');
      expect(find.textContaining('number; if empty', findRichText: true), findsWidgets);
      await write(t, '=ROUND(Price/Quantity, 1)');
      expect(find.text('Here it gives: 0.3'), findsOneWidget);
      await picture(t, name);
      // The list is closed: Enter writes.
      await press(t, LogicalKeyboardKey.enter);
      expect(s.grid.editing, isFalse);
      expect(s.columns[3]['formula'], '=ROUND(Price / Quantity, 1)');
      // Escape closes the list first, and then leaves the cell.
      s.grid.go(0, 4);
      await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
      await settle(t);
      await write(t, '=su');
      await press(t, LogicalKeyboardKey.escape);
      expect((s.grid.editing, find.text('SUM').evaluate().length), (true, 0));
      await press(t, LogicalKeyboardKey.escape);
      expect(s.grid.editing, isFalse);
      // Why a row has no result is told above the grid.
      s.grid.go(2, 3);
      await see(t, '“Quantity” is empty in this row.');
    });
  }

  testWidgets('a click on a column names it in a formula', (t) async {
    final s = await goods(t);
    Offset at(int row, int column) =>
        t.getTopLeft(find.byType(DataGrid)) + Offset(s.grid.headRight(column) - 30, 30 + row * 26 + 13);
    await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
    await settle(t);
    await t.tapAt(at(2, 2));
    await settle(t);
    expect(written(t), '=Quantity');
    // Another click: that one instead.
    await t.tapAt(at(1, 1));
    await settle(t);
    expect(written(t), '=Price');
    await write(t, '=Price*');
    await t.tapAt(at(0, 2));
    await settle(t);
    expect(written(t), '=Price*Quantity');
    await press(t, LogicalKeyboardKey.enter);
    expect(s.columns[3]['formula'], '=Price * Quantity');
    // Where no value is waited for, it ends the writing as ever.
    s.grid.go(0, 4);
    await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
    await settle(t);
    await write(t, '=Price+1');
    await t.tapAt(at(1, 0));
    await settle(t);
    expect((s.grid.editing, s.columns[4]['formula']), (false, '=Price + 1'));
  });

  testWidgets('a mistyped name gets a suggestion, which a click takes', (t) async {
    final s = await goods(t, language: 'hu');
    await t.sendKeyEvent(LogicalKeyboardKey.equal, character: '=');
    await settle(t);
    await write(t, '=KEREKITS(Egységár; 1)');
    await press(t, LogicalKeyboardKey.enter);
    await tap(t, 'Nincs „KEREKITS” nevű függvény. Erre gondolt: „KEREKÍTÉS”?');
    await settle(t);
    expect(written(t), '=KEREKÍTÉS(Egységár; 1)');
    await write(t, '=Egységar*2');
    await press(t, LogicalKeyboardKey.enter);
    // By another accent it is found all the same, or offered.
    if (s.grid.editing) await tap(t, 'Nincs „Egységar” nevű oszlop. Erre gondolt: „Egységár”?');
    await press(t, LogicalKeyboardKey.enter);
    expect(s.columns[3]['formula'], '=Egységár * 2');
  });

  testWidgets('a function is found in the library', (t) async {
    final s = await goods(t);
    await tap(t, 'fx');
    await see(t, 'Functions');
    await t.enterText(find.descendant(of: find.byType(AlertDialog), matching: find.byType(TextField)), 'round');
    await settle(t);
    await picture(t, 'library');
    await tap(t, 'Insert');
    await settle(t);
    expect(written(t), endsWith('()'));
    // In the middle of a formula it goes where the caret is.
    await write(t, '=1+');
    await tap(t, 'fx');
    await t.enterText(find.descendant(of: find.byType(AlertDialog), matching: find.byType(TextField)), 'today');
    await settle(t);
    await tap(t, 'Insert');
    await settle(t);
    expect(written(t), '=1+TODAY()');
    await press(t, LogicalKeyboardKey.escape);
    await press(t, LogicalKeyboardKey.escape);
    expect(s.columns.length, 3);
  });

  for (final (name, brightness) in const [('own', Brightness.light), ('own-dark', Brightness.dark)]) {
    testWidgets('one cell has a formula of its own: $name', (t) async {
      final s = await goods(t, brightness: brightness);
      String at(int row, int column) => all(s).split('\n')[row].split('\t')[column];
      // Among typed values it is the cell's only.
      s.grid.go(3, 2);
      await type(t, '=Price/15');
      expect((at(3, 2), s.columns[2]['formula']), ('12', null));
      s.grid.go(3, 1);
      await type(t, '300');
      expect(at(3, 2), '20');
      // In a new column the column's; and by one click only the cell's, and back.
      s.grid.go(1, 3);
      await type(t, '=Price*Quantity');
      expect((at(0, 3), at(1, 3)), ('2500', '3000'));
      await tap(t, 'Only this cell');
      expect((at(0, 3), at(1, 3), s.columns[3]['formula']), ('', '3000', null));
      await tap(t, 'Use for the whole column');
      expect((at(0, 3), s.columns[3]['formula']), ('2500', '=Price * Quantity'));
      // One computed cell gets a value of its own.
      s.grid.go(1, 3);
      await type(t, '2900');
      expect((at(0, 3), at(1, 3)), ('2500', '2900'));
      s.grid.go(1, 3);
      await see(t, 'Back to the column’s formula');
      await picture(t, name);
      await tap(t, 'Back to the column’s formula');
      expect(at(1, 3), '3000');
      // For the whole column values go only after a question.
      s.grid.go(3, 2);
      await tap(t, 'Use for the whole column');
      await tap(t, 'Cancel');
      expect(s.columns[2]['formula'], null);
    });
  }

  for (final (name, brightness) in const [('left-out', Brightness.light), ('left-out-dark', Brightness.dark)]) {
    testWidgets('a cell is left out of the sums, and that is told: $name', (t) async {
      final s = await goods(t, brightness: brightness);
      s.grid.go(0, 3);
      await type(t, '=Price*Quantity');
      s.book.change({'what': 'set_below', 'column': s.columns[3]['id'], 'by': 'sum', 'every': true, 'language': 'en'});
      await settle(t);
      expect((s.below[3]!['shown'], s.below[3]!['left']), ('7660', 0));
      // One that is seen, and one that is only behind another formula.
      s.grid.go(1, 3);
      await settle(t);
      await t.tap(find.byTooltip('Protection and calculation'));
      await settle(t);
      await tap(t, 'Left out of calculations');
      s.grid.go(0, 1);
      await settle(t);
      await t.tap(find.byTooltip('Protection and calculation'));
      await settle(t);
      await see(t, 'It only takes them off the screen: whoever has the file can read all of it.');
      await tap(t, 'Left out of calculations');
      expect((s.below[3]!['shown'], s.below[3]!['left']), ('2160', 2));
      s.grid.go(0, 3);
      await see(t, 'Something is left out');
      await picture(t, name);
      final foot = t.getBottomLeft(find.byType(DataGrid));
      await t.tapAt(foot + Offset(s.grid.headRight(3) - 40, -24), buttons: kSecondaryButton);
      await settle(t);
      await tap(t, '2 cells left out of this calculation');
      await see(t, 'With them: 7660');
      await see(t, 'Through another formula');
      if (name == 'left-out') await picture(t, 'left-out-list');
      await t.tap(find.text('Count it in').first);
      await see(t, '1 cell left out of this calculation');
      await t.tap(find.descendant(of: find.byType(AlertDialog), matching: find.byType(ListTile)));
      await settle(t);
      expect(find.byType(AlertDialog), findsNothing);
      // What is hidden is neither seen nor opened by F2.
      s.grid.go(3, 1);
      await settle(t);
      await t.tap(find.byTooltip('Protection and calculation'));
      await settle(t);
      await tap(t, 'Value hidden');
      expect(all(s).split('\n')[3].split('\t')[1], '•••');
      expect(s.line.value.text, '•••');
      await press(t, LogicalKeyboardKey.f2);
      expect(written(t), '');
      await press(t, LogicalKeyboardKey.enter);
      expect(s.book.undoes, 'set_style', reason: 'nothing was written');
      expect(t.takeException(), isNull);
    });
  }

  testWidgets('cells look as conditions and named looks say', (t) async {
    final s = await goods(t);
    s.grid.go(0, 2);
    await settle(t);
    await t.tap(find.byTooltip('Conditional formatting'));
    await see(t, 'There is no condition on this sheet yet.');
    await tap(t, 'New condition');
    await fill(t, 'Value', 'many');
    await tap(t, 'Keep');
    await see(t, 'This column holds numbers.');
    await t.tap(find.widgetWithText(TextField, 'Value'));
    await settle(t);
    await fill(t, 'Value', '100');
    await tap(t, 'yellow');
    expect(find.text('This column holds numbers.'), findsNothing);
    await picture(t, 'condition');
    await tap(t, 'Keep');
    await see(t, '=Quantity < 100');
    await tap(t, 'Close');
    s.grid.go(3, 2);
    await settle(t);
    expect(s.selected.value.$1['fill'], 'yellow');
    expect(s.selected.value.$2['fill'], 'condition');
    // A look by its name, for a whole row, and changed for all.
    s.grid.select(CellRange((0, 0), (0, 2)));
    await settle(t);
    await t.tap(find.byTooltip('Styles'));
    await settle(t);
    await tap(t, 'Header');
    expect(s.selected.value.$1['bold'], 'true');
    await picture(t, 'styles');
    await t.tap(find.byTooltip('Italic'));
    await settle(t);
    await t.tap(find.byTooltip('Styles'));
    await settle(t);
    await tap(t, 'Make “Header” look like this');
    expect((s.book.named.single['style'] as Map)['italic'], 'true');
    expect(t.takeException(), isNull);
  });

  testWidgets('a row is filled in by a form', (t) async {
    final s = await goods(t);
    s.grid.go(0, 3);
    await type(t, '=Price*Quantity');
    s.book.change({
      'what': 'add_column',
      'sheet': s.now['id'],
      'name': 'State',
      'kind': 'choice',
      'rules': {
        'required': true,
        'choices': ['new', 'sold'],
      },
    });
    await settle(t);
    s.grid.go(1, 1);
    await settle(t);
    await t.tap(find.byTooltip('Form'));
    await see(t, 'Row 2 of 4');
    Finder field(String name) => find.descendant(
      of: find.byType(AlertDialog),
      matching: find.ancestor(of: find.text(name), matching: find.byType(TextField)),
    );
    expect(find.text('3000'), findsWidgets, reason: 'what is computed is seen');
    await t.enterText(field('Price'), 'cheap');
    await t.tap(find.byTooltip('Next row'));
    await see(t, 'This column holds numbers.');
    await see(t, 'Row 2 of 4');
    await t.tap(field('Price'));
    await settle(t);
    await t.enterText(field('Price'), '14');
    await t.tap(find.byTooltip('Next row'));
    await see(t, 'Row 3 of 4');
    expect(all(s).split('\n')[1], startsWith('Nut M8\t14\t250\t3500'));
    // A new one, with one field that has to be there.
    await tap(t, 'Save and new row');
    await until(t, () => find.text('New row').evaluate().isNotEmpty, 'an empty form');
    await t.enterText(field('Product'), 'Lock');
    await tap(t, 'Save');
    await settle(t);
    expect((s.rows, find.byType(AlertDialog).evaluate().length), (4, 1));
    await picture(t, 'form');
    await t.tap(find.byType(DropdownButtonFormField<String>));
    await settle(t);
    await t.tap(find.text('new').last);
    await settle(t);
    await tap(t, 'Save');
    await until(t, () => s.rows == 5, 'the new row');
    expect(all(s).split('\n').last, 'Lock\t\t\t\tnew');
    expect(t.takeException(), isNull);
  });

  testWidgets('a finger writes, selects and opens the menu', (t) async {
    final s = await goods(t);
    final grid = t.getTopLeft(find.byType(DataGrid));
    Offset at(int row, int column) => grid + Offset(s.grid.headRight(column) - 30, 30 + 26 * (row + 0.5));
    await t.tapAt(at(1, 0));
    await t.pump(const Duration(seconds: 1));
    expect((s.grid.range.top, s.grid.range.left), (1, 0));
    expect(cell, findsNothing);
    await t.tapAt(at(1, 0));
    await settle(t);
    expect(written(t), 'Nut M8');
    expect(s.grid.finish(), true);
    await settle(t);
    final finger = await t.startGesture(at(0, 0));
    await t.pump(const Duration(seconds: 1));
    await finger.moveTo(at(2, 1));
    await t.pump();
    await finger.up();
    await settle(t);
    expect(s.grid.range, CellRange((0, 0), (2, 1)));
    expect(find.text('Copy'), findsNothing);
    await t.longPressAt(at(1, 1));
    await see(t, 'Copy');
    expect(s.grid.range, CellRange((0, 0), (2, 1)));
    await t.tapAt(at(8, 3));
    await settle(t);
  });

  testWidgets('a phone keeps workbooks in the folder of the program', (t) async {
    final folder = Directory('${dir.path}/own')..createSync(), passing = Directory('${dir.path}/passing')..createSync();
    final before = Files.of;
    addTearDown(() => Files.of = before);
    Files.of = Pocket(folder.path, passing.path);
    const phone = Size(390, 780);
    await show(t, size: phone);
    await tap(t, 'Orders');
    await see(t, 'Not saved');
    Future<void> file(String what) async {
      await tap(t, 'File');
      // With a finger the menu is longer than the window.
      await t.ensureVisible(find.text(what).last);
      await settle(t);
      await tap(t, what);
    }

    await touch(t, find.byTooltip('Form'));
    await see(t, 'New row');
    for (final (field, v) in [
      ('Order number', '2027/1'),
      ('Product', 'Hinge'),
      ('Amount', '12'),
      ('Unit price', '50'),
    ]) {
      await fill(t, field, v);
    }
    await see(t, '600');
    await picture(t, 'phone-form');
    await touch(t, find.widgetWithText(FilledButton, 'Save'));
    await see(t, '1 row');
    await picture(t, 'phone-sheet');
    await file('Save');
    await see(t, 'Save the workbook');
    await t.enterText(find.byType(TextField).last, 'Orders 2027');
    await t.pump();
    await touch(t, find.widgetWithText(FilledButton, 'Save'));
    await until(t, () => File('${folder.path}/Orders 2027.ncwb').existsSync(), 'the file');
    await until(t, () => find.text('Saved').evaluate().isNotEmpty, 'it is saved');
    await file('Close');
    await see(t, 'On this device');
    await picture(t, 'phone-start');
    await tap(t, 'Orders 2027');
    await see(t, 'Saved');
    await file('Close');
    await see(t, 'On this device');
    expect(folder.listSync().length, 1, reason: 'opened from there, it is not copied');
    await touch(t, find.byIcon(Icons.more_vert));
    await settle(t);
    await tap(t, 'Delete the file');
    await touch(t, find.widgetWithText(FilledButton, 'Delete the file'));
    await until(t, () => folder.listSync().isEmpty, 'it is deleted');
  });

  testWidgets('a form is arranged, and tells what will be computed', (t) async {
    final s = await goods(t);
    s.grid.go(0, 3);
    await type(t, '=Price*Quantity');
    s.book.change({'what': 'add_column', 'sheet': s.now['id'], 'name': 'Arrived', 'kind': 'date'});
    await settle(t);
    s.grid.go(0, 0);
    await settle(t);
    await touch(t, find.byTooltip('Form'));
    await see(t, 'Row 1 of 4');
    await touch(t, find.byTooltip('More'));
    await settle(t);
    await tap(t, 'Arrange the form…');
    await settle(t);
    // Quantity first, under other words; no product.
    await touch(t, find.byTooltip('Move up').at(2));
    await settle(t);
    await touch(t, find.byTooltip('Move up').at(1));
    await settle(t);
    await touch(t, find.byTooltip('Words of “Quantity”'));
    await settle(t);
    await fill(t, 'Shown instead of the column’s name', 'How many?');
    await fill(t, 'Help below the field', 'As counted on the shelf');
    await fill(t, 'Heading above the field', 'Stock');
    await touch(t, find.byType(Checkbox).at(1));
    await settle(t);
    await picture(t, 'form-arrange');
    await tap(t, 'OK');
    await settle(t);
    final dialog = find.byType(AlertDialog);
    Finder within(String text) => find.descendant(of: dialog, matching: find.text(text));
    expect((within('How many?').evaluate().length, within('Product').evaluate().length), (1, 0));
    // What is typed is counted with at once, and nothing is written yet.
    final before = all(s);
    await t.enterText(find.widgetWithText(TextField, 'How many?'), '7');
    final total = '${int.parse(before.split('\n').first.split('\t')[1]) * 7}';
    await until(t, () => within(total).evaluate().isNotEmpty, 'the total');
    expect(all(s), before);
    await touch(t, find.byTooltip('Choose a date'));
    await settle(t);
    await tap(t, 'OK');
    await settle(t);
    await picture(t, 'form-own');
    await tap(t, 'Cancel');
    await see(t, 'Leave without saving?');
    await t.tap(find.text('Cancel').last);
    await settle(t);
    // A copy of it, and that deleted.
    await touch(t, find.byTooltip('More'));
    await settle(t);
    await tap(t, 'Copy into a new row');
    await until(t, () => find.text('New row').evaluate().isNotEmpty, 'the copy');
    await tap(t, 'Save and new row');
    await until(t, () => s.rows == 5, 'the new row');
    expect(all(s).split('\n').last.split('\t').sublist(1), all(s).split('\n').first.split('\t').sublist(1));
    await touch(t, find.byTooltip('Previous row'));
    await see(t, 'Row 5 of 5');
    await touch(t, find.byTooltip('More'));
    await settle(t);
    await tap(t, 'Delete the row');
    await see(t, 'Row 5 will be deleted. Undo brings it back.');
    await tap(t, 'Delete');
    await see(t, 'Row 4 of 4');
    expect(t.takeException(), isNull);
  });

  testWidgets('one goes back to an earlier state', (t) async {
    final s = await goods(t);
    final path = '${dir.path}/Goods.ncwb';
    answers.save = path;
    await tap(t, 'File');
    await tap(t, 'Save as…');
    await until(t, () => File(path).existsSync() && !s.book.unsaved && !s.book.saving, 'the file');
    // Written the day before yesterday.
    File(path).setLastModifiedSync(DateTime.now().subtract(const Duration(days: 2)));
    Core.ask('earlier.keep', {'path': path, 'name': 'Before the audit'});
    File(path).setLastModifiedSync(DateTime.now().subtract(const Duration(days: 1)));
    s.grid.go(0, 1);
    await type(t, '99');
    await until(t, () => !s.book.unsaved && !s.book.saving, 'it to save itself');
    await tap(t, 'File');
    await tap(t, 'Earlier states…');
    await see(t, 'Before the audit');
    expect(find.text('Look at it'), findsNWidgets(2));
    await picture(t, 'earlier');
    await t.tap(find.text('Look at it').last);
    // The notice may come before the sheet is there.
    await until(
      t,
      () =>
          find.textContaining('This is an earlier state').evaluate().isNotEmpty &&
          find.byType(SheetView).evaluate().isNotEmpty,
      'the state',
    );
    SheetViewState now() => t.state(find.byType(SheetView).last);
    expect((now().book.readOnly, all(now()).split('\n').first), (true, 'Bolt M8\t25\t100'));
    await picture(t, 'earlier-state');
    await tap(t, 'Back to the present');
    // The notice goes before the sheet is there, and on the way back to the file the present
    // is seen for a moment: done is when nothing is being done.
    Future<void> back(String what) => until(
      t,
      () =>
          find.byType(LinearProgressIndicator).evaluate().isEmpty &&
          find.textContaining('This is an earlier state').evaluate().isEmpty &&
          find.byType(SheetView).evaluate().isNotEmpty,
      what,
    );
    await back('the present');
    expect(all(now()).split('\n').first, 'Bolt M8\t99\t100');
    await tap(t, 'File');
    await tap(t, 'Earlier states…');
    await tap(t, 'Look at it');
    await tap(t, 'Go back to this');
    await tap(t, 'Go back to this');
    await back('the file');
    expect(
      (now().book.readOnly, now().book.path?.replaceAll(r'\', '/'), all(now()).split('\n').first),
      (false, path.replaceAll(r'\', '/'), 'Bolt M8\t25\t100'),
    );
    expect(t.takeException(), isNull);
  });

  testWidgets('an assistant reads what it was let to', (t) async {
    final s = await goods(t);
    await tap(t, 'File');
    await tap(t, 'Assistants…');
    await see(t, 'Nothing yet.');
    expect(find.text('Claude Code, in a terminal'), findsNothing);
    await tap(t, 'Close');
    s.book.act('view.style', {
      'view': s.view,
      'at': {'top': 0, 'left': 2, 'bottom': 1, 'right': 3},
      'level': 'columns',
      'set': {'not_for_ai': 'true'},
    });
    await tap(t, 'File');
    await tap(t, 'Assistants…');
    await tap(t, 'Let assistants read this workbook');
    await see(t, 'Claude Code, in a terminal');
    await see(t, 'Kept from them: Quantity (Sheet 1)');
    final way = (s.book.ask('agents.status') as Map)['way'] as Map;
    // As an assistant does.
    Future<Map<String, dynamic>> tool(String name, Map<String, Object?> with_) async {
      final client = HttpClient();
      try {
        final q = await client.postUrl(Uri.parse(way['url'] as String));
        q.headers.set('Authorization', 'Bearer ${way['key']}');
        q.headers.set('Mcp-Session-Id', '436c61756465');
        final body = utf8.encode(
          jsonEncode({
            'jsonrpc': '2.0',
            'id': 1,
            'method': 'tools/call',
            'params': {'name': name, 'arguments': with_},
          }),
        );
        q.contentLength = body.length;
        q.add(body);
        final a = await q.close();
        return (jsonDecode(await utf8.decodeStream(a)) as Map)['result'] as Map<String, dynamic>;
      } finally {
        client.close();
      }
    }

    String said(Map<String, dynamic> r) => ((r['content'] as List).first as Map)['text'] as String;
    late Map<String, dynamic> sum, no;
    await t.runAsync(() async {
      await tool('describe_workbook', {});
      sum = await tool('compute', {
        'formulas': ['SUM(Price)', 'AVERAGE(Price)'],
      });
      no = await tool('read_rows', {
        'columns': ['Quantity'],
      });
    });
    expect((jsonDecode(said(sum)) as Map)['all'], ['221', '55.25']);
    expect((no['isError'], said(no)), (true, 'The user keeps the column "Quantity" from you.'));
    await tap(t, 'Close');
    await tap(t, 'File');
    await tap(t, 'Assistants…');
    await see(t, 'Claude: computed 1 line');
    await picture(t, 'assistants');
    await tap(t, 'Let assistants read this workbook');
    expect(find.text('Claude Code, in a terminal'), findsNothing);
    expect((s.book.ask('agents.status') as Map)['way'], isNull);
    await tap(t, 'Close');
  });

  testWidgets('the assistant proposes, and some of it is accepted', (t) async {
    final s = await goods(t);
    s.grid.go(0, 1);
    // A model on this computer, made for the test.
    final answers = [
      [
        ('describe_workbook', <String, Object?>{}),
        (
          'compute',
          {
            'formulas': ['SUM(Price * Quantity)'],
          },
        ),
      ],
      [
        (
          'propose_changes',
          {
            'note': 'The value of each product, and the missing quantity',
            'new_columns': [
              {'name': 'Value', 'formula': 'Price * Quantity'},
              {
                'name': 'Group',
                'kind': 'choice',
                'rules': {
                  'choices': ['fixing', 'fitting'],
                },
              },
            ],
            'below': [
              {'column': 'Value', 'formula': 'SUM(Value)'},
            ],
            'cells': [
              {'row': 3, 'column': 'Quantity', 'value': 500},
              {'row': 1, 'column': 'Group', 'value': 'fixing'},
              {'row': 4, 'column': 'Product', 'value': 'Door hinge'},
            ],
          },
        ),
      ],
      'Together they are worth 7,660, without the washers, which have no quantity. I proposed a column for the '
          'value of each product, and two small corrections.',
    ];
    final asked = <Map<String, dynamic>>[];
    final server = (await t.runAsync(() => HttpServer.bind('127.0.0.1', 0)))!;
    server.listen((q) async {
      final body = await utf8.decodeStream(q);
      q.response.headers.contentType = ContentType.json;
      if (q.uri.path.endsWith('/models')) {
        q.response.write(
          jsonEncode({
            'data': [
              {'id': 'small-model'},
              {'id': 'large-model'},
            ],
          }),
        );
      } else {
        final next = answers[asked.length];
        asked.add(jsonDecode(body) as Map<String, dynamic>);
        q.response.write(
          jsonEncode({
            'choices': [
              {
                'finish_reason': next is String ? 'stop' : 'tool_calls',
                'message': {
                  'role': 'assistant',
                  'content': next is String ? next : null,
                  if (next is List<(String, Map<String, Object?>)>)
                    'tool_calls': [
                      for (final (i, (name, with_)) in next.indexed)
                        {
                          'id': 'c$i',
                          'type': 'function',
                          'function': {'name': name, 'arguments': jsonEncode(with_)},
                        },
                    ],
                },
              },
            ],
            'usage': {'prompt_tokens': 900, 'completion_tokens': 60},
          }),
        );
      }
      await q.response.close();
    });
    addTearDown(() => server.close(force: true));

    await t.tap(find.byTooltip('Assistant'));
    await tap(t, 'Set up…');
    await see(t, 'From Anthropic, with an API key of your own');
    await picture(t, 'assistant-settings');
    await tap(t, 'A model on this computer');
    await settle(t);
    await fill(t, 'Address', 'http://127.0.0.1:${server.port}/v1');
    await tap(t, 'Look up models');
    await see(t, 'small-model');
    await tap(t, 'OK');
    // Nothing is sent before it is let to the workbook.
    expect(asked, isEmpty);
    await tap(t, 'Let it read this workbook');
    await see(t, 'Fill in empty cells');
    await fill(t, 'Ask or tell it', 'What are the products worth?');
    await t.tap(find.byTooltip('Send'));
    await see(t, 'Review 6 changes');
    expect(((asked.first['messages'] as List).last as Map)['content'], contains('{"column":"Price","row":1'));
    expect(find.textContaining('SUM(Price * Quantity)'), findsOneWidget);
    expect(s.columns.length, 3, reason: 'nothing has changed yet');
    await picture(t, 'assistant');

    await tap(t, 'Review 6 changes');
    await see(t, 'New column (number)');
    await picture(t, 'proposals');
    // Without its column the group cannot be either.
    final group = find.ancestor(of: find.text('New column (one of a list)'), matching: find.byType(CheckboxListTile));
    await t.tap(group);
    await tap(t, 'Accept 4');
    await until(t, () => s.columns.length == 4, 'the new column');
    await tap(t, 'Later');
    await settle(t);
    expect(all(s), 'Bolt M8\t25\t100\t2500\nNut M8\t12\t250\t3000\nWasher\t4\t500\t2000\nDoor hinge\t180\t12\t2160');
    await see(t, 'Review 2 changes');
    s.grid.go(2, 2);
    await see(t, 'Filled in by small-model: looked over');
    await picture(t, 'assistant-filled');
    s.book.undo();
    await settle(t);
    expect(all(s), 'Bolt M8\t25\t100\nNut M8\t12\t250\nWasher\t4\t\nHinge\t180\t12');
    s.book.redo();
    await settle(t);
    s.grid.go(2, 2);
    await tap(t, 'Filled in by small-model: looked over');
    await settle(t);
    expect(find.textContaining('looked over'), findsNothing);
    await tap(t, 'Review 2 changes');
    await tap(t, 'Decline all');
    await until(t, () => find.textContaining('Review').evaluate().isEmpty, 'nothing to wait');
    expect(t.takeException(), isNull);
  });

  testWidgets('a summary with a chart is two clicks away, and its numbers lead to their rows', (t) async {
    await show(t);
    await tap(t, 'New workbook');
    await see(t, 'Sheet 1');
    final page = t.state<SheetsPageState>(find.byType(SheetsPage)), book = page.book;
    final id = book.sheets.first['id'] as String;
    String column(String name, String kind, [List<String> choices = const []]) => book.change({
      'what': 'add_column',
      'sheet': id,
      'name': name,
      'kind': kind,
      'rules': {'choices': choices},
    }).first;
    final day = column('Day', 'date'), kind = column('Kind', 'choice', ['Fruit', 'Dairy', 'Bakery']);
    final income = column('Income', 'number');
    var sum = 0, fruit = 0;
    final rows = <Map<String, Object?>>[];
    for (var i = 0; i < 240; i++) {
      final value = 400 + (i * 7919) % 900 + (i ~/ 20) * 60, month = i ~/ 20 + 1, k = i % 3;
      sum += value;
      if (month == 3 && k == 0) fruit += value;
      rows.add({
        day: '2026-${'$month'.padLeft(2, '0')}-${'${i % 28 + 1}'.padLeft(2, '0')}',
        kind: ['Fruit', 'Dairy', 'Bakery'][k],
        income: '$value',
      });
    }
    book.change({'what': 'add_rows', 'sheet': id, 'rows': rows});
    await settle(t);
    page.sheet!.grid.select(CellRange((0, 0), (0, 2)));
    await settle(t);
    await t.tap(find.byTooltip('Summary and chart'));
    await until(t, () => find.byType(Chart).evaluate().isNotEmpty, 'the chart');
    // Months, a kind in each column, the income summed: as the core proposed.
    expect(find.text('Summary of Sheet 1'), findsOneWidget);
    expect(find.text('March 2026'), findsOneWidget);
    expect(page.summary!.shape['chart'], {'kind': 'lines', 'value': 0});
    expect(find.text('$sum'), findsOneWidget);
    await picture(t, 'summary');
    await t.tap(find.byTooltip('Columns: side by side'));
    await settle(t);
    await picture(t, 'summary-columns');
    await t.tap(find.byTooltip('Parts: how much of the whole'));
    await settle(t);
    await picture(t, 'summary-parts');
    // Saved as a picture, and onto paper.
    answers.save = '${dir.path}/chart.png';
    await t.tap(find.byTooltip('Save the chart as a picture…'));
    await until(t, () => File('${dir.path}/chart.png').existsSync(), 'the picture');
    answers.save = '${dir.path}/summary.pdf';
    await tap(t, 'File');
    await tap(t, 'Save as PDF…');
    await see(t, 'The sheet on paper');
    await tap(t, 'Save as PDF…');
    await until(t, () => File('${dir.path}/summary.pdf').existsSync(), 'the PDF');
    // It follows its rows.
    final first = page.summary;
    book.act('book.change', {
      'change': {
        'what': 'add_rows',
        'sheet': id,
        'rows': [
          {day: '2027-01-05', kind: 'Dairy', income: '5'},
        ],
      },
    });
    await until(t, () => find.text('${sum + 5}').evaluate().isNotEmpty, 'the new total');
    expect(page.summary, same(first));
    // From a number to its rows.
    await t.tap(find.text('$fruit').first);
    await until(t, () => page.sheet != null && page.sheet!.filtered, 'the rows');
    await settle(t);
    final s = page.sheet!;
    var again = 0;
    for (final (_, cells, _) in s.read(0, s.rows)!) {
      expect(cells[1], 'Fruit');
      again += int.parse(cells[2]!.replaceAll(RegExp('[^0-9]'), ''));
    }
    expect(again, fruit);
    expect(t.takeException(), isNull);
  });

  testWidgets('what changed since is seen cell by cell, and taken back', (t) async {
    final s = await goods(t);
    s.grid.go(0, 3);
    await type(t, '=Price*Quantity');
    final path = '${dir.path}/Goods.ncwb';
    answers.save = path;
    await tap(t, 'File');
    await tap(t, 'Save as…');
    await until(t, () => File(path).existsSync() && !s.book.unsaved && !s.book.saving, 'the file');
    File(path).copySync('${dir.path}/Goods in June.ncwb');
    s.grid.go(0, 1);
    await type(t, '30');
    final id = s.now['id'], row = s.read(2, 1)!.first.$1;
    s.book.change({
      'what': 'delete_rows',
      'sheet': id,
      'rows': [row],
    });
    s.book.change({
      'what': 'add_rows',
      'sheet': id,
      'rows': [
        {s.columns[0]['id']: 'Padlock', s.columns[1]['id']: '900'},
      ],
    });
    await settle(t);
    answers.open = '${dir.path}/Goods in June.ncwb';
    await tap(t, 'File');
    await tap(t, 'Compare with a file…');
    await see(t, 'Differences from Goods in June');
    await see(t, '1 new, 1 gone, 1 changed rows; 2 are the same.');
    expect(find.textContaining('Washer'), findsOneWidget);
    await picture(t, 'compare');
    // The price as it was; what is computed from it follows.
    await tap(t, 'Take back');
    await see(t, '1 new, 1 gone, 0 changed rows; 3 are the same.');
    await tap(t, 'Bring back');
    await see(t, '1 new, 0 gone, 0 changed rows; 4 are the same.');
    await tap(t, 'Remove');
    await see(t, '0 new, 0 gone, 0 changed rows; 4 are the same.');
    await tap(t, 'Close');
    await until(t, () => find.textContaining('Differences from').evaluate().isEmpty, 'the end');
    expect(all(s).split('\n').take(3).map((l) => l.split('\t').take(2).join(' ')), [
      'Bolt M8 25',
      'Nut M8 12',
      'Washer 4',
    ]);
    expect(t.takeException(), isNull);
  });

  testWidgets('rows are printed as labels', (t) async {
    await show(t);
    await tap(t, 'New workbook');
    await see(t, 'Sheet 1');
    final book = t.state<SheetsPageState>(find.byType(SheetsPage)).book, id = book.sheets.first['id'];
    final c = [
      for (final (name, kind) in [('Name', 'text'), ('Street', 'text'), ('City', 'text'), ('Owes', 'number')])
        book.change({'what': 'add_column', 'sheet': id, 'name': name, 'kind': kind}).first,
    ];
    book.change({
      'what': 'add_rows',
      'sheet': id,
      'rows': [
        for (var i = 0; i < 100; i++)
          {
            c[0]: '${['Ann', 'Béla', 'Cecil', 'Dóra', 'Ernő'][i % 5]} ${['Smith', 'Kovács', 'Őri', 'Green'][i % 4]}',
            c[1]: '${i + 1} ${['Main', 'Mill', 'Lake'][i % 3]} Street',
            c[2]: '${7600 + i} Pécs',
            c[3]: '${i * 13 % 70}.5',
          },
      ],
    });
    await settle(t);
    await t.tap(find.byTooltip('Labels and letters from rows'));
    await settle(t);
    await tap(t, 'New label or letter…');
    await see(t, 'New page');
    await see(t, 'Labels: 100, sheets of paper: 5.');
    await fill(t, 'Name', 'Address labels');
    await settle(t);
    await picture(t, 'labels');
    answers.save = '${dir.path}/labels.pdf';
    await tap(t, 'Save as PDF…');
    await until(t, () => File('${dir.path}/labels.pdf').existsSync(), 'the labels');
    final pdf = String.fromCharCodes(File('${dir.path}/labels.pdf').readAsBytesSync());
    expect(RegExp(r'/Type\s*/Page\b').allMatches(pdf).length, 5);
    // A letter for the one row selected; what is long goes on on another page.
    await tap(t, 'From every row that is seen, not only the selected ones');
    await see(t, 'Labels: 1, sheets of paper: 1.');
    final pen = Pen(PdfDocument(), await paperFonts());
    final layout = PageLayout({
      'across': 1,
      'down': 1,
      'margin_x': 20,
      'margin_y': 20,
      'blocks': [
        {'is': 'text'},
        {'is': 'line'},
      ],
    }, pen);
    expect(
      layout.lay([
        [List.filled(120, 'a line').join('\n'), null],
        ['short', null],
      ]).length,
      4,
    );
    final label = PageLayout({...layout.form, 'across': 2, 'down': 2}, pen);
    expect(
      (
        label.lay([
          [List.filled(120, 'a line').join('\n'), null],
          ['short', null],
        ]).length,
        label.cut,
      ),
      (1, 1),
    );
    // What is wrong is told, and the page is kept in the workbook.
    final text = find.widgetWithText(TextField, '{Street}');
    await t.enterText(text, 'At {Stret}');
    await settle(t);
    expect(find.textContaining('Stret'), findsNWidgets(2));
    await fill(t, 'At {Stret}', 'At {street}');
    await settle(t);
    await tap(t, 'Save');
    await settle(t);
    await tap(t, 'Close');
    await settle(t);
    final page = (book.sheets.first['pages'] as List).single as Map;
    expect((page['name'], ((page['form'] as Map)['blocks'] as List)[1]['text']), ('Address labels', 'At {Street}'));
    await t.tap(find.byTooltip('Labels and letters from rows'));
    await settle(t);
    await tap(t, 'Address labels…');
    await see(t, 'Delete the page');
    expect(t.takeException(), isNull);
  });

  testWidgets('a sheet goes onto paper as it looks', (t) async {
    final s = await goods(t);
    s.grid.go(0, 3);
    await type(t, '=Price*Quantity');
    s.book.change({'what': 'set_below', 'column': s.columns[3]['id'], 'by': 'sum', 'every': true, 'language': 'en'});
    s.grid.select(CellRange((0, 0), (0, 3)));
    await settle(t);
    await t.tap(find.byTooltip('Styles'));
    await settle(t);
    await tap(t, 'Header');
    await tap(t, 'File');
    await tap(t, 'Save as PDF…');
    await see(t, 'The sheet on paper');
    await fill(t, 'Title', 'Prices this autumn');
    await settle(t);
    await picture(t, 'print');
    await fill(t, 'Title', 'Árjegyzék őszre');
    await settle(t);
    answers.save = '${dir.path}/list.pdf';
    await tap(t, 'Save as PDF…');
    await until(t, () => File('${dir.path}/list.pdf').existsSync(), 'the PDF');
    final pdf = File('${dir.path}/list.pdf').readAsBytesSync();
    expect(String.fromCharCodes(pdf.take(5)), '%PDF-');
    await tap(t, 'File');
    await tap(t, 'Print…');
    await see(t, 'Only the selected rows and columns');
    await tap(t, 'Print…');
    await until(t, () => answers.printed != null, 'what is printed');
    expect(t.takeException(), isNull);
  });

  testWidgets('what is locked is not written over', (t) async {
    final s = await listed(t);
    s.grid.select(CellRange((1, 0), (2, 1)));
    await settle(t);
    await t.tap(find.byTooltip('Locked'));
    await settle(t);
    final was = all(s);
    await press(t, LogicalKeyboardKey.delete);
    await until(t, () => find.textContaining('4 of these cells are locked').evaluate().isNotEmpty, 'the reason');
    await picture(t, 'locked');
    expect(all(s), was);
    await tap(t, 'OK');
    await settle(t);
    await t.tap(find.byTooltip('Locked'));
    await settle(t);
    await press(t, LogicalKeyboardKey.delete);
    expect(all(s), isNot(was));
  });

  testWidgets('something is found and replaced', (t) async {
    final s = await listed(t, language: 'en');
    s.grid.go(0, 0);
    await press(t, LogicalKeyboardKey.keyF, command: true);
    await fill(t, 'Find', 'BOL');
    await t.tap(find.byTooltip('Next'));
    await settle(t);
    expect(s.grid.range, CellRange((5, 0), (5, 0)));
    await t.tap(find.widgetWithText(TextField, 'Find'));
    await settle(t);
    await fill(t, 'Find', 'NÉW');
    await fill(t, 'Replace with', 'open');
    await tap(t, 'Replace all');
    await settle(t);
    await picture(t, 'find');
    await see(t, 'Replaced in 3 cells.');
    await picture(t, 'find');
    expect('open'.allMatches(all(s)).length, 3);
    await t.tap(find.widgetWithText(TextField, 'Find'));
    await settle(t);
    await fill(t, 'Find', 'nothing');
    await t.tap(find.byTooltip('Next'));
    await see(t, 'Not found.');
    await press(t, LogicalKeyboardKey.escape);
    expect(find.text('Not found.'), findsNothing);
  });

  testWidgets('files of other programs are taken in, and written', (t) async {
    final csv = '${dir.path}/Orders.csv';
    File(csv).writeAsStringSync(
      'Orders of the week\n\nCode;Product;Amount;Ordered;Paid\n'
      '007;Bolt M8;1250,5;2026-12-21;yes\n012;Hinge;18400;2026-12-22;no\n031;"Lock; large";319,99;2026-12-28;yes\n',
    );
    await show(t);
    answers.open = csv;
    await tap(t, 'Open…');
    await see(t, 'Import Orders.csv');
    await see(t, '3 rows');
    expect(find.text('The 2 rows above the names are left out.'), findsNothing, reason: 'an empty line is no row');
    expect(find.text('The row above the names is left out.'), findsOneWidget);
    await picture(t, 'import');
    expect(find.text('2026-12-21'), findsOneWidget, reason: 'in the language of the window');
    await tap(t, 'Import');
    await until(t, () => find.byType(DataGrid).evaluate().isNotEmpty, 'the sheet');
    SheetViewState now() => t.state(find.byType(SheetView).last);
    var s = now();
    expect(
      [for (final c in s.columns) '${c['name']} ${c['kind']}'],
      ['Code text', 'Product text', 'Amount number', 'Ordered date', 'Paid truth'],
    );
    expect(all(s).split('\n').last, '031\tLock; large\t319.99\t2026-12-28\tyes');
    s.grid.select(CellRange((0, 2), (2, 2)));
    await settle(t);
    await t.tap(find.byTooltip('Bold'));
    await settle(t);
    // All of it as Excel, and back beside what there is.
    answers.save = '${dir.path}/All.xlsx';
    await tap(t, 'File');
    await tap(t, 'Export…');
    await see(t, 'The whole workbook, with its formats');
    await picture(t, 'export');
    await tap(t, 'Export…');
    await until(t, () => File('${dir.path}/All.xlsx').existsSync() && !s.book.working, 'the file');
    answers.open = '${dir.path}/All.xlsx';
    await tap(t, 'File');
    await tap(t, 'Import into this workbook…');
    await see(t, 'Import All.xlsx');
    // It would go into the sheet it is from.
    await see(t, 'Nothing differs.');
    await tap(t, 'Orders');
    await tap(t, 'a new sheet');
    await until(t, () => find.text('Nothing differs.').evaluate().isEmpty, 'the sample');
    await tap(t, 'Import');
    await see(t, 'Orders 2');
    s = now();
    expect(s.name, 'Orders 2');
    s.grid.go(1, 2);
    await settle(t);
    expect(s.selected.value.$1['bold'], 'true');
    expect(s.columns.first['kind'], 'text');
    // Only what is seen, as CSV.
    s.setLook({
      'filters': [
        {
          'column': s.columns.last['id'],
          'is': 'one_of',
          'values': ['true'],
        },
      ],
    });
    await settle(t);
    answers.save = '${dir.path}/some.csv';
    await tap(t, 'File');
    await tap(t, 'Export…');
    await tap(t, 'CSV');
    await tap(t, 'Export…');
    await until(t, () => File('${dir.path}/some.csv').existsSync() && !s.book.working, 'the file');
    expect(File('${dir.path}/some.csv').readAsLinesSync().skip(1), [
      '007,Bolt M8,1250.5,2026-12-21,yes',
      '031,Lock; large,319.99,2026-12-28,yes',
    ]);
    // What is none of these is said.
    File('${dir.path}/bad.xlsx').writeAsStringSync('no');
    answers.open = '${dir.path}/bad.xlsx';
    await tap(t, 'File');
    await tap(t, 'Import into this workbook…');
    await see(t, 'This is not an Excel file, or it is damaged.');
    await tap(t, 'Cancel');
    await settle(t);
    expect(t.takeException(), isNull);
  });

  testWidgets('a sheet shows another workbook, which is only read', (t) async {
    // Somebody's price list, in a file.
    final prices = '${dir.path}/Prices.ncwb';
    final there = Core.ask('book.new', {'sheet': 'Prices'});
    dynamic of(String command, [Map<String, Object?> q = const {}]) => Core.ask(command, {...q, 'book': there});
    List<String> change(Map<String, Object?> c) => ((of('book.change', {'change': c}) as Map)['new'] as List).cast();
    final far = (((of('book.describe') as Map)['sheets'] as List).first as Map)['id'] as String;
    final columns = [
      for (final (name, kind) in [('Good', 'text'), ('Price', 'number')])
        change({'what': 'add_column', 'sheet': far, 'name': name, 'kind': kind}).first,
    ];
    final rows = change({
      'what': 'add_rows',
      'sheet': far,
      'rows': [
        for (final (good, price) in [('Bolt M8', '25'), ('Nut M8', '10'), ('Washer', '4')])
          {columns[0]: good, columns[1]: price},
      ],
    });
    of('book.save', {'path': prices});

    await show(t);
    await tap(t, 'New workbook');
    await settle(t);
    answers.open = prices;
    await t.tap(find.byTooltip('Data source…'));
    await see(t, 'Data from elsewhere');
    await tap(t, 'PostgreSQL');
    await settle(t);
    final fields = find.descendant(of: find.byType(AlertDialog), matching: find.byType(TextField));
    for (final (i, text) in ['db.example.com', '5432', 'shop', 'reader', 'secret'].indexed) {
      await t.enterText(fields.at(i), text);
    }
    await picture(t, 'source-database');
    await tap(t, 'Another workbook');
    await tap(t, 'Choose a file…');
    await see(t, 'Which sheet?');
    await picture(t, 'source-workbook');
    await tap(t, 'Show it');
    await until(t, () => find.textContaining('From Prices.ncwb').evaluate().isNotEmpty, 'the sheet');
    SheetViewState s() => t.state(find.byType(SheetView).last);
    await until(t, () => s().rows == 3, 'its rows');
    expect(all(s()), 'Bolt M8\t25\nNut M8\t10\nWasher\t4');

    // It is only read, but a column of one's own can be beside it.
    s().grid.go(0, 1);
    await type(t, '1');
    await until(t, () => find.textContaining('comes from a data source').evaluate().isNotEmpty, 'the refusal');
    await press(t, LogicalKeyboardKey.escape);
    await settle(t);
    s().grid.go(1, 2);
    await type(t, 'our supplier');
    await until(t, () => all(s()).contains('our supplier'), 'the note');

    // There something changes.
    of('book.change', {
      'change': {
        'what': 'set_cells',
        'sheet': far,
        'cells': [
          {'row': rows[1], 'column': columns[1], 'value': '11'},
        ],
      },
    });
    of('book.save');
    await tap(t, 'Refresh');
    await until(t, () => all(s()).contains('Nut M8\t11\tour supplier'), 'the new price');
    await picture(t, 'source');

    // And then it is gone: what was read last is still here.
    File(prices).renameSync('$prices.away');
    await tap(t, 'Refresh');
    await until(t, () => find.textContaining('could not be refreshed').evaluate().isNotEmpty, 'why');
    expect(s().rows, 3);
    await picture(t, 'source-gone');
    of('book.close', {'lose': true});
    expect(t.takeException(), isNull);
  });

  // The other program: made by `cargo test`, or `cargo build -p workbook-sources --example shop`.
  File shop() {
    // The program under test is somewhere below the repository.
    var at = File(Platform.resolvedExecutable).parent;
    while (!File('${at.path}/Cargo.lock').existsSync() && at.path != at.parent.path) {
      at = at.parent;
    }
    return File('${at.path}/target/debug/examples/shop${Platform.isWindows ? '.exe' : ''}');
  }

  testWidgets('a table of a database is worked on, while another program does too', (t) async {
    final other = await t.runAsync(() => Process.start(shop().path, const []));
    addTearDown(other!.kill);
    final lines = StreamIterator(other.stdout.transform(utf8.decoder).transform(const LineSplitter()));
    Future<String> line() async => (await t.runAsync(() async => await lines.moveNext() ? lines.current : ''))!;
    Future<void> there(String sql) async {
      other.stdin.writeln(sql);
      expect(await line(), 'done');
    }

    final port = await line();
    await show(t);
    await tap(t, 'New workbook');
    await settle(t);
    await t.tap(find.byTooltip('Data source…'));
    await see(t, 'Data from elsewhere');
    await tap(t, 'nucleus');
    await settle(t);
    final fields = find.descendant(of: find.byType(AlertDialog), matching: find.byType(TextField));
    for (final (i, text) in ['127.0.0.1', port, 'nucleus', 'clerk', 'open'].indexed) {
      await t.enterText(fields.at(i), text);
    }
    await t.pump();
    await tap(t, 'Connect');
    await see(t, 'Which table?');
    await tap(t, 'Work on this table: what I write here goes into the database too');
    await settle(t);
    await picture(t, 'work-open');
    await tap(t, 'Show it');
    await until(t, () => find.textContaining('what you write goes there too').evaluate().isNotEmpty, 'the sheet');
    SheetViewState s() => t.state(find.byType(SheetView).last);
    await until(t, () => s().rows == 5, 'its rows');
    Map waits() => s().book.ask('sources.waits', {'sheet': s().book.sheets.last['id']}) as Map;
    Future<void> put(int row, int column, String text) async {
      s().grid.go(row, column);
      await type(t, text);
    }

    // What is written goes by itself.
    await put(0, 2, '115');
    await until(t, () => waits()['waits'] == 0, 'it goes');
    // Meanwhile the other writes two cells, and we write them too; one the database does not take.
    await there("UPDATE stock SET pieces = 320 WHERE id = 2");
    await there("UPDATE stock SET shelf = 'C7' WHERE id = 4");
    await put(1, 2, '335');
    await put(3, 4, 'B2');
    await put(2, 2, '-5');
    await until(t, () => find.text('To review: 3').evaluate().isNotEmpty, 'the questions');
    expect(all(s()), contains('Nut M8\t320'));
    await picture(t, 'work');
    await tap(t, 'To review: 3');
    await see(t, 'Changes to review');
    await picture(t, 'work-review');
    // Any of the three can be the last, and that one is only reached by scrolling.
    final mine = find.text('Overwrite with mine').first;
    await t.ensureVisible(mine);
    await settle(t);
    await t.tap(mine);
    await until(t, () => waits()['waits'] == 0 && waits()['asks'] == 2, 'the answer goes');
    await tap(t, 'Keep what is there for all');
    await tap(t, 'Close');
    await settle(t);
    expect(find.textContaining('To review').evaluate(), isEmpty);
    // The first asked about, by its place in the table, was one of the two.
    await tap(t, 'Refresh');
    await settle(t);
    final now = all(s());
    expect(now.contains('Nut M8\t335') != now.contains('0.12\tB2'), isTrue, reason: now);
    expect(now, contains('Bolt M8\t115'));

    // The database is gone: work goes on, and waits.
    other.kill();
    await t.runAsync(() => other.exitCode);
    await put(4, 2, '200');
    await until(t, () => find.textContaining('could not be refreshed').evaluate().isNotEmpty, 'why');
    expect(find.text('1 cell waits to be sent'), findsOneWidget);
    await picture(t, 'work-offline');
    expect(t.takeException(), isNull);
  }, skip: !shop().existsSync());

  testWidgets('a file that comes again changes only what differs', (t) async {
    final file = '${dir.path}/Prices.csv';
    void prices(Map<String, String> of) => File(file).writeAsStringSync(
      'Code,Product,Price\n${[for (final MapEntry(:key, :value) in of.entries) '$key,$value\n'].join()}',
    );
    final first = {for (var i = 1; i <= 24; i++) 'P-${100 + i}': 'Product $i,${i * 10 + 5}'};
    prices({...first, 'P-105': 'Product 5,n/a'});
    await show(t);
    answers.open = file;
    await tap(t, 'Open…');
    await see(t, 'Price: could be “Number”, but for 1 value (row 6).');
    await picture(t, 'import-checks');
    await tap(t, 'Take as “Number”, the rest empty');
    await see(t, 'Price: 1 value does not fit, and will be empty (row 6).');
    await tap(t, 'Import');
    await until(t, () => find.byType(DataGrid).evaluate().isNotEmpty, 'the sheet');
    final s = t.state<SheetViewState>(find.byType(SheetView).last);
    expect((s.rows, s.columns.last['kind']), (24, 'number'));
    // The same once more.
    await tap(t, 'File');
    await tap(t, 'Import into this workbook…');
    await see(t, 'Nothing differs.');
    await tap(t, 'Cancel');
    await settle(t);
    // The next one, with the user's own column beside it.
    s.book.change({'what': 'add_column', 'sheet': s.book.sheets.first['id'], 'name': 'Note', 'kind': 'text'});
    await settle(t);
    prices({
      ...first..remove('P-103'),
      'P-104': 'Product 4,48.50',
      'P-107': 'Product 7 XL,75',
      'P-201': 'Hinge,320',
      'P-202': 'Lock,1250',
    });
    await tap(t, 'File');
    await tap(t, 'Import into this workbook…');
    await see(t, '2 new rows  ·  3 changed  ·  20 the same  ·  1 no longer in the file');
    await picture(t, 'import-again');
    await tap(t, 'Import');
    await until(t, () => s.rows == 26, 'the new rows');
    expect([for (final c in s.columns) c['name']], ['Code', 'Product', 'Price', 'Note']);
    expect(all(s), contains('P-104\tProduct 4\t48.5'));
    expect(all(s), contains('P-103'), reason: 'it was not asked to delete it');
    // One step back.
    s.book.undo();
    await settle(t);
    expect(s.rows, 24);
    expect(t.takeException(), isNull);
  });

  testWidgets('workbooks begin as templates', (t) async {
    await show(t);
    await see(t, 'Start from a template');
    await tap(t, 'Orders');
    await until(t, () => find.byType(DataGrid).evaluate().isNotEmpty, 'the sheet');
    await see(t, 'Customers');
    final s = t.state<SheetViewState>(find.byType(SheetView).last);
    expect(s.columns.first['name'], 'Order number');
    // It computes as soon as there is something in it.
    void rows(int sheet, List<Map<String, String>> all) {
      final of = s.book.sheets[sheet];
      final ids = {for (final c in (of['columns'] as List).cast<Map>()) c['name'] as String: c['id'] as String};
      s.book.change({
        'what': 'add_rows',
        'sheet': of['id'],
        'rows': [
          for (final r in all) {for (final MapEntry(:key, :value) in r.entries) ids[key]!: value},
        ],
      });
    }

    rows(1, [
      {'Name': 'Kovács Bt.'},
      {'Name': 'Alma Kft.'},
    ]);
    Map<String, String> order(
      String n,
      String on,
      String who,
      String what,
      String many,
      String price,
      String due,
      String state,
    ) => {
      'Order number': n,
      'Ordered on': on,
      'Customer': who,
      'Product': what,
      'Amount': many,
      'Unit price': price,
      'Due on': due,
      'State': state,
    };
    rows(0, [
      order('R-101', '2026-01-05', 'Kovács Bt.', 'Shelf, oak', '4', '18500', '2026-01-20', 'done'),
      order('R-102', '2026-01-07', 'Alma Kft.', 'Table leg', '40', '1250', '2026-01-23', 'in progress'),
      order('R-103', '2026-01-08', 'Kovács Bt.', 'Hinge', '200', '180', '2026-02-02', 'sent'),
    ]);
    await until(t, () => s.rows == 3, 'the orders');
    expect(all(s), allOf(contains('74000'), contains('50000'), contains('36000')));
    await settle(t);
    await picture(t, 'template');
    s.book.change({'what': 'rename_sheet', 'sheet': s.book.sheets.first['id'], 'name': 'Our orders'});
    answers.save = '${dir.path}/Our way.ncwt';
    await tap(t, 'File');
    await tap(t, 'Save as template…');
    await until(t, () => File('${dir.path}/Our way.ncwt').existsSync() && !s.book.working, 'the file');
    await tap(t, 'File');
    await tap(t, 'Close');
    await tap(t, "Don't save");
    await see(t, 'Our way');
    await picture(t, 'templates');
    await tap(t, 'Our way');
    await see(t, 'Our orders');
    await see(t, 'Untitled');
    expect(t.takeException(), isNull);
  });

  testWidgets(
    'a million rows scroll smoothly',
    (t) async {
      final s = await sheet(t);
      await Clipboard.setData(const ClipboardData(text: 'bolt\t1\t2,000\nnut\t2\t4,000'));
      await press(t, LogicalKeyboardKey.keyV, command: true);
      await until(t, () => s.rows == 2, 'two rows');
      for (var n = 2; n < 1000000; n *= 10) {
        final to = math.min(n * 10, 1000000);
        await s.book.actLater('view.fill', {
          'view': 1,
          'from': {'top': 0, 'left': 0, 'bottom': 2, 'right': 3},
          'to': {'top': 0, 'left': 0, 'bottom': to, 'right': 3},
          'how': {'language': 'en', 'column': 'Column'},
        });
      }
      await settle(t);
      expect(s.rows, 1000000);
      // As many formatted cells as are promised to scroll.
      await s.book.actLater('view.style', {
        'view': 1,
        'at': {'top': 0, 'left': 0, 'bottom': 33334, 'right': 3},
        'level': 'cells',
        'set': {'bold': 'true', 'fill': 'yellow', 'border_bottom': 'thin', 'grouped': 'true'},
      });
      await settle(t);
      final grid = t.renderObject(find.byType(DataGrid).first);
      expect(grid.attached, isTrue);
      final vertical = t.state<ScrollableState>(
        find.descendant(of: find.byType(DataGrid), matching: find.byType(Scrollable)).first,
      );
      final times = <int>[];
      void note(List<ui.FrameTiming> f) => times.addAll(f.map((f) => f.buildDuration.inMicroseconds));
      t.binding.addTimingsCallback(note);
      final p = vertical.position;
      for (var i = 0; i < 240; i++) {
        // By a line, by a page, and anywhere.
        p.jumpTo(
          i < 80
              ? i * 60.0
              : i < 160
              ? 2e5 + i * 700.0
              : p.maxScrollExtent * ((i * 7919) % 1000) / 1000,
        );
        await t.pump(const Duration(milliseconds: 8));
      }
      await Future<void>.delayed(const Duration(milliseconds: 300));
      t.binding.removeTimingsCallback(note);
      times.sort();
      // ignore: avoid_print
      print('frames ${times.length}: median ${times[times.length ~/ 2]} µs, 99% ${times[times.length * 99 ~/ 100]} µs');
      expect(times[times.length ~/ 2], lessThan(16000));
    },
    skip: !const bool.fromEnvironment('MILLION'),
    timeout: const Timeout(Duration(minutes: 3)),
  );

  testWidgets('a workbook is shared from here, and joined by a link alone', (t) async {
    final free = await ServerSocket.bind('127.0.0.1', 0);
    final port = free.port;
    await free.close();
    await Sharing.hub({'do': 'set', 'port': port});
    // Not this computer's own name: the pictures are public.
    Sharing.machine = 'office-pc';
    addTearDown(() => Sharing.hub({'do': 'set', 'open': false}));
    await show(t, args: [await made('Stock.ncwb')]);
    await see(t, 'Saved');
    await tap(t, 'File');
    await tap(t, 'Share…');
    await fill(t, 'Your name, as others see it', 'Anna');
    await settle(t);
    await picture(t, 'share');
    await tap(t, 'Share');
    await see(t, 'People and devices');
    await see(t, 'Owner');
    await see(t, 'Shared');
    await fill(t, 'Whom do you invite?', 'Béla');
    await settle(t);
    await tap(t, 'Invite');
    await see(t, 'Copy the link');
    await picture(t, 'people');
    await tap(t, 'Copy the link');
    await see(t, 'Copied');
    final link = (await Clipboard.getData('text/plain'))!.text!;
    expect(Sharing.isLink(link), isTrue);
    await tap(t, 'Close');
    await tap(t, 'File');
    await tap(t, 'Close');
    // It stays on this computer, without a file.
    await see(t, 'Shared workbooks');
    await tap(t, 'Join');
    await fill(t, 'Link', 'https://example.com');
    await settle(t);
    expect(find.text('That is not a link for this.'), findsOneWidget);
    await fill(t, 'Link', link);
    await fill(t, 'Your name, as others see it', 'Béla');
    await settle(t);
    await picture(t, 'join');
    await tap(t, 'Join');
    await see(t, 'Shared');
    await tap(t, 'File');
    await see(t, 'Who changed what…');
    expect(find.text('People and devices…'), findsNothing);
    await tap(t, 'Close');
    await see(t, 'Shared workbooks');
    expect(find.text('Stock'), findsWidgets);
    await picture(t, 'shared');
  });

  testWidgets('a window closed while its workbook is being shared takes nothing any more', (t) async {
    final free = await ServerSocket.bind('127.0.0.1', 0);
    final port = free.port;
    await free.close();
    await Sharing.hub({'do': 'set', 'port': port});
    addTearDown(() => Sharing.hub({'do': 'set', 'open': false}));
    final before = Sharing.all.length;
    await show(t, args: [await made('Left.ncwb')]);
    await see(t, 'Saved');
    await tap(t, 'File');
    await tap(t, 'Share…');
    await fill(t, 'Your name, as others see it', 'Anna');
    await settle(t);
    await t.tap(find.text('Share').last);
    // At the first sight of it: here it is done in a moment.
    for (var i = 0; i < 1000 && find.byType(LinearProgressIndicator).evaluate().isEmpty; i++) {
      await t.pump(const Duration(milliseconds: 1));
    }
    await t.pumpWidget(const SizedBox());
    // Shared, or not yet begun and given up: what comes too late is no error.
    for (var i = 0; i < 30 && Sharing.all.length == before; i++) {
      await t.pump(const Duration(milliseconds: 100));
    }
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('two work in one workbook, and what met is asked about', (t) async {
    final free = await ServerSocket.bind('127.0.0.1', 0);
    final port = free.port;
    await free.close();
    await Sharing.hub({'do': 'set', 'port': port});
    Sharing.machine = 'office-pc';
    addTearDown(() => Sharing.hub({'do': 'set', 'open': false}));
    await goods(t);
    await tap(t, 'File');
    await tap(t, 'Share…');
    await fill(t, 'Name of the workbook', 'Stock');
    await fill(t, 'Your name, as others see it', 'Anna');
    await settle(t);
    await tap(t, 'Share');
    await see(t, 'People and devices');
    await fill(t, 'Whom do you invite?', 'Béla');
    await settle(t);
    await tap(t, 'Invite');
    await tap(t, 'Copy the link');
    await see(t, 'Copied');
    final link = (await Clipboard.getData('text/plain'))!.text!;
    await tap(t, 'Close');
    await see(t, 'Shared');
    // Another person's computer, without a window.
    final other = await Book.join(link, person: 'Béla', machine: 'laptop');
    final sheet = other.sheets.first['id'] as String;
    final view = (other.ask('view.open', {'sheet': sheet}) as Map)['view'];
    void enter(int row, int column, String value) => other.act('view.enter', {
      'view': view,
      'top': row,
      'left': column,
      'cells': [
        [value],
      ],
      'how': {'language': 'en', 'column': 'Column {n}'},
    });
    String there(int row, int column) =>
        ((((other.ask('view.rows', {'view': view, 'from': row, 'count': 1, 'language': 'en'}) as Map)['rows'] as List)
                    .first
                as List)[column + 1]
            as String?) ??
        '';
    final mine = t.state<SheetViewState>(find.byType(SheetView).first);
    String here(int row) => all(mine).split('\n')[row];

    // What one writes the other sees, and a menu that is open holds it back.
    enter(0, 1, '26');
    await until(t, () => here(0).split('\t')[1] == '26', 'the change of the other');
    mine.grid.go(1, 1);
    await type(t, '13');
    await until(t, () => there(1, 1) == '13', 'the change made here');
    await tap(t, 'File');
    await tap(t, 'People and devices…');
    await see(t, 'Béla');
    other.act('view.delete_rows', {'view': view, 'from': 0, 'to': 1});
    await t.pump(const Duration(milliseconds: 300));
    expect(here(0), startsWith('Bolt M8'));
    await tap(t, 'Close');
    await until(t, () => here(0).startsWith('Nut M8'), 'the row to go');

    // The other writes into a cell, and before that is seen here the hub is
    // away, and the same cell is written into.
    final may = mine.book.mayMove;
    mine.book.mayMove = () => false;
    enter(0, 1, '14');
    await until(t, () => other.together.value.waiting == 0, 'the change of the other at the hub');
    await t.pump(const Duration(milliseconds: 200));
    await Sharing.hub({'do': 'set', 'open': false});
    mine.grid.go(0, 1);
    await type(t, '15');
    mine.grid.go(1, 1);
    await type(t, '5');
    mine.book.mayMove = may;
    await see(t, 'Offline, 2 changes waiting');
    await picture(t, 'offline');
    await Sharing.hub({'do': 'set', 'open': true});
    await see(t, 'Shared');
    await tap(t, 'Review');
    await see(t, 'Yours: 15');
    await see(t, 'There now: 14');
    await picture(t, 'unsent');
    await tap(t, 'Show it');
    await settle(t);
    expect((mine.grid.range.top, mine.grid.range.left), (0, 1));
    expect(here(0).split('\t')[1], '14');
    mine.grid.go(3, 0);
    await settle(t);
    await picture(t, 'unsent-cell');
    await until(t, () => there(1, 1) == '5', 'the other change');
    await tap(t, 'Review');
    await tap(t, 'Overwrite with mine');
    await tap(t, 'Close');
    await until(t, () => there(0, 1) == '15' && here(0).split('\t')[1] == '15', 'mine for both');
    expect(find.text('Review'), findsNothing);
    await other.close(lose: true);
    other.dispose();
    expect(t.takeException(), isNull);
  });

  testWidgets('a newer version is told of, and taken only if it is ours', (t) async {
    // Signed by a key of this test's own.
    const text =
        '{"version":"99.0.0","files":{"macos-aarch64":{"name":"new.tar.gz","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"},"macos-x86_64":{"name":"new.tar.gz","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"},"linux-x86_64":{"name":"new.tar.gz","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"},"windows-x86_64":{"name":"new.tar.gz","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}}';
    const signature =
        'd28c4b519ebaa1416c1f3c6f0e6c50963b37c741d859875b7317acaa1fe95027'
        'add9769ba70cc0c822b73a3506d800e71c1d701f637ab82adcff1f62250f6701';
    final server = await HttpServer.bind('127.0.0.1', 0);
    addTearDown(() => server.close(force: true));
    var news = jsonEncode({'text': text.replaceFirst('99.0.0', '99.0.1'), 'signature': signature});
    server.listen((q) {
      q.response.write(q.uri.path.endsWith('update.json') ? news : 'abd');
      q.response.close();
    });
    Updates.instead = Channel(
      server: 'http://127.0.0.1:${server.port}',
      key: 'ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c',
    );
    addTearDown(() => Updates.instead = null);
    await show(t);
    await tap(t, 'About and licences');
    await see(t, 'Look for new versions');
    await tap(t, 'Look now');
    await until(t, () => find.textContaining('signature').evaluate().isNotEmpty, 'the refusal');
    news = jsonEncode({'text': text, 'signature': signature});
    await tap(t, 'Look now');
    await until(t, () => find.text('Version 99.0.0 is out.').evaluate().length == 2, 'the newer one');
    await picture(t, 'about');
    // What comes is not what was released.
    await t.tap(find.text('Update').last);
    await until(t, () => find.textContaining('not the one that was released').evaluate().isNotEmpty, 'the check');
    await tap(t, 'Licences');
    await see(t, 'Powered by Flutter');
    await t.tap(find.byType(BackButton).last);
    await settle(t);
    await t.tap(find.text('Close').last);
    await settle(t);
    await picture(t, 'update');
    await tap(t, 'Not now');
    expect(find.textContaining('99.0.0'), findsNothing);
    expect((Core.ask('desk.settings') as Map)['updates'], containsPair('passed', '99.0.0'));
  });

  testWidgets('who else is here is seen, and what they change flashes', (t) async {
    final free = await ServerSocket.bind('127.0.0.1', 0);
    final port = free.port;
    await free.close();
    await Sharing.hub({'do': 'set', 'port': port});
    Sharing.machine = 'office-pc';
    addTearDown(() => Sharing.hub({'do': 'set', 'open': false}));
    await goods(t);
    await tap(t, 'File');
    await tap(t, 'Share…');
    await fill(t, 'Name of the workbook', 'Stock');
    await fill(t, 'Your name, as others see it', 'Anna Kiss');
    await tap(t, 'Share');
    await see(t, 'People and devices');
    await tap(t, 'Close');
    await see(t, 'Shared');
    final s = t.state<SheetViewState>(find.byType(SheetView).first);
    final book = s.book;
    Future<dynamic> hub(Map<String, Object?> ask) => book.askBeside('share.manage', {'ask': ask});
    final others = <(Book, Object?)>[];
    for (final (name, machine) in [('Béla Nagy', 'laptop'), ('Cili Tóth', 'desk')]) {
      final person = await hub({'do': 'add', 'name': name, 'role': 'editor'});
      final b = await Book.join(
        await hub({'do': 'invite', 'person': person}) as String,
        person: name,
        machine: machine,
      );
      final sheet = b.sheets.first['id'] as String;
      others.add((b, (b.ask('view.open', {'sheet': sheet}) as Map)['view']));
    }
    void at(int who, int row, int column, {bool edits = false}) {
      final (b, view) = others[who];
      final sheet = b.sheets.first;
      final id = ((sheet['columns'] as List)[column] as Map)['id'];
      b.here({'sheet': sheet['id'], 'view': view, 'at': row, 'column': id, 'edits': edits});
    }

    // Where they are, here; and where the user is, there.
    at(0, 1, 1);
    at(1, 3, 0, edits: true);
    await see(t, 'BN');
    await see(t, 'CT');
    s.grid.go(2, 2);
    await until(t, () {
      final here = others[0].$1.together.value.others.where((o) => o.name == 'Anna Kiss').firstOrNull;
      return here?.column == s.columns[2]['id'] && here!.row != null && !here.edits;
    }, 'the user there');
    await settle(t);
    await picture(t, 'here');
    await t.tap(find.text('CT'));
    await until(t, () => (s.grid.range.top, s.grid.range.left) == (3, 0), 'the place of the other');
    s.grid.go(2, 2);
    // Their names go after a while, as they cover what is above.
    await until(t, () => s.guests.length == 2 && s.guests.every((g) => g.name == null), 'the names to go');
    // A change of theirs flashes, and fades.
    final (b, view) = others[0];
    b.act('view.enter', {
      'view': view,
      'top': 1,
      'left': 1,
      'cells': [
        ['14'],
      ],
      'how': {'language': 'en', 'column': 'Column {n}'},
    });
    for (var i = 0; i < 400 && s.grid.flashing == 0; i++) {
      await t.pump(const Duration(milliseconds: 10));
    }
    expect(s.grid.flashing, 1);
    await picture(t, 'flash');
    await until(t, () => s.grid.flashing == 0, 'it to fade');
    // One's own does not.
    s.grid.go(0, 1);
    await type(t, '27');
    expect(s.grid.flashing, 0);
    // While one writes it is told so.
    await press(t, LogicalKeyboardKey.f2);
    await until(t, () => b.together.value.others.any((o) => o.name == 'Anna Kiss' && o.edits), 'the writing');
    await press(t, LogicalKeyboardKey.escape);
    // Switched off, nobody sees the user, who still sees them.
    await tap(t, 'File');
    await tap(t, 'Live updates');
    await tap(t, 'Show others where I am');
    await until(t, () => b.together.value.others.every((o) => o.name != 'Anna Kiss'), 'the user to go');
    expect(find.text('BN'), findsOneWidget);
    await tap(t, 'File');
    await tap(t, 'Live updates');
    await tap(t, 'Show others where I am');
    await until(t, () => b.together.value.others.any((o) => o.name == 'Anna Kiss'), 'the user again');
    for (final (b, _) in others) {
      await b.close(lose: true);
      b.dispose();
    }
    await until(t, () => find.text('BN').evaluate().isEmpty, 'them to go');
    expect(t.takeException(), isNull);
  });

  testWidgets('each does what their role lets them, and the owner sees who changed what', (t) async {
    final free = await ServerSocket.bind('127.0.0.1', 0);
    final port = free.port;
    await free.close();
    await Sharing.hub({'do': 'set', 'port': port});
    Sharing.machine = 'office-pc';
    addTearDown(() => Sharing.hub({'do': 'set', 'open': false}));
    final mine = await goods(t);
    await tap(t, 'File');
    await tap(t, 'Share…');
    await fill(t, 'Name of the workbook', 'Stock');
    await fill(t, 'Your name, as others see it', 'Anna');
    await settle(t);
    await tap(t, 'Share');
    await see(t, 'People and devices');
    final book = mine.mounted ? mine.book : t.state<SheetViewState>(find.byType(SheetView).first).book;
    Future<dynamic> hub(Map<String, Object?> ask) => book.askBeside('share.manage', {'ask': ask});
    // Who is invited gets a role at once.
    await fill(t, 'Whom do you invite?', 'Béla');
    await settle(t);
    await tap(t, 'Editor');
    await see(t, 'Sees everything, and adds rows by the form.');
    await settle(t);
    await picture(t, 'roles');
    await tap(t, 'Contributor');
    await settle(t);
    await tap(t, 'Invite');
    await tap(t, 'Copy the link');
    await see(t, 'Copied');
    final link = (await Clipboard.getData('text/plain'))!.text!;
    await tap(t, 'Close');
    await see(t, 'Shared');
    final other = await Book.join(link, person: 'Béla', machine: 'laptop');
    addTearDown(other.dispose);
    expect((other.role, other.readOnly, other.adds), ('contributor', true, true));
    final sheet = other.sheets.first['id'] as String;
    final view = (other.ask('view.open', {'sheet': sheet}) as Map)['view'];
    final how = {'language': 'en', 'column': 'Column {n}'};
    void enter(int row, int column, String value) => other.act('view.enter', {
      'view': view,
      'top': row,
      'left': column,
      'cells': [
        [value],
      ],
      'how': how,
    });
    expect(() => enter(0, 1, '1'), throwsA(isA<CoreError>().having((e) => e.code, 'code', 'role')));
    // As an editor they may, without opening it again.
    final people = (await hub({'do': 'people'}) as Map)['people'] as List;
    final bela = people.cast<Map<String, dynamic>>().firstWhere((p) => p['name'] == 'Béla')['id'];
    await hub({'do': 'role', 'person': bela, 'role': 'editor'});
    await until(t, () => !other.readOnly, 'the other role');
    enter(0, 1, '26');
    final s = t.state<SheetViewState>(find.byType(SheetView).first);
    await until(t, () => all(s).startsWith('Bolt M8\t26'), 'the change of the other');
    s.grid.go(1, 2);
    await type(t, '300');
    await until(t, () => book.together.value.waiting == 0, 'the change made here');
    s.grid.go(0, 1);
    await settle(t);
    await tap(t, 'File');
    await tap(t, 'Who changed what…');
    await see(t, 'Price: 25 → 26');
    await see(t, 'Quantity: 250 → 300');
    await see(t, 'Béla joined (Contributor)');
    await see(t, 'Béla from Contributor to Editor');
    await settle(t);
    await picture(t, 'changes');
    await tap(t, 'Close');
    // Of one cell, by its menu.
    await t.tapAt(t.getRect(find.byType(DataGrid)).topLeft + const Offset(200, 48), buttons: kSecondaryButton);
    await tap(t, 'Who changed it…');
    await see(t, 'Price: 25 → 26');
    expect(find.text('Quantity: 250 → 300'), findsNothing);
    expect(find.text('Earlier ones'), findsNothing);
    await settle(t);
    await picture(t, 'changes-cell');
    await tap(t, 'Close');
    // Live updates wait as long as the user wants.
    await tap(t, 'File');
    await tap(t, 'Live updates');
    await tap(t, 'Pause live updates');
    await see(t, 'Paused');
    await tap(t, 'File');
    await tap(t, 'Live updates');
    await tap(t, 'Pause live updates');
    await see(t, 'Shared');

    // The window of one who adds rows, then of one who looks only, then it ends.
    final anna = people.cast<Map<String, dynamic>>().firstWhere((p) => p['name'] == 'Anna')['id'];
    await hub({'do': 'role', 'person': bela, 'role': 'owner'});
    Future<dynamic> theirs(Map<String, Object?> ask) => other.askBeside('share.manage', {'ask': ask});
    await theirs({'do': 'role', 'person': anna, 'role': 'contributor'});
    await see(t, 'You may add rows to this workbook, by the form.');
    expect(find.text('People and devices…'), findsNothing);
    await picture(t, 'contributor');
    await tap(t, 'New row');
    await fill(t, 'Product', 'Screw M4');
    await tap(t, 'Save');
    await until(t, () => all(s).contains('Screw M4'), 'the row');
    await theirs({'do': 'role', 'person': anna, 'role': 'reader'});
    await see(t, 'You may look at this workbook, not change it.');
    await picture(t, 'reader');
    await theirs({'do': 'end'});
    await see(t, 'Not shared any more');
    expect(find.textContaining('This workbook is not shared any more (since'), findsOneWidget);
    await picture(t, 'ended');
    await other.close(lose: true);
    expect(t.takeException(), isNull);
  });

  testWidgets('what the core refuses is an error with its reason', (t) async {
    expect(
      () => Core.ask('no.such'),
      throwsA(isA<CoreError>().having((e) => e.message, 'message', contains('no.such'))),
    );
  });
}
