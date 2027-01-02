// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A page with places for a row's values: an offer, a delivery note, labels.
/// It is written here, seen as it will be printed, and filled by rows.
library;

import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:flutter/services.dart' show ByteData, FontLoader, Uint8List;
import 'package:material_ui/material_ui.dart';
import 'package:pdf/pdf.dart';

import '../l10n/words.dart';
import 'carrier_native.dart' if (dart.library.js_interop) 'carrier_web.dart' as carrier;
import 'columns.dart' show Json;
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';
import 'paper.dart';
import 'sheets.dart';

/// Rows that are printed at once.
const _most = 5000;
const _mm = 72 / 25.4;

/// Sizes of labels as they are sold, in millimetres; the first is a whole page.
const _presets = {
  'page': (1, 1, 20.0, 20.0, 0.0, 0.0),
  '24': (3, 8, 0.0, 0.5, 0.0, 0.0),
  '21': (3, 7, 7.25, 15.15, 2.5, 0.0),
  '14': (2, 7, 4.65, 15.15, 2.5, 0.0),
  '8': (2, 4, 4.65, 13.1, 2.5, 0.0),
  // On the Letter size; the others are for A4.
  '30': (3, 10, 4.76, 12.7, 3.17, 0.0),
};

typedef PageText = ({double x, double y, String text, double size, bool strong});
typedef PageRule = ({double x, double y, double wide});

/// One sheet of paper, in points from its top left.
class PageDrawing {
  final texts = <PageText>[];
  final rules = <PageRule>[];
}

/// What stands where.
class PageLayout {
  PageLayout(this.form, this.pen);
  final Json form;
  final Pen pen;

  /// Rows that had more than their label holds.
  int cut = 0;
  double _of(String name) => (form[name] as num? ?? 0) * _mm;
  int get across => form['across'] as int;
  int get down => form['down'] as int;

  (double, double) get size {
    final p = form['paper'] == 'letter' ? PdfPageFormat.letter : PdfPageFormat.a4;
    return form['lying'] == true ? (p.height, p.width) : (p.width, p.height);
  }

  /// Of one label.
  (double, double) get label => (
    (size.$1 - 2 * _of('margin_x') - (across - 1) * _of('gap_x')) / across,
    (size.$2 - 2 * _of('margin_y') - (down - 1) * _of('gap_y')) / down,
  );

  /// Where the [n]th on a sheet begins.
  (double, double) corner(int n) => (
    _of('margin_x') + (n % across) * (label.$1 + _of('gap_x')),
    _of('margin_y') + (n ~/ across) * (label.$2 + _of('gap_y')),
  );

  List<PageDrawing> lay(List<List<String?>> rows) {
    final blocks = (form['blocks'] as List).cast<Json>(), pages = <PageDrawing>[], each = across * down;
    final pad = _of('pad');
    final (wide, high) = label;
    cut = 0;
    for (final (n, row) in rows.indexed) {
      if (n % each == 0) pages.add(PageDrawing());
      final (left, top) = corner(n % each);
      final x = left + pad, room = wide - 2 * pad, end = top + high - pad;
      var y = top + pad, full = false;
      // A page of its own goes on on another; a label ends at its edge.
      bool fits(double tall) {
        if (y + tall <= end + 0.01) return true;
        if (each > 1) return !(full = true);
        pages.add(PageDrawing());
        y = top + pad;
        return true;
      }

      for (final (i, b) in blocks.indexed) {
        if (full) break;
        final size = (b['size'] as num? ?? 11).toDouble(), line = size * 1.25;
        if (b['is'] == 'line' || b['is'] == 'space') {
          if (!fits(line)) break;
          if (b['is'] == 'line') pages.last.rules.add((x: x, y: y + line / 2, wide: room));
          y += line;
          continue;
        }
        final text = row[i];
        if (text == null) continue;
        final strong = b['bold'] == true, font = pen.of(null, strong: strong);
        for (final l in pen.lines(font, text, size, room, 100000)) {
          if (!fits(line)) break;
          final at = switch (b['align']) {
            'right' => x + room - pen.wide(font, l, size),
            'center' => x + (room - pen.wide(font, l, size)) / 2,
            _ => x,
          };
          if (l.isNotEmpty) pages.last.texts.add((x: at, y: y + line * 0.78, text: l, size: size, strong: strong));
          y += line;
        }
      }
      if (full) cut++;
    }
    return pages;
  }
}

