// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A grid that paints what is visible and holds little more, however many
/// rows there are.
///
/// Begun as a copy of nucleus workbench's `app/lib/grid.dart` (0.7.0, the
/// same holder), and changed for sheets that are written into.
library;

import 'dart:async';
import 'dart:collection';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'formula.dart';
import 'looks.dart';

/// Cells from one corner to the other, both in it.
@immutable
class CellRange {
  CellRange((int, int) a, (int, int) b)
    : top = math.min(a.$1, b.$1),
      bottom = math.max(a.$1, b.$1),
      left = math.min(a.$2, b.$2),
      right = math.max(a.$2, b.$2);

  final int top, bottom, left, right;
  bool get single => top == bottom && left == right;
  int get cells => (bottom - top + 1) * (right - left + 1);
  bool meets(CellRange o) => top <= o.bottom && o.top <= bottom && left <= o.right && o.left <= right;
  bool covers(CellRange o) => top <= o.top && o.bottom <= bottom && left <= o.left && o.right <= right;
  bool has(int row, int column) => row >= top && row <= bottom && column >= left && column <= right;

  /// As the core takes it: the ends not in it.
  Map<String, int> get area => {'top': top, 'left': left, 'bottom': bottom + 1, 'right': right + 1};

  @override
  bool operator ==(Object other) =>
      other is CellRange && (top, bottom, left, right) == (other.top, other.bottom, other.left, other.right);
  @override
  int get hashCode => Object.hash(top, bottom, left, right);
}

/// A column as the grid needs it.
@immutable
class GridColumn {
  const GridColumn(
    this.id,
    this.name, {
    this.right = false,
    this.choices = const [],
    this.search,
    this.down,
    this.filtered = false,
    this.computed = false,
    this.free = false,
  });

  /// Null: there is none here yet, and writing into it makes one.
  final String? id;
  final String name;

  /// Its values stand on the right.
  final bool right;

  /// What can be chosen while a cell is changed.
  final List<String> choices;

  /// What can be chosen that has this in it, where it is too much to hold.
  final List<String> Function(String typed)? search;

  /// The rows are in its order, the greatest first or last; null: not in its.
  final bool? down;

  /// Not all rows are seen, by its values.
  final bool filtered;

  /// By a formula.
  final bool computed;

  /// Of a calculation sheet: named by a letter.
  final bool free;

  bool same(GridColumn o) =>
      (id, name, right, down, filtered, computed) == (o.id, o.name, o.right, o.down, o.filtered, o.computed) &&
      (search == null) == (o.search == null) &&
      listEquals(choices, o.choices);
}

/// Why what was typed cannot be taken: in words, where in it, and what could
/// stand there instead.
typedef Wrong = ({String text, int? at, int length, String? instead});

/// What stands below a column: a value, or [wrong] why there is none.
/// [left]: something is left out of it.
typedef Below = ({String text, bool wrong, bool left});

/// Rows read: each its id, its cells, null where empty, and how they look if
/// any of them has a look.
typedef Rows = List<(String, List<String?>, List<CellLook>?)>;

/// What the grid asks of the sheet it is over.
abstract class GridSource {
  /// The rows there are; below them empty ones are shown.
  int get rows;

  /// Those there are of [count] from [first]; null: not now.
  Rows? read(int first, int count);

  /// Where a row is now; null: it is gone.
  int? find(String row);

  /// A cell's whole value as it is typed, however long.
  String? whole(int row, int column);

  /// Writes a cell; what is wrong with it, or null.
  Wrong? write(int row, int column, String text);

  /// Help for a formula that is being written, with the caret [at] a letter.
  Json? help(int row, int column, String text, int at);

  /// How a formula names the column of these cells, or the cells, on a
  /// calculation sheet; null: it cannot. The row is -1 for a column's head.
  String? written(CellRange at);

  /// Cells that are one; the upper left has their value.
  List<CellRange> get merged;

  /// Lets the user look for a function; null: none was taken.
  Future<Json?> library();

  void empty(CellRange at);
  void copy(CellRange at, {required bool cut});

  /// Pastes; where it went.
  Future<CellRange?> paste(CellRange at);

  /// Fills [to] from [from] in it.
  Future<bool> fill(CellRange from, CellRange to);
  void undo();
  void redo();

  /// The menu of cells, of rows or of a column is wanted there.
  void menu(Offset at, CellRange range, GridPart part);
  void rename(int column);

  /// What stands below a column was clicked.
  void menuBelow(Offset at, int column);

  /// The user has made a column wider or narrower.
  void widened();

  /// Bold and the like, on or off.
  void toggle(String property);

  /// Something else is selected.
  void chosen();

  /// A cell is being written into, or not any more.
  void writing(bool on);
}

/// Somebody else at a cell of the sheet.
/// Their name is there only at first, as it covers what is above.
typedef Guest = ({int row, int column, int color, String? name, bool edits});

/// What is selected: cells, or all of some rows, columns or the sheet.
enum GridPart { cells, rows, column, all }

/// Empty rows below the last.
const blankRows = 100;

class DataGrid extends StatefulWidget {
  const DataGrid({
    super.key,
    required this.columns,
    required this.source,
    required this.revision,
    this.frozen = 0,
    this.readOnly = false,
    this.widths,
    this.rowHeight = 26,
    this.autofocus = true,
    this.below = const [],
    this.guests = const [],
    this.came = 0,
    this.whose,
  });

  /// Those not there yet too, at the end.
  final List<GridColumn> columns;
  final GridSource source;

  /// Another number: something is not as it was.
  final int revision;

  /// So many columns stay in view.
  final int frozen;
  final bool readOnly;

  /// Kept from one time to the next, by the column's id.
  final Map<String, double>? widths;
  final double rowHeight;

  /// By column; if there is none at all, there is no such line.
  final List<Below?> below;
  final bool autofocus;
  final List<Guest> guests;

  /// Another number: something came from others. What is not as it was flashes.
  final int came;

  /// The colour of who was at a cell just now, by its row's id.
  final int? Function(String row, int column)? whose;

  @override
  State<DataGrid> createState() => DataGridState();
}

class DataGridState extends State<DataGrid> {
  final _vertical = ScrollController();
  final _horizontal = ScrollController();
  final _focus = FocusNode();
  late final Map<String, double> _widths = widget.widths ?? {};

  /// Until when a change of ours has not been painted: then the rows in view
  /// are asked again.
  (int, int) _selected = (0, 0);

  /// The other corner of what is selected; null: only the one cell is.
  (int, int)? _corner;

  /// How it was selected.
  GridPart part = GridPart.cells;

  /// The id of the selected row, by which it is found again.
  String? _row;

  /// While the mouse draws: where to, or what is selected.
  bool _drawing = false, _selecting = false, _selectingRows = false;
  int? _widening;

  /// The first of the cells being named in a formula.
  (int, int)? _naming;
  CellRange? _drawn;
  Offset _mouse = Offset.zero;
  Timer? _along;
  MouseCursor _cursor = MouseCursor.defer;

  (int, int)? _tapped;
  DateTime _tappedAt = DateTime(0);

  double get _rowHeight => widget.rowHeight;

  /// The cell being changed in its place, what it had, and what is wrong with
  /// what was typed.
  (int, int)? _editing;
  String _had = '';
  Wrong? _wrong;
  bool _typedOver = false;
  final _field = FormulaController();

  /// Of the formula being written: what the core told of it, whether the list
  /// is open and which of it is chosen, -1: none.
  Json? _help;
  bool _list = false;
  int _chosen = -1;

  /// The text and the caret it was asked for.
  (String, int) _asked = ('', -1);

  /// The last name in it came by a click: another click puts another there.
  bool _pointed = false;

  /// A window over this one is asked: what is being typed waits.
  bool _holding = false;
  final _fieldFocus = FocusNode();
  final _body = GlobalKey();
  _RenderGrid? get _grid => _body.currentContext?.findRenderObject() as _RenderGrid?;

  GridSource get _source => widget.source;
  int get _rows => _source.rows + blankRows;

  /// What is selected: merged cells all of them.
  CellRange get range => _whole(CellRange(_selected, _corner ?? _selected));

  CellRange _whole(CellRange r) {
    final merged = _source.merged;
    for (var i = 0; i < merged.length; i++) {
      final m = merged[i];
      if (!m.meets(r) || r.covers(m)) continue;
      r = CellRange(
        (math.min(r.top, m.top), math.min(r.left, m.left)),
        (math.max(r.bottom, m.bottom), math.max(r.right, m.right)),
      );
      // It may reach into another now.
      i = -1;
    }
    return r;
  }

  CellRange? _mergedAt((int, int) cell) => _source.merged.where((m) => m.has(cell.$1, cell.$2)).firstOrNull;

  /// The cell that stands for one.
  (int, int) _firstOf((int, int) cell) => switch (_mergedAt(cell)) {
    final m? => (m.top, m.left),
    _ => cell,
  };

  /// How many cells flash now.
  @visibleForTesting
  int get flashing => _grid?.flashes.length ?? 0;

  bool get editing => _editing != null;

  /// A formula is being written.
  bool get writing => _editing != null && _field.text.startsWith('=');
  List<Json> get _offers => _list && writing ? (_help?['offers'] as List? ?? const []).cast() : const [];

