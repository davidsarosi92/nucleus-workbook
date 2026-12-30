// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Files of other programs: what is asked before they are taken in, and
/// before they are written.
library;

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';

/// Shows what a file would become. The answer is how it is to be taken in.
Future<Json?> askImport(BuildContext context, String path, String language, String column) => showDialog<Json>(
  context: context,
  builder: (_) => _Import(path: path, language: language, column: column),
);

class _Import extends StatefulWidget {
  const _Import({required this.path, required this.language, required this.column});
  final String path, language, column;

  @override
  State<_Import> createState() => _ImportState();
}

class _ImportState extends State<_Import> {
  late final Json _how = {'language': widget.language, 'column': widget.column, 'sheets': <String, dynamic>{}};
  Json? _is;
  CoreError? _wrong;
  bool _busy = false;
  int _now = 0;
  final _along = ScrollController();

  List<Json> get _sheets => (_is?['sheets'] as List? ?? const []).cast();

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) => _look(first: true));
  }

  @override
  void dispose() {
    _along.dispose();
    super.dispose();
  }

  Future<void> _look({bool first = false}) async {
    setState(() => _busy = true);
    try {
      final is_ = await Core.later('file.look', {'path': widget.path, 'how': _how}) as Json;
      if (!mounted) return;
      setState(() {
        _wrong = null;
        _is = is_;
        if (!first) return;
        // Empty and hidden sheets are left out unless they are wanted, if there are others.
        bool full(Json s) => s['rows'] as int > 0 && s['hidden'] != true;
        if (!_sheets.any(full)) return;
        for (final (i, s) in _sheets.indexed) {
          if (!full(s)) {
            _of(i)['leave'] = true;
            s['take'] = false;
          }
        }
        _now = _sheets.indexWhere(full);
      });
    } on CoreError catch (e) {
      if (mounted) setState(() => _wrong = e);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Json _of(int sheet) => (_how['sheets'] as Json).putIfAbsent('$sheet', () => <String, dynamic>{}) as Json;

  void _set(VoidCallback what) {
    what();
    _look();
  }

  Widget _choice<T>(String label, T? value, List<(T, String)> all, void Function(T) take) => Row(
    mainAxisSize: .min,
    spacing: 8,
    children: [
      Text(label),
      DropdownButton<T>(
        value: value,
        isDense: true,
        style: TextTheme.of(context).bodyMedium,
        items: [for (final (v, t) in all) DropdownMenuItem(value: v, child: Text(t))],
        onChanged: _busy ? null : (v) => _set(() => take(v as T)),
      ),
    ],
  );

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final csv = _is?['csv'] as Json?;
    final some = _sheets.any((s) => s['take'] == true);
    return AlertDialog(
      title: Text(words.importTitle(fileName(widget.path))),
      content: SizedBox(
        width: 900,
        height: 460,
        child: Column(
          crossAxisAlignment: .start,
          spacing: 10,
          children: [
            SizedBox(height: 2, child: _busy ? const LinearProgressIndicator() : null),
            if (_wrong case final e?) Text(told(words, e), style: TextStyle(color: colors.error)),
            if (csv != null)
              Wrap(
                spacing: 24,
                runSpacing: 8,
                children: [
                  _choice<String>(words.csvSeparator, csv['separator'] as String, [
                    (';', words.semicolon),
                    (',', words.comma),
                    ('\t', words.tabulator),
                    ('|', '|'),
                    if (!const [';', ',', '\t', '|'].contains(csv['separator']))
                      (csv['separator'] as String, csv['separator'] as String),
                  ], (v) => _how['separator'] = v),
                  _choice<String>(words.csvWritten, csv['written'] as String, const [
                    ('hu', '1234,5'),
                    ('en', '1234.5'),
                  ], (v) => _how['written'] = v),
                  _choice<String>(words.csvEncoding, csv['encoding'] as String, [
                    for (final e in {
                      'utf-8',
                      'windows-1250',
                      'windows-1252',
                      'iso-8859-2',
                      'utf-16le',
                      csv['encoding'] as String,
                    })
                      (e, e.toUpperCase()),
                  ], (v) => _how['encoding'] = v),
                ],
              ),
            if (_is != null)
              Expanded(
                child: Row(
                  crossAxisAlignment: .stretch,
                  spacing: 16,
                  children: [
                    if (_sheets.length > 1) SizedBox(width: 200, child: _list(colors)),
                    Expanded(child: _sheet(words, colors, _now)),
                  ],
                ),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(
          onPressed: _busy || _wrong != null || !some ? null : () => Navigator.pop(context, _how),
          child: Text(words.importDo),
        ),
      ],
    );
  }

  Widget _list(ColorScheme colors) => ListView.builder(
    itemCount: _sheets.length,
    itemBuilder: (_, i) => Material(
      color: i == _now ? colors.secondaryContainer : Colors.transparent,
      child: InkWell(
        onTap: () => setState(() => _now = i),
        child: Row(
          children: [
            Checkbox(
              value: _sheets[i]['take'] as bool,
              onChanged: (on) => setState(() {
                _of(i)['leave'] = !on!;
                _sheets[i]['take'] = on;
                _now = i;
              }),
            ),
            Expanded(child: Text(_sheets[i]['name'] as String, overflow: .ellipsis)),
          ],
        ),
      ),
    ),
  );

  Widget _sheet(Words words, ColorScheme colors, int i) {
    final s = _sheets[i];
    final columns = (s['columns'] as List).cast<Json>();
    final sample = (s['sample'] as List).cast<List<dynamic>>();
    final names = s['names'] as int?;
    // More are not looked through one by one.
    final seen = math.min(columns.length, 40);
    final out = [
      for (final MapEntry(key: code, value: n) in (s['left_out'] as Json).entries) ?_leftOut(words, code, n as int),
    ];
    final soft = TextStyle(color: colors.onSurfaceVariant, fontSize: 13);
    return Opacity(
      opacity: s['take'] == true ? 1 : 0.5,
      child: Column(
        crossAxisAlignment: .start,
        spacing: 8,
        children: [
          Row(
            spacing: 24,
            children: [
              _choice<int>(words.importNames, names ?? -1, [
                (-1, words.importNoNames),
                for (var n = 0; n < math.max(30, (names ?? 0) + 1); n++) (n, words.importRow(n + 1)),
              ], (n) => _of(i)['names'] = n < 0 ? null : n),
              Text(words.rowCount(s['rows'] as int), style: soft),
            ],
          ),
          if ((names ?? 0) > 0) Text(words.importAbove(names!), style: soft),
          Expanded(
            child: Scrollbar(
              controller: _along,
              thumbVisibility: true,
              child: SingleChildScrollView(
                controller: _along,
                scrollDirection: Axis.horizontal,
                child: SingleChildScrollView(
                  child: Table(
                    defaultColumnWidth: const FixedColumnWidth(150),
                    border: TableBorder.all(color: colors.outlineVariant),
                    children: [
                      TableRow(
                        decoration: BoxDecoration(color: colors.surfaceContainerHigh),
                        children: [for (final c in columns.take(seen)) _head(words, i, c)],
                      ),
                      for (final r in sample)
                        TableRow(
                          children: [
                            for (final (j, v) in r.take(seen).indexed)
                              Padding(
                                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                                child: Text(
                                  '${v ?? ''}',
                                  maxLines: 1,
                                  overflow: .ellipsis,
                                  textAlign: columns[j]['kind'] == 'number' ? TextAlign.right : TextAlign.left,
                                  style: const TextStyle(fontSize: 13),
                                ),
                              ),
                          ],
                        ),
                    ],
                  ),
                ),
              ),
            ),
          ),
          if (columns.length > seen) Text(words.importMore(columns.length - seen), style: soft),
          if (out.isNotEmpty) Text(words.importLeftOut(out.join(', ')), style: soft),
        ],
      ),
    );
  }

  Widget _head(Words words, int sheet, Json c) {
    final fits = (c['fits'] as List).cast<String>();
    final name = c['name'] as String;
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 4, 4, 2),
      child: Column(
        crossAxisAlignment: .start,
        children: [
          Text(
            name.trim().isEmpty ? '–' : name.replaceAll('\n', ' '),
            maxLines: 1,
            overflow: .ellipsis,
            style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 13),
          ),
          DropdownButton<String>(
            value: c['kind'] as String,
            isDense: true,
            isExpanded: true,
            underline: const SizedBox(),
            style: TextTheme.of(context).bodySmall,
            items: [for (final k in fits) DropdownMenuItem(value: k, child: Text(kindName(words, k)))],
            onChanged: _busy || fits.length < 2
                ? null
                : (k) => _set(() {
                    final kinds = _of(sheet).putIfAbsent('kinds', () => <String, dynamic>{}) as Json;
                    kinds['${c['at']}'] = k;
                  }),
          ),
        ],
      ),
    );
  }

  static String? _leftOut(Words words, String code, int n) => switch (code) {
    'formulas' => words.outFormulas(n),
    'merged' => words.outMerged(n),
    'conditions' => words.outConditions(n),
    'drawings' => words.outDrawings,
    'errors' => words.outErrors(n),
    'hidden_rows' => words.outHiddenRows(n),
    _ => null,
  };
}