/// Apart from the window; and how many labels did not hold everything.
Future<(Uint8List, int)> pagesPdf(Json form, List<List<String?>> rows, List<ByteData> fonts) => carrier.apart(() async {
  final doc = PdfDocument(), pen = Pen(doc, fonts), layout = PageLayout(form, pen);
  final (width, height) = layout.size;
  final ink = PdfColor.fromInt(0xff1f2328);
  for (final p in layout.lay(rows)) {
    final g = PdfPage(doc, pageFormat: PdfPageFormat(width, height)).getGraphics();
    for (final r in p.rules) {
      g
        ..setStrokeColor(ink)
        ..setLineWidth(0.6)
        ..drawLine(r.x, height - r.y, r.x + r.wide, height - r.y)
        ..strokePath();
    }
    g.setFillColor(ink);
    for (final t in p.texts) {
      g.drawString(pen.of(null, strong: t.strong), t.size, t.text, t.x, height - t.y);
    }
  }
  return (await doc.save(), layout.cut);
});

/// The same letters for the window, so that it shows what is printed.
Future<List<ByteData>> _letters() => _loaded ??= () async {
  final fonts = await paperFonts();
  await (FontLoader('Workbook paper')..addFont(Future.value(fonts[0]))).load();
  await (FontLoader('Workbook paper strong')..addFont(Future.value(fonts[1]))).load();
  return fonts;
}();
Future<List<ByteData>>? _loaded;

/// Opens a page of the sheet's, or a new one.
Future<void> showPage(BuildContext context, SheetViewState sheet, [Json? page]) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) => PageEditor(sheet: sheet, page: page),
);

class _Block {
  _Block(this.is_, String text, {this.size = 11, this.bold = false, this.align = 'left'})
    : text = TextEditingController(text: text);
  _Block.of(Json b)
    : this(
        b['is'] as String? ?? 'text',
        b['text'] as String? ?? '',
        size: (b['size'] as num? ?? 11).toDouble(),
        bold: b['bold'] == true,
        align: b['align'] as String? ?? 'left',
      );
  final String is_;
  final TextEditingController text;
  double size;
  bool bold;
  String align;
  Json get form => {'is': is_, 'text': text.text, 'size': size, 'bold': bold, 'align': align};
}

class PageEditor extends StatefulWidget {
  const PageEditor({super.key, required this.sheet, this.page});
  final SheetViewState sheet;
  final Json? page;

  @override
  State<PageEditor> createState() => _PageEditorState();
}

class _PageEditorState extends State<PageEditor> {
  SheetViewState get s => widget.sheet;
  Words get words => Words.of(context);
  String? _id;
  late final _name = TextEditingController(text: widget.page?['name'] as String? ?? '');
  late Json _form;
  late final List<_Block> _blocks;
  late bool _all;
  bool _busy = false, _own = false;
  List<ByteData>? _fonts;
  Pen? _pen;
  PageLayout? _layout;
  PageDrawing? _seen;
  String? _wrong;

  /// Of all that was printed last.
  int _cut = 0;

  /// For the four sizes of one's own, and within a label.
  late final Map<String, TextEditingController> _sizes;

