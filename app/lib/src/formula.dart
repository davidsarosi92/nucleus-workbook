// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Writing formulas: their colours, what is offered while they are typed, the
/// line above the grid and the library of functions. All of it is made of
/// what the core tells of its functions.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';
import 'looks.dart';

typedef Json = Map<String, dynamic>;

/// By turns, for the columns of a formula.
const _colors = ['blue', 'orange', 'purple', 'green', 'pink', 'teal'];

/// The colour of the [n]th column a formula names.
Color columnColor(int n, {required bool dark}) => colorOf(_colors[n % _colors.length], fill: false, dark: dark)!;

/// A text that shows a formula's parts in their colours.
class FormulaController extends TextEditingController {
  /// As the core told them; of the text as it was then.
  List<Json> marks = const [];

  @override
  TextSpan buildTextSpan({required BuildContext context, TextStyle? style, required bool withComposing}) {
    if (!text.startsWith('=') || marks.isEmpty) {
      return super.buildTextSpan(context: context, style: style, withComposing: withComposing);
    }
    return coloured(text, marks, ColorScheme.of(context), style);
  }
}

TextSpan coloured(String text, List<Json> marks, ColorScheme colors, TextStyle? style) {
  final dark = colors.brightness == Brightness.dark;
  final parts = <TextSpan>[];
  var at = 0;
  for (final m in marks) {
    final from = m['at'] as int, to = from + (m['length'] as int);
    if (from < at || to > text.length) break;
    if (from > at) parts.add(TextSpan(text: text.substring(at, from)));
    parts.add(
      TextSpan(
        text: text.substring(from, to),
        style: switch (m['is']) {
          'column' || 'cells' => TextStyle(color: columnColor(m['color'] as int, dark: dark)),
          'function' => const TextStyle(fontWeight: FontWeight.w600),
          'text' => TextStyle(color: colors.tertiary),
          'unknown' => TextStyle(
            decoration: TextDecoration.underline,
            decorationColor: colors.error,
            decorationStyle: TextDecorationStyle.wavy,
          ),
          _ => null,
        },
      ),
    );
    at = to;
  }
  if (at < text.length) parts.add(TextSpan(text: text.substring(at)));
  return TextSpan(style: style, children: parts);
}

/// Under a formula being written: the function's parameters, what could be
/// meant, and what it gives in this row.
class FormulaHelp extends StatelessWidget {
  const FormulaHelp({super.key, required this.help, required this.open, required this.chosen, required this.take});
  final Json help;

