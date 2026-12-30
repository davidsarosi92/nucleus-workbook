// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:workbook/workbook.dart';

/// The folder the pictures go to; empty: none are made (`DOCS.md`, Pictures).
const shots = String.fromEnvironment('SHOTS');

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the window shows the version of the built-in nucleus', (t) async {
    await t.pumpWidget(const WorkbookApp(locale: Locale('en')));
    await t.pumpAndSettle();
    expect(Core.engineVersion(), matches(r'^\d+\.\d+\.\d+$'));
    expect(find.text('Built-in nucleus: ${Core.engineVersion()}'), findsOneWidget);
    expect(find.text('Parts: book, share, hub'), findsOneWidget);
  });

  testWidgets('it speaks Hungarian, and shows what another program adds', (t) async {
    await t.pumpWidget(
      WorkbookApp(
        locale: const Locale('hu'),
        parts: [WorkbookPart(onStart: (_) => const Text('a part of its own'))],
      ),
    );
    await t.pumpAndSettle();
    expect(find.text('Beépített nucleus: ${Core.engineVersion()}'), findsOneWidget);
    expect(find.text('a part of its own'), findsOneWidget);
  });

  for (final (name, language, brightness) in [
    ('start', 'en', Brightness.light),
    ('start-dark', 'en', Brightness.dark),
    ('start-hungarian', 'hu', Brightness.light),
  ]) {
    testWidgets('how it looks: $name', (t) async {
      const size = Size(1200, 760);
      final key = GlobalKey();
      await t.pumpWidget(
        Align(
          alignment: Alignment.topLeft,
          child: OverflowBox(
            alignment: Alignment.topLeft,
            minWidth: size.width,
            maxWidth: size.width,
            minHeight: size.height,
            maxHeight: size.height,
            child: RepaintBoundary(
              key: key,
              child: MediaQuery(
                data: MediaQueryData(size: size, platformBrightness: brightness),
                child: WorkbookApp(locale: Locale(language)),
              ),
            ),
          ),
        ),
      );
      await t.pumpAndSettle();
      expect(Theme.of(t.element(find.byType(Scaffold))).brightness, brightness);
      if (shots.isEmpty) return;
      final image = await (key.currentContext!.findRenderObject()! as RenderRepaintBoundary).toImage(pixelRatio: 1.5);
      final png = await image.toByteData(format: ui.ImageByteFormat.png);
      File('$shots/$name.png').writeAsBytesSync(png!.buffer.asUint8List());
    });
  }

  testWidgets('what the core refuses is an error with its reason', (t) async {
    expect(
      () => Core.ask('no.such'),
      throwsA(isA<CoreError>().having((e) => e.message, 'message', contains('no.such'))),
    );
  });
}
