// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// How cells look where a condition holds, looks with names, and what is left
/// out of a calculation.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart' show readValue;
import 'core.dart';
import 'dialogs.dart';
import 'looks.dart';
import 'sheets.dart';

typedef Json = Map<String, dynamic>;

/// Looks that are offered under a name before the workbook has any.
List<(String, Map<String, String>)> readyLooks(Words words) => [
  (words.lookHeader, const {'bold': 'true', 'fill': 'gray', 'border_bottom': 'medium'}),
  (words.lookTotal, const {'bold': 'true', 'border_top': 'thin'}),
  (words.lookWarning, const {'color': 'red', 'fill': 'yellow'}),
];

/// What a condition can give.
List<(String, Map<String, String>)> _looks(Words words) => [
  (words.condRedText, const {'color': 'red'}),
  (words.condRed, const {'fill': 'red'}),
  (words.condYellow, const {'fill': 'yellow'}),
  (words.condGreen, const {'fill': 'green'}),
  (words.condBlue, const {'fill': 'blue'}),
  (words.condBold, const {'bold': 'true'}),
];

/// The conditions of a sheet, to be changed at once.
Future<void> askConditions(BuildContext context, SheetViewState sheet) => showDialog<void>(
  context: context,
  builder: (_) => _Conditions(sheet: sheet),
);

class _Conditions extends StatefulWidget {
  const _Conditions({required this.sheet});
  final SheetViewState sheet;

  @override
  State<_Conditions> createState() => _ConditionsState();
}

class _ConditionsState extends State<_Conditions> {
  Book get book => widget.sheet.book;
  List<Json> get _columns => widget.sheet.columns;
  List<Json> get _all => (widget.sheet.now['conditions'] as List).cast();

  /// The one being written; its id is null while it is new.
  bool _writing = false;
  String? _id;
  String? _column;
  String _how = 'less';
  late Map<String, String> _look = _looks(Words.of(context)).first.$2;
  final _value = TextEditingController();
  String? _wrong;

  @override
  void dispose() {
    _value.dispose();
    super.dispose();
  }

  void _new() {
    final at = widget.sheet.grid.range.left;
    setState(() {
      _writing = true;
      _id = _wrong = null;
      _column = at < _columns.length ? _columns[at]['id'] as String : _columns.firstOrNull?['id'] as String?;
      _how = _column == null ? 'formula' : 'less';
      _value.text = '';
    });
  }

  void _edit(Json c) => setState(() {
    _writing = true;
    _wrong = null;
    _id = c['id'] as String;
    _column = (c['columns'] as List).firstOrNull as String?;
    _how = 'formula';
    _value.text = c['text'] as String;
    _look = (c['style'] as Map).cast();
  });

  /// The formula a simple condition is.
  String _text() {
    final typed = _value.text.trim();
    if (_how == 'formula') return typed.startsWith('=') ? typed : '=$typed';
    final c = _columns.firstWhere((c) => c['id'] == _column);
    final name = c['written'] as String;
    final functions = (Core.ask('formula.functions', {'language': book.language}) as List).cast<Json>();
    String call(String id, List<String> all) =>
        '${functions.firstWhere((f) => f['id'] == id)['name']}(${all.join(book.language == 'hu' ? ';' : ',')})';
    if (_how == 'empty') return '=${call('is_blank', [name])}';
    final value = switch (c['kind']) {
      'number' => (readValue(book, 'number', typed) ?? '').replaceAll('.', book.language == 'hu' ? ',' : '.'),
      'date' || 'moment' => switch (readValue(book, 'date', typed)) {
        final d? => call('date', [for (final p in d.split('-')) '${int.parse(p)}']),
        null => '',
      },
      'truth' => call(readValue(book, 'truth', typed) == 'true' ? 'true' : 'false', const []),
      _ => '"${typed.replaceAll('"', '""')}"',
    };
    final sign = switch (_how) {
      'less' => '<',
      'more' => '>',
      'not' => '<>',
      _ => '=',
    };
    return '=$name$sign$value';
  }

