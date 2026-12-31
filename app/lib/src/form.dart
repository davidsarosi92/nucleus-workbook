// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// One row at a time, a field for each column.
library;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'columns.dart' show choicesFrom, from, showValue;
import 'core.dart';
import 'dialogs.dart';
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

  /// As they were read, to tell what was changed.
  Map<String, String> _had = {};

  /// Those a computed column has a value for.
  Map<String, String> _computed = {};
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
    super.dispose();
  }

  void _read() {
    _wrong = {};
    _why = null;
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
      (_fields[id] ??= TextEditingController()).text = v;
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
    final cells = {
      for (final MapEntry(:key, :value) in _had.entries)
        if (_fields[key]!.text != value) key: _fields[key]!.text.isEmpty ? null : _fields[key]!.text,
    };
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

  Widget _field(Json c, Words words, bool first) {
    final id = c['id'] as String, kind = c['kind'] as String;
    final rules = c['rules'] as Json? ?? const {};
    final name = c['name'] as String;
    if (_computed[id] case final v?) {
      return InputDecorator(
        decoration: InputDecoration(labelText: name, helperText: words.formComputed, enabled: false),
        child: Text(v.isEmpty ? ' ' : v),
      );
    }
    final text = _fields[id]!;
    final decoration = InputDecoration(
      labelText: name,
      helperText: rules['required'] == true ? words.formRequired : null,
      errorText: _wrong[id],
      errorMaxLines: 3,
      suffixIcon: from(c) == null || !_can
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
      textInputAction: TextInputAction.next,
      decoration: decoration,
    );
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    final row = _row, count = s.rows;
    var first = true;
    return CallbackShortcuts(
      bindings: {
        for (final meta in const [true, false])
          SingleActivator(LogicalKeyboardKey.enter, meta: meta, control: !meta): () => _go(null),
      },
      child: AlertDialog(
        title: Row(
          children: [
            Expanded(child: Text(row == null ? words.formNew : words.formRow(row + 1, count))),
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
          ],
        ),
        scrollable: true,
        content: SizedBox(
          width: 460,
          child: Column(
            mainAxisSize: .min,
            crossAxisAlignment: .stretch,
            spacing: 12,
            children: [
              for (final c in s.columns)
                () {
                  final f = _field(c, words, first && c['formula'] == null);
                  if (c['formula'] == null) first = false;
                  return f;
                }(),
              if (_why case final w?) Text(w, style: TextStyle(color: ColorScheme.of(context).error)),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
          if (s.book.adds) TextButton(onPressed: () => _go(null), child: Text(words.formKeepNew)),
          FilledButton(onPressed: _close, child: Text(!_can ? words.close : words.formKeep)),
        ],
      ),
    );
  }
}
