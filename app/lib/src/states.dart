// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Earlier states of a workbook's file.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'core.dart';
import 'dialogs.dart';

/// A moment as this window's language writes it.
String momentOf(BuildContext context, int at) {
  final d = DateTime.fromMillisecondsSinceEpoch(at);
  final l = MaterialLocalizations.of(context);
  return '${l.formatFullDate(d)}, ${l.formatTimeOfDay(TimeOfDay.fromDateTime(d), alwaysUse24HourFormat: true)}';
}

/// Shows them; the one that is to be looked at, by its time, and whether only
/// what changed since.
Future<(int, bool)?> askEarlier(BuildContext context, Book book) => showDialog<(int, bool)>(
  context: context,
  builder: (_) => _States(book: book),
);

class _States extends StatefulWidget {
  const _States({required this.book});
  final Book book;

  @override
  State<_States> createState() => _StatesState();
}

class _StatesState extends State<_States> {
  String get path => widget.book.path!;
  late List<Map<String, dynamic>> _all = _list();

  List<Map<String, dynamic>> _list() => (Core.ask('earlier.list', {'path': path}) as List).cast();

  /// The file has to have what is to be kept.
  Future<void> _keep() async {
    try {
      if (widget.book.unsaved) await widget.book.save();
      if (!mounted) return;
      await askName(
        context,
        title: Words.of(context).statesKeepName,
        had: '',
        take: (name) => Core.ask('earlier.keep', {'path': path, 'name': name}),
      );
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
    }
    if (mounted) setState(() => _all = _list());
  }

  Future<void> _drop(int at) async {
    final words = Words.of(context);
    final sure = await choose(context, words.statesDropTitle, words.statesDropText, [(words.statesDrop, true)]);
    if (sure != true || !mounted) return;
    try {
      Core.ask('earlier.drop', {'path': path, 'at': at});
    } on CoreError catch (e) {
      await tell(context, e);
    }
    if (mounted) setState(() => _all = _list());
  }

  static String _size(int bytes) => bytes < 1000000 ? '${(bytes / 1000).ceil()} kB' : '${(bytes / 1e6).ceil()} MB';

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(words.statesTitle),
      scrollable: true,
      content: SizedBox(
        width: 560,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .start,
          children: [
            Text(words.statesText),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(words.statesOn),
              value: Book.keepsEarlier,
              onChanged: (on) => setState(() => Book.keepsEarlier = on),
            ),
            if (_all.isEmpty) Text(words.statesNone),
            for (final e in _all)
              ListTile(
                dense: true,
                contentPadding: EdgeInsets.zero,
                title: Text(e['name'] as String? ?? momentOf(context, e['at'] as int)),
                subtitle: Text(
                  e['name'] == null
                      ? _size(e['size'] as int)
                      : '${momentOf(context, e['at'] as int)} · ${_size(e['size'] as int)}',
                ),
                trailing: Row(
                  mainAxisSize: .min,
                  children: [
                    TextButton(
                      onPressed: () => Navigator.pop(context, (e['at'] as int, true)),
                      child: Text(words.diffLook),
                    ),
                    TextButton(
                      onPressed: () => Navigator.pop(context, (e['at'] as int, false)),
                      child: Text(words.statesLook),
                    ),
                    IconButton(
                      tooltip: words.statesDrop,
                      icon: const Icon(Icons.delete_outline, size: 18),
                      onPressed: () => _drop(e['at'] as int),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: _keep, child: Text(words.statesKeep)),
        FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close)),
      ],
    );
  }
}
