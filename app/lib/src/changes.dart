// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Who changed what and when in a shared workbook, as its hub noted it.
library;

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'states.dart';

typedef _Json = Map<String, dynamic>;

/// When it was, short: the time alone if that was today.
String whenOf(BuildContext context, int at) {
  final d = DateTime.fromMillisecondsSinceEpoch(at), now = DateTime.now();
  if (d.year != now.year || d.month != now.month || d.day != now.day) return momentOf(context, at);
  return MaterialLocalizations.of(context).formatTimeOfDay(TimeOfDay.fromDateTime(d), alwaysUse24HourFormat: true);
}

/// A role, as the window calls it.
String roleOf(Words words, Object? role) => switch (role) {
  'owner' => words.roleOwner,
  'editor' => words.roleEditor,
  'contributor' => words.roleContributor,
  'reader' => words.roleReader,
  _ => '',
};

/// All of [book]'s changes, or, by [of], those of a cell: `view`, `at` and
/// `column`, which is called [cell]. [go] goes to a cell.
Future<void> showChanges(
  BuildContext context,
  Book book, {
  Map<String, Object?> of = const {},
  String? cell,
  required void Function(String sheet, String row, String? column) go,
}) => showDialog<void>(
  context: context,
  builder: (_) => _Changes(book: book, of: of, cell: cell, go: go),
);

class _Changes extends StatefulWidget {
  const _Changes({required this.book, required this.of, required this.cell, required this.go});
  final Book book;
  final Map<String, Object?> of;
  final String? cell;
  final void Function(String sheet, String row, String? column) go;

  @override
  State<_Changes> createState() => _ChangesState();
}

class _ChangesState extends State<_Changes> {
  final _all = <_Json>[];
  String? _next;
  bool _busy = false;
  CoreError? _wrong;

  @override
  void initState() {
    super.initState();
    unawaited(_more());
  }

  Future<void> _more() async {
    setState(() => _busy = true);
    try {
      final is_ = await widget.book.askBeside('share.log', {...widget.of, 'before': _next}) as _Json;
      if (!mounted) return;
      setState(() {
        _all.addAll((is_['entries'] as List).cast());
        _next = is_['next'] as String?;
        _wrong = null;
      });
    } on CoreError catch (e) {
      if (mounted) setState(() => _wrong = e);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  String _did(Words words, _Json e) {
    final name = e['name'] as String? ?? '', was = e['was'] as String? ?? '';
    return switch (e['did'] as String) {
      'row_new' => words.didRowNew,
      'row_gone' => words.didRowGone,
      'cells' => words.didCells,
      'sheet_new' => words.didSheetNew(name),
      'sheet_gone' => words.didSheetGone(name),
      'sheet_back' => words.didSheetBack(name),
      'sheet_named' => words.didSheetNamed(was, name),
      'column_new' => words.didColumnNew(name),
      'column_gone' => words.didColumnGone(name),
      'column_back' => words.didColumnBack(name),
      'column_named' => words.didColumnNamed(was, name),
      'formula' => words.didFormula(name),
      _ => switch (e['role']) {
        ['invited', final to] => words.didJoined(name, roleOf(words, to)),
        [null, final to] => words.didInvited(name, roleOf(words, to)),
        [_, null] => words.didShutOut(name),
        [final from, final to] => words.didRole(name, roleOf(words, from), roleOf(words, to)),
        _ => name,
      },
    };
  }

  Widget _one(Words words, _Json e) {
    final theme = TextTheme.of(context), sheet = e['sheet'] as List?, row = e['row'] as String?;
    final cells = (e['cells'] as List? ?? const []).cast<_Json>();
    String shown(_Json c, String which, String own) {
      final v = c[which] as String?;
      final text = v == null ? words.srcEmpty : showValue(widget.book, c['kind'] as String, v);
      return c[own] == true ? words.didOwnFormula(text) : text;
    }

    return Column(
      crossAxisAlignment: .start,
      spacing: 2,
      children: [
        Text('${e['who'] ?? words.didSomebody} · ${whenOf(context, e['at'] as int)}', style: theme.titleSmall),
        Text(
          [
            if (row != null) sheet?[1] as String?,
            if (row != null) e['name'] as String?,
            _did(words, e),
          ].whereType<String>().where((s) => s.isNotEmpty).join(' · '),
        ),
        for (final c in cells)
          Text(switch (e['did']) {
            'cells' => '${c['name']}: ${shown(c, 'was', 'own_was')} → ${shown(c, 'is', 'own')}',
            'row_gone' => '${c['name']}: ${shown(c, 'was', 'own_was')}',
            _ => '${c['name']}: ${shown(c, 'is', 'own')}',
          }, style: theme.bodySmall),
        if (row != null && sheet != null && e['there'] == true && widget.cell == null)
          Align(
            alignment: .centerRight,
            child: TextButton(
              onPressed: () {
                Navigator.pop(context);
                widget.go(sheet[0] as String, row, cells.length == 1 ? cells.first['column'] as String : null);
              },
              child: Text(words.unsentShow),
            ),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(widget.cell == null ? words.changesTitle : words.changesOf(widget.cell!)),
      content: SizedBox(
        width: 640,
        height: 420,
        child: Column(
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            if (_busy) const LinearProgressIndicator(minHeight: 2),
            if (_wrong case final e?) Text(told(words, e), style: TextStyle(color: ColorScheme.of(context).error)),
            if (_all.isEmpty && !_busy && _wrong == null) Text(words.changesNone),
            Expanded(
              child: ListView.separated(
                itemCount: _all.length + (_next == null ? 0 : 1),
                separatorBuilder: (_, _) => const Divider(height: 16),
                itemBuilder: (_, i) => i < _all.length
                    ? _one(words, _all[i])
                    : TextButton(onPressed: _busy ? null : _more, child: Text(words.changesMore)),
              ),
            ),
          ],
        ),
      ),
      actions: [FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close))],
    );
  }
}
