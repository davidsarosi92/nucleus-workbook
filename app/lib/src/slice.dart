// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// What a sheet of some rows of another shows: which columns, and which rows
/// by each of them.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'sheets.dart';

/// Makes a sheet of what is seen in one, before another.
Future<void> askSlice(BuildContext context, SheetViewState sheet, {String? before}) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) => _Slice(sheet: sheet, before: before, fresh: true),
);

/// Changes what one shows.
Future<void> editSlice(BuildContext context, SheetViewState sheet) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) => _Slice(sheet: sheet, fresh: false),
);

/// The sheet whose rows one shows, if it is such a sheet.
Json? wholeOf(Book book, Json sheet) {
  final of = (sheet['slice'] as Json?)?['of'];
  return of == null ? null : book.sheets.where((s) => s['id'] == of).firstOrNull;
}

class _Slice extends StatefulWidget {
  const _Slice({required this.sheet, required this.fresh, this.before});
  final SheetViewState sheet;
  final bool fresh;
  final String? before;

  @override
  State<_Slice> createState() => _SliceState();
}

class _SliceState extends State<_Slice> {
  Book get book => widget.sheet.book;
  late final Json _had = widget.sheet.now['slice'] as Json? ?? const {};
  late final Json _of = wholeOf(book, widget.sheet.now) ?? widget.sheet.now;
  late final List<Json> _columns = (_of['columns'] as List).cast();

  /// Of the whole sheet: every value can be chosen there.
  late final int _view = (book.ask('view.open', {'sheet': _of['id']}) as Json)['view'] as int;
  late final List<Json> _filters = _both('filters').cast<Json>();
  late final Set<String> _hidden = _both('hidden').cast<String>().toSet();
  final _name = TextEditingController();
  String? _wrong;

  /// What it has already, and for a new one what is seen now.
  List<Object?> _both(String what) => [
    ...(_had['look'] as Json?)?[what] as List? ?? const [],
    if (widget.fresh) ...widget.sheet.look[what] as List? ?? const [],
  ];

  @override
  void dispose() {
    book.ask('view.close', {'view': _view});
    _name.dispose();
    super.dispose();
  }

  void _done() {
    final sort = widget.fresh ? widget.sheet.look['sort'] as List? ?? const [] : const [];
    final look = {
      if (widget.fresh) ...widget.sheet.look,
      'sort': sort.isNotEmpty ? sort : (_had['look'] as Json?)?['sort'] ?? const [],
      'filters': _filters,
      'hidden': _hidden.toList(),
    };
    try {
      if (widget.fresh) {
        final change = {
          'what': 'add_slice',
          'name': _name.text,
          'of': _of['id'],
          'look': look,
          'before': widget.before,
        };
        book.show = book.change(change).first;
      } else {
        book.change({'what': 'set_slice', 'sheet': widget.sheet.now['id'], 'look': look});
      }
      Navigator.pop(context);
    } on CoreError catch (e) {
      setState(() => _wrong = told(Words.of(context), e));
    }
  }

  Future<void> _filter(Json column) async {
    final id = column['id'], had = _filters.where((f) => f['column'] == id).toList();
    final to = await askFilter(context, book, _view, column, had);
    if (to == null || !mounted) return;
    setState(() {
      _filters.removeWhere((f) => f['column'] == id);
      _filters.addAll(to);
    });
  }

  String _told(Words words, Json column) {
    String shown(Object? v) => v == null ? words.emptyCells : showValue(book, column['kind'] as String, v as String);
    return [
      for (final f in _filters.where((f) => f['column'] == column['id']))
        switch (f['is']) {
          'one_of' => (f['values'] as List).map(shown).join(', '),
          'containing' => words.sliceHas(f['text'] as String),
          'between' => switch ((f['min'], f['max'])) {
            (final a?, final b?) => words.formBetween(shown(a), shown(b)),
            (final a?, _) => words.formLeast(shown(a)),
            (_, final b) => words.formMost(shown(b)),
          },
          'empty' => words.emptyCells,
          _ => words.filter,
        },
    ].join(' · ');
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final some = _columns.any((c) => !_hidden.contains(c['id']));
    return AlertDialog(
      title: Text(widget.fresh ? words.sliceNewTitle : words.sliceEdit),
      content: SizedBox(
        width: 460,
        height: 440,
        child: Column(
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            Text(words.sliceText(_of['name'] as String), style: TextStyle(color: colors.onSurfaceVariant)),
            if (widget.fresh)
              TextField(
                controller: _name,
                autofocus: true,
                onSubmitted: (_) => some ? _done() : null,
                decoration: InputDecoration(labelText: words.sliceName),
              ),
            Expanded(
              child: ListView(
                children: [
                  for (final c in _columns)
                    Row(
                      children: [
                        Checkbox(
                          value: !_hidden.contains(c['id']),
                          semanticLabel: c['name'] as String,
                          onChanged: (on) =>
                              setState(() => on! ? _hidden.remove(c['id']) : _hidden.add(c['id'] as String)),
                        ),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: .start,
                            children: [
                              Text(c['name'] as String, overflow: .ellipsis),
                              if (_told(words, c) case final t when t.isNotEmpty)
                                Text(
                                  t,
                                  maxLines: 2,
                                  overflow: .ellipsis,
                                  style: TextStyle(color: colors.primary, fontSize: 12),
                                ),
                            ],
                          ),
                        ),
                        IconButton(
                          tooltip: words.sliceRows(c['name'] as String),
                          isSelected: _filters.any((f) => f['column'] == c['id']),
                          icon: const Icon(Icons.filter_alt_outlined, size: 18),
                          selectedIcon: const Icon(Icons.filter_alt, size: 18),
                          onPressed: () => _filter(c),
                        ),
                      ],
                    ),
                ],
              ),
            ),
            if (_wrong case final w?) Text(w, style: TextStyle(color: colors.error)),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: some ? _done : null, child: Text(words.ok)),
      ],
    );
  }
}
