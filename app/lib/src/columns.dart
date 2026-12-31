// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// What a column holds, what may be put into it, and which of its rows are
/// seen: the questions about these.
library;

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'core.dart';
import 'dialogs.dart';

typedef Json = Map<String, dynamic>;

const kinds = ['text', 'number', 'date', 'moment', 'truth', 'choice'];

/// Those whose values have a least and a greatest.
bool ordered(String kind) => const {'number', 'date', 'moment'}.contains(kind);

String kindName(Words words, String kind) => switch (kind) {
  'number' => words.kindNumber,
  'date' => words.kindDate,
  'moment' => words.kindMoment,
  'truth' => words.kindTruth,
  'choice' => words.kindChoice,
  _ => words.kindText,
};

/// What was typed, in the one form of values; null if nothing was.
String? readValue(Book book, String kind, String text) => text.trim().isEmpty
    ? null
    : Core.ask('value.read', {'language': book.language, 'kind': kind, 'text': text}) as String;

String showValue(Book book, String kind, String? value) =>
    value == null ? '' : Core.ask('value.show', {'language': book.language, 'kind': kind, 'value': value}) as String;

class _Frame extends StatelessWidget {
  const _Frame({required this.title, required this.children, required this.done, this.more = const []});
  final String title;
  final List<Widget> children, more;
  final VoidCallback? done;

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: Text(title),
    scrollable: true,
    content: SizedBox(
      width: 420,
      child: Column(mainAxisSize: .min, crossAxisAlignment: .start, spacing: 12, children: children),
    ),
    actions: [
      ...more,
      TextButton(onPressed: () => Navigator.pop(context), child: Text(Words.of(context).cancel)),
      FilledButton(onPressed: done, child: Text(Words.of(context).ok)),
    ],
  );
}

/// Asks what a column is to hold, and shows what would become of its values.
/// The answer is the kind, or the row of the first cell in the way.
Future<Object?> askKind(BuildContext context, Book book, int view, Json column) => showDialog<Object>(
  context: context,
  builder: (_) => _Kind(book: book, view: view, column: column),
);

class _Kind extends StatefulWidget {
  const _Kind({required this.book, required this.view, required this.column});
  final Book book;
  final int view;
  final Json column;

  @override
  State<_Kind> createState() => _KindState();
}

class _KindState extends State<_Kind> {
  late final String _had = widget.column['kind'] as String;
  late String _kind = _had;
  Json? _would;
  CoreError? _wrong;
  bool _busy = false;

  Future<void> _try(String kind) async {
    setState(() {
      _kind = kind;
      _would = null;
      _wrong = null;
      _busy = true;
    });
    try {
      final would = await widget.book.askLater('view.preview_kind', {
        'view': widget.view,
        'column': widget.column['id'],
        'kind': kind,
        'language': widget.book.language,
      });
      if (mounted && kind == _kind) setState(() => _would = would as Json);
    } on CoreError catch (e) {
      if (mounted && kind == _kind) setState(() => _wrong = e);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final some = (_would?['some'] as List?)?.cast<List<dynamic>>() ?? const [];
    final cells = (_wrong?.values['cells'] as List?)?.cast<Json>() ?? const [];
    final count = _wrong?.values['count'] as int? ?? 0;
    return _Frame(
      title: words.kindOf(widget.column['name'] as String),
      done: _kind == _had || _busy || _wrong != null || _would == null ? null : () => Navigator.pop(context, _kind),
      more: [
        if (cells.isNotEmpty)
          TextButton(onPressed: () => Navigator.pop(context, cells.first['row'] as int), child: Text(words.goToFirst)),
      ],
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final k in kinds)
              ChoiceChip(
                label: Text(kindName(words, k)),
                selected: k == _kind,
                onSelected: _busy ? null : (_) => _try(k),
              ),
          ],
        ),
        if (_busy) const LinearProgressIndicator(),
        if (_would != null && _kind != _had) ...[
          Text(some.isEmpty ? words.kindNothing : words.kindFine(_would!['count'] as int)),
          for (final s in some)
            Text(
              s[0] == s[1] ? '${s[0]}' : '${s[0]}  →  ${s[1] ?? ''}',
              maxLines: 1,
              overflow: .ellipsis,
              style: TextStyle(color: colors.onSurfaceVariant),
            ),
        ],
        if (_wrong case final e?) ...[
          Text(cells.isEmpty ? told(words, e) : words.kindWrong(count), style: TextStyle(color: colors.error)),
          for (final c in cells.take(6))
            Text(
              words.rowHas((c['row'] as int) + 1, '${(c['with'] as Json)['typed']}'),
              maxLines: 1,
              overflow: .ellipsis,
            ),
          if (count > 6) const Text('…'),
        ],
      ],
    );
  }
}