  void _keep() {
    final words = Words.of(context);
    try {
      book.change({
        'what': 'set_condition',
        'id': _id,
        'sheet': widget.sheet.now['id'],
        'columns': [?_column],
        'text': _text(),
        'style': _look,
        'language': book.language,
      });
      setState(() => _writing = false);
    } on CoreError catch (e) {
      setState(() => _wrong = told(words, e));
    }
  }

  Widget _sample(Map<String, String> look, String text) {
    final dark = ColorScheme.of(context).brightness == Brightness.dark;
    final l = CellLook(look);
    return Container(
      color: l.fill(dark: dark),
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      child: Text(
        text,
        style: TextStyle(
          color: l.color(dark: dark),
          fontWeight: l.is_('bold') ? FontWeight.w700 : null,
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    final names = {for (final c in _columns) c['id']: c['name'] as String};
    return AlertDialog(
      title: Text(words.conditions),
      scrollable: true,
      content: SizedBox(
        width: 520,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .start,
          spacing: 10,
          children: _writing
              ? _written(words, names)
              : [
                  if (_all.isEmpty) Text(words.condNone),
                  for (final c in _all)
                    Row(
                      spacing: 8,
                      children: [
                        _sample((c['style'] as Map).cast(), 'Aa 12'),
                        Expanded(child: Text(c['text'] as String)),
                        Text(
                          names[(c['columns'] as List).firstOrNull] ?? words.condRow,
                          style: TextStyle(color: ColorScheme.of(context).onSurfaceVariant),
                        ),
                        IconButton(
                          tooltip: words.condEdit,
                          icon: const Icon(Icons.edit_outlined, size: 18),
                          onPressed: () => _edit(c),
                        ),
                        IconButton(
                          tooltip: words.condDelete,
                          icon: const Icon(Icons.delete_outline, size: 18),
                          onPressed: () => setState(() => book.change({'what': 'delete_condition', 'id': c['id']})),
                        ),
                      ],
                    ),
                  if (_all.length > 1) Text(words.condOrder),
                ],
        ),
      ),
      actions: _writing
          ? [
              TextButton(onPressed: () => setState(() => _writing = false), child: Text(words.cancel)),
              FilledButton(onPressed: _keep, child: Text(words.condKeep)),
            ]
          : [
              TextButton(onPressed: _new, child: Text(words.condNew)),
              FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close)),
            ],
    );
  }

  List<Widget> _written(Words words, Map<Object?, String> names) => [
    DropdownMenu<String?>(
      label: Text(words.condWhere),
      width: 300,
      initialSelection: _column,
      requestFocusOnTap: false,
      onSelected: (v) => setState(() {
        _column = v;
        if (v == null) _how = 'formula';
      }),
      dropdownMenuEntries: [
        for (final MapEntry(key: id, value: name) in names.entries) DropdownMenuEntry(value: id as String, label: name),
        DropdownMenuEntry(value: null, label: words.condRow),
      ],
    ),
    DropdownMenu<String>(
      key: ValueKey(_how),
      label: Text(words.condWhen),
      width: 300,
      initialSelection: _how,
      requestFocusOnTap: false,
      onSelected: (v) => setState(() {
        if (v == 'formula' && _how != 'formula') _value.text = '=';
        _how = v ?? _how;
      }),
      dropdownMenuEntries: [
        if (_column != null) ...[
          DropdownMenuEntry(value: 'less', label: words.condLess),
          DropdownMenuEntry(value: 'more', label: words.condMore),
          DropdownMenuEntry(value: 'is', label: words.condIs),
          DropdownMenuEntry(value: 'not', label: words.condNot),
          DropdownMenuEntry(value: 'empty', label: words.condEmpty),
        ],
        DropdownMenuEntry(value: 'formula', label: words.condFormula),
      ],
    ),
    if (_how != 'empty')
      TextField(
        controller: _value,
        autofocus: true,
        onChanged: (_) => _wrong == null ? null : setState(() => _wrong = null),
        onSubmitted: (_) => _keep(),
        decoration: InputDecoration(
          labelText: _how == 'formula' ? words.condFormulaIs : words.condValue,
          errorText: _wrong,
          errorMaxLines: 3,
        ),
      ),
    if (_how == 'empty' && _wrong != null) Text(_wrong!, style: TextStyle(color: ColorScheme.of(context).error)),
    Text(words.condLook),
    Wrap(
      spacing: 6,
      runSpacing: 6,
      children: [
        for (final (label, look) in _looks(words))
          ChoiceChip(
            label: _sample(look, label),
            selected: '$look' == '$_look',
            onSelected: (_) => setState(() => _look = look),
          ),
      ],
    ),
  ];
}

