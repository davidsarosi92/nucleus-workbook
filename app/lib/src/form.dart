// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// One row at a time, a field for each column, or those of a form the user
/// arranged.
library;

import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'columns.dart' show choicesFrom, from, readValue, showValue;
import 'core.dart';
import 'dialogs.dart';
import 'formed.dart';
import 'sheets.dart';

typedef Json = Map<String, dynamic>;

/// Opens at the selected row, or at a new one: below the last, or if [fresh].
Future<void> showForm(BuildContext context, SheetViewState sheet, {bool fresh = false}) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) => RowForm(sheet: sheet, fresh: fresh),
);

class RowForm extends StatefulWidget {
  const RowForm({super.key, required this.sheet, this.fresh = false});
  final SheetViewState sheet;
  final bool fresh;

  @override
  State<RowForm> createState() => _RowFormState();
}

class _RowFormState extends State<RowForm> {
  SheetViewState get s => widget.sheet;

  /// Null: a new one.
  late int? _row = !widget.fresh && s.grid.range.top < s.rows ? s.grid.range.top : null;
  final _fields = <String, TextEditingController>{};
  final _first = FocusNode();
  Timer? _soon;

  /// As they were read, to tell what was changed.
  Map<String, String> _had = {};

  /// Those a computed column has a value for.
  Map<String, String> _computed = {};

  /// And why there is none.
  Map<String, String> _reasons = {};
  Map<String, String> _wrong = {};
  String? _why;

  @override
  void initState() {
    super.initState();
    _read();
  }

  @override
  void dispose() {
    for (final c in _fields.values) {
      c.dispose();
    }
    _first.dispose();
    _soon?.cancel();
    super.dispose();
  }

  /// What is in the form: a column with what the user set for its field. What
  /// has to be filled in, and what is wrong, is there in any case.
  List<(Json, Json)> get _shown {
    final fields = ((s.now['form'] as Json?)?['fields'] as List?)?.cast<Json>();
    if (fields == null) return [for (final c in s.columns) (c, const {})];
    final by = {for (final c in s.columns) c['id']: c};
    final own = {for (final f in fields) f['column']};
    return [
      for (final f in fields)
        if (by[f['column']] case final c?) (c, f),
      for (final c in s.columns)
        if (!own.contains(c['id']) &&
            (_wrong.containsKey(c['id']) ||
                _row == null && c['formula'] == null && (c['rules'] as Json?)?['required'] == true))
          (c, const {}),
    ];
  }

  Map<String, String?> get _cells => {
    for (final MapEntry(:key, :value) in _had.entries)
      if (_fields[key]!.text != value) key: _fields[key]!.text.isEmpty ? null : _fields[key]!.text,
  };

  /// What the computed fields give follows what is typed.
  void _typed() {
    if (_computed.isEmpty) return;
    _soon?.cancel();
    _soon = Timer(const Duration(milliseconds: 150), _try);
  }

  void _try() {
    if (!mounted || s.book.working) return;
    try {
      final is_ = s.book.ask('view.try_row', {
        'view': s.view,
        'row': _row,
        'cells': _cells,
        'language': s.book.language,
      }) as Json;
      setState(() {
        for (final MapEntry(:key, :value) in is_.entries) {
          if (!_computed.containsKey(key)) continue;
          _computed[key] = (value as Json)['shown'] as String? ?? '';
          _reasons[key] = value['why'] as String? ?? '';
        }
      });
    } on CoreError {
      // It is told when it is to be kept.
    }
  }

