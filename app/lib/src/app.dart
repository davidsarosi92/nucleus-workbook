// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'beginning.dart';
import 'desk.dart';
import 'looks.dart' show letters;
import 'updates.dart';

/// What a program built on this one adds to its window. Its commands are
/// added to the core, in Rust.
class WorkbookPart {
  const WorkbookPart({this.words = const [], this.onStart});

  /// Its own texts.
  final List<LocalizationsDelegate<dynamic>> words;

  /// Shown on the first page.
  final WidgetBuilder? onStart;
}

class WorkbookApp extends StatelessWidget {
  const WorkbookApp({super.key, this.parts = const [], this.locale, this.args = const [], this.updates = Channel.own});

  final List<WorkbookPart> parts;

  /// Where its newer versions come from.
  final Channel updates;

  /// What the program was started with: files to open.
  final List<String> args;

  /// Null: the system's.
  final Locale? locale;

  @override
  Widget build(BuildContext context) => MaterialApp(
    onGenerateTitle: (context) => Words.of(context).appName,
    debugShowCheckedModeBanner: false,
    locale: locale,
    supportedLocales: Words.supportedLocales,
    localizationsDelegates: [
      Words.delegate,
      for (final p in parts) ...p.words,
      ...GlobalMaterialLocalizations.delegates,
    ],
    theme: ThemeData(
      colorScheme: .fromSeed(seedColor: _green),
      fontFamily: letters,
    ),
    darkTheme: ThemeData(
      colorScheme: .fromSeed(seedColor: _green, brightness: .dark),
      fontFamily: letters,
    ),
    home: Beginning(
      then: (_) => DeskPage(parts: parts, args: args, updates: updates),
    ),
  );
}

const _green = Color(0xFF1E7A4C);
