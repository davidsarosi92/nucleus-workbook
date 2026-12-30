// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The open workbook: its sheets, one of them seen, and their tabs.
library;

import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'core.dart';
import 'dialogs.dart';
import 'grid.dart';

class SheetsPage extends StatefulWidget {
  const SheetsPage({super.key, required this.book});
  final Book book;

  @override
  State<SheetsPage> createState() => SheetsPageState();
}

class SheetsPageState extends State<SheetsPage> {
  Book get book => widget.book;
  late String _now = book.sheets.first['id'] as String;

  /// Those looked at: they keep their place and selection.
  final _seen = <String, GlobalKey<SheetViewState>>{};

  /// The one seen.
  SheetViewState? get sheet => _seen[_now]?.currentState;

  Words get words => Words.of(context);

  void _try(void Function() what) {
    try {
      what();
    } on CoreError catch (e) {
      tell(context, e);
    }
  }

  void _to(String id) {
    if (sheet?.grid.finish() == false) return;
    setState(() => _now = id);
    WidgetsBinding.instance.addPostFrameCallback((_) => sheet?.grid.focus());
  }

  void _add() {
    final names = {for (final s in book.sheets) (s['name'] as String).toLowerCase()};
    var n = book.sheets.length + 1;
    while (names.contains(words.sheetName(n).toLowerCase())) {
      n++;
    }
    _try(() => _now = book.change({'what': 'add_sheet', 'name': words.sheetName(n)}).first);
  }

  Future<void> _rename(Map<String, dynamic> s) async {
    final id = s['id'] as String;
    await askName(
      context,
      title: words.renameSheet,
      had: s['name'] as String,
      take: (name) => book.change({'what': 'rename_sheet', 'sheet': id, 'name': name}),
    );
  }

  void _move(int from, int to) => _try(() {
    final all = book.sheets;
    final before = to > from ? to + 1 : to;
    book.change({
      'what': 'move_sheet',
      'sheet': all[from]['id'],
      'before': before < all.length ? all[before]['id'] : null,
    });
  });

  Future<void> _menu(Offset at, int i) async {
    final all = book.sheets;
    final what = await popup<VoidCallback>(context, at, [
      (words.rename, () => _rename(all[i])),
      if (i > 0) (words.moveLeft, () => _move(i, i - 1)),
      if (i < all.length - 1) (words.moveRight, () => _move(i, i + 1)),
      // Undo brings it back, so it is not asked about.
      if (all.length > 1)
        (words.deleteSheet, () => _try(() => book.change({'what': 'delete_sheet', 'sheet': all[i]['id']}))),
    ]);
    what?.call();
  }