  @override
  void initState() {
    super.initState();
    _id = widget.page?['id'] as String?;
    final columns = (s.now['columns'] as List).cast<Json>().map((c) => c['name'] as String).toList();
    String named(String n) => '{$n}';
    _form =
        (widget.page?['form'] as Json?) ??
        {
          'paper': s.letterPaper ? 'letter' : 'a4',
          ..._preset(s.letterPaper ? '30' : '24'),
          'blocks': [
            for (final (i, c) in columns.take(4).indexed) {'text': named(c), 'size': i == 0 ? 13 : 10, 'bold': i == 0},
          ],
        };
    _blocks = [for (final b in (_form['blocks'] as List).cast<Json>()) _Block.of(b)];
    _own = _presetOf() == null;
    _sizes = {
      for (final n in ['across', 'down', 'margin_x', 'margin_y', 'gap_x', 'gap_y', 'pad'])
        n: TextEditingController(text: '${_form[n] ?? 0}'),
    };
    final r = s.grid.range;
    _all = r.top == r.bottom || r.top >= s.rows;
    unawaited(
      _letters().then((f) {
        if (!mounted) return;
        _fonts = f;
        _pen = Pen(PdfDocument(), f);
        _look();
      }),
    );
  }

  @override
  void dispose() {
    _name.dispose();
    for (final b in _blocks) {
      b.text.dispose();
    }
    for (final c in _sizes.values) {
      c.dispose();
    }
    super.dispose();
  }

  static Json _preset(String name) {
    final (across, down, mx, my, gx, gy) = _presets[name]!;
    return {
      'across': across,
      'down': down,
      'margin_x': mx,
      'margin_y': my,
      'gap_x': gx,
      'gap_y': gy,
      'pad': switch (name) {
        'page' => 0,
        '30' => 2.5,
        _ => 4,
      },
    };
  }

  String? _presetOf() {
    for (final k in _presets.keys) {
      if (_preset(k).entries.every((e) => e.value == _form[e.key])) return k;
    }
    return null;
  }

  Json get _whole => {
    ..._form,
    'blocks': [for (final b in _blocks) b.form],
  };

  (int, int) get _rows {
    final r = s.grid.range;
    return _all ? (0, s.rows) : (r.top, min(r.bottom + 1, s.rows));
  }

  List<List<String?>> _filled(int from, int count) => [
    for (final r in s.book.ask('page.fill', {
      'view': s.view,
      'form': _whole,
      'from': from,
      'count': count,
      'language': s.book.language,
    }) as List)
      (r as List).cast<String?>(),
  ];

  /// As it will be, of the first rows.
  void _look() {
    final pen = _pen;
    if (pen == null) return;
    try {
      final layout = PageLayout(_whole, pen);
      final (from, to) = _rows;
      final n = min(to - from, layout.across * layout.down);
      // Without rows its places are seen by their names.
      final rows = n > 0
          ? _filled(from, n)
          : [
              [for (final b in _blocks) b.text.text],
            ];
      final pages = layout.lay(rows);
      setState(() {
        _layout = layout;
        _seen = pages.firstOrNull;
        _wrong = null;
        _cut = layout.cut;
      });
    } on CoreError catch (e) {
      setState(() => _wrong = told(words, e));
    }
  }

  void _set(Json to) {
    setState(() => _form = {..._form, ...to});
    _look();
  }

  void _sized(String name, String text) {
    final n = num.tryParse(text.replaceAll(',', '.'));
    if (n == null) return;
    _set({name: name == 'across' || name == 'down' ? n.round() : n.toDouble()});
  }

  bool _save() {
    try {
      final done = s.book.change({
        'what': 'set_page',
        'id': _id,
        'sheet': s.now['id'],
        'name': _name.text,
        'form': _whole,
      });
      _id = done.first;
      return true;
    } on CoreError catch (e) {
      tell(context, e);
      return false;
    }
  }