  void _read() {
    _wrong = {};
    _why = null;
    _reasons = {};
    _soon?.cancel();
    final row = _row;
    final shown = row == null ? null : s.read(row, 1)?.firstOrNull?.$2;
    _had = {};
    _computed = {};
    for (final (i, c) in s.columns.indexed) {
      final id = c['id'] as String;
      if (c['formula'] != null) {
        _computed[id] = shown?[i] ?? '';
        continue;
      }
      // Typed as it would be, not as it looks. What is hidden stays so.
      final v = row == null ? '' : (shown?[i] == '•••' ? '•••' : s.whole(row, i) ?? '');
      _had[id] = v;
      (_fields[id] ??= TextEditingController()..addListener(_typed)).text = v;
    }
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _first.requestFocus();
    });
  }

  /// Whether what is shown may be changed: with some, only a new row.
  bool get _can => _row == null ? s.book.adds : !s.book.readOnly;

  bool get _changed => _had.entries.any((e) => _fields[e.key]!.text != e.value);

  /// Writes what was changed; false: something is wrong.
  bool _keep() {
    if (!_changed && _row != null) return true;
    final cells = _cells;
    if (_row == null && cells.values.every((v) => v == null)) return true;
    final words = Words.of(context);
    try {
      s.book.act('view.write_row', {'view': s.view, 'row': _row, 'cells': cells, 'how': s.how});
      return true;
    } on CoreError catch (e) {
      setState(() {
        final fields = e.values['fields'] as Map?;
        _wrong = {
          for (final MapEntry(:key, value: f as Map) in (fields ?? const {}).entries)
            key as String: toldBy(words, f['code'] as String, (f['with'] as Map).cast(), f['text'] as String),
        };
        _why = fields == null ? told(words, e) : null;
      });
      return false;
    }
  }

  void _go(int? to) {
    if (!_keep()) return;
    setState(() {
      _row = to;
      _read();
    });
    if (to != null) s.grid.go(to, 0);
  }

  void _close() {
    if (_keep()) Navigator.pop(context);
  }

  /// Leaves it, if what was typed may be lost.
  Future<void> _leave() async {
    final words = Words.of(context);
    if (_changed && await choose(context, words.formLose, words.formLoseText, [(words.formLoseIt, true)]) != true) {
      return;
    }
    if (mounted) Navigator.pop(context);
  }

  /// A new row that begins as this one.
  void _copy() {
    if (!_keep()) return;
    final was = {for (final k in _had.keys) k: _fields[k]!.text};
    setState(() {
      _row = null;
      _read();
      for (final MapEntry(:key, :value) in was.entries) {
        if (value != '•••' && !value.startsWith('=')) _fields[key]!.text = value;
      }
    });
  }

  Future<void> _delete() async {
    final words = Words.of(context), row = _row;
    if (row == null) return;
    final sure = await choose(context, words.formDelete, words.formDeleteText(row + 1), [(words.formDeleteIt, true)]);
    if (sure != true || !mounted) return;
    try {
      s.book.act('view.delete_rows', {'view': s.view, 'from': row, 'to': row + 1});
      setState(() {
        _row = s.rows == 0 ? null : row.clamp(0, s.rows - 1);
        _read();
      });
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
    }
  }

  Future<void> _arrange() async {
    if (!_keep()) return;
    await arrangeForm(context, s);
    if (mounted) setState(_read);
  }

  /// A day, and where the column has it the time.
  Future<void> _pick(String id, String kind) async {
    final text = _fields[id]!, now = DateTime.now();
    String? had;
    try {
      had = text.text.isEmpty ? null : readValue(s.book, kind, text.text);
    } on CoreError {
      // What is there is no date: it begins with today.
    }
    final at = DateTime.tryParse(had ?? '') ?? now;
    final day = await showDatePicker(
      context: context,
      initialDate: at,
      firstDate: DateTime(1),
      lastDate: DateTime(9999, 12, 31),
    );
    if (day == null || !mounted) return;
    var is_ = _iso(day);
    if (kind == 'moment') {
      final time = await showTimePicker(context: context, initialTime: TimeOfDay.fromDateTime(at));
      if (time == null || !mounted) return;
      is_ += ' ${_two(time.hour)}:${_two(time.minute)}:00';
    }
    text.text = showValue(s.book, kind, is_);
  }

  static String _two(int n) => '$n'.padLeft(2, '0');
  static String _iso(DateTime d) => '${'${d.year}'.padLeft(4, '0')}-${_two(d.month)}-${_two(d.day)}';

  /// What the rules of a column ask for.
  String? _asks(Json c, Json own, Words words) {
    final rules = c['rules'] as Json? ?? const {}, kind = c['kind'] as String;
    String of(String n) => showValue(s.book, kind, rules[n] as String);
    final range = switch ((rules['min'], rules['max'])) {
      (null, null) => null,
      (_, null) => words.formLeast(of('min')),
      (null, _) => words.formMost(of('max')),
      _ => words.formBetween(of('min'), of('max')),
    };
    final all = [?own['help'] as String?, if (rules['required'] == true) words.formRequired, ?range];
    return all.isEmpty ? null : all.join(' · ');
  }

  Widget _field(Json c, Json own, Words words, bool first) {
    final id = c['id'] as String, kind = c['kind'] as String;
    final rules = c['rules'] as Json? ?? const {};
    final name = own['label'] as String? ?? c['name'] as String;
    if (_computed[id] case final v?) {
      return InputDecorator(
        decoration: InputDecoration(
          labelText: name,
          helperText: switch (_reasons[id] ?? '') {
            '' => own['help'] as String? ?? words.formComputed,
            final why => why,
          },
          helperMaxLines: 3,
          enabled: false,
        ),
        child: Text(v.isEmpty ? ' ' : v),
      );
    }
    final text = _fields[id]!;
    final decoration = InputDecoration(
      labelText: name,
      helperText: _asks(c, own, words),
      helperMaxLines: 3,
      errorText: _wrong[id],
      errorMaxLines: 3,
      suffixIcon: !_can
          ? null
          : kind == 'date' || kind == 'moment'
          ? IconButton(
              tooltip: words.formPick,
              icon: const Icon(Icons.calendar_today_outlined, size: 18),
              onPressed: () => _pick(id, kind),
            )
          : from(c) == null
          ? null
          : PopupMenuButton<String>(
              tooltip: words.choicesShow,
              icon: const Icon(Icons.arrow_drop_down),
              constraints: const BoxConstraints(maxHeight: 320),
              onSelected: (v) => text.text = v,
              itemBuilder: (_) => [
                for (final v in choicesFrom(s.book, id, text.text == _had[id] ? '' : text.text))
                  PopupMenuItem(value: v, height: 36, child: Text(v)),
              ],
            ),
    );
    final choices = (rules['choices'] as List?)?.cast<String>() ?? const [];
    if (kind == 'truth' || choices.isNotEmpty) {
      final all = kind == 'truth'
          ? [
              for (final v in const ['true', 'false']) showValue(s.book, 'truth', v),
            ]
          : choices;
      return DropdownButtonFormField<String>(
        // Made anew with another row.
        key: ValueKey('$id $_row ${_had[id]}'),
        focusNode: first ? _first : null,
        isExpanded: true,
        initialValue: all.contains(text.text) ? text.text : '',
        decoration: decoration,
        items: [
          const DropdownMenuItem(value: '', child: Text('')),
          for (final v in all) DropdownMenuItem(value: v, child: Text(v)),
        ],
        onChanged: !_can ? null : (v) => text.text = v ?? '',
      );
    }
    return TextField(
      controller: text,
      focusNode: first ? _first : null,
      readOnly: !_can,
      minLines: 1,
      maxLines: kind == 'text' ? 4 : 1,
      keyboardType: switch (kind) {
        'number' => const TextInputType.numberWithOptions(signed: true, decimal: true),
        'date' || 'moment' => TextInputType.datetime,
        _ => null,
      },
      textInputAction: TextInputAction.next,
      decoration: decoration,
    );
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), theme = Theme.of(context);
    final row = _row, count = s.rows;
    // A telephone has no room around it.
    final narrow = MediaQuery.sizeOf(context).width < 600;
    var first = true;
    final arranges = !s.book.readOnly;
    final title = Row(
      children: [
        Expanded(
          child: Text(
            row == null ? words.formNew : words.formRow(row + 1, count),
            style: narrow ? theme.textTheme.titleMedium : null,
          ),
        ),
        IconButton(
          tooltip: words.formPrevious,
          icon: const Icon(Icons.chevron_left),
          onPressed: (row ?? count) > 0 ? () => _go((row ?? count) - 1) : null,
        ),
        IconButton(
          tooltip: words.formNext,
          icon: const Icon(Icons.chevron_right),
          onPressed: row != null && row + 1 < count ? () => _go(row + 1) : null,
        ),
        if (s.book.adds || arranges)
          PopupMenuButton<void Function()>(
            tooltip: words.formMore,
            onSelected: (f) => f(),
            itemBuilder: (_) => [
              if (row != null && s.book.adds) PopupMenuItem(value: _copy, child: Text(words.formCopy)),
              if (row != null && arranges) PopupMenuItem(value: _delete, child: Text(words.formDelete)),
              if (arranges) PopupMenuItem(value: _arrange, child: Text(words.formArrange)),
            ],
          ),
      ],
    );
    final fields = Column(
      mainAxisSize: .min,
      crossAxisAlignment: .stretch,
      spacing: 12,
      children: [
        for (final (c, own) in _shown) ...[
          if (own['heading'] case final String h)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(h, style: theme.textTheme.titleSmall?.copyWith(color: theme.colorScheme.primary)),
            ),
          () {
            final f = _field(c, own, words, first && c['formula'] == null);
            if (c['formula'] == null) first = false;
            return f;
          }(),
        ],
        if (_why case final w?) Text(w, style: TextStyle(color: theme.colorScheme.error)),
      ],
    );
    return CallbackShortcuts(
      bindings: {
        for (final meta in const [true, false])
          SingleActivator(LogicalKeyboardKey.enter, meta: meta, control: !meta): () => _go(null),
      },
      child: PopScope(
        canPop: false,
        onPopInvokedWithResult: (gone, _) => gone ? null : unawaited(_leave()),
        child: AlertDialog(
          insetPadding: narrow ? EdgeInsets.zero : const EdgeInsets.symmetric(horizontal: 40, vertical: 24),
          shape: narrow ? const RoundedRectangleBorder() : null,
          title: title,
          scrollable: true,
          content: SizedBox(width: narrow ? MediaQuery.sizeOf(context).width : 460, child: fields),
          actions: [
            TextButton(onPressed: _leave, child: Text(words.cancel)),
            if (s.book.adds) TextButton(onPressed: () => _go(null), child: Text(words.formKeepNew)),
            FilledButton(onPressed: _close, child: Text(!_can ? words.close : words.formKeep)),
          ],
        ),
      ),
    );
  }
}
