// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The workbook beside an earlier state of it, or beside another file: which
/// rows are new, gone or changed, cell by cell.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart' show Json, kindName;
import 'core.dart';
import 'dialogs.dart';

/// Rows that are shown of each sheet; of more it is told.
const _most = 2000;

/// [then]: how the other one is called.
Future<void> showDifferences(BuildContext context, Book now, Book other, String then) => showDialog<void>(
  context: context,
  builder: (_) => _Differences(now: now, other: other, then: then),
);

class _Differences extends StatefulWidget {
  const _Differences({required this.now, required this.other, required this.then});
  final Book now, other;
  final String then;

  @override
  State<_Differences> createState() => _DifferencesState();
}

class _DifferencesState extends State<_Differences> {
  Words get words => Words.of(context);
  List<Json>? _all;
  CoreError? _wrong;
  bool _busy = true;

  /// By the sheet's id now, or then.
  String? _at;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _read());
  }

  static String _id(Json s) => (s['now'] ?? s['then']) as String;

  Future<void> _read() async {
    try {
      final all = await widget.now.differences(widget.other, _most);
      if (!mounted) return;
      setState(() {
        _all = all;
        if (!all.any((s) => _id(s) == _at)) {
          _at = all.isEmpty ? null : _id(all.firstWhere((s) => s['state'] != 'same', orElse: () => all.first));
        }
      });
    } on CoreError catch (e) {
      if (mounted) setState(() => _wrong = e);
    }
    if (mounted) setState(() => _busy = false);
  }

  Future<void> _back(Object what) async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await widget.now.takeBack(widget.other, what);
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
    }
    if (mounted) await _read();
  }

  bool get _can => !widget.now.readOnly;

  String _state(String state) => switch (state) {
    'new' => words.diffNew,
    'gone' => words.diffGone,
    'changed' => words.diffChanged,
    _ => words.diffSame,
  };

  /// What it is by a word, and by its colour too.
  Widget _tag(String state) {
    final colors = ColorScheme.of(context);
    final (fill, ink) = switch (state) {
      'new' => (colors.primaryContainer, colors.onPrimaryContainer),
      'gone' => (colors.errorContainer, colors.onErrorContainer),
      'changed' => (colors.tertiaryContainer, colors.onTertiaryContainer),
      _ => (colors.surfaceContainerHighest, colors.onSurfaceVariant),
    };
    return Container(
      width: 76,
      padding: const EdgeInsets.symmetric(vertical: 2),
      decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(4)),
      child: Text(
        _state(state),
        textAlign: .center,
        style: TextStyle(fontSize: 12, color: ink),
      ),
    );
  }

  Widget _undo(VoidCallback back, {String? label}) => TextButton.icon(
    style: TextButton.styleFrom(
      visualDensity: .compact,
      minimumSize: const Size(0, 26),
      padding: const EdgeInsets.symmetric(horizontal: 10),
      tapTargetSize: .shrinkWrap,
    ),
    onPressed: _busy || !_can ? null : back,
    icon: const Icon(Icons.undo, size: 15),
    label: Text(label ?? words.diffBack),
  );

  Widget _column(Json c) {
    final kind = (c['kind'] as List?)?.cast<String>(), formula = (c['formula'] as List?)?.cast<String?>();
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 3),
      child: Row(
        spacing: 10,
        children: [
          _tag(c['state'] as String),
          Expanded(
            child: Text(
              [
                words.diffColumn(c['name'] as String),
                if (c['was'] case final String was) words.diffNamed(was),
                if (kind != null) '${kindName(words, kind[0])} → ${kindName(words, kind[1])}',
                if (formula != null) '${formula[0] ?? words.diffTyped} → ${formula[1] ?? words.diffTyped}',
              ].join(' · '),
            ),
          ),
          if (c['back'] == true && _can) _undo(() => _back({'column': c['then']}), label: words.diffBring),
        ],
      ),
    );
  }

  Widget _cell(Json row, Json c) {
    final colors = ColorScheme.of(context);
    final had = c['had'] as String?, formula = c['formula'] as String?;
    String text(Object? shown, String? f) => [f, shown ?? words.emptyCells].nonNulls.join('  ');
    return Row(
      children: [
        SizedBox(
          width: 150,
          child: Text(
            c['name'] as String,
            maxLines: 1,
            overflow: .ellipsis,
            style: TextStyle(color: colors.onSurfaceVariant),
          ),
        ),
        Flexible(
          child: Text.rich(
            TextSpan(
              children: [
                TextSpan(
                  text: text(c['was'], had),
                  style: TextStyle(color: colors.onSurfaceVariant, decoration: .lineThrough),
                ),
                const TextSpan(text: '   →   '),
                TextSpan(
                  text: text(c['is'], formula),
                  style: const TextStyle(fontWeight: .w600),
                ),
              ],
            ),
            maxLines: 3,
            overflow: .ellipsis,
          ),
        ),
        if (c['computed'] == true)
          Padding(
            padding: const EdgeInsets.only(left: 10),
            child: Tooltip(
              message: words.diffComputedTip,
              child: Text(words.diffComputed, style: TextStyle(fontSize: 12, color: colors.onSurfaceVariant)),
            ),
          )
        else if (_can)
          _undo(
            () => _back({
              'rows': {
                'sheet': _at,
                'changed': [
                  [
                    row['now'],
                    row['then'],
                    [c['column']],
                  ],
                ],
              },
            }),
          ),
      ],
    );
  }

  Widget _row(Json r) {
    final state = r['state'] as String;
    final told = (r['told'] as List).cast<Json>().map((t) => t['shown']).join(' · ');
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        crossAxisAlignment: .start,
        spacing: 10,
        children: [
          _tag(state),
          Expanded(
            child: Column(
              crossAxisAlignment: .start,
              spacing: 2,
              children: [
                Text('${words.diffRow(r['line'] as int)}  $told', maxLines: 1, overflow: .ellipsis),
                for (final c in (r['cells'] as List? ?? const []).cast<Json>()) _cell(r, c),
              ],
            ),
          ),
          if (_can && state != 'changed')
            _undo(
              () => _back({
                'rows': {
                  'sheet': _at,
                  if (state == 'new') 'new': [r['now']] else 'gone': [r['then']],
                },
              }),
              label: state == 'new' ? words.diffRemove : words.diffBring,
            ),
        ],
      ),
    );
  }

  Widget _sheet(Json s) {
    final quiet = TextStyle(color: ColorScheme.of(context).onSurfaceVariant);
    if (s['state'] == 'new') return Text(words.diffSheetNew);
    if (s['state'] == 'gone') {
      return Column(
        crossAxisAlignment: .start,
        spacing: 8,
        children: [
          Text(words.diffSheetGone(widget.then)),
          if (s['back'] == true && _can) _undo(() => _back({'sheet': s['then']}), label: words.diffBring),
        ],
      );
    }
    final of = s['of'] as Json;
    final columns = (of['columns'] as List).cast<Json>(), rows = (of['rows'] as List).cast<Json>();
    final differ = (of['new'] as int) + (of['gone'] as int) + (of['changed'] as int);
    final head = [
      if (s['was'] case final String was) Text(words.diffNamed(was)),
      if (s['summary'] == true) Text(words.diffSummary),
      Text(words.diffCount(of['new'] as int, of['gone'] as int, of['changed'] as int, of['same'] as int)),
      if (of['by'] == 'column') Text(words.diffBy(of['key'] as String), style: quiet),
      if (of['by'] == 'whole' && differ > 0) Text(words.diffWhole, style: quiet),
      for (final c in columns) _column(c),
      if (rows.isNotEmpty) const Divider(height: 16),
    ];
    return Column(
      crossAxisAlignment: .stretch,
      children: [
        ...head,
        Expanded(
          child: ListView.builder(itemCount: rows.length, itemBuilder: (_, i) => _row(rows[i])),
        ),
        if (differ > rows.length)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Text(words.sumMore(rows.length, differ), style: quiet),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final all = _all, wrong = _wrong;
    final at = all?.where((s) => _id(s) == _at).firstOrNull;
    return AlertDialog(
      title: Text(words.diffTitle(widget.then)),
      content: SizedBox(
        width: 980,
        height: 560,
        child: wrong != null
            ? Text(told(words, wrong))
            : all == null
            ? const Center(child: CircularProgressIndicator())
            : Row(
                crossAxisAlignment: .stretch,
                children: [
                  SizedBox(
                    width: 250,
                    child: ListView(
                      children: [
                        for (final s in all)
                          ListTile(
                            dense: true,
                            contentPadding: const EdgeInsets.symmetric(horizontal: 8),
                            selected: _id(s) == _at,
                            title: Text(s['name'] as String, maxLines: 1, overflow: .ellipsis),
                            trailing: _tag(s['state'] as String),
                            onTap: () => setState(() => _at = _id(s)),
                          ),
                      ],
                    ),
                  ),
                  const VerticalDivider(width: 25),
                  if (at != null) Expanded(child: _sheet(at)),
                ],
              ),
      ),
      actions: [
        if (_can) Text(words.diffNote, style: TextTheme.of(context).bodySmall),
        FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close)),
      ],
    );
  }
}
