// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// What of one's own did not get into a shared workbook, and the answers to it.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'changes.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';

typedef _Json = Map<String, dynamic>;

/// How a shared workbook stands, in a few words.
String standing(Words words, Together is_) => switch (is_) {
  Together(trouble: 'ended' || 'out') => words.overState,
  Together(trouble: 'paused', :final waiting) => waiting == 0 ? words.syncPaused : words.syncPausedWaits(waiting),
  Together(online: false, known: true, :final waiting) =>
    waiting == 0 ? words.syncOffline : words.syncOfflineWaits(waiting),
  _ => words.sharedState,
};

/// Tells that something is to be reviewed, above the sheet.
class UnsentBar extends StatelessWidget {
  const UnsentBar({super.key, required this.book, required this.go});
  final Book book;

  /// Goes to a cell: the sheet, the row and the column.
  final void Function(String sheet, String row, String? column) go;

  @override
  Widget build(BuildContext context) => ValueListenableBuilder(
    valueListenable: book.together,
    builder: (context, is_, _) {
      final words = Words.of(context), colors = ColorScheme.of(context);
      if (is_.asks == 0) return const SizedBox.shrink();
      return Material(
        color: colors.tertiaryContainer,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
          child: Row(
            children: [
              Expanded(
                child: Text(words.unsentWaits(is_.asks), style: TextStyle(color: colors.onTertiaryContainer)),
              ),
              TextButton(
                onPressed: () => showDialog<void>(
                  context: context,
                  builder: (_) => _Unsent(book: book, go: go),
                ),
                child: Text(words.aiReview),
              ),
            ],
          ),
        ),
      );
    },
  );
}

class _Unsent extends StatefulWidget {
  const _Unsent({required this.book, required this.go});
  final Book book;
  final void Function(String sheet, String row, String? column) go;

  @override
  State<_Unsent> createState() => _UnsentState();
}

class _UnsentState extends State<_Unsent> {
  Book get book => widget.book;
  late List<_Json> _all = book.unsent();

  void _answer(List<_Json> which, {required bool over}) {
    try {
      book.act('share.answer', {
        'which': [
          for (final u in which) [u['id'], u['now']],
        ],
        'over': over,
      });
    } on CoreError catch (e) {
      tell(context, e);
    }
    setState(() => _all = book.unsent());
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), theme = TextTheme.of(context);
    final columns = {
      for (final s in book.sheets)
        for (final c in (s['columns'] as List).cast<_Json>()) c['id']: c,
    };
    String shown(Object? column, Object? value) => value == null
        ? words.srcEmpty
        : showValue(book, columns[column]?['kind'] as String? ?? 'text', value as String);
    Widget one(_Json u) {
      final sheet = u['sheet'] as List?, what = u['what'] as String, column = columns[u['column']];
      final mine = (u['mine'] as List).cast<List>();
      final can = const {'cell', 'gone', 'kept'}.contains(what);
      return Column(
        crossAxisAlignment: .start,
        spacing: 4,
        children: [
          Text(
            [sheet?[1], u['name'], column?['name']].whereType<String>().where((s) => s.isNotEmpty).join(' · '),
            style: theme.titleSmall,
          ),
          Text(switch (what) {
            'cell' => switch (u['by']) {
              [final String who, final int at] => words.unsentFirstBy(who, whenOf(context, at)),
              _ => words.srcFirst,
            },
            'locked' => words.unsentLocked,
            'role' => words.unsentRole,
            'gone' => words.unsentGone,
            'kept' => words.unsentKept,
            'later' => words.unsentLater,
            _ => words.unsentRefused('${u['text'] ?? ''}'),
          }, style: theme.bodySmall),
          if (what == 'cell') ...[
            Text('${words.srcTheirs}: ${shown(u['column'], u['now'])}'),
            Text('${words.srcMine}: ${u['formula'] ?? shown(u['column'], mine.firstOrNull?[1])}'),
          ] else
            for (final [id, value] in mine)
              if (value != null) Text('${columns[id]?['name'] ?? ''}: ${shown(id, value)}'),
          Row(
            mainAxisAlignment: .end,
            spacing: 8,
            children: [
              if (sheet != null && u['row'] != null && what != 'gone')
                TextButton(
                  onPressed: () {
                    Navigator.pop(context);
                    widget.go(sheet[0] as String, u['row'] as String, u['column'] as String?);
                  },
                  child: Text(words.unsentShow),
                ),
              TextButton(onPressed: () => _answer([u], over: false), child: Text(can ? words.srcLetGo : words.ok)),
              if (can)
                FilledButton.tonal(
                  onPressed: () => _answer([u], over: true),
                  child: Text(switch (what) {
                    'gone' => words.unsentPutBack,
                    'kept' => words.unsentDelete,
                    _ => words.srcOverwrite,
                  }),
                ),
            ],
          ),
        ],
      );
    }

    return AlertDialog(
      title: Text(words.srcReviewTitle),
      content: SizedBox(
        width: 640,
        height: 380,
        child: Column(
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            Text(words.unsentText),
            Expanded(
              child: ListView.separated(
                itemCount: _all.length,
                separatorBuilder: (_, _) => const Divider(height: 20),
                itemBuilder: (_, i) => one(_all[i]),
              ),
            ),
          ],
        ),
      ),
      actions: [
        if (_all.length > 1) ...[
          TextButton(onPressed: () => _answer(_all, over: false), child: Text(words.srcLetGoAll)),
          TextButton(onPressed: () => _answer(_all, over: true), child: Text(words.unsentOverAll)),
        ],
        FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close)),
      ],
    );
  }
}
