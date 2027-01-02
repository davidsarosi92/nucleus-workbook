// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The open workbook: its sheets, one of them seen, and their tabs.
library;

import 'dart:async';
import 'dart:convert';
import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'agents.dart';
import 'assistant.dart' hide Json;
import 'book.dart';
import 'changes.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';
import 'format.dart';
import 'formula.dart' hide Json;
import 'grid.dart';
import 'looks.dart';
import 'pages.dart';
import 'rules.dart' hide Json;
import 'form.dart' hide Json;
import 'search.dart';
import 'slice.dart';
import 'sources.dart' hide Json;
import 'summary.dart';
import 'unsent.dart';

class SheetsPage extends StatefulWidget {
  const SheetsPage({super.key, required this.book});
  final Book book;

  @override
  State<SheetsPage> createState() => SheetsPageState();
}

class SheetsPageState extends State<SheetsPage> {
  Book get book => widget.book;
  late String _now = book.sheets.first['id'] as String;

  /// The one the others were told of.
  String? _told;

  /// Those looked at: they keep their place and selection.
  final _seen = <String, GlobalKey>{};

  /// The one seen.
  SheetViewState? get sheet => switch (_seen[_now]?.currentState) {
    final SheetViewState s => s,
    _ => null,
  };

  /// Or if it is a summary, that.
  SummaryViewState? get summary => switch (_seen[_now]?.currentState) {
    final SummaryViewState s => s,
    _ => null,
  };

  Words get words => Words.of(context);

  late final _sources = Sources(book);
  late final _helper = Helper(book);
  bool _asking = false;

  @override
  void initState() {
    super.initState();
    _sources;
    _helper;
  }

  @override
  void dispose() {
    _sources.dispose();
    _helper.dispose();
    super.dispose();
  }

  Future<void> _addSource() async {
    if (book.working || sheet?.grid.finish() == false) return;
    await addSource(context, book);
    if (mounted) setState(() {});
  }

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
          MenuItemButton(onPressed: () => _slice(s), child: Text(words.sliceNew)),
          if (s.now['slice'] != null)
            MenuItemButton(
              onPressed: () => s.book.working || !s.grid.finish() ? null : editSlice(context, s),
              child: Text(words.sliceEdit),
            ),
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

  /// Opens the form for a new row of the sheet shown.
  void newRow() {
    if (sheet case final s? when !s.free && s.columns.isNotEmpty && !s.book.working && s.grid.finish()) {
      unawaited(showForm(context, s, fresh: true));
    }
  }

