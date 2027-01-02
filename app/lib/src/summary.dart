// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A sheet that is a summary of another: what it groups by and shows is
/// clicked together, its numbers and its chart follow the rows.
library;

import 'dart:io';
import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'chart.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';
import 'paper.dart';
import 'print.dart';
import 'states.dart' show momentOf;

/// Lines that are shown; of more it is told.
const _mostLines = 5000;

/// Places a chart has room for.
const _mostBars = 30, _mostColumns = 60;

String partName(Words words, String? part) => switch (part) {
  'year' => words.partYear,
  'quarter' => words.partQuarter,
  'month' => words.partMonth,
  'week' => words.partWeek,
  _ => words.partDay,
};

String _by(Words words, String by) => switch (by) {
  'sum' => words.belowSum,
  'average' => words.belowAverage,
  'min' => words.belowMin,
  'max' => words.belowMax,
  'median' => words.belowMedian,
  _ => words.belowCount,
};

const _icons = {
  'bars': Icons.align_horizontal_left,
  'columns': Icons.bar_chart,
  'lines': Icons.show_chart,
  'shares': Icons.donut_small_outlined,
};

class SummaryView extends StatefulWidget {
  const SummaryView({super.key, required this.book, required this.sheet, required this.seen, required this.rowsOf});
  final Book book;
  final Json sheet;

  /// Whether it is in front.
  final bool seen;

  /// Goes to a sheet, with only the rows seen that these let through.
  final void Function(String sheet, List<Json> filters) rowsOf;

  @override
  State<SummaryView> createState() => SummaryViewState();
}

class SummaryViewState extends State<SummaryView> {
  Book get book => widget.book;
  Words get words => Words.of(context);
  String get _id => widget.sheet['id'] as String;
  Json get now => book.sheets.firstWhere((s) => s['id'] == _id, orElse: () => widget.sheet);
  String get name => now['name'] as String;
  Json get shape => now['summary'] as Json;
  Json get _ask => shape['ask'] as Json;
  List<Json> get _rows => (_ask['rows'] as List).cast();
  Json? get _across => _ask['across'] as Json?;
  List<Object> get _values => (_ask['values'] as List).cast();
  Json? get _chart => shape['chart'] as Json?;

  /// The sheet it is made of; null: that was deleted.
  Json? get _of => book.sheets.where((s) => s['id'] == shape['of']).firstOrNull;
  List<Json> get _columns => (_of?['columns'] as List? ?? const []).cast();
  Json? _column(Object? id) => _columns.where((c) => c['id'] == id).firstOrNull;

  Json? _told;
  CoreError? _wrong;
  bool _old = true;
  int _asked = 0;
  final _along = ScrollController(), _down = ScrollController();

  @override
  void initState() {
    super.initState();
    book.addListener(_changed);
    WidgetsBinding.instance.addPostFrameCallback((_) => _fresh());
  }