  /// Whether the list is; and which one of it is chosen, -1: none.
  final bool open;
  final int chosen;
  final void Function(Json offer) take;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final offers = open ? (help['offers'] as List).cast<Json>() : const <Json>[];
    final call = help['call'] as Json?;
    final result = help['result'] as Json?;
    final small = TextStyle(fontSize: 12, color: colors.onSurfaceVariant);
    // What is chosen in it is still the text's: it does not end the typing.
    return TextFieldTapRegion(
      child: Material(
        color: colors.surfaceContainerLow,
        elevation: 4,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minWidth: 300, maxWidth: 440),
          child: Column(
            mainAxisSize: .min,
            crossAxisAlignment: .start,
            children: [
              if (call != null)
                Padding(
                  padding: const EdgeInsets.fromLTRB(8, 6, 8, 4),
                  child: Column(
                    crossAxisAlignment: .start,
                    children: [
                      _call(call, words, colors),
                      if (call['takes'] case final String t) Text(t, style: small),
                    ],
                  ),
                ),
              if (offers.isNotEmpty)
                ConstrainedBox(
                  constraints: const BoxConstraints(maxHeight: 26.0 * 7),
                  child: ListView.builder(
                    shrinkWrap: true,
                    itemExtent: 26,
                    controller: ScrollController(initialScrollOffset: (chosen - 6).clamp(0, offers.length) * 26.0),
                    itemCount: offers.length,
                    itemBuilder: (context, i) => _offer(offers[i], i == chosen, colors, small),
                  ),
                ),
              if (offers.isNotEmpty && chosen >= 0 && offers[chosen]['text'] != null)
                Padding(
                  padding: const EdgeInsets.fromLTRB(8, 4, 8, 4),
                  child: Text(offers[chosen]['text'] as String, style: small),
                ),
              if (result != null)
                Container(
                  width: double.infinity,
                  color: colors.surfaceContainerHigh,
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                  child: Text(
                    result['why'] as String? ?? words.formulaGives('${result['shown'] ?? ''}'),
                    style: small.copyWith(color: result['why'] == null ? colors.onSurface : colors.error),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _call(Json call, Words words, ColorScheme colors) {
    final params = (call['params'] as List).cast<String>();
    final between = words.localeName == 'hu' ? '; ' : ', ';
    return Text.rich(
      TextSpan(
        style: const TextStyle(fontSize: 12.5),
        children: [
          TextSpan(text: '${call['name']}('),
          for (final (i, p) in params.indexed) ...[
            if (i > 0) TextSpan(text: between),
            TextSpan(
              text: p,
              style: i == call['now'] ? TextStyle(fontWeight: FontWeight.w700, color: colors.primary) : null,
            ),
          ],
          if (call['repeat'] == true) TextSpan(text: '$between…'),
          const TextSpan(text: ')'),
        ],
      ),
    );
  }

  Widget _offer(Json o, bool on, ColorScheme colors, TextStyle small) {
    final function = o['is'] == 'function';
    return InkWell(
      onTap: () => take(o),
      child: Container(
        color: on ? colors.primaryContainer : null,
        padding: const EdgeInsets.symmetric(horizontal: 8),
        child: Row(
          spacing: 8,
          children: [
            Icon(function ? Icons.functions : Icons.view_column_outlined, size: 15, color: colors.onSurfaceVariant),
            Text(o['name'] as String, style: const TextStyle(fontSize: 13)),
            if (function)
              Expanded(
                child: Text((o['params'] as List).join(' · '), overflow: TextOverflow.ellipsis, style: small),
              ),
          ],
        ),
      ),
    );
  }
}

/// The line above the grid: what the selected cell is computed by, or holds,
/// and why there is no result.
class FormulaLine extends StatelessWidget {
  const FormulaLine({
    super.key,
    required this.text,
    required this.marks,
    required this.why,
    required this.offers,
    required this.edit,
    required this.library,
  });
  final String text;
  final List<Json> marks;
  final String? why;

  /// What else can be done with it.
  final List<(String, VoidCallback)> offers;

  /// Null: it is read only.
  final VoidCallback? edit, library;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    const style = TextStyle(fontSize: 13);
    return Material(
      color: colors.surface,
      child: Container(
        height: 30,
        decoration: BoxDecoration(
          border: Border(top: BorderSide(color: colors.outlineVariant)),
        ),
        child: Row(
          children: [
            Tooltip(
              message: words.library,
              child: InkWell(
                onTap: library,
                child: SizedBox(
                  width: 44,
                  height: 30,
                  child: Center(
                    child: Text(
                      'fx',
                      style: TextStyle(
                        fontStyle: FontStyle.italic,
                        fontWeight: FontWeight.w600,
                        color: library == null ? colors.outline : colors.primary,
                      ),
                    ),
                  ),
                ),
              ),
            ),
            VerticalDivider(width: 1, color: colors.outlineVariant),
            Expanded(
              child: InkWell(
                onTap: edit,
                mouseCursor: edit == null ? MouseCursor.defer : SystemMouseCursors.text,
                child: Container(
                  height: 30,
                  alignment: Alignment.centerLeft,
                  padding: const EdgeInsets.symmetric(horizontal: 8),
                  child: Text.rich(
                    coloured(text.replaceAll('\n', '↵'), marks, colors, style.copyWith(color: colors.onSurface)),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ),
            ),
            if (why case final w?)
              Flexible(
                child: Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: Text(
                    w,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: 12.5, color: colors.error),
                  ),
                ),
              ),
            for (final (label, act) in offers)
              TextButton(
                onPressed: act,
                style: TextButton.styleFrom(
                  visualDensity: VisualDensity.compact,
                  textStyle: const TextStyle(fontSize: 12.5),
                ),
                child: Text(label),
              ),
          ],
        ),
      ),
    );
  }
}

String categoryName(Words words, String category) => switch (category) {
  'mathematics' => words.catMathematics,
  'statistics' => words.catStatistics,
  'logic' => words.catLogic,
  'text' => words.catText,
  'time' => words.catTime,
  'lookup' => words.catLookup,
  'finance' => words.catFinance,
  _ => category,
};

/// The library: what each function does. The one that is to be put in.
Future<Json?> askFunction(BuildContext context, String language) => showDialog<Json>(
  context: context,
  builder: (context) => _Library((Core.ask('formula.functions', {'language': language}) as List).cast()),
);

class _Library extends StatefulWidget {
  const _Library(this.all);
  final List<Json> all;

  @override
  State<_Library> createState() => _LibraryState();
}

class _LibraryState extends State<_Library> {
  final _sought = TextEditingController();
  String? _category;
  late Json _now = widget.all.first;

  @override
  void dispose() {
    _sought.dispose();
    super.dispose();
  }

  List<Json> get _some {
    final t = _sought.text.trim().toLowerCase();
    bool has(Json f) => [f['name'], f['english'], f['text'], f['plain']].any((v) => '$v'.toLowerCase().contains(t));
    return [
      for (final f in widget.all)
        if ((_category == null || f['category'] == _category) && (t.isEmpty || has(f))) f,
    ];
  }

  void _find() => setState(() {
    final some = _some;
    if (some.isNotEmpty && !some.contains(_now)) _now = some.first;
  });

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final some = _some;
    final categories = {for (final f in widget.all) f['category'] as String};
    return AlertDialog(
      title: Text(words.library),
      content: SizedBox(
        width: 680,
        height: 400,
        child: Column(
          crossAxisAlignment: .start,
          spacing: 10,
          children: [
            TextField(
              controller: _sought,
              autofocus: true,
              onChanged: (_) => _find(),
              onSubmitted: (_) => some.isEmpty ? null : Navigator.pop(context, _now),
              decoration: InputDecoration(
                hintText: words.librarySearch,
                isDense: true,
                prefixIcon: const Icon(Icons.search, size: 18),
              ),
            ),
            Wrap(
              spacing: 6,
              children: [
                for (final c in [null, ...categories])
                  ChoiceChip(
                    label: Text(c == null ? words.catAll : categoryName(words, c)),
                    visualDensity: VisualDensity.compact,
                    selected: c == _category,
                    onSelected: (_) {
                      _category = c;
                      _find();
                    },
                  ),
              ],
            ),
            Expanded(
              child: Row(
                crossAxisAlignment: .start,
                spacing: 16,
                children: [
                  SizedBox(
                    width: 210,
                    child: ListView(
                      children: [
                        for (final f in some)
                          InkWell(
                            onTap: () => setState(() => _now = f),
                            onDoubleTap: () => Navigator.pop(context, f),
                            child: Container(
                              color: f == _now ? colors.primaryContainer : null,
                              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                              child: Text(f['name'] as String),
                            ),
                          ),
                      ],
                    ),
                  ),
                  Expanded(
                    child: some.isEmpty ? Text(words.libraryNone) : SingleChildScrollView(child: _about(words, colors)),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(
          onPressed: some.isEmpty ? null : () => Navigator.pop(context, _now),
          child: Text(words.libraryInsert),
        ),
      ],
    );
  }

  Widget _about(Words words, ColorScheme colors) {
    final between = words.localeName == 'hu' ? '; ' : ', ';
    final params = (_now['params'] as List).cast<Json>();
    final muted = TextStyle(color: colors.onSurfaceVariant);
    final names = [for (final p in params) p['name'], if ((_now['repeat'] as int) > 0) '…'].join(between);
    return Column(
      crossAxisAlignment: .start,
      spacing: 8,
      children: [
        Text('${_now['name']}($names)', style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15)),
        if (_now['english'] != _now['name']) Text(words.libraryEnglish('${_now['english']}'), style: muted),
        Text(_now['text'] as String),
        for (final p in params)
          Text.rich(
            TextSpan(
              children: [
                TextSpan(
                  text: '${p['name']}: ',
                  style: const TextStyle(fontWeight: FontWeight.w600),
                ),
                TextSpan(text: p['takes'] as String),
                if (p['optional'] == true) TextSpan(text: ' ${words.libraryOptional}', style: muted),
              ],
            ),
          ),
        if (_now['rows'] == true) Text(words.libraryRows, style: muted),
        Text(words.libraryExample('${_now['example']}', '${_now['result'] ?? ''}')),
      ],
    );
  }
}