  void _typed() {
    final at = _editing;
    if (at == null) return;
    final text = _field.text;
    final caret = _field.selection.isValid ? _field.selection.extentOffset : text.length;
    if ((text, caret) == _asked) return;
    final same = text == _asked.$1;
    _asked = (text, caret);
    final help = text.startsWith('=') ? _source.help(at.$1, at.$2, text, caret) : null;
    _field.marks = (help?['marks'] as List? ?? const []).cast();
    setState(() {
      if (!same) {
        _wrong = null;
        _pointed = false;
      }
      _help = help;
      // Going about in it with the arrows opens no list.
      _list = !same;
      _chosen = help?['choose'] == true && (help!['offers'] as List).isNotEmpty ? 0 : -1;
    });
  }

  /// Puts something in the place of the word at the caret.
  void _put(String what, {int back = 0}) {
    final word = _help?['word'] as Json?;
    final s = _field.selection;
    final from = word?['at'] as int? ?? (s.isValid ? s.start : _field.text.length);
    final to = word == null ? (s.isValid ? s.end : from) : from + (word['length'] as int);
    _field.value = TextEditingValue(
      text: _field.text.replaceRange(from, to, what),
      selection: TextSelection.collapsed(offset: from + what.length - back),
    );
  }

  void _take(Json offer) => _put(offer['insert'] as String, back: offer['back'] as int);

  /// While a formula waits for a value, a click on a column names it there.
  bool _point(CellRange at) {
    if (!writing) return false;
    final word = _help?['word'] as Json?;
    if (word == null || word['length'] != 0 && !_pointed) return false;
    final name = _source.written(at);
    if (name == null) return false;
    _put(name);
    setState(() {
      _pointed = true;
      _list = false;
    });
    return true;
  }

  /// Lets the user look for a function, and begins or goes on with it.
  Future<void> library() async {
    if (widget.readOnly || widget.columns.isEmpty) return;
    _holding = true;
    final f = await _source.library();
    _holding = false;
    if (!mounted) return;
    if (f == null) return _editing == null ? focus() : _fieldFocus.requestFocus();
    if (!writing) edit(typed: '=');
    _fieldFocus.requestFocus();
    // Where there is a value already, the function begins anew after it.
    _put('${f['name']}()', back: (f['params'] as List).isEmpty ? 0 : 1);
  }

  @override
  void initState() {
    super.initState();
    _fieldFocus.addListener(() {
      if (!_fieldFocus.hasFocus && _editing != null && !_holding) finish();
    });
    _field.addListener(_typed);
    for (final c in [_vertical, _horizontal]) {
      c.addListener(() {
        if (_editing != null) setState(() {});
      });
    }
  }

  @override
  void dispose() {
    _along?.cancel();
    _field.dispose();
    _fieldFocus.dispose();
    _vertical.dispose();
    _horizontal.dispose();
    _focus.dispose();
    super.dispose();
  }

