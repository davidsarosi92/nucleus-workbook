// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:workbook/workbook.dart';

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

  testWidgets('what the core refuses is an error with its reason', (t) async {
    expect(
      () => Core.ask('no.such'),
      throwsA(isA<CoreError>().having((e) => e.message, 'message', contains('no.such'))),
    );
  });
}