/// The column of another sheet that has every value of this one.
String? from(Json column) => column['formula'] == null ? ((column['rules'] as Json?)?['from'] as String?) : null;

/// What can be chosen in such a column.
List<String> choicesFrom(Book book, String column, String sought) =>
    ((book.ask('column.choices', {'column': column, 'sought': sought, 'language': book.language}) as Json)['values']
            as List)
        .cast();

/// Asks for the rules of a column until they are taken.
Future<void> askRules(BuildContext context, Book book, Json column) => showDialog<void>(
  context: context,
  builder: (_) => _Rules(book: book, column: column),
);

class _Rules extends StatefulWidget {
  const _Rules({required this.book, required this.column});
  final Book book;
  final Json column;

  @override
  State<_Rules> createState() => _RulesState();
}

class _RulesState extends State<_Rules> {
  String get kind => widget.column['kind'] as String;
  Json get rules => widget.column['rules'] as Json;
  late bool _required = rules['required'] == true;
  late final _min = TextEditingController(text: showValue(widget.book, kind, rules['min'] as String?));
  late final _max = TextEditingController(text: showValue(widget.book, kind, rules['max'] as String?));
  late final _choices = TextEditingController(text: ((rules['choices'] as List?) ?? const []).join('\n'));
  late String? _from = rules['from'] as String?;
  String? _wrong;

  /// What was wrong is being corrected.
  void _again() => _wrong == null ? null : setState(() => _wrong = null);

  /// The columns of other sheets it can have its values from.
  late final List<(String, String)> _others = [
    if (kind != 'choice' && kind != 'truth')
      for (final s in widget.book.sheets)
        if (!(s['columns'] as List).any((c) => (c as Json)['id'] == widget.column['id']))
          for (final c in (s['columns'] as List).cast<Json>())
            if (c['kind'] == kind || kind == 'text' && c['kind'] == 'choice')
              (c['id'] as String, '${s['name']}: ${c['name']}'),
  ];

  @override
  void dispose() {
    for (final c in [_min, _max, _choices]) {
      c.dispose();
    }
    super.dispose();
  }

  void _done() {
    try {
      final choices = {
        for (final c in _choices.text.split('\n'))
          if (c.trim().isNotEmpty) c.trim(),
      };
      widget.book.change({
        'what': 'set_rules',
        'column': widget.column['id'],
        'rules': {
          'required': _required,
          if (ordered(kind)) ...{
            'min': readValue(widget.book, kind, _min.text),
            'max': readValue(widget.book, kind, _max.text),
          },
          if (kind == 'choice') 'choices': choices.toList(),
          'from': ?_from,
        },
      });
      Navigator.pop(context);
    } on CoreError catch (e) {
      setState(() => _wrong = told(Words.of(context), e));
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return _Frame(
      title: words.rulesOf(widget.column['name'] as String),
      done: _done,
      children: [
        CheckboxListTile(
          value: _required,
          onChanged: (v) => setState(() => _required = v!),
          title: Text(words.ruleRequired),
          controlAffinity: ListTileControlAffinity.leading,
          contentPadding: EdgeInsets.zero,
        ),
        if (ordered(kind)) FromTo(from: _min, to: _max, done: _done, changed: _again),
        if (kind == 'choice')
          TextField(
            controller: _choices,
            onChanged: (_) => _again(),
            minLines: 5,
            maxLines: 12,
            decoration: InputDecoration(labelText: words.ruleChoices, border: const OutlineInputBorder()),
          ),
        if (_others.isNotEmpty)
          DropdownMenu<String?>(
            label: Text(words.ruleFrom),
            width: 360,
            menuHeight: 320,
            initialSelection: _from,
            requestFocusOnTap: false,
            onSelected: (v) => setState(() => _from = v),
            dropdownMenuEntries: [
              DropdownMenuEntry(value: null, label: words.ruleFromNone),
              for (final (id, name) in _others) DropdownMenuEntry(value: id, label: name),
            ],
          ),
        if (_from != null) Text(words.ruleFromHint, style: TextTheme.of(context).bodySmall),
        if (_wrong case final w?) Text(w, style: TextStyle(color: ColorScheme.of(context).error)),
        Text(words.rulesFromNow, style: TextTheme.of(context).bodySmall),
      ],
    );
  }
}

/// The least and the greatest.
class FromTo extends StatelessWidget {
  const FromTo({super.key, required this.from, required this.to, required this.done, required this.changed});
  final TextEditingController from, to;
  final VoidCallback done, changed;

