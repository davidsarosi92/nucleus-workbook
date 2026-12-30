// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:convert';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:workbook/src/book.dart';
import 'package:workbook/src/desk.dart';
import 'package:workbook/src/files.dart';
import 'package:workbook/workbook.dart';

/// The folder the pictures go to; empty: none are made (`DOCS.md`, Pictures).
const shots = String.fromEnvironment('SHOTS');

/// The dialogs of the system, answered before they are asked.
class Answers extends Files {
  String? open, save;
  final windows = <String?>[];
  @override
  Future<String?> toOpen(String kind) async => open;
  @override
  Future<String?> toSave(String name) async => save;
  @override
  Future<void> window([String? path]) async => windows.add(path);
}

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  late Directory dir;
  late Answers answers;

  setUp(() {
    dir = Directory(Directory.systemTemp.createTempSync('workbook').resolveSymbolicLinksSync());
    Core.ask('desk.at', {'folder': '${dir.path}/data'});
    Files.of = answers = Answers();
    pause = const Duration(milliseconds: 100);
  });
  tearDown(() => dir.deleteSync(recursive: true));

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
  }) async {
    const size = Size(1200, 760);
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
    for (var i = 0; i < 200; i++) {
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
    expect(find.text('Beépített nucleus: ${Core.engineVersion()}'), findsOneWidget);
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
    await see(t, 'Not saved');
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
        File('${dir.path}/data/recent.json')
          ..createSync(recursive: true)
          ..writeAsStringSync(jsonEncode([for (final f in list) f.path]));
        await show(t, language: language, brightness: brightness);
        expect(Theme.of(t.element(find.byType(Scaffold))).brightness, brightness);
        await see(t, hu ? 'Leltár' : 'Stock');
        await picture(t, name);
      } finally {
        shown.deleteSync(recursive: true);
      }
    });
  }

  testWidgets('what the core refuses is an error with its reason', (t) async {
    expect(
      () => Core.ask('no.such'),
      throwsA(isA<CoreError>().having((e) => e.message, 'message', contains('no.such'))),
    );
  });
}