  @override
  void didUpdateWidget(SummaryView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.seen && !oldWidget.seen) WidgetsBinding.instance.addPostFrameCallback((_) => _fresh());
  }

  @override
  void dispose() {
    book.removeListener(_changed);
    _along.dispose();
    _down.dispose();
    super.dispose();
  }

  void _changed() {
    _old = true;
    _fresh();
  }

  /// Computes it again, beside the window, if it is looked at.
  Future<void> _fresh() async {
    if (!mounted || !_old || !widget.seen || book.working) return;
    if (!book.sheets.any((s) => s['id'] == _id && s['summary'] != null)) return;
    _old = false;
    final n = ++_asked;
    Json? told;
    CoreError? wrong;
    try {
      told =
          await book.askBeside('summary.read', {'sheet': _id, 'language': book.language, 'limit': _mostLines}) as Json;
    } on CoreError catch (e) {
      wrong = e;
    }
    if (!mounted || n != _asked) return;
    setState(() {
      _told = told;
      _wrong = wrong;
    });
  }

  void _set(Json to) {
    try {
      book.change({'what': 'set_summary', 'sheet': _id, 'shape': to});
    } on CoreError catch (e) {
      tell(context, e);
    }
  }

  void _ask_(Json to) => _set({...shape, 'ask': to});

  // ------------------------------------------------------------- the clicking

  Widget _chip(String label, List<Widget> menu, {IconData? icon, VoidCallback? remove}) => MenuAnchor(
    menuChildren: [
      ...menu,
      if (remove != null) ...[
        if (menu.isNotEmpty) const Divider(height: 8),
        MenuItemButton(onPressed: remove, child: Text(words.sumRemove)),
      ],
    ],
    builder: (context, c, _) => ActionChip(
      visualDensity: .compact,
      avatar: icon == null ? null : Icon(icon, size: 16),
      label: Text(label),
      onPressed: book.readOnly ? null : () => c.isOpen ? c.close() : c.open(),
    ),
  );

  /// The columns to group by, dates by their parts.
  List<Widget> _groups(void Function(Json) pick) => [
    for (final c in _columns)
      if (c['kind'] == 'date' || c['kind'] == 'moment')
        SubmenuButton(
          menuChildren: [
            for (final p in ['year', 'quarter', 'month', 'week', if (c['kind'] == 'moment') 'day' else null])
              MenuItemButton(onPressed: () => pick({'column': c['id'], 'by': ?p}), child: Text(partName(words, p))),
          ],
          child: Text(c['name'] as String),
        )
      else
        MenuItemButton(onPressed: () => pick({'column': c['id']}), child: Text(c['name'] as String)),
  ];

  String _groupName(Json g) {
    final c = _column(g['column']);
    if (c == null) return '?';
    final dated = c['kind'] == 'date' || c['kind'] == 'moment';
    return dated ? '${c['name']}: ${partName(words, g['by'] as String?)}' : c['name'] as String;
  }

  List<Widget> _measures(void Function(Object) pick) => [
    MenuItemButton(onPressed: () => pick('rows'), child: Text(words.sumRows)),
    for (final c in _columns)
      SubmenuButton(
        menuChildren: [
          for (final by in [
            if (c['kind'] == 'number') ...['sum', 'average'],
            if (ordered(c['kind'] as String)) ...['min', 'max'],
            if (c['kind'] == 'number') 'median',
            'count_all',
          ])
            MenuItemButton(
              onPressed: () => pick({
                'of': {'by': by, 'column': c['id']},
              }),
              child: Text(_by(words, by)),
            ),
        ],
        child: Text(c['name'] as String),
      ),
  ];

  String _measureName(Object m) {
    if (m == 'rows') return words.sumRows;
    if (m case {'of': {'by': final String by, 'column': final String column}}) {
      return '${_by(words, by)}: ${_column(column)?['name'] ?? '?'}';
    }
    return words.sumFormula;
  }

  /// Whether parts of it add up to the whole.
  static bool _adds(Object m) =>
      m == 'rows' || m is Map && const {'sum', 'count_all'}.contains((m['of'] as Map?)?['by']);

  Widget _bar() {
    final colors = ColorScheme.of(context);
    final quiet = TextStyle(color: colors.onSurfaceVariant);
    final of = _of, chart = _chart;
    List<Object> without(List<Object> all, int i) => [...all]..removeAt(i);
    List<Object> with_(List<Object> all, int i, Object to) => [...all]..[i] = to;
    void values(List<Object> all, {int? gone}) {
      // The chart and the order keep the value they were by, or have the first.
      int moved(int at) => gone == null || at < gone
          ? at
          : at == gone
          ? 0
          : at - 1;
      final order = _ask['order'] as Json?;
      _set({
        ...shape,
        'ask': {
          ..._ask,
          'values': all,
          if (order != null) 'order': order['value'] == gone ? null : {...order, 'value': moved(order['value'] as int)},
        },
        if (chart != null) 'chart': {...chart, 'value': moved(chart['value'] as int)},
      });
    }

    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 8, 12, 8),
      child: Wrap(
        spacing: 8,
        runSpacing: 6,
        crossAxisAlignment: .center,
        children: [
          if (of != null)
            TextButton.icon(
              onPressed: () => widget.rowsOf(of['id'] as String, const []),
              icon: const Icon(Icons.table_rows_outlined, size: 16),
              label: Text(words.sumOf(of['name'] as String)),
            ),
          Text(words.sumBy, style: quiet),
          for (final (i, g) in _rows.indexed)
            _chip(
              _groupName(g),
              _groups((to) => _ask_({..._ask, 'rows': with_(_rows, i, to)})),
              remove: () => _ask_({..._ask, 'rows': without(_rows, i)}),
            ),
          if (_rows.length < 4 && !book.readOnly)
            _chip(
              words.sumAdd,
              _groups(
                (to) => _ask_({
                  ..._ask,
                  'rows': [..._rows, to],
                }),
              ),
              icon: Icons.add,
            ),
          Text(words.sumAcross, style: quiet),
          _chip(
            _across == null ? words.sumNone : _groupName(_across!),
            _groups((to) => _ask_({..._ask, 'across': to})),
            remove: _across == null ? null : () => _ask_({..._ask, 'across': null}),
          ),
          Text(words.sumShow, style: quiet),
          for (final (i, m) in _values.indexed)
            _chip(
              _measureName(m),
              _measures((to) => values(with_(_values, i, to))),
              remove: _values.length == 1 ? null : () => values(without(_values, i), gone: i),
            ),
          if (!book.readOnly) _chip(words.sumAdd, _measures((to) => values([..._values, to])), icon: Icons.add),
          if ((_ask['filters'] as List? ?? const []).isNotEmpty)
            InputChip(
              visualDensity: .compact,
              avatar: const Icon(Icons.filter_alt_outlined, size: 16),
              label: Text(words.sumFiltered),
              tooltip: words.sumFilteredTip,
              onDeleted: book.readOnly ? null : () => _ask_({..._ask, 'filters': <Json>[]}),
              deleteButtonTooltipMessage: words.showAllRows,
            ),
          Text(words.sumChart, style: quiet),
          for (final kind in _icons.keys)
            IconButton(
              visualDensity: .compact,
              isSelected: chart?['kind'] == kind,
              style: chart?['kind'] == kind ? IconButton.styleFrom(backgroundColor: colors.secondaryContainer) : null,
              tooltip: switch (kind) {
                'bars' => words.chartBars,
                'columns' => words.chartColumns,
                'lines' => words.chartLines,
                _ => words.chartShares,
              },
              icon: Icon(_icons[kind], size: 18),
              onPressed: book.readOnly
                  ? null
                  // Clicked again it goes.
                  : () => _set({
                      ...shape,
                      'chart': chart?['kind'] == kind ? null : {'kind': kind, 'value': chart?['value'] ?? 0},
                    }),
            ),
          if (chart != null && _values.length > 1)
            _chip(_measureName(_values[chart['value'] as int]), [
              for (final (i, m) in _values.indexed)
                MenuItemButton(
                  onPressed: () => _set({
                    ...shape,
                    'chart': {...chart, 'value': i},
                  }),
                  child: Text(_measureName(m)),
                ),
            ]),
          if (chart != null)
            IconButton(
              visualDensity: .compact,
              tooltip: words.chartSave,
              icon: const Icon(Icons.image_outlined, size: 18),
              onPressed: _picture,
            ),
        ],
      ),
    );
  }

  // --------------------------------------------------------------- the chart

  String _key(Json k) => k['shown'] as String? ?? words.emptyCells;
  List<Json> _keys(Json line) => (line['keys'] as List).cast();
  String _label(Json line) => _keys(line).map(_key).join(' · ');

  /// The cell of a line, across (after the last of these: all), and value.
  static Json? _cell(List<dynamic> cells, int across, int value) => (cells[across] as List)[value] as Json?;
  static double? _number(Json? cell) => double.tryParse('${cell?['value']}');

  /// What is drawn, the lines it is of, and what is told of the rest.
  (ChartSpec, List<int?>, String?)? _drawn() {
    final told = _told, chart = _chart;
    if (told == null || chart == null) return null;
    final value = chart['value'] as int;
    final all = (told['lines'] as List).cast<Json>(), across = (told['across'] as List).cast<Json>();
    if (all.isEmpty || value >= _values.length || (told['values'] as List)[value]['kind'] != 'number') return null;
    var kind = ChartKind.values.byName(chart['kind'] as String);
    final adds = _adds(_values[value]);
    double? of(int i, int a) => _number(_cell(all[i]['cells'] as List, a, value));
    String? shown(int i, int a) => _cell(all[i]['cells'] as List, a, value)?['shown'] as String?;
    var lines = [for (var i = 0; i < all.length; i++) i];
    // Averages are no parts of a whole, and neither is less than nothing.
    if (kind == ChartKind.shares && (!adds || lines.any((i) => (of(i, across.length) ?? 0) < 0))) kind = ChartKind.bars;
    List<double>? at;
    if (kind == ChartKind.lines && _rows.length == 1) {
      final days = [for (final l in all) DateTime.tryParse('${_keys(l).single['key']}')];
      final column = _column(_rows.single['column']);
      if (const {'date', 'moment'}.contains(column?['kind'])) {
        // Those without a day have no place in time.
        lines = [
          for (final i in lines)
            if (days[i] != null) i,
        ]..sort((a, b) => days[a]!.compareTo(days[b]!));
        at = [for (final i in lines) days[i]!.millisecondsSinceEpoch.toDouble()];
      }
    }
    if (lines.isEmpty) return null;
    final most = switch (kind) {
      ChartKind.lines => _mostLines,
      ChartKind.columns => _mostColumns,
      _ => _mostBars,
    };
    final notes = <String>[if (lines.length < all.length) words.chartUndated(all.length - lines.length)];
    // The parts of a whole are all of it: those without room are one together.
    final rest = kind == ChartKind.shares && lines.length > most ? lines.sublist(most - 1) : const <int>[];
    if (rest.isNotEmpty) {
      lines = lines.sublist(0, most - 1);
      notes.add(words.chartRest(rest.length));
    } else if (lines.length > most) {
      notes.add(words.chartFirst(most, lines.length));
      lines = lines.sublist(0, most);
    }
    var series = [for (var a = 0; a < math.max(1, across.length); a++) a];
    var others = const <int>[];
    if (series.length > mostSeries) {
      // One hue more could not be told from the others.
      others = adds ? series.sublist(mostSeries - 1) : const [];
      if (!adds) notes.add(words.chartSeries(mostSeries, series.length));
      series = series.sublist(0, adds ? mostSeries - 1 : mostSeries);
    }
    double? sum(Iterable<double?> v) => v.nonNulls.isEmpty ? null : v.nonNulls.reduce((a, b) => a + b);
    ChartSeries one(String name, List<int> of_) {
      final alone = of_.length == 1;
      final values = [
        for (final i in lines) alone ? of(i, of_.single) : sum(of_.map((a) => of(i, a))),
        if (rest.isNotEmpty)
          sum([
            for (final i in rest)
              for (final a in of_) of(i, a),
          ]),
      ];
      return ChartSeries(name, values, [
        for (final (n, v) in values.indexed)
          alone && n < lines.length
              ? shown(lines[n], of_.single)
              : v == null
              ? null
              : figure(v, book.language),
      ]);
    }

    return (
      ChartSpec(
        kind: kind,
        language: book.language,
        title: [_measureName(_values[value]), if (_rows.isNotEmpty) _rows.map(_groupName).join(' · ')].join(' – '),
        labels: [for (final i in lines) _label(all[i]), if (rest.isNotEmpty) words.chartOthers],
        at: at,
        series: [
          for (final a in series) one(across.isEmpty ? _measureName(_values[value]) : _key(across[a]), [a]),
          if (others.isNotEmpty) one(words.chartOthers, others),
        ],
      ),
      [...lines, if (rest.isNotEmpty) null],
      notes.isEmpty ? null : notes.join(' '),
    );
  }

  static const _onPaper = Size(900, 420);

  Future<void> _picture() async {
    final drawn = _drawn();
    if (drawn == null) return;
    final path = await Files.of.toSave(name.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' '), 'png');
    if (path == null) return;
    try {
      await writeWhole(path, await chartPng(drawn.$1, _onPaper));
      await Files.of.given(path);
    } on FileSystemException catch (e) {
      if (mounted) await tell(context, CoreError(e.osError?.message ?? e.message, 'io'));
    }
  }

  // --------------------------------------------------------------- the table

  /// Of the columns after the keys: across (null: all) and value.
  List<(int?, int)> get _cells {
    final across = (_told!['across'] as List).length;
    return [
      for (var a = 0; a <= across; a++)
        for (var v = 0; v < (_told!['values'] as List).length; v++) (a < across ? a : null, v),
    ];
  }

  String _head((int?, int) c) {
    final across = (_told!['across'] as List).cast<Json>();
    final of = c.$1 == null ? (across.isEmpty ? null : words.sumTotal) : _key(across[c.$1!]);
    final value = _measureName(_values[c.$2]);
    return of == null
        ? value
        : _values.length > 1
        ? '$of · $value'
        : of;
  }

  void _toRows(List<Json> keys, int? across) {
    final of = _of;
    if (of == null) return;
    final by = (_told!['across'] as List).cast<Json>();
    widget.rowsOf(of['id'] as String, [
      ...(_ask['filters'] as List? ?? const []).cast(),
      for (final k in keys) k['filter'] as Json,
      if (across != null) by[across]['filter'] as Json,
    ]);
  }

  void _order(int value) {
    final had = _ask['order'] as Json?;
    // The greatest first, the least first, then by the groups again.
    final to = had?['value'] != value
        ? {'value': value, 'down': true}
        : had!['down'] == true
        ? {'value': value, 'down': false}
        : null;
    _ask_({..._ask, 'order': to});
  }

  Widget _table() {
    final told = _told!, colors = ColorScheme.of(context);
    final lines = (told['lines'] as List).cast<Json>(), cells = _cells;
    final count = (told['across'] as List).length, order = _ask['order'] as Json?;
    const wide = 180.0, narrow = 140.0, high = 28.0;
    final deep = math.max(1, _rows.length);
    final width = deep * wide + cells.length * narrow;
    final line = BorderSide(color: colors.outlineVariant, width: 0.5);
    Widget box(double w, Widget child, {bool right = true, bool head = false, VoidCallback? tap}) {
      final inside = Container(
        width: w,
        height: high,
        padding: const EdgeInsets.symmetric(horizontal: 8),
        alignment: right ? .centerRight : .centerLeft,
        decoration: BoxDecoration(
          color: head ? colors.surfaceContainer : null,
          border: Border(right: line, bottom: line),
        ),
        child: child,
      );
      return tap == null ? inside : InkWell(onTap: tap, child: inside);
    }

    Text text(String s, {bool strong = false}) => Text(
      s,
      maxLines: 1,
      overflow: .ellipsis,
      style: TextStyle(fontSize: 13, fontWeight: strong ? .w600 : null),
    );
    Widget cell(List<dynamic> of, List<Json> keys, (int?, int) c, {bool strong = false}) {
      final v = _cell(of, c.$1 ?? count, c.$2);
      final shown = v?['shown'] as String?, why = v?['why'] as String?;
      final to = shown == null && why == null ? null : () => _toRows(keys, c.$1);
      if (why != null) {
        return box(
          narrow,
          Tooltip(
            message: why,
            child: Icon(Icons.error_outline, size: 16, color: colors.error),
          ),
          tap: to,
        );
      }
      return box(narrow, text(shown ?? '', strong: strong || c.$1 == null && count > 0), tap: to);
    }

    final head = Row(
      children: [
        for (final g in _rows) box(wide, text(_groupName(g), strong: true), right: false, head: true),
        if (_rows.isEmpty) box(wide, const SizedBox(), head: true),
        for (final c in cells)
          box(
            narrow,
            Row(
              mainAxisAlignment: .end,
              children: [
                if (c.$1 == null && order?['value'] == c.$2)
                  Icon(order!['down'] == true ? Icons.arrow_downward : Icons.arrow_upward, size: 13),
                Flexible(
                  child: Tooltip(message: _head(c), child: text(_head(c), strong: true)),
                ),
              ],
            ),
            head: true,
            // Only by the number of all of a line there is an order.
            tap: c.$1 != null || book.readOnly || _rows.isEmpty ? null : () => _order(c.$2),
          ),
      ],
    );
    final total = Row(
      children: [
        box(deep * wide, text(words.sumTotal, strong: true), right: false, head: true),
        for (final c in cells) cell(told['total'] as List, const [], c, strong: true),
      ],
    );
    return LayoutBuilder(
      builder: (context, room) => Scrollbar(
        controller: _along,
        child: SingleChildScrollView(
          controller: _along,
          scrollDirection: .horizontal,
          child: SizedBox(
            width: math.max(width, room.maxWidth),
            child: Column(
              crossAxisAlignment: .start,
              children: [
                head,
                Flexible(
                  child: ListView.builder(
                    controller: _down,
                    shrinkWrap: lines.length < 200,
                    itemExtent: high,
                    itemCount: lines.length,
                    itemBuilder: (context, i) {
                      final keys = _keys(lines[i]), before = i == 0 ? null : _keys(lines[i - 1]);
                      // A group's name once, where its lines begin.
                      bool again(int k) =>
                          before != null &&
                          [for (var j = 0; j <= k; j++) keys[j]['key'] == before[j]['key']].every((s) => s);
                      return Row(
                        children: [
                          for (final (k, key) in keys.indexed)
                            box(wide, text(k < keys.length - 1 && again(k) ? '' : _key(key)), right: false),
                          if (keys.isEmpty) box(wide, const SizedBox()),
                          for (final c in cells) cell(lines[i]['cells'] as List, keys, c),
                        ],
                      );
                    },
                  ),
                ),
                if (_rows.isNotEmpty) total,
              ],
            ),
          ),
        ),
      ),
    );
  }

  /// As it goes onto paper: the chart, and the table under it.
  SheetPaper paper(PaperPlan plan, String workbook) {
    final told = _told ?? (throw CoreError('$_wrong', _wrong?.code ?? 'other', _wrong?.values ?? const {}));
    final lines = (told['lines'] as List).cast<Json>(), cells = _cells, drawn = _drawn();
    final count = (told['across'] as List).length;
    String? value(List<dynamic> of, (int?, int) c) {
      final v = _cell(of, c.$1 ?? count, c.$2);
      return v?['shown'] as String? ?? v?['why'] as String?;
    }

    final keys = math.max(1, _rows.length), more = (told['count'] as int) > lines.length;
    return SheetPaper(
      title: plan.title,
      under: [
        workbook,
        name,
        momentOf(context, DateTime.now().millisecondsSinceEpoch),
        if (more) words.paperMore(lines.length),
      ].join(' · '),
      page: words.paperPage('{page}', '{all}'),
      columns: [
        for (final g in _rows) PaperColumn(_groupName(g), 180),
        if (_rows.isEmpty) const PaperColumn('', 180),
        for (final c in cells) PaperColumn(_head(c), 140, right: true),
      ],
      rows: [
        for (final l in lines)
          (
            [
              for (final k in _keys(l)) _key(k),
              if (_rows.isEmpty) '',
              for (final c in cells) value(l['cells'] as List, c),
            ],
            null,
          ),
      ],
      foot: _rows.isEmpty
          ? const []
          : [
              words.sumTotal,
              for (var i = 1; i < keys; i++) null,
              for (final c in cells) value(told['total'] as List, c),
            ],
      frozen: keys,
      letter: plan.letter,
      lying: plan.lying,
      fit: plan.fit,
      chart: drawn == null ? null : (chartStrokes(drawn.$1, _onPaper), _onPaper),
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = ColorScheme.of(context);
    if (now['summary'] == null) return const SizedBox();
    final told = _told, wrong = _wrong, drawn = wrong == null ? _drawn() : null;
    final quiet = TextStyle(fontSize: 12, color: colors.onSurfaceVariant);
    return Column(
      crossAxisAlignment: .stretch,
      children: [
        Material(color: colors.surfaceContainerLow, child: _bar()),
        const Divider(height: 1),
        Expanded(
          child: wrong != null
              ? Center(
                  child: Padding(
                    padding: const EdgeInsets.all(24),
                    child: Text(_of == null ? words.sumGone : toldBy(words, wrong.code, wrong.values, wrong.message)),
                  ),
                )
              : told == null
              ? const Center(child: CircularProgressIndicator())
              : LayoutBuilder(
                  builder: (context, room) => Column(
                    crossAxisAlignment: .stretch,
                    children: [
                      if (drawn != null) ...[
                        SizedBox(
                          height: math.min(room.maxHeight * 0.5, 380),
                          child: Chart(
                            drawn.$1,
                            onTap: (i) {
                              final line = drawn.$2[i];
                              if (line != null) _toRows(_keys((told['lines'] as List)[line] as Json), null);
                            },
                          ),
                        ),
                        if (drawn.$3 case final note?)
                          Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
                            child: Text(note, style: quiet),
                          ),
                        const Divider(height: 1),
                      ] else if (_chart != null)
                        Padding(
                          padding: const EdgeInsets.all(12),
                          child: Text(words.chartNothing, style: quiet),
                        ),
                      Expanded(child: _table()),
                      if ((told['count'] as int) > (told['lines'] as List).length)
                        Padding(
                          padding: const EdgeInsets.all(8),
                          child: Text(
                            words.sumMore((told['lines'] as List).length, told['count'] as int),
                            style: quiet,
                          ),
                        ),
                    ],
                  ),
                ),
        ),
      ],
    );
  }
}