  /// Goes to a cell, if it can be seen.
  void toCell(String id, String row, String? column) {
    if (!book.sheets.any((s) => s['id'] == id)) return;
    _to(id);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final s = sheet, at = s?.find(row);
      if (s == null || at == null) return;
      s.grid.go(at, math.max(0, s.columns.indexWhere((c) => c['id'] == column)));
    });
  }

  void _add() {
    final names = {for (final s in book.sheets) (s['name'] as String).toLowerCase()};
    var n = book.sheets.length + 1;
    while (names.contains(words.sheetName(n).toLowerCase())) {
      n++;
    }
    _try(() => _now = book.change({'what': 'add_sheet', 'name': words.sheetName(n)}).first);
  }

  void _addFree() {
    final names = {for (final s in book.sheets) (s['name'] as String).toLowerCase()};
    var n = 1;
    while (names.contains(words.calculationName(n).toLowerCase())) {
      n++;
    }
    _try(() => _now = book.change({'what': 'add_calculation', 'name': words.calculationName(n)}).first);
  }

  Widget _pages(SheetViewState s) {
    final all = (s.now['pages'] as List? ?? const []).cast<Json>();
    void open([Json? page]) => s.book.working || !s.grid.finish() ? null : showPage(context, s, page);
    return MenuAnchor(
      menuChildren: [
        for (final p in all) MenuItemButton(onPressed: () => open(p), child: Text('${p['name']}…')),
        if (all.isNotEmpty) const Divider(height: 8),
        MenuItemButton(onPressed: open, child: Text(words.pageNewMenu)),
      ],
      builder: (context, c, _) => IconButton(
        tooltip: words.pagesMenu,
        icon: const Icon(Icons.label_outline, size: 18),
        onPressed: () => c.isOpen ? c.close() : c.open(),
      ),
    );
  }

  /// A sheet of what is seen, after this one.
  Future<void> _slice(SheetViewState s) async {
    if (s.book.working || !s.grid.finish()) return;
    final all = book.sheets, at = all.indexWhere((s) => s['id'] == _now) + 1;
    await askSlice(context, s, before: at < all.length ? all[at]['id'] as String : null);
    if (mounted) setState(() {});
  }

  /// A summary of what is seen, by the columns selected, with a chart.
  void _summary(SheetViewState s) => _try(() {
    if (s.book.working || !s.grid.finish()) return;
    final r = s.grid.range, name = words.sumName(s.name);
    final names = {for (final s in book.sheets) (s['name'] as String).toLowerCase()};
    var as = name;
    for (var n = 2; names.contains(as.toLowerCase()); n++) {
      as = '$name $n';
    }
    final shape = book.ask('summary.likely', {
      'view': s.view,
      'columns': [
        for (final (i, c) in s.columns.indexed)
          if (i >= r.left && i <= r.right) c['id'],
      ],
    });
    final all = book.sheets, at = all.indexWhere((s) => s['id'] == _now) + 1;
    book.show = book.change({
      'what': 'add_summary',
      'name': as,
      'shape': shape,
      'before': at < all.length ? all[at]['id'] : null,
    }).first;
    setState(() {});
  });

  /// Goes to a sheet, and with some filters to the rows these let through.
  void _rowsOf(String id, List<Json> filters) {
    _to(id);
    if (filters.isEmpty) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (sheet case final s?) s.setLook({...s.look, 'filters': filters});
    });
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
      // What shows rows of it goes with it; one has to stay.
      if (all.any((s) => s['id'] != all[i]['id'] && (s['slice'] as Json?)?['of'] != all[i]['id']))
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
    if (_told != _now) {
      _told = _now;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) sheet == null ? book.here({'sheet': _now}) : sheet!.tellWhere();
      });
    }
    final shown = [
      for (final s in all)
        if (_seen.containsKey(s['id'])) s,
    ];
    if (_seen[_now]!.currentState == null) {
      // How many rows it has is known once it is there.
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) setState(() {});
      });
    }
    final find = SingleActivator(LogicalKeyboardKey.keyF, meta: withCommand, control: !withCommand);
    return CallbackShortcuts(
      bindings: {find: _find},
      child: Row(
        crossAxisAlignment: .stretch,
        children: [
          Expanded(child: _all(context, all, shown)),
          if (_asking)
            AssistantPanel(
              helper: _helper,
              at: () => sheet?.where,
              close: () {
                setState(() => _asking = false);
                sheet?.grid.focus();
              },
            ),
        ],
      ),
    );
  }

  Widget _all(BuildContext context, List<Json> all, List<Json> shown) {
    final colors = ColorScheme.of(context);
    final tabs = SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          for (final (i, s) in all.indexed)
            GestureDetector(
              onSecondaryTapUp: book.readOnly ? null : (d) => _menu(d.globalPosition, i),
              onLongPressStart: book.readOnly ? null : (d) => _menu(d.globalPosition, i),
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
                  child: Row(
                    spacing: 6,
                    children: [
                      if (s['summary'] != null) const Icon(Icons.insert_chart_outlined, size: 15),
                      if (s['link'] != null) const Icon(Icons.link, size: 15),
                      if (wholeOf(book, s) case final of?)
                        Tooltip(
                          message: words.sliceOf(of['name'] as String),
                          child: const Icon(Icons.filter_alt_outlined, size: 15),
                        ),
                      if (s['free'] == true) const Icon(Icons.calculate_outlined, size: 15),
                      Text(s['name'] as String),
                    ],
                  ),
                ),
              ),
            ),
          if (!book.readOnly) ...[
            IconButton(
              onPressed: _add,
              icon: const Icon(Icons.add, size: 18),
              tooltip: words.addSheet,
              visualDensity: VisualDensity.compact,
            ),
            IconButton(
              onPressed: _addFree,
              icon: const Icon(Icons.calculate_outlined, size: 18),
              tooltip: words.addCalculation,
              visualDensity: VisualDensity.compact,
            ),
            if (Sources.there)
              IconButton(
                onPressed: _addSource,
                icon: const Icon(Icons.link, size: 18),
                tooltip: words.srcAdd,
                visualDensity: VisualDensity.compact,
              ),
          ],
        ],
      ),
    );
    final tools = [
      if (sheet case final s? when !s.free && s.columns.isNotEmpty && !book.readOnly)
        IconButton(
          tooltip: words.sumMake,
          icon: const Icon(Icons.insert_chart_outlined, size: 18),
          onPressed: () => _summary(s),
        ),
      if (sheet case final s? when !s.free && s.columns.isNotEmpty) _pages(s),
      if (sheet case final s? when !s.free && s.columns.isNotEmpty)
        IconButton(
          tooltip: Words.of(context).formMenu,
          icon: const Icon(Icons.dynamic_form_outlined, size: 18),
          onPressed: () => s.book.working || !s.grid.finish() ? null : showForm(context, s),
        ),
      if (_helper.there && !book.readOnly)
        IconButton(
          onPressed: () => setState(() => _asking = !_asking),
          icon: const Icon(Icons.auto_awesome_outlined, size: 18),
          tooltip: words.aiPanel,
          isSelected: _asking,
          visualDensity: VisualDensity.compact,
        ),
      if (summary == null)
        IconButton(
          onPressed: _searching ? _found : _find,
          icon: const Icon(Icons.search, size: 18),
          tooltip: words.find,
          visualDensity: VisualDensity.compact,
        ),
      if (sheet case final s?) ...[
        if (!s.free) _views(s),
        if (s.filtered)
          TextButton(onPressed: () => s.setLook({...s.look, 'filters': <Json>[]}), child: Text(words.showAllRows)),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: Text(
            s.filtered ? words.someRows(s.rows, s.all) : words.rowCount(s.rows),
            style: TextStyle(color: colors.onSurfaceVariant),
          ),
        ),
      ],
    ];
    return Column(
      children: [
        if (_helper.there) ProposalsBar(helper: _helper),
        if (book.sharedAs != null) UnsentBar(book: book, go: toCell),
        if (sheet case final s? when !book.readOnly) FormatBar(sheet: s),
        if (_searching) SearchBarRow(key: _search, sheet: () => sheet, readOnly: book.readOnly, close: _found),
        if (all.firstWhere((s) => s['id'] == _now) case final s when s['link'] != null)
          SourceBar(sources: _sources, sheet: s),
        Expanded(
          child: IndexedStack(
            index: shown.indexWhere((s) => s['id'] == _now),
            sizing: StackFit.expand,
            children: [
              for (final s in shown)
                ExcludeFocus(
                  key: ValueKey(s['id']),
                  excluding: s['id'] != _now,
                  child: s['summary'] == null
                      ? SheetView(key: _seen[s['id']], book: book, sheet: s, shown: s['id'] == _now)
                      : SummaryView(key: _seen[s['id']], book: book, sheet: s, seen: s['id'] == _now, rowsOf: _rowsOf),
                ),
            ],
          ),
        ),
        Material(
          color: colors.surfaceContainer,
          // On a phone the sheets have a line of their own.
          child: MediaQuery.sizeOf(context).width < 600
              ? Column(
                  children: [
                    SizedBox(
                      height: 40,
                      child: SingleChildScrollView(
                        scrollDirection: Axis.horizontal,
                        reverse: true,
                        child: Row(children: tools),
                      ),
                    ),
                    SizedBox(height: 40, width: double.infinity, child: tabs),
                  ],
                )
              : SizedBox(
                  height: 34,
                  child: Row(
                    children: [
                      Expanded(child: tabs),
                      ...tools,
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

/// With more rows than this, all of a column is looked at beside the window.
const _long = 50000;

/// What a column of a calculation sheet is called: A, Z, AA.
String lettersOf(int column) {
  var out = '';
  for (var n = column + 1; n > 0; n = (n - 1) ~/ 26) {
    out = String.fromCharCode(65 + (n - 1) % 26) + out;
  }
  return out;
}

/// What a menu does.
typedef _Act = FutureOr<void> Function();

/// One sheet.
class SheetView extends StatefulWidget {
  const SheetView({super.key, required this.book, required this.sheet, this.shown = true});

  /// Whether it is the one seen of all.
  final bool shown;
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

  /// As it is now: the widget is told only when it is built again.
  Json get now => book.sheets.firstWhere((s) => s['id'] == _id, orElse: () => widget.sheet);

  /// A calculation sheet.
  late final bool free = widget.sheet['free'] == true;
  @override
  List<CellRange> merged = const [];
  void _readMerged() {
    if (!free) return;
    merged = [
      for (final m in (book.ask('view.merged', {'view': _view}) as List).cast<Json>())
        CellRange((m['top'] as int, m['left'] as int), ((m['bottom'] as int) - 1, (m['right'] as int) - 1)),
    ];
  }

  List<Json> get _every => (now['columns'] as List).cast();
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
  Map<String, Object?> get how => _how;
  int get frozen => _frozen;
  double get rowHeight => 26 + (lines - 1) * 17;
  List<GridColumn> get seen => _columns;
  List<Below?> get foot => _foot;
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
    _readMerged();
    book.addListener(_changed);
    book.together.addListener(_others);
    // The keyboard is the grid's from the first.
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      grid.focus();
      chosen();
      _sum();
    });
  }

  @override
  void dispose() {
    book.removeListener(_changed);
    book.together.removeListener(_others);
    _unnamed?.cancel();
    selected.dispose();
    line.dispose();
    super.dispose();
  }

  @override
  void didUpdateWidget(SheetView oldWidget) {
    super.didUpdateWidget(oldWidget);
    // Which rows are its own may be others since it was seen, or it shows others.
    final slice = jsonEncode(widget.sheet['slice']);
    if (widget.shown && widget.sheet['slice'] != null && (!oldWidget.shown || slice != _sliced)) {
      _sliced = slice;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted && !book.working) setLook(look);
      });
    }
    final now = _read();
    // The same list while they are the same: a grid measures and paints by it.
    if (!_same(now, _columns)) _columns = now;
  }

  late String _sliced = jsonEncode(widget.sheet['slice']);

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
        search: from(c) == null ? null : (typed) => choicesFrom(book, c['id'] as String, typed),
        down: switch (_sort.where((s) => s['column'] == c['id']).firstOrNull) {
          null => null,
          final s => s['down'] == true,
        },
        filtered: _filters.any((f) => f['column'] == c['id']),
        computed: c['formula'] != null,
        free: free,
      ),
    for (var i = 0; i < math.max(4, 12 - columns.length); i++)
      GridColumn(null, free ? lettersOf(columns.length + i) : '', free: free),
  ];

  /// A new column with what another one there holds, by a formula.
  Future<void> _bringOver(Json c) async {
    final all = (book.ask('column.beside', {'column': c['id']}) as List).cast<Json>();
    final sheet = book.sheets.firstWhere((s) => (s['columns'] as List).any((o) => (o as Json)['id'] == from(c)));
    final other = await showDialog<String>(
      context: context,
      builder: (context) => SimpleDialog(
        title: Text(Words.of(context).bringOverOf(sheet['name'] as String)),
        children: [
          for (final o in all)
            SimpleDialogOption(
              onPressed: () => Navigator.pop(context, o['id'] as String),
              child: Text(o['name'] as String),
            ),
        ],
      ),
    );
    if (other == null || !mounted) return;
    await _do('column.bring_over', {'column': c['id'], 'other': other, 'language': book.language}, rows);
  }

  /// Those others who are at a cell seen here.
  List<Guest> _guests = const [];
  @visibleForTesting
  List<Guest> get guests => _guests;

  /// Who was where a moment ago, by the row and the column: what came from
  /// there flashes in their colour.
  final _trail = <(String, String), (int, DateTime)>{};

  /// Where each of them is, and since when.
  final _since = <String, (String?, String?, DateTime)>{};
  Timer? _unnamed;
  static const _nameFor = Duration(seconds: 3);

  bool _isNamed(Other o) => switch (_since[o.device]) {
    (_, _, final at) => DateTime.now().difference(at) < _nameFor,
    _ => false,
  };

  List<Guest> _seeOthers() {
    if (book.working) return _guests;
    return [
      for (final o in book.together.value.others)
        if (o case Other(:final row?, :final column?) when o.sheet == _id)
          if (columns.indexWhere((c) => c['id'] == column) case final c when c >= 0)
            if (find(row) case final r?)
              (row: r, column: c, color: o.color, name: _isNamed(o) ? o.name : null, edits: o.edits),
    ];
  }

  void _others() {
    if (!mounted || !book.sheets.any((s) => s['id'] == _id)) return;
    final now = DateTime.now();
    _trail.removeWhere((_, t) => now.difference(t.$2).inSeconds > 10);
    for (final o in book.together.value.others) {
      final was = _since[o.device];
      if (was == null || was.$1 != o.row || was.$2 != o.column) {
        _since[o.device] = (o.row, o.column, now);
        _unnamed?.cancel();
        _unnamed = Timer(_nameFor + const Duration(milliseconds: 50), _others);
      }
      if (o case Other(:final row?, :final column?) when o.sheet == _id) _trail[(row, column)] = (o.color, now);
    }
    final guests = _seeOthers();
    if (!listEquals(guests, _guests)) setState(() => _guests = guests);
  }

  /// Tells the others where the user is, if this sheet is the one seen.
  void tellWhere({bool writes = false}) {
    final at = _grid.currentState?.range;
    if (!widget.shown || at == null) return;
    book.here({
      'sheet': _id,
      'view': _view,
      if (at.top < rows) 'at': at.top,
      if (at.left < columns.length) 'column': columns[at.left]['id'],
      'edits': writes,
    });
  }

  @override
  void writing(bool on) => tellWhere(writes: on);

  /// Something in the workbook is not as it was.
  void _changed() {
    if (book.working || !book.sheets.any((s) => s['id'] == _id)) return;
    setState(() {
      final now = book.ask('view.rows', {'view': _view, 'from': 0, 'count': 0}) as Map;
      rows = now['count'] as int;
      all = now['all'] as int;
      if (all == 0) _named = false;
      _readMerged();
      _guests = _seeOthers();
      _revision++;
    });
    chosen();
    _sum();
  }

  /// What stands below the columns, by the column.
  List<Json?> below = const [];
  int _asked = 0;

  /// Asks for it: of many rows beside the window, which goes on meanwhile.
  Future<void> _sum() async {
    final n = ++_asked;
    // As the workbook is now: this widget may still have the sheet as it was.
    final now = book.sheets.where((s) => s['id'] == _id).firstOrNull;
    if (now == null) return;
    if (!(now['columns'] as List).any((c) => (c as Json)['below'] != null)) {
      if (below.any((b) => b != null)) setState(() => below = const []);
      return;
    }
    if (book.working) return;
    final request = {'view': _view, 'language': book.language};
    try {
      final got = all > _long ? await book.askBeside('view.below', request) : book.ask('view.below', request);
      // Something was changed since, and it was asked again.
      if (mounted && n == _asked) setState(() => below = (got as List).cast());
    } on CoreError catch (e) {
      // The workbook was closed, or it is told when it is asked again.
      if (mounted && n == _asked) debugPrint('$e');
    }
  }

  List<Below?> get _foot => [
    for (final b in below)
      if (b == null)
        null
      else
        (text: (b['shown'] ?? b['why'] ?? '') as String, wrong: b['why'] != null, left: b['left'] != 0),
  ];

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
      _guests = _seeOthers();
      _revision++;
    });
    chosen();
    _sum();
    grid.focus();
  }

  /// How the selected cell looks, and by which level. Asked when that may have
  /// changed, not when it is painted: the workbook may be closed by then.
  final selected = ValueNotifier<(Json, Json)>((const {}, const {}));

  @override
  void chosen() {
    final at = _grid.currentState?.range;
    if (at == null || book.working) return;
    tellWhere(writes: grid.editing);
    final is_ = book.ask('view.style_of', {'view': _view, 'row': at.top, 'column': at.left}) as Json;
    selected.value = (is_['style'] as Json, is_['from'] as Json);
    final hidden = selected.value.$1['hidden'] == 'true';
    final text = hidden ? '•••' : whole(at.top, at.left) ?? '';
    final computed = at.left < columns.length && columns[at.left]['formula'] != null;
    String? why;
    var formula = computed, own = false, left = false;
    String? made;
    if (at.top < rows && at.left < columns.length) {
      final row = book.ask('view.rows', {'view': _view, 'from': at.top, 'count': 1, 'language': book.language}) as Map;
      why = (row['reasons'] as List).cast<List>().where((r) => r[1] == at.left).firstOrNull?[3] as String?;
      if ((row['own'] as List).cast<List>().where((r) => r[1] == at.left).firstOrNull case final o?) {
        (own, formula) = (true, o[2] != null);
      }
      left = (row['left'] as List).cast<List>().any((r) => r[1] == at.left);
      made = (row['made'] as List).cast<List>().where((r) => r[1] == at.left).firstOrNull?[2] as String?;
    }
    if (hidden || selected.value.$1['formula_hidden'] == 'true') formula = false;
    line.value = (
      text: text,
      marks: formula ? _marks(at.top, at.left, text) : const [],
      why: why,
      offers: [
        if (made != null && !book.readOnly) (words.aiMade(made), _lookedOver),
        if (left) (words.leftSome, () => showLeftOut(context, this, row: at.top, column: at.left)),
        if (!book.readOnly) ?_offer(at.top, at.left, text, own: own, computed: computed, formula: formula),
      ],
    );
  }

  /// The user takes over what an assistant filled in.
  void _lookedOver() {
    book.act('view.looked_over', {'view': _view, 'at': grid.range.area});
    chosen();
  }

  /// The last formula entered: where, what, whether it became the column's,
  /// and when, as nothing may have been done since.
  (int, int, String, bool, int)? _entered;

  /// What else a formula could be for.
  (String, VoidCallback)? _offer(
    int row,
    int column,
    String text, {
    required bool own,
    required bool computed,
    required bool formula,
  }) {
    if (free) return null;
    if (_entered case (final r, final c, final t, final whole, final then) when then == _revision) {
      return (
        whole ? words.onlyCell : words.wholeColumn,
        () {
          book.undo();
          _formula(r, c, t, whole: !whole);
          grid.focus();
        },
      );
    }
    if (own && computed) return (words.columnsFormula, () => empty(CellRange((row, column), (row, column))));
    if (own && formula) return (words.wholeColumn, () => _formula(row, column, text, whole: true));
    return null;
  }

  /// What the line above the grid tells.
  final line = ValueNotifier<({String text, List<Json> marks, String? why, List<(String, VoidCallback)> offers})>((
    text: '',
    marks: const [],
    why: null,
    offers: const [],
  ));

  List<Json> _marks(int row, int column, String text) =>
      ((_help(row, column, text, text.length))['marks'] as List).cast();

  Json _help(int row, int column, String text, int at) => book.ask('formula.help', {
    'view': _view,
    'row': row,
    'column': column,
    'text': text,
    'caret': at,
    'language': book.language,
  }) as Json;

  @override
  Json? help(int row, int column, String text, int at) {
    if (book.working) return null;
    final h = _help(row, column, text, at);
    line.value = (text: text, marks: (h['marks'] as List).cast(), why: null, offers: const []);
    return h;
  }

  @override
  String? written(CellRange at) {
    if (!free) return at.left < columns.length ? columns[at.left]['written'] as String : null;
    if (at.top < 0) return null;
    String cell(int r, int c) => '${lettersOf(c)}${r + 1}';
    final one = cell(at.top, at.left);
    return at.single ? one : '$one:${cell(at.bottom, at.right)}';
  }

  @override
  Future<Json?> library() => askFunction(context, book.language);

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

  /// A border around what is selected.
  Future<void> frame(String? line) async {
    if (!grid.finish()) return;
    await _do('view.frame', {'at': _there(grid.range).area, 'line': line}, 1);
    if (mounted) grid.focus();
  }

  /// Whether some of the cells selected are merged.
  bool get anyMerged => merged.any((m) => m.meets(grid.range));

  /// Makes one cell of those selected, or takes them apart.
  Future<void> merge({required bool apart}) async {
    if (!grid.finish()) return;
    final request = {'view': _view, 'at': grid.range.area, 'apart': apart};
    try {
      book.act('view.merge', request);
    } on CoreError catch (e) {
      if (!mounted) return;
      if (e.code != 'merge_loses') return tell(context, e);
      final go = await choose(context, words.mergeLoses, words.mergeLosesText(e.values['count'] as int), [
        (words.mergeAnyway, true),
      ]);
      if (go == true) await _do('view.merge', {...request, 'over': true}, 1);
    }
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

  /// Where paper is measured in inches.
  bool get letterPaper => const {'US', 'CA', 'MX', 'PH'}.contains(Localizations.localeOf(context).countryCode);

  /// Its number in the core, and its name.
  int get view => _view;
  String get name => book.sheets.firstWhere((s) => s['id'] == _id)['name'] as String;

  /// What the user looks at, for the assistant: no value of it.
  Json get where => {
    'sheet': name,
    if (_grid.currentState?.range case final r? when !free && r.left < columns.length) ...{
      'column': columns[r.left]['name'],
      // Rows are numbered as they are without a filter.
      if (_filters.isEmpty && _sort.isEmpty && r.top < rows) 'row': r.top + 1,
    },
  };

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
    // On a calculation sheet each cell tells whether it is a number.
    final right = (got['right'] as List?)?.cast<List>();
    final wide = columns.length;
    // An empty value it needs is told where the cell is selected: rows that
    // are being filled in are not to be full of words.
    final why = <int, Map<int, String>>{for (final r in got['reasons'] as List) r[0] as int: {}};
    for (final [row as int, column as int, code, text as String] in (got['reasons'] as List).cast<List>()) {
      if (code != 'empty') why[row]![column] = text;
    }
    final own = <int, Set<int>>{};
    // On a calculation sheet every formula is a cell's own.
    for (final [row as int, column as int, _] in free ? const <List>[] : (got['own'] as List).cast<List>()) {
      (own[row] ??= {}).add(column);
    }
    final left = <int, Set<int>>{};
    for (final [row as int, column as int] in (got['left'] as List).cast<List>()) {
      (left[row] ??= {}).add(column);
    }
    final made = <int, Set<int>>{};
    for (final [row as int, column as int, _] in (got['made'] as List).cast<List>()) {
      (made[row] ??= {}).add(column);
    }
    List<String?> cells(int i, List<String?> had) => [for (var c = 0; c < had.length; c++) why[i]?[c] ?? had[c]];
    List<CellLook>? looked(int i) {
      final of = looks[i] == null ? null : [for (final l in looks[i] as List) each[l as int]];
      final wrong = why[i];
      final its = own[i], lacks = left[i], filled = made[i];
      final out = of != null && of.any((l) => l.is_('left_out') && l.set['color'] == null);
      final numbers = right?[i] ?? const [];
      final id = ((got['rows'] as List)[i] as List).first as String;
      final asks = {
        if (book.asking.isNotEmpty)
          for (var c = 0; c < wide; c++)
            if (book.asking.contains((id, columns[c]['id']))) c,
      };
      if ((wrong == null || wrong.isEmpty) &&
          its == null &&
          lacks == null &&
          filled == null &&
          asks.isEmpty &&
          !out &&
          numbers.isEmpty) {
        return of;
      }
      bool dim(int c) => out && of[c].is_('left_out') && of[c].set['color'] == null;
      return [
        for (var c = 0; c < wide; c++)
          if (dim(c) ||
              (wrong?.containsKey(c) ?? false) ||
              (its?.contains(c) ?? false) ||
              (lacks?.contains(c) ?? false) ||
              (filled?.contains(c) ?? false) ||
              asks.contains(c) ||
              numbers.contains(c))
            CellLook({
              ...?of?[c].set,
              // What does not count is paler.
              if (dim(c)) 'color': 'gray',
              if (wrong?.containsKey(c) ?? false) ...const {'color': 'red', 'align': 'left', 'italic': 'true'},
              if (numbers.contains(c)) 'number': 'true',
              if (its?.contains(c) ?? false) 'own': 'true',
              if (lacks?.contains(c) ?? false) 'left': 'true',
              if (filled?.contains(c) ?? false) 'made': 'true',
              if (asks.contains(c)) 'asks': 'true',
            })
          else
            of?[c] ?? CellLook(const {}),
      ];
    }

    return [
      for (final (i, r) in (got['rows'] as List).indexed)
        ((r as List).first as String, cells(i, r.sublist(1).cast<String?>()), looked(i)),
    ];
  }

  @override
  int? find(String row) => book.working ? null : book.ask('view.find', {'view': _view, 'row': row}) as int?;

  @override
  String? whole(int row, int column) {
    if (column >= columns.length || book.working) return null;
    final style = (book.ask('view.style_of', {'view': _view, 'row': row, 'column': column}) as Json)['style'] as Json;
    // What is hidden is not opened by writing over it either.
    if (style['hidden'] == 'true') return null;
    final secret = style['formula_hidden'] == 'true';
    final formula = secret ? null : columns[column]['formula'] as String?;
    if (row >= rows) return formula;
    final got = book.ask('view.rows', {'view': _view, 'from': row, 'count': 1, 'language': book.language}) as Map;
    final value = ((got['rows'] as List).first as List)[column + 1] as String?;
    final own = (got['own'] as List).cast<List>().where((o) => o[1] == column).firstOrNull;
    return own == null || secret ? formula ?? value : own[2] as String? ?? value;
  }

  @override
  Wrong? write(int row, int column, String text) {
    try {
      if (text.length > 1 && text.startsWith('=')) {
        _formula(row, column, text);
        return null;
      }
      // As elsewhere, this is a text that only begins with =.
      if (text.startsWith("'=")) text = text.substring(1);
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
      return (
        text: told(words, e),
        at: e.values['at'] as int?,
        length: e.values['length'] as int? ?? 0,
        instead: e.values['instead'] as String?,
      );
    }
  }

  /// Without [whole] it is the column's if that is empty or computed.
  void _formula(int row, int column, String text, {bool? whole}) {
    final request = {'view': _view, 'row': row, 'column': column, 'text': text, 'how': _how};
    try {
      final is_ = book.act('view.formula', {...request, 'whole': whole}) as bool?;
      _entered = is_ == null ? null : (row, column, text, is_, _revision);
      chosen();
    } on CoreError catch (e) {
      if (e.code != 'column_has_values') rethrow;
      WidgetsBinding.instance.addPostFrameCallback((_) async {
        if (!mounted) return;
        final what = words.formulaOverText(e.values['count'] as int, '${e.values['name']}');
        final go = await choose(context, words.formulaOver, what, [(words.formulaReplace, true)]);
        if (go == true) {
          await _do('view.formula', {...request, 'whole': true, 'over': true}, 1);
        }
        if (mounted) grid.focus();
      });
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
      final request = {'view': _view, 'at': at.area, 'language': book.language, 'cut': cut};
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
    if (free) return;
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

  Future<void> _insert(Json before) => free
      ? _do('book.change', {
          'change': {'what': 'add_column', 'sheet': _id, 'name': '', 'kind': 'free', 'before': before['id']},
        }, 1)
      : askName(
          context,
          title: words.newColumn,
          had: '',
          take: (name) =>
              book.change({'what': 'add_column', 'sheet': _id, 'name': name, 'kind': 'text', 'before': before['id']}),
        );

  /// What is to stand below a column.
  @override
  Future<void> menuBelow(Offset where, int column) async {
    if (free || book.readOnly || book.working || column >= columns.length || !grid.finish()) return;
    final c = columns[column], id = c['id'] as String;
    final now = c['below'] as Json?;
    final every = now?['every'] == true;
    void set(Map<String, Object?> what, {bool? of}) => _do('book.change', {
      'change': {'what': 'set_below', 'column': id, 'every': of ?? every, 'language': book.language, ...what},
    }, 1);
    (String, _Act) by(String label, String function) => (label, () => set({'by': function}));
    final kind = c['kind'];
    final ordered = kind == 'number' || kind == 'date' || kind == 'moment';
    final left = (below.elementAtOrNull(column)?['left'] as int?) ?? 0;
    final what = await popup<_Act>(context, where, [
      if (left > 0) ...[(words.leftOut(left), () => showLeftOut(context, this, column: column)), null],
      if (kind == 'number') ...[by(words.belowSum, 'sum'), by(words.belowAverage, 'average')],
      if (ordered) ...[by(words.belowMin, 'min'), by(words.belowMax, 'max')],
      if (kind == 'number') by(words.belowMedian, 'median'),
      by(words.belowCount, 'count_all'),
      (
        words.belowOwn,
        () => askName(
          context,
          title: words.belowOwnTitle,
          had: now?['text'] as String? ?? '=',
          take: (text) =>
              book.change({'what': 'set_below', 'column': id, 'text': text, 'every': every, 'language': book.language}),
        ),
      ),
      if (now != null) ...[
        null,
        ('${every ? '' : '✓ '}${words.belowSeen}', () => set({'text': now['text']}, of: false)),
        ('${every ? '✓ ' : ''}${words.belowEvery}', () => set({'text': now['text']}, of: true)),
        null,
        (words.belowNone, () => set({})),
      ],
    ]);
    await what?.call();
    if (mounted) grid.focus();
  }

  bool _withheld(int column) =>
      ((book.ask('view.style_of', {'view': _view, 'row': 0, 'column': column}) as Json)['style']
          as Json)['not_for_ai'] ==
      'true';

  (String, _Act) _keepFrom(int at) => (
    '${_withheld(at) ? '✓ ' : ''}${words.aiKeepFrom}',
    () => _do('view.style', {
      'at': {'top': 0, 'left': at, 'bottom': 1, 'right': at + 1},
      'level': 'columns',
      'set': {'not_for_ai': _withheld(at) ? null : 'true'},
    }, rows),
  );

  /// What can be done to a column, by the menu in its head.
  List<(String, _Act)?> _ofColumn(int at, bool can, Offset where) {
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
    if (free) {
      return [
        if (can) ...[
          (words.insertColumn, () => _insert(c)),
          if (columns.length > 1)
            (
              words.deleteColumn,
              () => _do('book.change', {
                'change': {'what': 'delete_column', 'column': id},
              }, 1),
            ),
          if (Assistants.there) _keepFrom(at),
        ],
      ];
    }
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
        if (c['formula'] == null) ...[
          (words.kind, () => _kind(c)),
          (words.rules, () => askRules(context, book, c)),
          if (from(c) != null) (words.bringOver, () => _bringOver(c)),
        ] else
          (
            words.keepValues,
            () => _do('book.change', {
              'change': {'what': 'set_formula', 'column': id, 'language': book.language},
            }, rows),
          ),
        (words.belowColumn, () => menuBelow(where, at)),
        if (Assistants.there) _keepFrom(at),
        null,
        (words.insertColumn, () => _insert(c)),
        if (at > 0) (words.moveLeft, () => move(at - 1)),
        if (at < columns.length - 1) (words.moveRight, () => move(at + 2)),
        // Here it would be taken for leaving it out.
        if (now['slice'] == null)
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
        if (r.left < columns.length)
          ..._ofColumn(r.left, can, at)
        else if (can && !free)
          (words.newColumn, () => rename(r.left)),
        if (_every.where((c) => _hidden.contains(c['id'])).length case final n when n > 0)
          (words.showHidden(n), () => setLook({...look, 'hidden': <String>[]})),
        if (_frozen != r.left + 1) (words.freezeTo, () => setLook({...look, 'frozen': r.left + 1})),
        if (_frozen > 0) (words.unfreeze, () => setLook({...look, 'frozen': 0})),
      ] else ...[
        if (can) (words.cut, () => copy(r, cut: true)),
        (words.copy, () => copy(r, cut: false)),
        if (can) (words.paste, () => grid.paste()),
        if (can) (words.empty, () => empty(r)),
        if (can && free && !r.single && !merged.contains(r)) (words.mergeCells, () => merge(apart: false)),
        if (can && merged.any((m) => m.meets(r))) (words.unmergeCells, () => merge(apart: true)),
        if (can && there) ...[
          (words.insertAbove(count), () => _do('view.insert_rows', {'at': r.top, 'count': count}, count)),
          (words.insertBelow(count), () => _do('view.insert_rows', {'at': r.top + count, 'count': count}, count)),
          if (count == 1 && !free) (words.useAsNames, () => _names(r.top)),
          (words.deleteRows(count), () => _do('view.delete_rows', {'from': r.top, 'to': r.top + count}, count)),
          if (r.single && book.sharedAs != null && r.left < columns.length)
            (
              words.changesCell,
              () => showChanges(
                context,
                book,
                of: {'sheet': widget.sheet['id'], 'view': _view, 'at': r.top, 'column': columns[r.left]['id']},
                cell: columns[r.left]['name'] as String,
                go: (_, _, _) {},
              ),
            ),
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
      ValueListenableBuilder(
        valueListenable: line,
        // It belongs to what is being typed: a click here does not end that.
        builder: (context, l, _) => TextFieldTapRegion(
          child: FormulaLine(
            text: l.text,
            marks: l.marks,
            why: l.why,
            offers: l.offers,
            edit: book.readOnly ? null : () => grid.editing ? null : grid.edit(),
            library: book.readOnly ? null : () => grid.library(),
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
    rowHeight: rowHeight,
    below: _foot,
    guests: _guests,
    came: book.came,
    whose: (row, c) => c < columns.length ? _trail[(row, columns[c]['id'])]?.$1 : null,
  );
}
