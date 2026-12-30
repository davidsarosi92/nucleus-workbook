// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The open workbook: its sheets, one of them seen, and their tabs.
library;

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'format.dart';
import 'grid.dart';
import 'looks.dart';
import 'search.dart';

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

  final _search = GlobalKey<SearchBarRowState>();
  bool _searching = false;

  void _find() {
    if (sheet?.grid.finish() == false) return;
    setState(() => _searching = true);
    _search.currentState?.focus();
  }

  void _found() {
    setState(() => _searching = false);
    sheet?.grid.focus();
  }

  Future<void> _saveView(SheetViewState s) async {
    await askName(
      context,
      title: words.viewName,
      had: '',
      take: (name) => book.change({'what': 'save_view', 'sheet': _now, 'name': name, 'look': s.look}),
    );
  }

  Widget _views(SheetViewState s) {
    final saved = (s.widget.sheet['views'] as List).cast<Json>();
    return MenuAnchor(
      menuChildren: [
        MenuItemButton(onPressed: () => s.setLook({}), child: Text(words.plainView)),
        for (final v in saved)
          MenuItemButton(onPressed: () => s.setLook(v['look'] as Json), child: Text(v['name'] as String)),
        if (!book.readOnly) ...[
          const Divider(height: 8),
          MenuItemButton(onPressed: () => _saveView(s), child: Text(words.saveView)),
          if (saved.isNotEmpty)
            SubmenuButton(
              menuChildren: [
                for (final v in saved)
                  MenuItemButton(
                    onPressed: () => _try(() => book.change({'what': 'delete_view', 'view': v['id']})),
                    child: Text(v['name'] as String),
                  ),
              ],
              child: Text(words.deleteView),
            ),
        ],
      ],
      builder: (context, c, _) =>
          TextButton(onPressed: () => c.isOpen ? c.close() : c.open(), child: Text(words.views)),
    );
  }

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
    if (book.show case final id?) {
      _now = id;
      book.show = null;
    }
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
    final find = SingleActivator(LogicalKeyboardKey.keyF, meta: Platform.isMacOS, control: !Platform.isMacOS);
    return CallbackShortcuts(
      bindings: {find: _find},
      child: Column(
        children: [
          if (sheet case final s? when !book.readOnly) FormatBar(sheet: s),
          if (_searching) SearchBarRow(key: _search, sheet: () => sheet, readOnly: book.readOnly, close: _found),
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
                  IconButton(
                    onPressed: _searching ? _found : _find,
                    icon: const Icon(Icons.search, size: 18),
                    tooltip: words.find,
                    visualDensity: VisualDensity.compact,
                  ),
                  if (sheet case final s?) ...[
                    _views(s),
                    if (s.filtered)
                      TextButton(
                        onPressed: () => s.setLook({...s.look, 'filters': <Json>[]}),
                        child: Text(words.showAllRows),
                      ),
                    Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 16),
                      child: Text(
                        s.filtered ? words.someRows(s.rows, s.all) : words.rowCount(s.rows),
                        style: TextStyle(color: colors.onSurfaceVariant),
                      ),
                    ),
                  ],
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// More cells than this are done beside the window.
const _many = 3000;

/// With more rows than this, all of a column is looked at beside the window.
const _long = 50000;

/// What a menu does.
typedef _Act = FutureOr<void> Function();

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

  /// Those of the sheet, seen or not.
  late int all;
  int _revision = 0;

  /// How it is looked at: its order, its filters, what is hidden.
  Json look = {};

  /// Something pasted has a first row that looks like names.
  bool _named = false;
  late List<GridColumn> _columns = _read();

  Book get book => widget.book;
  Words get words => Words.of(context);
  DataGridState get grid => _grid.currentState!;
  String get _id => widget.sheet['id'] as String;
  List<Json> get _every => (widget.sheet['columns'] as List).cast();
  List<Object?> get _hidden => look['hidden'] as List? ?? const [];

  /// Those seen.
  List<Json> get columns => _hidden.isEmpty
      ? _every
      : [
          for (final c in _every)
            if (!_hidden.contains(c['id'])) c,
        ];
  List<Json> get _sort => (look['sort'] as List? ?? const []).cast();
  List<Json> get _filters => (look['filters'] as List? ?? const []).cast();
  int get _frozen => look['frozen'] as int? ?? 0;
  bool get filtered => _filters.isNotEmpty;
  Map<String, Object?> get _how => {'language': book.language, 'column': words.columnName};

  @override
  void initState() {
    super.initState();
    final v = book.ask('view.open', {'sheet': _id}) as Map;
    _view = v['view'] as int;
    rows = all = v['count'] as int;
    look = v['look'] as Json;
    if (look.isNotEmpty) {
      rows = book.ask('view.look', {'view': _view, 'look': look, 'language': book.language}) as int;
      _wide();
    }
    book.addListener(_changed);
    // The keyboard is the grid's from the first.
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      grid.focus();
      chosen();
    });
  }

  @override
  void dispose() {
    book.removeListener(_changed);
    selected.dispose();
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
      if (!a[i].same(b[i])) return false;
    }
    return true;
  }

  List<GridColumn> _read() => [
    for (final c in columns)
      GridColumn(
        c['id'] as String,
        c['name'] as String,
        right: c['kind'] == 'number',
        choices: switch (c['kind']) {
          'choice' => ((c['rules'] as Json)['choices'] as List? ?? const []).cast(),
          'truth' => [showValue(book, 'truth', 'true'), showValue(book, 'truth', 'false')],
          _ => const [],
        },
        down: switch (_sort.where((s) => s['column'] == c['id']).firstOrNull) {
          null => null,
          final s => s['down'] == true,
        },
        filtered: _filters.any((f) => f['column'] == c['id']),
      ),
    for (var i = 0; i < math.max(4, 12 - columns.length); i++) const GridColumn(null, ''),
  ];

  /// Something in the workbook is not as it was.
  void _changed() {
    if (book.working || !book.sheets.any((s) => s['id'] == _id)) return;
    setState(() {
      final now = book.ask('view.rows', {'view': _view, 'from': 0, 'count': 0}) as Map;
      rows = now['count'] as int;
      all = now['all'] as int;
      if (all == 0) _named = false;
      _revision++;
    });
    chosen();
  }

  void _wide() => _widths
    ..clear()
    ..addAll({
      for (final MapEntry(:key, :value) in (look['widths'] as Json? ?? const {}).entries)
        key: (value as num).toDouble(),
    });

  /// Looks at it another way.
  Future<void> setLook(Json to) async {
    if (!grid.finish()) return;
    final heavy =
        all > _long &&
        ((to['sort'] as List? ?? const []).isNotEmpty || (to['filters'] as List? ?? const []).isNotEmpty);
    final done = await _do('view.look', {'look': to, 'language': book.language}, heavy ? _many + 1 : 0);
    if (done == null || !mounted) return;
    String rows(Json l) => jsonEncode([l['sort'] ?? const [], l['filters'] ?? const []]);
    if (rows(look) != rows(to)) grid.toTop();
    setState(() {
      look = to;
      _wide();
      _columns = _read();
      _revision++;
    });
    chosen();
    grid.focus();
  }

  /// How the selected cell looks, and by which level. Asked when that may have
  /// changed, not when it is painted: the workbook may be closed by then.
  final selected = ValueNotifier<(Json, Json)>((const {}, const {}));

  @override
  void chosen() {
    final at = _grid.currentState?.range;
    if (at == null || book.working) return;
    final is_ = book.ask('view.style_of', {'view': _view, 'row': at.top, 'column': at.left}) as Json;
    selected.value = (is_['style'] as Json, is_['from'] as Json);
  }

  String get _level => switch (grid.part) {
    GridPart.cells => 'cells',
    GridPart.rows => 'rows',
    GridPart.column => 'columns',
    GridPart.all => 'sheet',
  };

  Future<void> format(Map<String, String?> set) async {
    if (!grid.finish()) return;
    final at = grid.range, level = _level;
    await _do('view.style', {'at': at.area, 'level': level, 'set': set}, level == 'cells' ? _there(at).cells : 1);
    if (mounted) grid.focus();
  }

  @override
  Future<void> toggle(String property) => format({property: selected.value.$1[property] == 'true' ? 'false' : 'true'});

  Future<void> clearLooks() async {
    if (!grid.finish()) return;
    final at = grid.range, level = _level;
    await _do('view.clear_style', {'at': at.area, 'level': level}, level == 'cells' ? _there(at).cells : rows);
    if (mounted) grid.focus();
  }

  /// Its number in the core, and its name.
  int get view => _view;
  String get name => book.sheets.firstWhere((s) => s['id'] == _id)['name'] as String;

  /// Whether some rows or columns are not seen.
  bool get narrowed => _filters.isNotEmpty || (look['hidden'] as List? ?? const []).isNotEmpty;

  /// How high the rows are, in lines.
  int get lines => math.max(1, look['lines'] as int? ?? 1);
  void setLines(int n) => setLook({...look, 'lines': n});

  /// A day as it would be written so.
  String dateAs(String how) => Core.ask('value.show', {
    'language': book.language,
    'kind': 'date',
    'value': '2026-12-30',
    'style': {'dates': how},
  }) as String;

  @override
  void widened() => setLook({...look, 'widths': Map.of(_widths)});

  /// Goes to the next cell with it; false: there is none.
  Future<bool> search(Map<String, Object?> sought, {required bool back}) async {
    final r = grid.range;
    final request = {
      'view': _view,
      'sought': sought,
      'row': r.top,
      'column': r.left,
      'back': back,
      'language': book.language,
    };
    final at = (all > _long ? await book.askLater('view.search', request) : book.ask('view.search', request)) as List?;
    if (at != null && mounted) grid.go(at[0] as int, at[1] as int);
    return at != null;
  }

  /// Replaces it in the cell selected, or in all; in how many it did.
  Future<int?> replace(Map<String, Object?> sought, String with_, {required bool all}) async =>
      await _do('view.replace', {
        'sought': sought,
        'with': with_,
        'at': all ? null : [grid.range.top, grid.range.left],
        'language': book.language,
      }, all ? rows * columns.length : 1) as int?;

  Future<void> _kind(Json column) async {
    final to = await askKind(context, book, _view, column);
    if (!mounted) return;
    final at = columns.indexWhere((c) => c['id'] == column['id']);
    if (to is int) return grid.go(math.min(to, rows - 1), at);
    if (to is! String) return;
    // Its filters are of values it will not have.
    if (_filters.any((f) => f['column'] == column['id'])) await _filter(column['id'] as String, const []);
    await _do('view.set_kind', {'column': column['id'], 'kind': to, 'language': book.language}, rows);
  }

  Future<void> _filter(String id, List<Json> tests) => setLook({
    ...look,
    'filters': [..._filters.where((f) => f['column'] != id), ...tests],
  });

  Future<void> _names(int row) async {
    setState(() => _named = false);
    await _do('view.names', {'row': row, 'language': book.language}, all);
    if (mounted) grid.focus();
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
      'styled': true,
    }) as Map;
    final each = [for (final s in got['styles'] as List) CellLook((s as Map).cast())];
    final looks = got['looks'] as List;
    return [
      for (final (i, r) in (got['rows'] as List).indexed)
        (
          (r as List).first as String,
          r.sublist(1).cast<String?>(),
          looks[i] == null ? null : [for (final l in looks[i] as List) each[l as int]],
        ),
    ];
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
        if (to['names'] == true && mounted) setState(() => _named = true);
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

  Future<void> _insert(Json before) => askName(
    context,
    title: words.newColumn,
    had: '',
    take: (name) =>
        book.change({'what': 'add_column', 'sheet': _id, 'name': name, 'kind': 'text', 'before': before['id']}),
  );

  /// What can be done to a column, by the menu in its head.
  List<(String, _Act)?> _ofColumn(int at, bool can) {
    final c = columns[at], id = c['id'] as String;
    final had = [
      for (final f in _filters)
        if (f['column'] == id) f,
    ];
    Future<void> sort(bool down, {bool then = false}) => setLook({
      ...look,
      'sort': [
        if (then) ..._sort.where((s) => s['column'] != id),
        {'column': id, 'down': down},
      ],
    });
    Future<void> move(int? before) => _do('book.change', {
      'change': {
        'what': 'move_column',
        'column': id,
        'before': before != null && before < columns.length ? columns[before]['id'] : null,
      },
    }, 1);
    return [
      (words.sortUp, () => sort(false)),
      (words.sortDown, () => sort(true)),
      if (_sort.any((s) => s['column'] != id)) ...[
        (words.sortThenUp, () => sort(false, then: true)),
        (words.sortThenDown, () => sort(true, then: true)),
      ],
      if (_sort.isNotEmpty) (words.sortNone, () => setLook({...look, 'sort': <Json>[]})),
      (
        words.filter,
        () async {
          final to = await askFilter(context, book, _view, c, had);
          if (to != null) await _filter(id, to);
        },
      ),
      if (had.isNotEmpty) (words.clearFilter, () => _filter(id, const [])),
      null,
      if (can) ...[
        (words.renameColumn, () => rename(at)),
        (words.kind, () => _kind(c)),
        (words.rules, () => askRules(context, book, c)),
        null,
        (words.insertColumn, () => _insert(c)),
        if (at > 0) (words.moveLeft, () => move(at - 1)),
        if (at < columns.length - 1) (words.moveRight, () => move(at + 2)),
        (
          words.deleteColumn,
          () => _do('book.change', {
            'change': {'what': 'delete_column', 'column': id},
          }, 1),
        ),
        null,
      ],
      if (columns.length > 1)
        (
          words.hideColumn,
          () => setLook({
            ...look,
            'hidden': [..._hidden, id],
          }),
        ),
    ];
  }

  @override
  Future<void> menu(Offset at, CellRange r, GridPart part) async {
    final can = !book.readOnly && !book.working;
    final there = r.top < rows;
    final count = math.min(r.bottom, rows - 1) - r.top + 1;
    final what = await popup<_Act>(context, at, [
      if (part == GridPart.column) ...[
        if (r.left < columns.length) ..._ofColumn(r.left, can) else if (can) (words.newColumn, () => rename(r.left)),
        if (_every.where((c) => _hidden.contains(c['id'])).length case final n when n > 0)
          (words.showHidden(n), () => setLook({...look, 'hidden': <String>[]})),
        if (_frozen != r.left + 1) (words.freezeTo, () => setLook({...look, 'frozen': r.left + 1})),
        if (_frozen > 0) (words.unfreeze, () => setLook({...look, 'frozen': 0})),
      ] else ...[
        if (can) (words.cut, () => copy(r, cut: true)),
        (words.copy, () => copy(r, cut: false)),
        if (can) (words.paste, () => grid.paste()),
        if (can) (words.empty, () => empty(r)),
        if (can && there) ...[
          (words.insertAbove(count), () => _do('view.insert_rows', {'at': r.top, 'count': count}, count)),
          (words.insertBelow(count), () => _do('view.insert_rows', {'at': r.top + count, 'count': count}, count)),
          if (count == 1) (words.useAsNames, () => _names(r.top)),
          (words.deleteRows(count), () => _do('view.delete_rows', {'from': r.top, 'to': r.top + count}, count)),
        ],
      ],
    ]);
    // A question asked by it comes first.
    await what?.call();
    if (mounted) grid.focus();
  }

  @override
  Widget build(BuildContext context) => Column(
    children: [
      if (_named)
        Material(
          color: ColorScheme.of(context).secondaryContainer,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
            child: Row(
              children: [
                Expanded(child: Text(words.namesLikely)),
                TextButton(onPressed: () => setState(() => _named = false), child: Text(words.leaveThem)),
                TextButton(onPressed: () => _names(0), child: Text(words.useAsNames)),
              ],
            ),
          ),
        ),
      Expanded(child: _body()),
    ],
  );

  Widget _body() => DataGrid(
    key: _grid,
    columns: _columns,
    source: this,
    revision: _revision,
    frozen: _frozen,
    readOnly: book.readOnly,
    widths: _widths,
    rowHeight: 26 + (lines - 1) * 17,
  );
}