  @override
  void didUpdateWidget(DataGrid oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.revision != widget.revision) _follow();
  }

  /// The rows may be others: stays on the same one, and stays in view where
  /// it was. So does what is being typed.
  void _follow() {
    if (_row case final id?) {
      final now = _source.find(id);
      if (now != null && now != _selected.$1) {
        final by = now - _selected.$1;
        _selected = (now, _selected.$2);
        if (_corner case (final r, final c)?) _corner = (math.max(0, r + by), c);
        if (_editing case (_, final c)?) _editing = (now, c);
        if (_vertical.hasClients) {
          // After the build, when the grid knows its new length.
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (!mounted || !_vertical.hasClients) return;
            final p = _vertical.position;
            _vertical.jumpTo((p.pixels + by * _rowHeight).clamp(0, p.maxScrollExtent));
          });
        }
      } else if (now == null && _editing != null) {
        // Its row is gone, but not what was typed: it would be a new row's.
        _row = null;
      }
    }
    final (r, c) = _selected;
    _selected = (math.min(r, _rows - 1), math.min(c, math.max(0, widget.columns.length - 1)));
    if (_corner case (final r, final c)?) {
      _corner = (math.min(r, _rows - 1), math.min(c, math.max(0, widget.columns.length - 1)));
    }
  }

  void _pick((int, int) cell, {(int, int)? to, GridPart part = GridPart.cells}) {
    this.part = part;
    _selected = cell;
    _corner = to == cell ? null : to;
    _row = cell.$1 < _source.rows ? _source.read(cell.$1, 1)?.firstOrNull?.$1 : null;
    _source.chosen();
  }

  /// How wide a column is.
  double widthOf(int column) => _width(column);

  /// Where a column's head ends, from the left of the grid.
  @visibleForTesting
  double headRight(int column) => _grid!.rangeRect(CellRange((0, column), (0, column))).right;

  /// The rows are others, or in another order: it begins at the top.
  void toTop() {
    _pick((0, _selected.$2));
    if (_vertical.hasClients) _vertical.jumpTo(0);
  }

  void select(CellRange r) => setState(() => _pick((r.top, r.left), to: (r.bottom, r.right)));
  void focus() => _focus.requestFocus();

  /// Selects a cell and brings it into view.
  void go(int row, int column) {
    _pick((row, column));
    _move(0, 0);
  }

  /// Changes a cell where it is, starting with [typed].
  void edit({String? typed}) {
    if (widget.readOnly || widget.columns.isEmpty) return;
    final (row, column) = _selected;
    _corner = null;
    _move(0, 0);
    _had = _source.whole(row, column) ?? '';
    final text = typed ?? _had;
    _field.value = TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
    setState(() {
      _wrong = null;
      _typedOver = typed != null;
      _editing = (row, column);
      _source.writing(true);
      _help = null;
      _asked = ('', -1);
    });
    _typed();
    // It is offered as one types, not when a formula is only opened.
    _list = typed != null;
    _fieldFocus.requestFocus();
  }

  /// Takes over what was typed, or leaves the cell as it was. False: it
  /// cannot be taken over, and is still there to be corrected.
  bool finish({bool keep = true}) {
    final at = _editing;
    if (at == null) return true;
    if (keep && _field.text != _had) {
      // While it is written the rows change; that is not to end it again.
      _editing = null;
      _source.writing(false);
      final row = _row == null && at.$1 < _source.rows ? _source.rows : at.$1;
      final wrong = _source.write(row, at.$2, _field.text);
      if (wrong != null) {
        setState(() {
          _editing = at;
          _source.writing(true);
          _wrong = wrong;
          _list = false;
        });
        if (wrong.at case final from? when from + wrong.length <= _field.text.length) {
          // What is wrong is marked, and typed over by the next letter.
          final is_ = TextSelection(baseOffset: from, extentOffset: from + wrong.length);
          _asked = (_field.text, is_.extentOffset);
          _field.selection = is_;
        }
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted && _editing != null) _fieldFocus.requestFocus();
        });
        return false;
      }
    }
    _editing = null;
    _source.writing(false);
    if (mounted) {
      setState(() {});
      _source.chosen();
    }
    return true;
  }

  /// Keeps what was typed and goes on to the cell beside it.
  void _next(int rows, int columns) {
    if (!finish()) return;
    _focus.requestFocus();
    _move(rows, columns);
  }

  double _width(int i) => _widths[widget.columns[i].id ?? ''] ?? _first(widget.columns[i]);
  static double _first(GridColumn c) =>
      c.id == null || c.free ? 96 : (math.max(c.name.length, c.right ? 9 : 14) * 8.0 + 38).clamp(72.0, 320.0);

  /// [extend]: the first cell stays, and all up to there is selected.
  void _move(int rows, int columns, {bool extend = false}) {
    if (widget.columns.isEmpty) return;
    final (r, c) = (extend ? _corner : null) ?? _selected;
    // From merged cells it goes on after the last of them.
    final m = extend ? null : _mergedAt((r, c));
    final from = m == null ? (r, c) : (rows == 1 ? m.bottom : r, columns == 1 ? m.right : c);
    var to = ((from.$1 + rows).clamp(0, _rows - 1), (from.$2 + columns).clamp(0, widget.columns.length - 1));
    if (!extend) to = _firstOf(to);
    setState(() => extend ? _corner = to : _pick(to));
    _show(to);
  }

  void _show((int, int) cell) {
    if (!_vertical.hasClients) return;
    final p = _vertical.position;
    final top = cell.$1 * _rowHeight;
    if (top < p.pixels) {
      _vertical.jumpTo(top);
    } else if (top + _rowHeight > p.pixels + p.viewportDimension) {
      _vertical.jumpTo(math.min(top + _rowHeight - p.viewportDimension, p.maxScrollExtent));
    }
    final at = cell.$2, h = _horizontal.position;
    if (at < widget.frozen) return;
    var left = 0.0, stays = 0.0;
    for (var i = 0; i < at; i++) {
      left += _width(i);
      if (i < widget.frozen) stays += _width(i);
    }
    if (left - stays < h.pixels) {
      _horizontal.jumpTo(math.max(0, left - stays));
    } else if (left + _width(at) > h.pixels + h.viewportDimension) {
      _horizontal.jumpTo(math.min(left - stays, left + _width(at) - h.viewportDimension).clamp(0, h.maxScrollExtent));
    }
  }

  KeyEventResult _key(FocusNode _, KeyEvent e) {
    // The field takes what is typed from the next frame on: until then it is put there.
    if (_editing != null && !_fieldFocus.hasFocus && e is! KeyUpEvent) {
      final c = e.character ?? '', keys = HardwareKeyboard.instance;
      if (c.isEmpty || c.codeUnitAt(0) < 32 || keys.isMetaPressed || keys.isControlPressed) {
        return KeyEventResult.ignored;
      }
      final text = _field.text + c;
      _field.value = TextEditingValue(
        text: text,
        selection: TextSelection.collapsed(offset: text.length),
      );
      return KeyEventResult.handled;
    }
    if (e is KeyUpEvent || _editing != null || widget.columns.isEmpty) return KeyEventResult.ignored;
    final page = _vertical.hasClients ? _vertical.position.viewportDimension ~/ _rowHeight - 1 : 20;
    final k = e.logicalKey;
    final keys = HardwareKeyboard.instance;
    final command = keys.isMetaPressed || keys.isControlPressed;
    final shift = keys.isShiftPressed;
    final can = !widget.readOnly;
    if (command) {
      switch (k) {
        case LogicalKeyboardKey.keyC:
          _source.copy(range, cut: false);
        case LogicalKeyboardKey.keyX when can:
          _source.copy(range, cut: true);
        case LogicalKeyboardKey.keyV when can:
          if (e is KeyDownEvent) paste();
        case LogicalKeyboardKey.keyZ when can:
          shift ? _source.redo() : _source.undo();
        case LogicalKeyboardKey.keyY when can:
          _source.redo();
        case LogicalKeyboardKey.keyD when can && range.bottom > range.top:
          final r = range;
          _fill(CellRange((r.top, r.left), (r.top, r.right)), r);
        case LogicalKeyboardKey.keyA:
          select(CellRange((0, 0), (math.max(0, _source.rows - 1), widget.columns.length - 1)));
          part = GridPart.all;
          _source.chosen();
        case LogicalKeyboardKey.keyB when can:
          _source.toggle('bold');
        case LogicalKeyboardKey.keyI when can:
          _source.toggle('italic');
        case LogicalKeyboardKey.keyU when can:
          _source.toggle('underline');
        case LogicalKeyboardKey.arrowDown:
          // To the last row, and from there to the end of the empty ones.
          final last = _source.rows - 1, now = (shift ? _corner : null)?.$1 ?? _selected.$1;
          _move((now < last ? last : _rows - 1) - now, 0, extend: shift);
        case LogicalKeyboardKey.arrowUp:
          _move(-_rows, 0, extend: shift);
        case LogicalKeyboardKey.arrowLeft:
          _move(0, -widget.columns.length, extend: shift);
        case LogicalKeyboardKey.arrowRight:
          final last = widget.columns.lastIndexWhere((c) => c.id != null);
          final now = (shift ? _corner : null)?.$2 ?? _selected.$2;
          _move(0, (now < last ? last : widget.columns.length - 1) - now, extend: shift);
        case LogicalKeyboardKey.home:
          _move(-_rows, -widget.columns.length, extend: shift);
        case LogicalKeyboardKey.end:
          final last = widget.columns.lastIndexWhere((c) => c.id != null);
          final (r, c) = (shift ? _corner : null) ?? _selected;
          _move(_source.rows - 1 - r, last - c, extend: shift);
        default:
          return KeyEventResult.ignored;
      }
      return KeyEventResult.handled;
    }
    final (int, int)? step = switch (k) {
      LogicalKeyboardKey.arrowDown => (1, 0),
      LogicalKeyboardKey.arrowUp => (-1, 0),
      LogicalKeyboardKey.arrowLeft => (0, -1),
      LogicalKeyboardKey.arrowRight => (0, 1),
      LogicalKeyboardKey.pageDown => (page, 0),
      LogicalKeyboardKey.pageUp => (-page, 0),
      LogicalKeyboardKey.home => (0, -widget.columns.length),
      LogicalKeyboardKey.end => (0, widget.columns.length),
      _ => null,
    };
    if (step != null) {
      _move(step.$1, step.$2, extend: shift);
      return KeyEventResult.handled;
    }
    switch (k) {
      case LogicalKeyboardKey.tab:
        _move(0, shift ? -1 : 1);
        return KeyEventResult.handled;
      case LogicalKeyboardKey.enter || LogicalKeyboardKey.numpadEnter:
        _move(shift ? -1 : 1, 0);
        return KeyEventResult.handled;
      case LogicalKeyboardKey.f2:
        edit();
        return KeyEventResult.handled;
      case LogicalKeyboardKey.delete || LogicalKeyboardKey.backspace:
        if (can) _source.empty(range);
        return KeyEventResult.handled;
      case LogicalKeyboardKey.escape:
        setState(() => _corner = null);
        return KeyEventResult.handled;
    }
    final typed = e.character;
    if (can && typed != null && typed.isNotEmpty && typed.codeUnitAt(0) >= 32 && !keys.isAltPressed ||
        can && typed != null && keys.isAltPressed && typed.length == 1 && typed.codeUnitAt(0) > 32) {
      edit(typed: typed);
      return KeyEventResult.handled;
    }
    return KeyEventResult.ignored;
  }

  Future<void> paste() async {
    final to = await _source.paste(range);
    if (mounted && to != null) select(to);
  }

  Future<void> _fill(CellRange from, CellRange to) async {
    if (await _source.fill(from, to) && mounted) select(to);
  }

  /// Whether the finger that is held has moved.
  bool _moved = false;

  void _tap(TapUpDetails d) {
    final at = d.localPosition, grid = _grid!;
    if (writing) {
      final cell = grid.headAt(at) == null ? grid.cellAt(at) : (-1, grid.headAt(at)!);
      if (cell != null && _point(CellRange(cell, cell))) return;
    }
    if (!finish()) return;
    _focus.requestFocus();
    final shift = HardwareKeyboard.instance.isShiftPressed;
    final now = DateTime.now();
    // With a finger one tap more on the selected cell writes in it.
    final again = d.kind == .touch && _selected == grid.cellAt(at) && _corner == null;
    final last = math.max(0, _source.rows - 1);
    final (int, int) place;
    if (grid.belowAt(at) case final column?) {
      return _source.menuBelow(d.globalPosition, column);
    } else if (grid.headAt(at) case final column?) {
      place = (-1, column);
      setState(() => _pick((0, shift ? _selected.$2 : column), to: (last, column), part: .column));
      if (grid.onMenu(at)) return _source.menu(d.globalPosition, range, GridPart.column);
    } else if (grid.rowAt(at) case final row?) {
      place = (row, -1);
      setState(() => _pick((shift ? _selected.$1 : row, 0), to: (row, widget.columns.length - 1), part: .rows));
    } else if (grid.cellAt(at) case final there?) {
      final cell = _firstOf(there);
      place = cell;
      setState(() => shift ? _corner = cell : _pick(cell));
    } else {
      return;
    }
    if (place == _tapped && (again || now.difference(_tappedAt) < kDoubleTapTimeout)) {
      _tapped = null;
      if (place.$1 < 0) {
        if (!widget.readOnly) _source.rename(place.$2);
      } else if (place.$2 >= 0) {
        edit();
      }
      return;
    }
    _tapped = place;
    _tappedAt = now;
  }

  void _menu(Offset at, Offset global) {
    if (!finish()) return;
    final grid = _grid!;
    _focus.requestFocus();
    final last = math.max(0, _source.rows - 1), wide = widget.columns.length - 1;
    GridPart part;
    if (grid.belowAt(at) case final column?) return _source.menuBelow(global, column);
    if (grid.headAt(at) case final column?) {
      part = GridPart.column;
      setState(() => _pick((0, column), to: (last, column), part: .column));
    } else if (grid.rowAt(at) case final row?) {
      part = GridPart.rows;
      final r = range;
      if (!(r.has(row, 0) && r.has(row, wide))) setState(() => _pick((row, 0), to: (row, wide), part: .rows));
    } else if (grid.cellAt(at) case (final row, final column)?) {
      part = GridPart.cells;
      // On one of those selected: it is about all of them.
      if (!range.has(row, column)) setState(() => _pick((row, column)));
    } else {
      return;
    }
    _source.menu(global, range, part);
  }

  /// A finger draws over cells once it was held on the first; drawn nowhere,
  /// there is the menu. Without that it moves the sheet.
  void _held(LongPressStartDetails d) {
    final grid = _grid!, at = d.localPosition;
    HapticFeedback.selectionClick().ignore();
    _mouse = at;
    _moved = false;
    if (writing) {
      final cell = grid.cellAt(at);
      if (cell != null && _point(CellRange(cell, cell))) _naming = cell;
    } else if (!finish()) {
      return;
    } else if (grid.headAt(at) != null || grid.belowAt(at) != null) {
      // A column's menu, at the end.
    } else if (grid.rowAt(at) case final row?) {
      if (range.has(row, 0) && range.has(row, widget.columns.length - 1)) return;
      _selectingRows = true;
      setState(() => _pick((row, 0), to: (row, widget.columns.length - 1), part: .rows));
    } else if (grid.cellAt(at) case final cell? when !range.has(cell.$1, cell.$2) || range.single) {
      _selecting = true;
      setState(() => _pick(cell));
    }
  }

  void _heldTo(LongPressMoveUpdateDetails d) {
    if (!_moved && d.localOffsetFromOrigin.distance < kTouchSlop) return;
    _moved = true;
    _dragTo(DragUpdateDetails(globalPosition: d.globalPosition, localPosition: d.localPosition));
  }

  void _heldEnd(LongPressEndDetails d) {
    final menu = !_moved && _naming == null && !writing;
    _dragEnd();
    if (menu) _menu(_mouse, d.globalPosition);
  }

  void _hover(Offset at) {
    final grid = _grid;
    if (grid == null) return;
    final now = grid.edgeAt(at) != null
        ? SystemMouseCursors.resizeColumn
        : !widget.readOnly && grid.onCorner(at)
        ? SystemMouseCursors.precise
        : MouseCursor.defer;
    if (now != _cursor) setState(() => _cursor = now);
  }

  void _dragFrom(DragStartDetails d) {
    final grid = _grid!;
    _mouse = d.localPosition;
    if (grid.edgeAt(_mouse) case final column? when widget.columns[column].id != null) {
      _widening = column;
      return;
    }
    if (writing) {
      // Drawn over cells, all of them are named.
      final cell = grid.cellAt(_mouse);
      if (cell != null && _point(CellRange(cell, cell))) _naming = cell;
      return;
    }
    if (!finish()) return;
    _focus.requestFocus();
    if (!widget.readOnly && grid.onCorner(_mouse)) {
      _drawing = true;
    } else if (grid.rowAt(_mouse) case final row?) {
      _selectingRows = true;
      setState(() => _pick((row, 0), to: (row, widget.columns.length - 1), part: .rows));
    } else if (grid.cellAt(_mouse) case final cell?) {
      _selecting = true;
      setState(() => _pick(cell));
    }
  }

  void _dragTo(DragUpdateDetails d) {
    if (_widening case final column?) {
      final id = widget.columns[column].id!;
      setState(() => _widths[id] = math.max(32, _width(column) + d.delta.dx));
      return;
    }
    if (_naming case final from?) {
      final to = _grid?.nearest(d.localPosition);
      if (to != null) _point(CellRange(from, to));
      return;
    }
    if (!_drawing && !_selecting && !_selectingRows) return;
    _mouse = d.localPosition;
    _reach();
    // Past the edge it goes on by itself.
    _along ??= Timer.periodic(const Duration(milliseconds: 50), (_) {
      final grid = _grid;
      if (grid == null) return;
      final (x, y) = grid.beyond(_mouse);
      if (x == 0 && y == 0) return;
      final (h, v) = (_horizontal.position, _vertical.position);
      if (y != 0) _vertical.jumpTo((v.pixels + y).clamp(0, v.maxScrollExtent));
      if (x != 0) _horizontal.jumpTo((h.pixels + x).clamp(0, h.maxScrollExtent));
      _reach();
    });
  }

  void _reach() {
    final cell = _grid?.nearest(_mouse);
    if (cell == null) return;
    if (_selecting || _selectingRows) {
      final to = _selectingRows ? (cell.$1, widget.columns.length - 1) : cell;
      if (to != (_corner ?? _selected)) setState(() => _corner = to);
      return;
    }
    // In one direction: the one it was drawn further in.
    final r = range;
    final down = cell.$1 > r.bottom ? cell.$1 - r.bottom : math.min(0, cell.$1 - r.top);
    final right = cell.$2 > r.right ? cell.$2 - r.right : math.min(0, cell.$2 - r.left);
    final to = down.abs() >= right.abs()
        ? CellRange((math.min(r.top, cell.$1), r.left), (math.max(r.bottom, cell.$1), r.right))
        : CellRange((r.top, math.min(r.left, cell.$2)), (r.bottom, math.max(r.right, cell.$2)));
    if (to != _drawn) setState(() => _drawn = to);
  }

  void _dragEnd({bool keep = true}) {
    _along?.cancel();
    _along = null;
    if (_widening != null) _source.widened();
    final (from, to, drew) = (range, _drawn, _drawing);
    setState(() {
      _drawing = _selecting = _selectingRows = false;
      _widening = null;
      _naming = null;
      _drawn = null;
    });
    if (keep && drew && to != null && to != from) _fill(from, to);
  }

  @override
  Widget build(BuildContext context) {
    final colors = ColorScheme.of(context);
    final grid = Focus(
      focusNode: _focus,
      autofocus: widget.autofocus,
      onKeyEvent: _key,
      child: Scrollbar(
        controller: _vertical,
        thumbVisibility: true,
        interactive: true,
        child: Scrollbar(
          controller: _horizontal,
          thumbVisibility: true,
          notificationPredicate: (n) => n.metrics.axis == Axis.horizontal,
          child: Scrollable(
            controller: _vertical,
            physics: const ClampingScrollPhysics(),
            viewportBuilder: (context, vertical) => Scrollable(
              controller: _horizontal,
              physics: const ClampingScrollPhysics(),
              axisDirection: AxisDirection.right,
              viewportBuilder: (context, horizontal) => GestureDetector(
                onTapUp: _tap,
                onSecondaryTapUp: (d) => _menu(d.localPosition, d.globalPosition),
                child: GestureDetector(
                  supportedDevices: const {PointerDeviceKind.touch, PointerDeviceKind.stylus},
                  onLongPressStart: _held,
                  onLongPressMoveUpdate: _heldTo,
                  onLongPressEnd: _heldEnd,
                  onLongPressCancel: () => _dragEnd(keep: false),
                  child: MouseRegion(
                    cursor: _cursor,
                    onHover: (e) => _hover(e.localPosition),
                    child: GestureDetector(
                      supportedDevices: const {PointerDeviceKind.mouse},
                      dragStartBehavior: DragStartBehavior.down,
                      onPanStart: _dragFrom,
                      onPanUpdate: _dragTo,
                      onPanEnd: (_) => _dragEnd(),
                      onPanCancel: () => _dragEnd(keep: false),
                      child: _GridBody(
                        key: _body,
                        vertical: vertical,
                        horizontal: horizontal,
                        columns: widget.columns,
                        widths: [for (var i = 0; i < widget.columns.length; i++) _width(i)],
                        filled: _source.rows,
                        rows: _rows,
                        rowHeight: _rowHeight,
                        frozen: math.min(widget.frozen, widget.columns.length),
                        source: _source,
                        selected: _selected,
                        range: range,
                        drawn: _drawn,
                        corner: !widget.readOnly && _editing == null,
                        revision: widget.revision,
                        colors: colors,
                        below: widget.below,
                        guests: widget.guests,
                        came: widget.came,
                        whose: widget.whose,
                        named: {
                          if (writing)
                            for (final m in _field.marks)
                              if (m['id'] case final String id) id: m['color'] as int,
                        },
                        merged: _source.merged,
                        cells: [
                          if (writing)
                            for (final m in _field.marks)
                              if (m['id'] case [final int l, final int t, final int r, final int b])
                                (CellRange((t, l), (b, r)), m['color'] as int),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
    return LayoutBuilder(
      builder: (context, _) => Stack(
        children: [
          Positioned.fill(child: grid),
          if (_editing case (final row, final column)) _editor(row, column, colors),
        ],
      ),
    );
  }

  Widget _editor(int row, int column, ColorScheme colors) {
    final grid = _grid!;
    final at = grid.cellRect(row, column);
    final edge = _wrong == null ? colors.primary : colors.error;
    // A formula is longer than a number.
    final room = grid.size.width - grid.gutter;
    final width = writing ? math.min(room, math.max(at.width, 320.0)) : at.width;
    final offers = _offers;
    void choose(int by) => setState(() => _chosen = (_chosen + by).clamp(0, offers.length - 1));
    void enter(int rows, int columns) =>
        offers.isNotEmpty && _chosen >= 0 ? _take(offers[_chosen]) : _next(rows, columns);
    // Near the lower edge what belongs to it stands above it.
    final up = at.bottom > grid.size.height - 240 && at.top > 260;
    // It scrolls with its cell, under the heads.
    return Positioned.fill(
      left: grid.gutter,
      top: grid.headHeight,
      child: Stack(
        children: [
          Positioned(
            left: math.min(at.left - grid.gutter, room - width),
            top: up ? null : at.top - grid.headHeight,
            bottom: up ? grid.size.height - at.bottom : null,
            child: CallbackShortcuts(
              bindings: {
                const SingleActivator(LogicalKeyboardKey.escape): () {
                  if (offers.isNotEmpty) return setState(() => _list = false);
                  finish(keep: false);
                  _focus.requestFocus();
                },
                const SingleActivator(LogicalKeyboardKey.tab): () => enter(0, 1),
                const SingleActivator(LogicalKeyboardKey.tab, shift: true): () => _next(0, -1),
                const SingleActivator(LogicalKeyboardKey.enter): () => enter(1, 0),
                const SingleActivator(LogicalKeyboardKey.numpadEnter): () => enter(1, 0),
                const SingleActivator(LogicalKeyboardKey.enter, shift: true): () => _next(-1, 0),
                const SingleActivator(LogicalKeyboardKey.enter, alt: true): _newLine,
                if (offers.isNotEmpty) ...{
                  const SingleActivator(LogicalKeyboardKey.arrowDown): () => choose(1),
                  const SingleActivator(LogicalKeyboardKey.arrowUp): () => choose(-1),
                } else if (_typedOver && !writing) ...{
                  // Typed over, the arrows go on; else they go in the text.
                  const SingleActivator(LogicalKeyboardKey.arrowDown): () => _next(1, 0),
                  const SingleActivator(LogicalKeyboardKey.arrowUp): () => _next(-1, 0),
                  const SingleActivator(LogicalKeyboardKey.arrowLeft): () => _next(0, -1),
                  const SingleActivator(LogicalKeyboardKey.arrowRight): () => _next(0, 1),
                },
              },
              child: Column(
                mainAxisSize: .min,
                verticalDirection: up ? .up : .down,
                crossAxisAlignment: .start,
                children: [
                  Material(
                    color: colors.surface,
                    elevation: 2,
                    shape: Border.all(color: edge, width: 2),
                    child: SizedBox(
                      width: width,
                      child: TextField(
                        controller: _field,
                        focusNode: _fieldFocus,
                        autocorrect: false,
                        enableSuggestions: false,
                        minLines: 1,
                        maxLines: 8,
                        textAlign: widget.columns[column].right && !writing ? TextAlign.right : TextAlign.left,
                        onTapOutside: (e) {
                          // A click on a column may name it in the formula.
                          final here = grid.globalToLocal(e.position);
                          if (!writing || !(Offset.zero & grid.size).contains(here)) _fieldFocus.unfocus();
                        },
                        style: const TextStyle(fontSize: 13),
                        onChanged: (_) {
                          if (_wrong != null) setState(() => _wrong = null);
                        },
                        decoration: const InputDecoration(
                          isCollapsed: true,
                          border: InputBorder.none,
                          contentPadding: EdgeInsets.symmetric(horizontal: 6, vertical: 4),
                        ),
                      ),
                    ),
                  ),
                  if (_help case final h? when _wrong == null && writing)
                    FormulaHelp(help: h, open: _list, chosen: _chosen, take: _take),
                  if (_wrong == null && !writing)
                    if (widget.columns[column] case final c when c.choices.isNotEmpty || c.search != null)
                      _Choices(
                        key: ValueKey(_editing),
                        column: c,
                        field: _field,
                        had: _had,
                        width: at.width,
                        chosen: () => _next(1, 0),
                      ),
                  if (_wrong case final w?)
                    TextFieldTapRegion(
                      child: Material(
                        color: colors.errorContainer,
                        elevation: 2,
                        child: InkWell(
                          onTap: w.instead == null || w.at == null
                              ? null
                              : () => _field.value = TextEditingValue(
                                  text: _field.text.replaceRange(w.at!, w.at! + w.length, w.instead!),
                                  selection: TextSelection.collapsed(offset: w.at! + w.instead!.length),
                                ),
                          child: Container(
                            constraints: const BoxConstraints(maxWidth: 360),
                            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                            child: Text(w.text, style: TextStyle(color: colors.onErrorContainer, fontSize: 12.5)),
                          ),
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  void _newLine() {
    final s = _field.selection;
    if (!s.isValid) return;
    _field.value = TextEditingValue(
      text: _field.text.replaceRange(s.start, s.end, '\n'),
      selection: TextSelection.collapsed(offset: s.start + 1),
    );
  }
}

/// What can be chosen in a cell: all of it, or what goes with what was typed.
class _Choices extends StatefulWidget {
  const _Choices({
    super.key,
    required this.column,
    required this.field,
    required this.had,
    required this.width,
    required this.chosen,
  });
  final GridColumn column;
  final TextEditingController field;

  /// What the cell held.
  final String had;
  final double width;
  final VoidCallback chosen;

  @override
  State<_Choices> createState() => _ChoicesState();
}

class _ChoicesState extends State<_Choices> {
  late String _typed = widget.field.text;
  late List<String> _some = _find();

  @override
  void initState() {
    super.initState();
    widget.field.addListener(_look);
  }

  @override
  void dispose() {
    widget.field.removeListener(_look);
    super.dispose();
  }

  void _look() {
    if (widget.field.text == _typed) return;
    setState(() {
      _typed = widget.field.text;
      _some = _find();
    });
  }

  List<String> _find() {
    final typed = _typed == widget.had ? '' : _typed;
    if (widget.column.search case final search?) return search(typed);
    return [
      for (final c in widget.column.choices)
        if (c.toLowerCase().contains(typed.toLowerCase())) c,
    ];
  }

  @override
  Widget build(BuildContext context) {
    final colors = ColorScheme.of(context);
    // What is chosen is still the text's: it does not end the typing.
    return TextFieldTapRegion(
      child: Material(
        elevation: 4,
        color: colors.surfaceContainerLow,
        child: ConstrainedBox(
          constraints: BoxConstraints(maxHeight: 208, minWidth: widget.width, maxWidth: math.max(widget.width, 280)),
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: .start,
              children: [
                for (final c in _some.take(200))
                  InkWell(
                    onTap: () {
                      widget.field.text = c;
                      widget.chosen();
                    },
                    child: Container(
                      constraints: BoxConstraints(minWidth: widget.width),
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                      color: c == _typed ? colors.primaryContainer : null,
                      child: Text(c, style: const TextStyle(fontSize: 13)),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _GridBody extends LeafRenderObjectWidget {
  const _GridBody({
    super.key,
    required this.vertical,
    required this.horizontal,
    required this.columns,
    required this.widths,
    required this.filled,
    required this.rows,
    required this.rowHeight,
    required this.frozen,
    required this.source,
    required this.selected,
    required this.range,
    required this.drawn,
    required this.corner,
    required this.revision,
    required this.colors,
    required this.below,
    required this.named,
    required this.merged,
    required this.cells,
    required this.guests,
    required this.came,
    required this.whose,
  });

  final ViewportOffset vertical;
  final ViewportOffset horizontal;
  final List<GridColumn> columns;
  final List<double> widths;

  /// The rows there are, and with the empty ones below.
  final int filled, rows;
  final double rowHeight;
  final int frozen;
  final GridSource source;
  final (int, int) selected;
  final CellRange range;

  /// Up to where it is being drawn.
  final CellRange? drawn;

  /// Whether it has a corner to draw it by.
  final bool corner;
  final int revision;
  final ColorScheme colors;
  final List<Below?> below;

  /// The columns a formula being written names, each with its colour's number.
  final Map<String, int> named;

  /// Cells that are one.
  final List<CellRange> merged;

  /// The cells such a formula names, and their colour's number.
  final List<(CellRange, int)> cells;
  final List<Guest> guests;
  final int came;
  final int? Function(String row, int column)? whose;

  @override
  RenderObject createRenderObject(BuildContext context) => _RenderGrid(this);

  @override
  void updateRenderObject(BuildContext context, _RenderGrid renderObject) => renderObject.update(this);
}

/// A row ready to paint: a paragraph a cell, null for an empty one.
class _Row {
  _Row(this.id, this.texts, this.cells, this.looks);
  final String id;
  final List<String?> texts;
  final List<ui.Paragraph?> cells;
  final List<CellLook>? looks;
  void dispose() {
    for (final c in cells) {
      c?.dispose();
    }
  }
}

class _RenderGrid extends RenderBox {
  _RenderGrid(this._w);

  _GridBody _w;
  final _rows = SplayTreeMap<int, _Row>();
  List<ui.Paragraph> _heads = [];

  /// Beside each name: its order, that it is filtered, and what opens its menu.
  List<ui.Paragraph> _signs = [];

  /// What others have changed just now: by the row's id and the column, since when and whose.
  final flashes = <(String, int), (DateTime, int?)>{};
  static const _flash = Duration(milliseconds: 1500);
  bool _came = false;
  Timer? _again;

  /// The rows held are of an earlier state: shown until there are others.
  bool _old = false;

  double get headHeight => 30;

  /// Of the line below the rows; under its words there is room for the scroll bar.
  double get footHeight => _w.below.any((b) => b != null) ? 28 + _bar : 0;
  static const _bar = 12.0;
  double get _bottom => size.height - footHeight;
  double get gutter => math.max(44, '${_w.rows}'.length * 8.0 + 16);

  void update(_GridBody w) {
    final old = _w;
    _w = w;
    if (attached && (old.vertical != w.vertical || old.horizontal != w.horizontal)) {
      old.vertical.removeListener(markNeedsPaint);
      old.horizontal.removeListener(markNeedsPaint);
      w.vertical.addListener(markNeedsPaint);
      w.horizontal.addListener(markNeedsPaint);
    }
    final widths = !_same(old.widths, w.widths);
    if (!identical(old.columns, w.columns) || widths || old.colors != w.colors || old.rowHeight != w.rowHeight) {
      _clear();
    } else if (old.revision != w.revision) {
      _old = true;
      _came |= old.came != w.came;
    }
    final foot = old.below.any((b) => b != null) != w.below.any((b) => b != null);
    if (old.rows != w.rows || foot || widths || old.frozen != w.frozen || old.rowHeight != w.rowHeight) {
      markNeedsLayout();
    }
    markNeedsPaint();
  }

  static bool _same(List<double> a, List<double> b) {
    if (a.length != b.length) return false;
    for (var i = 0; i < a.length; i++) {
      if (a[i] != b[i]) return false;
    }
    return true;
  }

  void _clear() {
    _drop();
    for (final h in [..._heads, ..._signs]) {
      h.dispose();
    }
    _heads = [];
    _signs = [];
  }

  void _drop() {
    for (final r in _rows.values) {
      r.dispose();
    }
    _rows.clear();
    _old = false;
  }

  @override
  void attach(PipelineOwner owner) {
    super.attach(owner);
    _w.vertical.addListener(markNeedsPaint);
    _w.horizontal.addListener(markNeedsPaint);
  }

  @override
  void detach() {
    _w.vertical.removeListener(markNeedsPaint);
    _w.horizontal.removeListener(markNeedsPaint);
    super.detach();
  }

  @override
  void dispose() {
    _again?.cancel();
    _clear();
    super.dispose();
  }

  @override
  bool hitTestSelf(Offset position) => true;

  @override
  bool get isRepaintBoundary => true;

  @override
  void performLayout() {
    size = constraints.biggest;
    final height = math.max(0.0, size.height - headHeight - footHeight);
    _w.vertical.applyViewportDimension(height);
    _w.vertical.applyContentDimensions(0, math.max(0, _w.rows * _w.rowHeight - height));
    final width = math.max(0.0, size.width - gutter);
    _w.horizontal.applyViewportDimension(width);
    _w.horizontal.applyContentDimensions(0, math.max(0, _w.widths.fold(0.0, (a, b) => a + b) - width));
  }

  double _left(int column) {
    var x = gutter;
    for (var i = 0; i < column; i++) {
      x += _w.widths[i];
    }
    return column < _w.frozen ? x : x - _w.horizontal.pixels;
  }

  /// Up to where the columns that stay reach.
  double get _stay => _w.frozen == 0 ? gutter : _left(_w.frozen - 1) + _w.widths[_w.frozen - 1];

  /// Where a cell is, wide enough to type in and never outside the grid.
  Rect cellRect(int row, int column) {
    final width = math.min(math.max(_wide(row, column) + 1, 120.0), math.max(0.0, size.width - gutter));
    final x = _left(column).clamp(gutter, math.max(gutter, size.width - width)).toDouble();
    return Rect.fromLTWH(x, headHeight + row * _w.rowHeight - _w.vertical.pixels, width, _w.rowHeight + 1);
  }

  CellRange? _one(int row, int column) {
    for (final m in _w.merged) {
      if (m.has(row, column)) return m;
    }
    return null;
  }

  double _wide(int row, int column) {
    final m = _w.merged.isEmpty ? null : _one(row, column);
    if (m == null) return _w.widths[column];
    var w = 0.0;
    for (var i = m.left; i <= math.min(m.right, _w.widths.length - 1); i++) {
      w += _w.widths[i];
    }
    return w;
  }

  /// Where cells are, as far as they are in view.
  Rect rangeRect(CellRange r) {
    final y = headHeight - _w.vertical.pixels;
    return Rect.fromLTRB(
      _left(r.left),
      y + r.top * _w.rowHeight,
      _left(r.right) + _w.widths[r.right],
      y + (r.bottom + 1) * _w.rowHeight,
    );
  }

  bool onCorner(Offset p) {
    if (!_w.corner || _w.range.right >= _w.widths.length) return false;
    final at = rangeRect(_w.range).bottomRight;
    return p.dx >= gutter && p.dy >= headHeight && (p.dx - at.dx).abs() <= 5 && (p.dy - at.dy).abs() <= 5;
  }

  /// How far to go on when the mouse is past the edge.
  (double, double) beyond(Offset p) {
    double past(double v, double from, double to) => v < from
        ? math.max(-60, v - from)
        : v > to
        ? math.min(60, v - to)
        : 0;
    return (past(p.dx, gutter, size.width - 2), past(p.dy, headHeight, _bottom - 2));
  }

  int? _columnAt(double x) {
    if (x < gutter) return null;
    for (var i = 0; i < _w.columns.length; i++) {
      final from = _left(i);
      // One that scrolls is not seen under those that stay.
      if (i >= _w.frozen && x < _stay) return null;
      if (x >= from && x < from + _w.widths[i]) return i;
    }
    return null;
  }

  /// The cell there, or the last one in that direction.
  (int, int)? nearest(Offset p) {
    if (_w.columns.isEmpty) return null;
    final y = p.dy.clamp(headHeight, math.max(headHeight, _bottom - 1));
    final row = ((y - headHeight + _w.vertical.pixels) ~/ _w.rowHeight).clamp(0, _w.rows - 1);
    final x = p.dx.clamp(gutter, math.max(gutter, size.width - 1)).toDouble();
    return (row, _columnAt(x) ?? _w.columns.length - 1);
  }

  /// The column whose right edge is there, in the heads.
  int? edgeAt(Offset p) {
    if (p.dy >= headHeight) return null;
    for (var i = 0; i < _w.columns.length; i++) {
      final x = _left(i) + _w.widths[i];
      if (x > gutter && (i < _w.frozen || x > _stay) && (p.dx - x).abs() <= 4) return i;
    }
    return null;
  }

  /// On what opens a column's menu, in its head.
  bool onMenu(Offset p) {
    final i = headAt(p);
    return i != null && _w.columns[i].id != null && p.dx >= _left(i) + _w.widths[i] - 20;
  }

  /// The column below which it is, in the line there.
  int? belowAt(Offset p) {
    final i = p.dy >= _bottom ? _columnAt(p.dx) : null;
    return i != null && _w.columns[i].id != null ? i : null;
  }

  int? headAt(Offset p) => p.dy < headHeight ? _columnAt(p.dx) : null;

  int? rowAt(Offset p) => p.dx < gutter && p.dy >= headHeight ? _row(p.dy) : null;

  int? _row(double y) {
    if (y >= _bottom) return null;
    final row = (y - headHeight + _w.vertical.pixels) ~/ _w.rowHeight;
    return row < _w.rows ? row : null;
  }

  (int, int)? cellAt(Offset p) {
    if (p.dy < headHeight) return null;
    return switch ((_row(p.dy), _columnAt(p.dx))) {
      (final row?, final column?) => (row, column),
      _ => null,
    };
  }

  ui.Paragraph _text(String s, double width, Color color, {bool right = false, bool strong = false}) {
    final b =
        ui.ParagraphBuilder(
            ui.ParagraphStyle(
              maxLines: 1,
              ellipsis: '…',
              fontSize: 13,
              fontFamily: letters,
              fontWeight: strong ? FontWeight.w600 : FontWeight.w400,
              textAlign: right ? TextAlign.right : TextAlign.left,
            ),
          )
          ..pushStyle(ui.TextStyle(color: color, fontFeatures: const [ui.FontFeature.tabularFigures()]))
          ..addText(s);
    return b.build()..layout(ui.ParagraphConstraints(width: math.max(0, width - 14)));
  }

  bool get _dark => _w.colors.brightness == Brightness.dark;

  ui.Paragraph _styled(String v, int c, CellLook look, double width) {
    final right = _w.columns[c].right || look.is_('number');
    final wrap = look.is_('wrap');
    final lines = wrap ? math.max(1, _w.rowHeight ~/ (look.size * 1.25)) : 1;
    final b =
        ui.ParagraphBuilder(
            ui.ParagraphStyle(
              maxLines: lines,
              ellipsis: '…',
              fontSize: look.size,
              textAlign: switch (look.set['align']) {
                'left' => TextAlign.left,
                'center' => TextAlign.center,
                'right' => TextAlign.right,
                _ => right ? TextAlign.right : TextAlign.left,
              },
            ),
          )
          ..pushStyle(
            ui.TextStyle(
              color: look.color(dark: _dark) ?? _w.colors.onSurface,
              fontFamily: look.set['font'] ?? letters,
              fontWeight: look.is_('bold') ? FontWeight.w700 : FontWeight.w400,
              fontStyle: look.is_('italic') ? FontStyle.italic : FontStyle.normal,
              decoration: TextDecoration.combine([
                if (look.is_('underline')) TextDecoration.underline,
                if (look.is_('strike')) TextDecoration.lineThrough,
              ]),
              fontFeatures: const [ui.FontFeature.tabularFigures()],
            ),
          )
          ..addText(wrap ? v : v.replaceAll('\n', '↵'));
    return b.build()..layout(ui.ParagraphConstraints(width: math.max(0, width - 14 - look.indent)));
  }

  static double _signsWidth(GridColumn c) =>
      c.id == null ? 0 : 14.0 * (1 + (c.down == null ? 0 : 1) + (c.filtered ? 1 : 0) + (c.computed ? 1 : 0));

  ui.Paragraph _sign(GridColumn c) {
    ui.TextStyle style(Color color) =>
        ui.TextStyle(color: color, fontSize: 14, fontFamily: Icons.sort.fontFamily, height: 1);
    void add(ui.ParagraphBuilder b, IconData icon, Color color) => b
      ..pushStyle(style(color))
      ..addText(String.fromCharCode(icon.codePoint))
      ..pop();
    final b = ui.ParagraphBuilder(ui.ParagraphStyle(maxLines: 1, fontSize: 14));
    if (c.computed) add(b, Icons.functions, _w.colors.outline);
    if (c.down case final down?) add(b, down ? Icons.arrow_downward : Icons.arrow_upward, _w.colors.primary);
    if (c.filtered) add(b, Icons.filter_alt, _w.colors.primary);
    if (c.id != null) add(b, Icons.arrow_drop_down, _w.colors.outline);
    return b.build()..layout(const ui.ParagraphConstraints(width: 60));
  }

  /// A cell of one line. A number that does not fit is not cut, as it would
  /// read as another.
  ui.Paragraph _cell(String v, int c, CellLook? look, double width) {
    // Words why there is no number stand in the place of one.
    final right = (_w.columns[c].right || (look?.is_('number') ?? false)) && look?.set['align'] != 'left';
    final p = look == null
        ? _text(v.replaceAll('\n', '↵'), width, _w.colors.onSurface, right: right)
        : _styled(v, c, look, width);
    if (!right || !p.didExceedMaxLines) return p;
    p.dispose();
    return _text('#' * math.max(1, (width - 14) ~/ 9), width, _w.colors.onSurface, right: true);
  }

  /// Reads the rows of [from, to) not held yet.
  void _fetch(int from, int to) {
    to = math.min(to, _w.filled);
    if (_old) {
      // Another state: all in view are read again, or stay for now.
      final w = from < to ? _w.source.read(from, to - from) : const <(String, List<String?>, List<CellLook>?)>[];
      if (w == null) return;
      final had = {
        if (_came)
          for (final r in _rows.values) r.id: r.texts,
      };
      _came = false;
      _drop();
      _keep(from, w);
      final now = DateTime.now();
      for (final (id, cells, _) in w) {
        final was = had[id];
        if (was == null || was.length != cells.length) continue;
        for (var c = 0; c < cells.length; c++) {
          if (was[c] != cells[c]) flashes[(id, c)] = (now, _w.whose?.call(id, c));
        }
      }
      return;
    }
    while (from < to && _rows.containsKey(from)) {
      from++;
    }
    while (to > from && _rows.containsKey(to - 1)) {
      to--;
    }
    if (from >= to) return;
    final w = _w.source.read(from, to - from);
    if (w == null) return;
    _keep(from, w);
    // Two screens around stay.
    final keep = (to - from) * 2 + 100;
    while (_rows.isNotEmpty && _rows.firstKey()! < from - keep) {
      _rows.remove(_rows.firstKey())!.dispose();
    }
    while (_rows.isNotEmpty && _rows.lastKey()! > to + keep) {
      _rows.remove(_rows.lastKey())!.dispose();
    }
  }

  void _keep(int from, Rows rows) {
    for (final (i, (id, cells, looks)) in rows.indexed) {
      if (_rows.containsKey(from + i)) continue;
      _rows[from + i] = _Row(id, cells, [
        for (var c = 0; c < math.min(cells.length, _w.columns.length); c++)
          if (cells[c] case final v?) _cell(v, c, looks?[c], _wide(from + i, c)) else null,
      ], looks);
    }
  }

  /// It is not as the rest of its column.
  void _ownFormula(Canvas canvas, Offset at) => canvas.drawPath(
    Path()
      ..moveTo(at.dx + 1, at.dy + 1)
      ..lineTo(at.dx + 7, at.dy + 1)
      ..lineTo(at.dx + 1, at.dy + 7)
      ..close(),
    Paint()..color = _w.colors.primary,
  );

  /// An assistant filled it in.
  void _made(Canvas canvas, Offset at) => canvas.drawPath(
    Path()
      ..moveTo(at.dx - 1, at.dy + 1)
      ..lineTo(at.dx - 7, at.dy + 1)
      ..lineTo(at.dx - 1, at.dy + 7)
      ..close(),
    Paint()..color = _w.colors.tertiary,
  );

  /// Something is left out of what is computed here.
  void _corner(Canvas canvas, Offset at) => canvas.drawPath(
    Path()
      ..moveTo(at.dx, at.dy)
      ..lineTo(at.dx + 7, at.dy)
      ..lineTo(at.dx, at.dy - 7)
      ..close(),
    Paint()..color = _w.colors.error,
  );

  void _edge(Canvas canvas, Edge? e, Offset from, Offset to) {
    if (e == null) return;
    final paint = Paint()
      ..color = colorOf(e.color, fill: false, dark: _dark) ?? _w.colors.onSurface
      ..strokeWidth = e.line == 'double' ? 1 : e.width;
    if (e.line == 'double') {
      final by = from.dx == to.dx ? const Offset(1.5, 0) : const Offset(0, 1.5);
      canvas.drawLine(from - by, to - by, paint);
      canvas.drawLine(from + by, to + by, paint);
    } else if (e.line == 'dashed' || e.line == 'dotted') {
      final long = (to - from).distance, on = e.line == 'dashed' ? 4.0 : 1.5;
      final one = (to - from) / long;
      for (var d = 0.0; d < long; d += on * 2) {
        canvas.drawLine(from + one * d, from + one * math.min(long, d + on), paint);
      }
    } else {
      canvas.drawLine(from, to, paint);
    }
  }

  @override
  void paint(PaintingContext context, Offset offset) {
    if (flashes.isNotEmpty) {
      final now = DateTime.now();
      flashes.removeWhere((_, f) => now.difference(f.$1) > _flash);
    }
    _paint(context, offset);
    // It fades.
    if (flashes.isNotEmpty && !(_again?.isActive ?? false)) {
      _again = Timer(const Duration(milliseconds: 50), markNeedsPaint);
    }
  }

  void _paint(PaintingContext context, Offset offset) {
    final canvas = context.canvas;
    final c = _w.colors;
    final h = _w.rowHeight;
    canvas.save();
    canvas.clipRect(offset & size);
    canvas.translate(offset.dx, offset.dy);
    canvas.drawRect(Offset.zero & size, Paint()..color = c.surface);
    final top = _w.vertical.pixels;
    final first = math.max(0, top ~/ h);
    final last = math.min(_w.rows, ((top + _bottom - headHeight) / h).ceil());
    // One more above: its lower border may be on the edge.
    // Merged cells may begin above, and their value is there.
    var above = math.max(0, first - 1);
    for (final m in _w.merged) {
      if (m.top < last && m.bottom >= first) above = math.min(above, math.max(m.top, first - 500));
    }
    if (first < last && _w.columns.isNotEmpty) _fetch(above, last);
    final line = Paint()
      ..color = c.outlineVariant.withValues(alpha: 0.6)
      ..strokeWidth = 1;
    final wait = Paint()..color = c.onSurface.withValues(alpha: 0.08);
    final chosen = Paint()..color = c.primary.withValues(alpha: 0.12);
    final frozen = _w.frozen;
    final range = _w.range;

    void columns(int from, int to) {
      for (var i = from; i < to; i++) {
        final x = _left(i);
        final width = _w.widths[i];
        if (x + width < gutter || x > size.width) continue;
        for (var r = first; r < last; r++) {
          if (_w.merged.isNotEmpty && _one(r, i) != null) continue;
          final y = headHeight + r * h - top;
          final row = _rows[r];
          final look = i < (row?.looks?.length ?? 0) ? row!.looks![i] : null;
          if (look?.fill(dark: _dark) case final fill?) {
            canvas.drawRect(Rect.fromLTWH(x, y, width, h), Paint()..color = fill);
          }
          if (_w.selected != (r, i) && range.has(r, i)) canvas.drawRect(Rect.fromLTWH(x, y, width, h), chosen);
          if (flashes.isNotEmpty && row != null) {
            if (flashes[(row.id, i)] case (final since, final whose)?) {
              final left = 1 - DateTime.now().difference(since).inMilliseconds / _flash.inMilliseconds;
              final color = whose == null ? c.tertiary : columnColor(whose, dark: _dark);
              canvas.drawRect(
                Rect.fromLTWH(x, y, width, h),
                Paint()..color = color.withValues(alpha: 0.4 * left.clamp(0, 1)),
              );
            }
          }
          if (row == null) {
            if (r < _w.filled && _w.columns[i].id != null) {
              canvas.drawRRect(
                RRect.fromLTRBR(x + 8, y + h * 0.3, x + width * 0.7, y + h * 0.7, const Radius.circular(3)),
                wait,
              );
            }
            continue;
          }
          final p = i < row.cells.length ? row.cells[i] : null;
          if (p != null) {
            final left = look == null || look.set['align'] == 'right' ? 0.0 : look.indent;
            final top = switch (look?.set['valign']) {
              'top' => 3.0,
              'bottom' => h - p.height - 3,
              _ => (h - p.height) / 2,
            };
            // Letters too large for the row do not go into the next.
            final high = p.height > h;
            if (high) {
              canvas.save();
              canvas.clipRect(Rect.fromLTWH(x, y, width, h));
            }
            canvas.drawParagraph(p, Offset(x + 7 + left, high ? y : y + top));
            if (high) canvas.restore();
          }
          if (look?.is_('left') ?? false) _corner(canvas, Offset(x + 1, y + h - 1));
          if (look?.is_('made') ?? false) _made(canvas, Offset(x + width, y));
          if (look?.is_('asks') ?? false) {
            // Something of one's own waits for an answer here.
            canvas.drawRect(
              Rect.fromLTWH(x + 2, y + 2, width - 4, h - 4),
              Paint()
                ..color = _w.colors.error
                ..style = PaintingStyle.stroke
                ..strokeWidth = 1.5,
            );
          }
          // It is not as the rest of its column: a formula or a value of its own.
          if (look?.is_('own') ?? false) {
            _ownFormula(canvas, Offset(x, y));
          }
        }
        canvas.drawLine(Offset(x + width, headHeight), Offset(x + width, size.height), line);
      }
      CellLook? look(int r, int i) {
        final l = _rows[r]?.looks;
        return l != null && i >= 0 && i < l.length ? l[i] : null;
      }

      for (final m in _w.merged) {
        if (m.left < from || m.left >= to || m.top >= last || m.bottom < first || m.right >= _w.widths.length) {
          continue;
        }
        final at = rangeRect(m), own = look(m.top, m.left), row = _rows[m.top];
        canvas.drawRect(at, Paint()..color = own?.fill(dark: _dark) ?? c.surface);
        if (_w.selected != (m.top, m.left) && range.has(m.top, m.left)) canvas.drawRect(at, chosen);
        canvas.drawLine(at.bottomLeft, at.bottomRight, line);
        canvas.drawLine(at.topRight, at.bottomRight, line);
        final p = row != null && m.left < row.cells.length ? row.cells[m.left] : null;
        if (p != null) {
          final left = own == null || own.set['align'] == 'right' ? 0.0 : own.indent;
          final down = switch (own?.set['valign']) {
            'top' => 3.0,
            'bottom' => at.height - p.height - 3,
            _ => (at.height - p.height) / 2,
          };
          canvas.save();
          canvas.clipRect(at);
          canvas.drawParagraph(p, at.topLeft + Offset(7 + left, math.max(0, down)));
          canvas.restore();
        }
        if (own?.is_('own') ?? false) _ownFormula(canvas, at.topLeft);
      }

      // Between cells that are one there is no line.
      bool inside(int r, int i, int r1, int i1) {
        final m = _w.merged.isEmpty ? null : _one(r, i);
        return m != null && m.has(r1, i1);
      }

      for (var r = math.max(0, first - 1); r < last; r++) {
        // Few rows have any.
        if (_rows[r]?.looks == null && _rows[r + 1]?.looks == null) continue;
        final y = headHeight + r * h - top;
        for (var i = from; i < to && i < _w.columns.length; i++) {
          final x = _left(i), width = _w.widths[i];
          if (x + width < gutter || x > size.width) continue;
          final own = look(r, i);
          if (!inside(r, i, r, i + 1)) {
            _edge(canvas, Edge.wider(own?.right, look(r, i + 1)?.left), Offset(x + width, y), Offset(x + width, y + h));
          }
          if (!inside(r, i, r + 1, i)) {
            _edge(canvas, Edge.wider(own?.bottom, look(r + 1, i)?.top), Offset(x, y + h), Offset(x + width, y + h));
          }
          if (i == 0) _edge(canvas, own?.left, Offset(x, y), Offset(x, y + h));
          if (r == 0) _edge(canvas, own?.top, Offset(x, y), Offset(x + width, y));
        }
      }
    }

    // Others, at theirs: a frame with their name above it.
    void guests(int from, int to) {
      for (final g in _w.guests) {
        if (g.column < from || g.column >= to || g.column >= _w.widths.length) continue;
        final at = rangeRect(_one(g.row, g.column) ?? CellRange((g.row, g.column), (g.row, g.column)));
        if (at.bottom < headHeight || at.top > _bottom || at.right < gutter || at.left > size.width) continue;
        final color = columnColor(g.color, dark: _dark);
        canvas.drawRect(
          at.deflate(1),
          Paint()
            ..color = color
            ..style = PaintingStyle.stroke
            ..strokeWidth = g.edits ? 3 : 1.5,
        );
        final name = g.name;
        if (name == null) continue;
        final b =
            ui.ParagraphBuilder(
                ui.ParagraphStyle(maxLines: 1, ellipsis: '…', fontSize: 11, fontWeight: FontWeight.w600),
              )
              ..pushStyle(ui.TextStyle(color: c.surface))
              ..addText(g.edits ? '$name ✎' : name);
        final p = b.build()..layout(const ui.ParagraphConstraints(width: 140));
        final wide = p.longestLine + 8, high = p.height + 2;
        // Above the cell, or below it in the first row seen.
        final y = at.top - high >= headHeight ? at.top - high : at.bottom;
        canvas.drawRect(Rect.fromLTWH(at.left, y, wide, high), Paint()..color = color);
        canvas.drawParagraph(p, Offset(at.left + 4, y + 1));
        p.dispose();
      }
    }

    void marks() {
      if (range.right >= _w.widths.length) return;
      Paint edge(double w) => Paint()
        ..color = c.primary
        ..style = PaintingStyle.stroke
        ..strokeWidth = w;
      final (r, i) = _w.selected;
      canvas.drawRect(rangeRect(_one(r, i) ?? CellRange((r, i), (r, i))), edge(2));
      for (final (at, color) in _w.cells) {
        if (at.right >= _w.widths.length) continue;
        canvas.drawRect(
          rangeRect(at).deflate(1),
          Paint()
            ..color = columnColor(color, dark: _dark)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 2,
        );
      }
      if (!range.single) canvas.drawRect(rangeRect(range), edge(1));
      if (_w.drawn case final d?) canvas.drawRect(rangeRect(d), edge(1.5));
      if (_w.corner) {
        final at = Rect.fromCenter(center: rangeRect(range).bottomRight, width: 7, height: 7);
        canvas.drawRect(at.inflate(1), Paint()..color = c.surface);
        canvas.drawRect(at, Paint()..color = c.primary);
      }
    }

    final head = Paint()..color = c.surfaceContainerHigh;
    final headOf = Paint()..color = c.primaryContainer;
    void heads(int from, int to) {
      if (_heads.length != _w.columns.length) {
        _heads = [
          for (final (i, col) in _w.columns.indexed)
            _text(col.name, _w.widths[i] - _signsWidth(col), c.onSurface, right: col.right, strong: true),
        ];
        _signs = [for (final col in _w.columns) _sign(col)];
      }
      for (var i = from; i < to; i++) {
        final x = _left(i);
        if (x + _w.widths[i] < gutter || x > size.width) continue;
        if (i >= range.left && i <= range.right) {
          canvas.drawRect(Rect.fromLTWH(x, 0, _w.widths[i], headHeight), headOf);
        }
        if (_w.named[_w.columns[i].id] case final n?) {
          canvas.drawRect(
            Rect.fromLTWH(x, headHeight - 4, _w.widths[i], 4),
            Paint()..color = columnColor(n, dark: _dark),
          );
        }
        canvas.drawParagraph(_heads[i], Offset(x + 7, (headHeight - _heads[i].height) / 2));
        final signs = Offset(x + _w.widths[i] - _signsWidth(_w.columns[i]) - 4, (headHeight - _signs[i].height) / 2);
        canvas.drawParagraph(_signs[i], signs);
        canvas.drawLine(Offset(x + _w.widths[i], 0), Offset(x + _w.widths[i], headHeight), line);
      }
    }

    void lines(double from, double to) {
      for (var r = first; r < last; r++) {
        final y = headHeight + (r + 1) * h - top;
        canvas.drawLine(Offset(from, y), Offset(to, y), line);
      }
    }

    // The empty part beyond is a shade darker.
    final end = headHeight + _w.filled * h - top;
    void ground(double from, double to) {
      canvas.drawRect(Rect.fromLTRB(from, headHeight, to, size.height), Paint()..color = c.surface);
      if (end < size.height) {
        canvas.drawRect(
          Rect.fromLTRB(from, math.max(headHeight, end), to, size.height),
          Paint()..color = c.surfaceContainerLow,
        );
      }
    }

    ground(gutter, size.width);
    lines(gutter, size.width);
    columns(frozen, _w.columns.length);
    guests(frozen, _w.columns.length);
    marks();
    canvas.drawRect(Rect.fromLTWH(0, 0, size.width, headHeight), head);
    heads(frozen, _w.columns.length);
    if (frozen > 0) {
      final right = _stay;
      ground(gutter, right);
      canvas.drawRect(Rect.fromLTRB(gutter, 0, right, headHeight), head);
      lines(gutter, right);
      columns(0, frozen);
      guests(0, frozen);
      canvas.save();
      canvas.clipRect(Rect.fromLTRB(gutter, headHeight, range.left < frozen ? size.width : gutter, size.height));
      if (range.left < frozen) marks();
      canvas.restore();
      canvas.drawRect(Rect.fromLTRB(gutter, 0, right, headHeight), head);
      heads(0, frozen);
      canvas.drawLine(
        Offset(right, 0),
        Offset(right, size.height),
        Paint()
          ..color = c.outline
          ..strokeWidth = 1.5,
      );
    }
    canvas.drawRect(Rect.fromLTWH(0, 0, gutter, size.height), Paint()..color = c.surfaceContainer);
    canvas.save();
    canvas.clipRect(Rect.fromLTRB(0, headHeight, gutter, size.height));
    for (var r = first; r < last; r++) {
      final y = headHeight + r * h - top;
      if (r >= range.top && r <= range.bottom) canvas.drawRect(Rect.fromLTWH(0, y, gutter, h), headOf);
      final p = _text(
        '${r + 1}',
        gutter,
        r < _w.filled ? c.onSurfaceVariant : c.outline.withValues(alpha: 0.6),
        right: true,
      );
      canvas.drawParagraph(p, Offset(7, y + (h - p.height) / 2));
      p.dispose();
    }
    lines(0, gutter);
    canvas.restore();
    canvas.drawRect(Rect.fromLTWH(0, 0, gutter, headHeight), head);
    canvas.drawLine(Offset(0, headHeight), Offset(size.width, headHeight), line);
    if (footHeight > 0) {
      final y = _bottom;
      canvas.drawRect(Rect.fromLTRB(0, y, size.width, size.height), head);
      void foot(int from, int to) {
        for (var i = from; i < to && i < _w.below.length; i++) {
          final x = _left(i), b = _w.below[i];
          if (x + _w.widths[i] < gutter || x > size.width) continue;
          canvas.drawLine(Offset(x + _w.widths[i], y), Offset(x + _w.widths[i], size.height), line);
          if (b == null) continue;
          final right = _w.columns[i].right && !b.wrong;
          final p = _text(b.text, _w.widths[i], b.wrong ? c.error : c.onSurface, right: right, strong: true);
          canvas.drawParagraph(p, Offset(x + 7, y + (footHeight - _bar - p.height) / 2));
          p.dispose();
          if (b.left) _corner(canvas, Offset(x + 1, y + footHeight - _bar - 1));
        }
      }

      canvas.save();
      canvas.clipRect(Rect.fromLTRB(gutter, y, size.width, size.height));
      foot(frozen, _w.columns.length);
      if (frozen > 0) {
        canvas.drawRect(Rect.fromLTRB(gutter, y, _stay, size.height), head);
        foot(0, frozen);
      }
      canvas.restore();
      final sign = _text('Σ', gutter, c.onSurfaceVariant, right: true, strong: true);
      canvas.drawParagraph(sign, Offset(7, y + (footHeight - _bar - sign.height) / 2));
      sign.dispose();
      canvas.drawLine(
        Offset(0, y),
        Offset(size.width, y),
        Paint()
          ..color = c.outline
          ..strokeWidth = 1.5,
      );
    }
    canvas.restore();
  }
}