  Future<void> _print({required bool print}) async {
    final (from, end) = _rows;
    final to = min(end, from + _most);
    final name = _name.text.trim().isEmpty ? s.name : _name.text.trim();
    final path = print ? null : await Files.of.toSave(name.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' '), 'pdf');
    if (!mounted || !print && path == null) return;
    setState(() => _busy = true);
    try {
      final rows = <List<String?>>[];
      for (var at = from; at < to; at += 500) {
        await Future<void>.delayed(Duration.zero);
        rows.addAll(_filled(at, min(500, to - at)));
      }
      final (pdf, cut) = await pagesPdf(_whole, rows, _fonts!);
      if (mounted) setState(() => _cut = cut);
      path == null ? await Files.of.print(name, pdf) : await writeWhole(path, pdf);
      if (path != null) await Files.of.given(path);
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
    } on IOException catch (e) {
      if (mounted) await tell(context, CoreError('$e', 'io'));
    }
    if (mounted) setState(() => _busy = false);
  }

  void _insert(_Block b, String name) {
    final at = b.text.selection.isValid ? b.text.selection : TextSelection.collapsed(offset: b.text.text.length);
    final put = '{$name}';
    b.text.value = TextEditingValue(
      text: b.text.text.replaceRange(at.start, at.end, put),
      selection: TextSelection.collapsed(offset: at.start + put.length),
    );
    _look();
  }

  Widget _block(int i) {
    final b = _blocks[i], colors = ColorScheme.of(context);
    Widget icon(IconData i, String tip, VoidCallback? press, {bool on = false}) => IconButton(
      visualDensity: .compact,
      tooltip: tip,
      style: on ? IconButton.styleFrom(backgroundColor: colors.secondaryContainer) : null,
      icon: Icon(i, size: 17),
      onPressed: press,
    );
    final sizes = {8.0, 10.0, 11.0, 13.0, 16.0, 20.0, 28.0, 40.0, b.size}.toList()..sort();
    void now(VoidCallback f) {
      f();
      _look();
    }

    final all = [for (final c in (s.now['columns'] as List).cast<Json>()) c['name'] as String, words.pageToday];
    return Padding(
      key: ObjectKey(b),
      padding: const EdgeInsets.only(bottom: 10),
      child: Column(
        crossAxisAlignment: .stretch,
        children: [
          if (b.is_ == 'text')
            TextField(
              controller: b.text,
              maxLines: null,
              onChanged: (_) => _look(),
              decoration: InputDecoration(isDense: true, hintText: words.pageHint),
            ),
          Row(
            children: [
              if (b.is_ == 'text') ...[
                MenuAnchor(
                  menuChildren: [for (final n in all) MenuItemButton(onPressed: () => _insert(b, n), child: Text(n))],
                  builder: (_, c, _) => TextButton.icon(
                    onPressed: () => c.isOpen ? c.close() : c.open(),
                    icon: const Icon(Icons.data_object, size: 15),
                    label: Text(words.pageColumn),
                  ),
                ),
                DropdownButton<double>(
                  value: b.size,
                  isDense: true,
                  underline: const SizedBox(),
                  items: [for (final n in sizes) DropdownMenuItem(value: n, child: Text('${n.round()}'))],
                  onChanged: (n) => now(() => b.size = n!),
                ),
                icon(Icons.format_bold, words.bold, () => now(() => b.bold = !b.bold), on: b.bold),
                for (final (a, i, tip) in [
                  ('left', Icons.format_align_left, words.alignLeft),
                  ('center', Icons.format_align_center, words.alignCenter),
                  ('right', Icons.format_align_right, words.alignRight),
                ])
                  icon(i, tip, () => now(() => b.align = a), on: b.align == a),
              ] else
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 12),
                  child: Text(b.is_ == 'line' ? words.pageLine : words.pageSpace),
                ),
              const Spacer(),
              icon(
                Icons.arrow_upward,
                words.pageUp,
                i == 0 ? null : () => now(() => _blocks.insert(i - 1, _blocks.removeAt(i))),
              ),
              icon(
                Icons.delete_outline,
                words.sumRemove,
                () => now(() {
                  final gone = _blocks.removeAt(i);
                  WidgetsBinding.instance.addPostFrameCallback((_) => gone.text.dispose());
                }),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _size() => Column(
    crossAxisAlignment: .stretch,
    spacing: 8,
    children: [
      Row(
        spacing: 8,
        children: [
          Expanded(
            flex: 3,
            child: DropdownButtonFormField<String>(
              isExpanded: true,
              initialValue: _own ? 'own' : _presetOf(),
              decoration: InputDecoration(labelText: words.pageSize),
              items: [
                DropdownMenuItem(value: 'page', child: Text(words.pageWhole)),
                for (final (n, mm) in const [
                  ('24', '70 × 37'),
                  ('21', '63.5 × 38.1'),
                  ('14', '99.1 × 38.1'),
                  ('8', '99.1 × 67.7'),
                  ('30', '66.7 × 25.4'),
                ])
                  DropdownMenuItem(value: n, child: Text(words.pageLabels(int.parse(n), mm))),
                DropdownMenuItem(value: 'own', child: Text(words.pageOwn)),
              ],
              onChanged: (k) {
                _own = k == 'own';
                if (_own) return setState(() {});
                _set({
                  ..._preset(k!),
                  if (k != 'page') 'paper': k == '30' ? 'letter' : 'a4',
                  if (k != 'page') 'lying': false,
                });
                _sizes.forEach((n, c) => c.text = '${_form[n]}');
              },
            ),
          ),
          Expanded(
            child: DropdownButtonFormField<String>(
              key: ValueKey(_form['paper']),
              initialValue: _form['paper'] as String? ?? 'a4',
              decoration: InputDecoration(labelText: words.paperSize),
              items: const [
                DropdownMenuItem(value: 'a4', child: Text('A4')),
                DropdownMenuItem(value: 'letter', child: Text('Letter')),
              ],
              onChanged: (v) => _set({'paper': v}),
            ),
          ),
        ],
      ),
      if (_own)
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final (n, label) in [
              ('across', words.pageAcross),
              ('down', words.pageDown),
              ('margin_x', words.pageMarginX),
              ('margin_y', words.pageMarginY),
              ('gap_x', words.pageGapX),
              ('gap_y', words.pageGapY),
              ('pad', words.pagePad),
            ])
              SizedBox(
                width: 128,
                child: TextField(
                  controller: _sizes[n],
                  onChanged: (t) => _sized(n, t),
                  decoration: InputDecoration(isDense: true, labelText: label),
                ),
              ),
          ],
        ),
    ],
  );

  @override
  Widget build(BuildContext context) {
    final can = !s.book.readOnly, layout = _layout;
    final (from, to) = _rows;
    final n = to - from, each = layout == null ? 1 : layout.across * layout.down;
    final quiet = TextTheme.of(context).bodySmall;
    void add(_Block b) {
      _blocks.add(b);
      _look();
    }

    return AlertDialog(
      title: Text(_id == null ? words.pageNew : _name.text),
      content: SizedBox(
        width: 1020,
        height: 580,
        child: Row(
          crossAxisAlignment: .stretch,
          spacing: 24,
          children: [
            SizedBox(
              width: 520,
              child: ListView(
                padding: const EdgeInsets.only(top: 6, right: 12),
                children: [
                  TextField(
                    controller: _name,
                    decoration: InputDecoration(labelText: words.pageName),
                  ),
                  const SizedBox(height: 12),
                  _size(),
                  const SizedBox(height: 16),
                  for (var i = 0; i < _blocks.length; i++) _block(i),
                  Wrap(
                    spacing: 8,
                    children: [
                      OutlinedButton.icon(
                        onPressed: () => add(_Block('text', '')),
                        icon: const Icon(Icons.add, size: 16),
                        label: Text(words.pageText),
                      ),
                      OutlinedButton(onPressed: () => add(_Block('line', '')), child: Text(words.pageLine)),
                      OutlinedButton(onPressed: () => add(_Block('space', '')), child: Text(words.pageSpace)),
                    ],
                  ),
                ],
              ),
            ),
            Expanded(
              child: Column(
                crossAxisAlignment: .stretch,
                spacing: 8,
                children: [
                  Expanded(
                    child: layout == null
                        ? const Center(child: CircularProgressIndicator())
                        : Center(
                            child: AspectRatio(
                              aspectRatio: layout.size.$1 / layout.size.$2,
                              child: CustomPaint(painter: _PagePainter(layout, _seen)),
                            ),
                          ),
                  ),
                  if (_wrong != null)
                    Text(_wrong!, style: TextStyle(color: ColorScheme.of(context).error))
                  else if (_cut > 0)
                    Text(words.pageCut(_cut), style: quiet),
                  if (s.grid.range.top < s.rows)
                    SwitchListTile(
                      dense: true,
                      contentPadding: EdgeInsets.zero,
                      title: Text(words.pageAll),
                      value: _all,
                      onChanged: (on) {
                        _all = on;
                        _look();
                      },
                    ),
                  Text(each == 1 ? words.pageRows(n) : words.pageSheets(n, (n / each).ceil()), style: quiet),
                  if (n > _most) Text(words.paperMore(_most), style: quiet),
                ],
              ),
            ),
          ],
        ),
      ),
      actions: [
        if (can && _id != null)
          TextButton(
            // Undo brings it back, so it is not asked about.
            onPressed: _busy
                ? null
                : () {
                    s.book.change({'what': 'delete_page', 'id': _id});
                    Navigator.pop(context);
                  },
            child: Text(words.pageDelete),
          ),
        TextButton(onPressed: _busy ? null : () => Navigator.pop(context), child: Text(words.close)),
        OutlinedButton(
          onPressed: _busy || n == 0 || _wrong != null || _fonts == null ? null : () => _print(print: false),
          child: Text(words.paperPdf),
        ),
        OutlinedButton(
          onPressed: _busy || n == 0 || _wrong != null || _fonts == null ? null : () => _print(print: true),
          child: Text(words.paperPrint),
        ),
        if (can)
          FilledButton(
            onPressed: _busy
                ? null
                : () {
                    if (_save()) setState(() {});
                  },
            child: Text(words.save),
          ),
      ],
    );
  }
}

/// The first sheet of paper as it will be.
class _PagePainter extends CustomPainter {
  _PagePainter(this.layout, this.page);
  final PageLayout layout;
  final PageDrawing? page;

  @override
  void paint(Canvas canvas, Size size) {
    final k = size.width / layout.size.$1;
    canvas
      ..drawRect(Offset.zero & size, Paint()..color = const Color(0xffffffff))
      ..drawRect(
        Offset.zero & size,
        Paint()
          ..style = .stroke
          ..color = const Color(0xffb8bec4),
      )
      ..save()
      ..scale(k);
    final edge = Paint()
      ..style = .stroke
      ..strokeWidth = 0.5
      ..color = const Color(0xffd1d9e0);
    // Where the labels are; these lines are not printed.
    for (var n = 0; n < layout.across * layout.down && layout.across * layout.down > 1; n++) {
      final (x, y) = layout.corner(n);
      final (w, h) = layout.label;
      canvas.drawRect(Rect.fromLTWH(x, y, w, h), edge);
    }
    const ink = Color(0xff1f2328);
    for (final r in page?.rules ?? const <PageRule>[]) {
      canvas.drawLine(
        Offset(r.x, r.y),
        Offset(r.x + r.wide, r.y),
        Paint()
          ..color = ink
          ..strokeWidth = 0.6,
      );
    }
    for (final t in page?.texts ?? const <PageText>[]) {
      final p = TextPainter(
        text: TextSpan(
          text: t.text,
          style: TextStyle(
            fontFamily: t.strong ? 'Workbook paper strong' : 'Workbook paper',
            fontSize: t.size,
            color: ink,
          ),
        ),
        textDirection: .ltr,
      )..layout();
      p.paint(canvas, Offset(t.x, t.y - p.computeDistanceToActualBaseline(.alphabetic)));
      p.dispose();
    }
    canvas.restore();
  }

  @override
  bool shouldRepaint(_PagePainter old) => old.page != page || old.layout != layout;
}