  @override
  Widget build(BuildContext context) => Row(
    spacing: 12,
    children: [
      for (final (c, label) in [(from, Words.of(context).atLeast), (to, Words.of(context).atMost)])
        Expanded(
          child: TextField(
            controller: c,
            onChanged: (_) => changed(),
            onSubmitted: (_) => done(),
            decoration: InputDecoration(labelText: label),
          ),
        ),
    ],
  );
}

/// Asks which rows are seen by a column; the tests of it, or null if it was
/// left.
Future<List<Json>?> askFilter(BuildContext context, Book book, int view, Json column, List<Json> had) =>
    showDialog<List<Json>>(
      context: context,
      builder: (_) => _Filter(book: book, view: view, column: column, had: had),
    );

class _Filter extends StatefulWidget {
  const _Filter({required this.book, required this.view, required this.column, required this.had});
  final Book book;
  final int view;
  final Json column;
  final List<Json> had;

  @override
  State<_Filter> createState() => _FilterState();
}

class _FilterState extends State<_Filter> {
  static const _limit = 500;
  String get kind => widget.column['kind'] as String;
  Json? _had(String test) => widget.had.where((f) => f['is'] == test).firstOrNull;
  late final _text = TextEditingController(text: _had('containing')?['text'] as String? ?? '');
  late final _min = TextEditingController(text: showValue(widget.book, kind, _had('between')?['min'] as String?));
  late final _max = TextEditingController(text: showValue(widget.book, kind, _had('between')?['max'] as String?));
  late final Json _different = widget.book.ask('view.different', {
    'view': widget.view,
    'column': widget.column['id'],
    'language': widget.book.language,
    'limit': _limit,
  }) as Json;
  late final List<Json> _values = (_different['values'] as List).cast();

  /// Those not wanted; null while all are, whatever comes.
  late final Set<String?> _out = {
    if (_had('one_of') case final f?)
      for (final v in _values)
        if (!(f['values'] as List).contains(v['value'])) v['value'] as String?,
  };
  String? _wrong;

  /// What was wrong is being corrected.
  void _again() => _wrong == null ? null : setState(() => _wrong = null);

  @override
  void dispose() {
    for (final c in [_text, _min, _max]) {
      c.dispose();
    }
    super.dispose();
  }

  void _done() {
    try {
      final id = widget.column['id'];
      final (min, max) = (readValue(widget.book, kind, _min.text), readValue(widget.book, kind, _max.text));
      Navigator.pop(context, <Json>[
        if (_text.text.isNotEmpty) {'column': id, 'is': 'containing', 'text': _text.text},
        if (min != null || max != null) {'column': id, 'is': 'between', 'min': min, 'max': max},
        if (_out.isNotEmpty)
          {
            'column': id,
            'is': 'one_of',
            'values': [
              for (final v in _values)
                if (!_out.contains(v['value'])) v['value'],
            ],
          },
      ]);
    } on CoreError catch (e) {
      setState(() => _wrong = told(Words.of(context), e));
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return _Frame(
      title: words.filterOf(widget.column['name'] as String),
      done: _values.isNotEmpty && _out.length == _values.length ? null : _done,
      more: [
        if (widget.had.isNotEmpty)
          TextButton(onPressed: () => Navigator.pop(context, <Json>[]), child: Text(words.clearFilter)),
      ],
      children: [
        if (ordered(kind))
          FromTo(from: _min, to: _max, done: _done, changed: _again)
        else if (kind != 'truth')
          TextField(
            controller: _text,
            autofocus: true,
            onSubmitted: (_) => _done(),
            decoration: InputDecoration(labelText: words.containing),
          ),
        if (_wrong case final w?) Text(w, style: TextStyle(color: ColorScheme.of(context).error)),
        CheckboxListTile(
          dense: true,
          tristate: true,
          contentPadding: EdgeInsets.zero,
          controlAffinity: ListTileControlAffinity.leading,
          value: _out.isEmpty
              ? true
              : _out.length == _values.length
              ? false
              : null,
          onChanged: (_) => setState(
            () => _out.isEmpty ? _out.addAll([for (final v in _values) v['value'] as String?]) : _out.clear(),
          ),
          title: Text(words.allValues),
        ),
        SizedBox(
          height: math.min(240, _values.length * 32),
          width: 420,
          child: ListView.builder(
            itemCount: _values.length,
            itemExtent: 32,
            itemBuilder: (context, i) {
              final v = _values[i], value = v['value'] as String?;
              return CheckboxListTile(
                dense: true,
                visualDensity: VisualDensity.compact,
                contentPadding: EdgeInsets.zero,
                controlAffinity: ListTileControlAffinity.leading,
                value: !_out.contains(value),
                onChanged: (on) => setState(() => on! ? _out.remove(value) : _out.add(value)),
                title: Text(v['shown'] as String? ?? words.emptyCells, maxLines: 1, overflow: .ellipsis),
                secondary: Text('${v['count']}'),
              );
            },
          ),
        ),
        if (_different['all'] != true) Text(words.firstValues(_limit), style: TextTheme.of(context).bodySmall),
      ],
    );
  }
}
