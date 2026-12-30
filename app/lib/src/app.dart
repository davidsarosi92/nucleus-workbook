// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';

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
  const WorkbookApp({super.key, this.parts = const [], this.locale});

  final List<WorkbookPart> parts;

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
    theme: ThemeData(colorScheme: .fromSeed(seedColor: _green)),
    darkTheme: ThemeData(
      colorScheme: .fromSeed(seedColor: _green, brightness: .dark),
    ),
    home: _Start(parts: parts),
  );
}

const _green = Color(0xFF1E7A4C);

class _Start extends StatefulWidget {
  const _Start({required this.parts});
  final List<WorkbookPart> parts;

  @override
  State<_Start> createState() => _StartState();
}

class _StartState extends State<_Start> {
  String? version, wrong;
  List<String> parts = const [];

  @override
  void initState() {
    super.initState();
    try {
      version = Core.engineVersion();
      parts = Core.parts();
    } on CoreError catch (e) {
      wrong = e.message;
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return Scaffold(
      body: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: .min,
            spacing: 12,
            children: [
              Text(words.appName, style: TextTheme.of(context).headlineMedium),
              if (wrong case final w?)
                Text(words.coreFailed(w), style: TextStyle(color: ColorScheme.of(context).error))
              else ...[
                Text(words.notYet),
                Text(words.engine(version!)),
                Text(words.parts(parts.join(', '))),
                for (final p in widget.parts) ?p.onStart?.call(context),
              ],
            ],
          ),
        ),
      ),
    );
  }
}