/// What was left out of a calculation: by a click one goes to a cell, and can
/// take it back in.
Future<void> showLeftOut(BuildContext context, SheetViewState sheet, {int? row, required int column}) =>
    showDialog<void>(
      context: context,
      builder: (_) => _LeftOut(sheet: sheet, row: row, column: column),
    );

class _LeftOut extends StatefulWidget {
  const _LeftOut({required this.sheet, required this.row, required this.column});
  final SheetViewState sheet;
  final int? row;
  final int column;

  @override
  State<_LeftOut> createState() => _LeftOutState();
}

class _LeftOutState extends State<_LeftOut> {
  late Json _is = _ask();

  Json _ask() => widget.sheet.book.ask('view.left_out', {
    'view': widget.sheet.view,
    'row': widget.row,
    'column': widget.column,
    'language': widget.sheet.book.language,
  }) as Json;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final some = (_is['some'] as List).cast<Json>();
    final count = _is['count'] as int;
    final with_ = _is['with'] as Json?;
    final small = TextStyle(fontSize: 12, color: colors.onSurfaceVariant);
    return AlertDialog(
      title: Text(words.leftOut(count)),
      scrollable: true,
      content: SizedBox(
        width: 480,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .start,
          children: [
            for (final c in some)
              ListTile(
                dense: true,
                contentPadding: EdgeInsets.zero,
                title: Text('${c['of'] ?? ''} · ${c['column']}'),
                subtitle: c['near'] == true ? null : Text(words.leftFar, style: small),
                onTap: c['row'] == null || c['seen'] == null
                    ? null
                    : () {
                        Navigator.pop(context);
                        widget.sheet.grid.go(c['row'] as int, c['seen'] as int);
                      },
                trailing: Row(
                  mainAxisSize: .min,
                  children: [
                    Text(c['hidden'] == true ? '•••' : '${c['value'] ?? words.leftEmpty}'),
                    if (!widget.sheet.book.readOnly && c['row'] != null && c['seen'] != null)
                      TextButton(
                        onPressed: () {
                          final (r, s) = (c['row'] as int, c['seen'] as int);
                          widget.sheet.book.act('view.style', {
                            'view': widget.sheet.view,
                            'at': {'top': r, 'left': s, 'bottom': r + 1, 'right': s + 1},
                            'level': 'cells',
                            'set': {'left_out': 'false'},
                          });
                          setState(() => _is = _ask());
                        },
                        child: Text(words.leftIn),
                      ),
                  ],
                ),
              ),
            if (count > some.length) Text(words.leftMore(count - some.length), style: small),
            if (count > 0)
              Padding(
                padding: const EdgeInsets.only(top: 12),
                child: Text(
                  with_ == null ? words.leftHidden : words.leftWith('${with_['shown'] ?? with_['why'] ?? ''}'),
                  style: with_ == null ? small : const TextStyle(fontWeight: FontWeight.w600),
                ),
              ),
          ],
        ),
      ),
      actions: [FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close))],
    );
  }
}
