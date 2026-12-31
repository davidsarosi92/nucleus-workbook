// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Asks how a sheet goes onto paper, and makes the PDF of it.
library;

import 'dart:io';
import 'dart:math';
import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'grid.dart' show CellRange;
import 'looks.dart';
import 'paper.dart';
import 'sheets.dart';
import 'states.dart' show momentOf;

/// How it is to be.
class PaperPlan {
  const PaperPlan({
    required this.title,
    required this.letter,
    required this.lying,
    required this.fit,
    required this.only,
    required this.print,
  });
  final String title;
  final bool letter, fit, only;
  final bool? lying;

  /// Not saved, but opened to be printed.
  final bool print;
}

/// [part]: some of it is selected, and may go alone.
Future<PaperPlan?> askPaper(BuildContext context, String name, {required bool print, bool part = false}) =>
    showDialog<PaperPlan>(
      context: context,
      builder: (_) => _Ask(name: name, part: part, print: print),
    );

/// The rows as they are seen, page by page.
Future<Uint8List> paperOf(BuildContext context, SheetViewState s, PaperPlan plan, String workbook) async {
  final words = Words.of(context);
  final now = momentOf(context, DateTime.now().millisecondsSinceEpoch);
  final wide = s.columns.length;
  final r = s.grid.range;
  final (top, end) = plan.only ? (r.top, min(r.bottom + 1, s.rows)) : (0, s.rows);
  final (left, right) = plan.only ? (min(r.left, wide), min(r.right + 1, wide)) : (0, wide);
  final columns = [
    for (var c = left; c < right; c++) PaperColumn(s.seen[c].name, s.grid.widthOf(c), right: s.seen[c].right),
  ];
  final rows = <PaperRow>[];
  final until = min(end, top + paperRows);
  for (var at = top; at < until; at += 500) {
    // The window goes on between them.
    await Future<void>.delayed(Duration.zero);
    for (final (_, cells, looks)
        in s.read(at, min(500, until - at)) ?? const <(String, List<String?>, List<CellLook>?)>[]) {
      rows.add((cells.sublist(left, right), looks?.sublist(left, right)));
    }
  }
  // Of a calculation sheet as far as something is in it.
  var used = right - left;
  if (s.free) {
    bool empty(int c) =>
        rows.every((r) => (r.$1[c] ?? '').isEmpty && !(r.$2?[c].set.keys.any((k) => k.startsWith('border_')) ?? false));
    while (used > 1 && empty(used - 1)) {
      used--;
    }
    for (final m in s.merged) {
      if (m.left - left < used) used = max(used, min(right, m.right + 1) - left);
    }
  }
  final foot = s.foot;
  return sheetPdf(
    SheetPaper(
      title: plan.title,
      under: [workbook, s.name, now, if (end > until) words.paperMore(paperRows)].join(' · '),
      page: words.paperPage('{page}', '{all}'),
      columns: columns.sublist(0, used),
      heads: !s.free,
      merged: [
        for (final m in s.merged)
          if (m.top >= top && m.left >= left) CellRange((m.top - top, m.left - left), (m.bottom - top, m.right - left)),
      ],
      rows: rows,
      rowHeight: s.rowHeight,
      frozen: plan.only ? 0 : s.frozen,
      // Below a part of the rows it would be the sum of others.
      foot: plan.only || foot.isEmpty
          ? const []
          : [for (var c = left; c < right; c++) foot.elementAtOrNull(c)?.wrong ?? true ? null : foot[c]!.text],
      letter: plan.letter,
      lying: plan.lying,
      fit: plan.fit,
    ),
  );
}

/// Whole, or as it was before.
Future<void> writeWhole(String path, Uint8List bytes) async {
  final part = File('$path.part');
  try {
    await part.writeAsBytes(bytes, flush: true);
    await part.rename(path);
  } on FileSystemException {
    if (part.existsSync()) part.deleteSync();
    rethrow;
  }
}

class _Ask extends StatefulWidget {
  const _Ask({required this.name, required this.part, required this.print});
  final String name;
  final bool part, print;

  @override
  State<_Ask> createState() => _AskState();
}

class _AskState extends State<_Ask> {
  late final _title = TextEditingController(text: widget.name);

  // Where paper is measured in inches.
  late bool _letter = const {'US', 'CA', 'MX', 'PH'}.contains(Localizations.localeOf(context).countryCode);
  bool? _lying;
  bool _fit = true, _only = false;

  @override
  void dispose() {
    _title.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(words.paperTitle),
      scrollable: true,
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            TextField(
              controller: _title,
              decoration: InputDecoration(labelText: words.paperName),
            ),
            Row(
              spacing: 12,
              children: [
                Expanded(
                  child: DropdownButtonFormField<bool>(
                    initialValue: _letter,
                    decoration: InputDecoration(labelText: words.paperSize),
                    items: const [
                      DropdownMenuItem(value: false, child: Text('A4')),
                      DropdownMenuItem(value: true, child: Text('Letter')),
                    ],
                    onChanged: (v) => _letter = v!,
                  ),
                ),
                Expanded(
                  flex: 2,
                  child: DropdownButtonFormField<String>(
                    initialValue: 'auto',
                    decoration: InputDecoration(labelText: words.paperLies),
                    items: [
                      DropdownMenuItem(value: 'auto', child: Text(words.paperAuto)),
                      DropdownMenuItem(value: 'stands', child: Text(words.paperStands)),
                      DropdownMenuItem(value: 'lies', child: Text(words.paperLying)),
                    ],
                    onChanged: (v) => _lying = v == 'auto' ? null : v == 'lies',
                  ),
                ),
              ],
            ),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(words.paperFit),
              value: _fit,
              onChanged: (on) => setState(() => _fit = on),
            ),
            if (widget.part)
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(words.paperOnly),
                value: _only,
                onChanged: (on) => setState(() => _only = on),
              ),
            Text(
              widget.print ? '${words.paperOpens} ${words.paperNote}' : words.paperNote,
              style: TextTheme.of(context).bodySmall,
            ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(
          onPressed: () => Navigator.pop(
            context,
            PaperPlan(
              title: _title.text.trim(),
              letter: _letter,
              lying: _lying,
              fit: _fit,
              only: _only,
              print: widget.print,
            ),
          ),
          child: Text(widget.print ? words.paperPrint : words.paperPdf),
        ),
      ],
    );
  }
}