  @override
  Widget build(BuildContext context) {
    final all = book.sheets;
    if (!all.any((s) => s['id'] == _now)) _now = all.first['id'] as String;
    _seen.removeWhere((id, _) => !all.any((s) => s['id'] == id));
    _seen.putIfAbsent(_now, GlobalKey.new);
    final shown = [
      for (final s in all)
        if (_seen.containsKey(s['id'])) s,
    ];
    final colors = ColorScheme.of(context);
    if (sheet == null) {
      // How many rows it has is known once it is there.
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) setState(() {});
      });
    }
    return Column(
      children: [
        Expanded(
          child: IndexedStack(
            index: shown.indexWhere((s) => s['id'] == _now),
            sizing: StackFit.expand,
            children: [
              for (final s in shown)
                ExcludeFocus(
                  key: ValueKey(s['id']),
                  excluding: s['id'] != _now,
                  child: SheetView(key: _seen[s['id']], book: book, sheet: s),
                ),
            ],
          ),
        ),
        Material(
          color: colors.surfaceContainer,
          child: SizedBox(
            height: 34,
            child: Row(
              children: [
                Expanded(
                  child: SingleChildScrollView(
                    scrollDirection: Axis.horizontal,
                    child: Row(
                      children: [
                        for (final (i, s) in all.indexed)
                          GestureDetector(
                            onSecondaryTapUp: book.readOnly ? null : (d) => _menu(d.globalPosition, i),
                            child: InkWell(
                              onTap: () => _to(s['id'] as String),
                              onDoubleTap: book.readOnly || s['id'] != _now ? null : () => _rename(s),
                              child: Container(
                                alignment: Alignment.center,
                                height: 34,
                                padding: const EdgeInsets.symmetric(horizontal: 16),
                                decoration: s['id'] == _now
                                    ? BoxDecoration(
                                        color: colors.surface,
                                        border: Border(top: BorderSide(color: colors.primary, width: 2)),
                                      )
                                    : null,
                                child: Text(s['name'] as String),
                              ),
                            ),
                          ),
                        if (!book.readOnly)
                          IconButton(
                            onPressed: _add,
                            icon: const Icon(Icons.add, size: 18),
                            tooltip: words.addSheet,
                            visualDensity: VisualDensity.compact,
                          ),
                      ],
                    ),
                  ),
                ),
                if (sheet case final s?)
                  Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 16),
                    child: Text(words.rowCount(s.rows), style: TextStyle(color: colors.onSurfaceVariant)),
                  ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// More cells than this are done beside the window.
const _many = 3000;

/// One sheet.
class SheetView extends StatefulWidget {
  const SheetView({super.key, required this.book, required this.sheet});
  final Book book;
  final Map<String, dynamic> sheet;

  @override
  State<SheetView> createState() => SheetViewState();
}

class SheetViewState extends State<SheetView> implements GridSource {
  final _grid = GlobalKey<DataGridState>();
  final _widths = <String, double>{};
  late final int _view;
  @override
  late int rows;
  int _revision = 0, _frozen = 0;
  late List<GridColumn> _columns = _read();

  Book get book => widget.book;
  Words get words => Words.of(context);
  DataGridState get grid => _grid.currentState!;
  String get _id => widget.sheet['id'] as String;
  List<Map<String, dynamic>> get columns => (widget.sheet['columns'] as List).cast();
  Map<String, Object?> get _how => {'language': book.language, 'column': words.columnName};

  @override
  void initState() {
    super.initState();
    final v = book.ask('view.open', {'sheet': _id}) as Map;
    _view = v['view'] as int;
    rows = v['count'] as int;
    book.addListener(_changed);
    // The keyboard is the grid's from the first.
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) grid.focus();
    });
  }

  @override
  void dispose() {
    book.removeListener(_changed);
    super.dispose();
  }

  @override
  void didUpdateWidget(SheetView oldWidget) {
    super.didUpdateWidget(oldWidget);
    final now = _read();
    // The same list while they are the same: a grid measures and paints by it.
    if (!_same(now, _columns)) _columns = now;
  }

  static bool _same(List<GridColumn> a, List<GridColumn> b) {
    if (a.length != b.length) return false;
    for (var i = 0; i < a.length; i++) {
      if ((a[i].id, a[i].name, a[i].right) != (b[i].id, b[i].name, b[i].right)) return false;
    }
    return true;
  }

  List<GridColumn> _read() => [
    for (final c in columns) GridColumn(c['id'] as String, c['name'] as String, right: c['kind'] == 'number'),
    for (var i = 0; i < math.max(4, 12 - columns.length); i++) const GridColumn(null, ''),
  ];

  /// Something in the workbook is not as it was.
  void _changed() {
    if (book.working || !book.sheets.any((s) => s['id'] == _id)) return;
    setState(() {
      rows = (book.ask('view.rows', {'view': _view, 'from': 0, 'count': 0}) as Map)['count'] as int;
      _revision++;
    });
  }

  @override
  Rows? read(int first, int count) {
    if (book.working) return null;
    final got = book.ask('view.rows', {
      'view': _view,
      'from': first,
      'count': count,
      'language': book.language,
      'limit': 300,
    }) as Map;
    return [for (final r in got['rows'] as List) ((r as List).first as String, r.sublist(1).cast<String?>())];
  }

  @override
  int? find(String row) => book.working ? null : book.ask('view.find', {'view': _view, 'row': row}) as int?;

  @override
  String? whole(int row, int column) {
    if (row >= rows || column >= columns.length || book.working) return null;
    final text = book.ask('view.rows', {'view': _view, 'from': row, 'count': 1, 'language': book.language}) as Map;
    return (((text['rows'] as List).first as List)[column + 1]) as String?;
  }

  @override
  String? write(int row, int column, String text) {
    try {
      book.act('view.enter', {
        'view': _view,
        'top': row,
        'left': column,
        'cells': [
          [text.isEmpty ? null : text],
        ],
        'how': _how,
      });
      return null;
    } on CoreError catch (e) {
      return told(words, e);
    }
  }

  /// Does something to many cells or few; whether it was done.
  Future<Object?> _do(String command, Map<String, Object?> request, int cells) async {
    try {
      final done = cells > _many
          ? await book.actLater(command, {...request, 'view': _view})
          : book.act(command, {...request, 'view': _view});
      return done ?? true;
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
      return null;
    }
  }

  CellRange _there(CellRange r) => CellRange(
    (r.top, r.left),
    (math.max(r.top, math.min(r.bottom, rows - 1)), math.max(r.left, math.min(r.right, columns.length - 1))),
  );

  @override
  Future<void> empty(CellRange at) => _do('view.empty', {'at': at.area}, _there(at).cells);

  @override
  Future<void> copy(CellRange at, {required bool cut}) async {
    if (book.working) return;
    try {
      final request = {'view': _view, 'at': at.area, 'language': book.language};
      final text = _there(at).cells > _many
          ? await book.askLater('view.copy', request)
          : book.ask('view.copy', request);
      await Clipboard.setData(ClipboardData(text: text as String));
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
      return;
    }
    if (cut) await empty(at);
  }

  @override
  Future<CellRange?> paste(CellRange at) async {
    final text = (await Clipboard.getData(Clipboard.kTextPlain))?.text;
    if (text == null || text.isEmpty || !mounted) return null;
    var how = _how;
    while (true) {
      try {
        final request = {'view': _view, 'at': at.area, 'text': text, 'how': how};
        final to =
            (text.length > _many * 4 || at.cells > _many
                    ? await book.actLater('view.paste', request)
                    : book.act('view.paste', request))
                as Map;
        return CellRange((to['top'] as int, to['left'] as int), ((to['bottom'] as int) - 1, (to['right'] as int) - 1));
      } on CoreError catch (e) {
        if (!mounted) return null;
        final cells = (e.values['cells'] as List?)?.cast<Map<String, dynamic>>();
        if (cells == null || how['lenient'] == true) {
          await tell(context, e);
          return null;
        }
        final names = {for (final c in columns) c['id']: c['name']};
        final some = [
          for (final c in cells.take(5))
            words.wrongAt(
              (c['row'] as int) + 1,
              '${names[c['column']] ?? ''}',
              toldBy(words, c['code'] as String, c['with'] as Map<String, dynamic>, ''),
            ),
        ].join('\n');
        final count = e.values['count'] as int;
        final go = await choose(context, words.pasteWrong(count), count > 5 ? '$some\n…' : some, [
          (words.pasteRest, true),
        ]);
        if (go != true) return null;
        how = {...how, 'lenient': true};
      }
    }
  }

  @override
  Future<bool> fill(CellRange from, CellRange to) async =>
      await _do('view.fill', {'from': from.area, 'to': to.area, 'how': _how}, to.cells) != null;

  @override
  void undo() => _back(book.undo);
  @override
  void redo() => _back(book.redo);
  void _back(bool Function() what) {
    if (book.working) return;
    try {
      what();
    } on CoreError catch (e) {
      tell(context, e);
    }
  }

  @override
  Future<void> rename(int column) async {
    final had = column < columns.length ? columns[column] : null;
    await askName(
      context,
      title: had == null ? words.newColumn : words.renameColumn,
      had: had?['name'] as String? ?? '',
      take: (name) => had == null
          ? book.change({'what': 'add_column', 'sheet': _id, 'name': name, 'kind': 'text'})
          : book.change({'what': 'rename_column', 'column': had['id'], 'name': name}),
    );
    if (mounted) grid.focus();
  }

  @override
  Future<void> menu(Offset at, CellRange r, GridPart part) async {
    final can = !book.readOnly && !book.working;
    final there = r.top < rows;
    final count = math.min(r.bottom, rows - 1) - r.top + 1;
    final what = await popup<VoidCallback>(context, at, [
      if (part == GridPart.column) ...[
        if (can) (r.left < columns.length ? words.renameColumn : words.newColumn, () => rename(r.left)),
        if (_frozen != r.left + 1) (words.freezeTo, () => setState(() => _frozen = r.left + 1)),
        if (_frozen > 0) (words.unfreeze, () => setState(() => _frozen = 0)),
        if (can && r.left < columns.length)
          (
            words.deleteColumn,
            () => _do('book.change', {
              'change': {'what': 'delete_column', 'column': columns[r.left]['id']},
            }, 1),
          ),
      ] else ...[
        if (can) (words.cut, () => copy(r, cut: true)),
        (words.copy, () => copy(r, cut: false)),
        if (can) (words.paste, () => grid.paste()),
        if (can) (words.empty, () => empty(r)),
        if (can && there) ...[
          (words.insertAbove(count), () => _do('view.insert_rows', {'at': r.top, 'count': count}, count)),
          (words.insertBelow(count), () => _do('view.insert_rows', {'at': r.top + count, 'count': count}, count)),
          (words.deleteRows(count), () => _do('view.delete_rows', {'from': r.top, 'to': r.top + count}, count)),
        ],
      ],
    ]);
    what?.call();
    if (mounted) grid.focus();
  }

  @override
  Widget build(BuildContext context) => DataGrid(
    key: _grid,
    columns: _columns,
    source: this,
    revision: _revision,
    frozen: _frozen,
    readOnly: book.readOnly,
    widths: _widths,
  );
}