/// What is to be written, and how; the answer is without the file's name.
class ToExport {
  const ToExport(this.kind, {this.separator = ';', this.all = true});
  final String kind, separator;
  final bool all;
  String get extension => switch (kind) {
    'excel' => 'xlsx',
    'csv' => 'csv',
    final k => k,
  };
}

/// Asks in what form a workbook, or the sheet that is seen, is to be written.
/// [narrowed]: not all of the sheet is seen.
Future<ToExport?> askExport(BuildContext context, {required String sheet, required bool narrowed}) =>
    showDialog<ToExport>(
      context: context,
      builder: (_) => _Export(sheet: sheet, narrowed: narrowed),
    );

class _Export extends StatefulWidget {
  const _Export({required this.sheet, required this.narrowed});
  final String sheet;
  final bool narrowed;

  @override
  State<_Export> createState() => _ExportState();
}

class _ExportState extends State<_Export> {
  String _kind = 'excel';
  String? _separator;
  late bool _all = !widget.narrowed;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    // What Excel opens rightly by a double click in that language.
    final separator = _separator ?? (words.localeName == 'hu' ? ';' : ',');
    Widget kind(String k, String title, String text) =>
        RadioListTile<String>(value: k, contentPadding: EdgeInsets.zero, title: Text(title), subtitle: Text(text));
    return AlertDialog(
      title: Text(words.exportTitle),
      scrollable: true,
      content: SizedBox(
        width: 460,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .start,
          children: [
            RadioGroup<String>(
              groupValue: _kind,
              onChanged: (k) => setState(() => _kind = k!),
              child: Column(
                children: [
                  kind('excel', 'Excel (.xlsx)', words.exportExcel),
                  kind('csv', 'CSV', words.exportCsv(widget.sheet)),
                  kind('json', 'JSON', words.exportJson(widget.sheet)),
                  kind('sql', 'SQL', words.exportSql(widget.sheet)),
                ],
              ),
            ),
            if (_kind == 'csv')
              Row(
                spacing: 8,
                children: [
                  Text(words.csvSeparator),
                  DropdownButton<String>(
                    value: separator,
                    isDense: true,
                    items: [
                      for (final (v, t) in [(';', words.semicolon), (',', words.comma), ('\t', words.tabulator)])
                        DropdownMenuItem(value: v, child: Text(t)),
                    ],
                    onChanged: (v) => setState(() => _separator = v),
                  ),
                ],
              ),
            if (_kind != 'excel' && widget.narrowed)
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                value: !_all,
                title: Text(words.exportSeen),
                onChanged: (on) => setState(() => _all = !on),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(
          onPressed: () => Navigator.pop(context, ToExport(_kind, separator: separator, all: _all)),
          child: Text(words.exportDo),
        ),
      ],
    );
  }
}
