// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A sheet on paper: its rows with their looks as PDF, page by page. It is put
/// together where no window waits for it.
library;

import 'dart:math';
import 'dart:typed_data';
import 'dart:ui' show Color, Offset, Rect, Size;

import 'package:flutter/services.dart' show rootBundle;
import 'package:pdf/pdf.dart';

import 'carrier_native.dart' if (dart.library.js_interop) 'carrier_web.dart' as carrier;
import 'chart.dart';
import 'grid.dart' show CellRange;
import 'looks.dart';

/// Rows that go onto paper; of more it is told.
const paperRows = 20000;

class PaperColumn {
  const PaperColumn(this.name, this.width, {this.right = false});
  final String name;

  /// As in the window.
  final double width;
  final bool right;
}

typedef PaperRow = (List<String?>, List<CellLook>?);

class SheetPaper {
  const SheetPaper({
    required this.title,
    required this.under,
    required this.page,
    required this.columns,
    required this.rows,
    this.rowHeight = 26,
    this.frozen = 0,
    this.foot = const [],
    this.letter = false,
    this.lying,
    this.fit = true,
    this.chart,
    this.heads = true,
    this.merged = const [],
  });
  final String title;

  /// The names of the columns stand above them.
  final bool heads;

  /// Cells that are one, by the rows and columns here.
  final List<CellRange> merged;

  /// At the bottom of each page: which workbook, and when.
  final String under;

  /// "{page} of {all}", in the user's language.
  final String page;
  final List<PaperColumn> columns;
  final List<PaperRow> rows;
  final double rowHeight;

  /// The first columns, on each page again if they do not fit on one.
  final int frozen;

  /// What stands below each column.
  final List<String?> foot;

  /// Letter's paper instead of A4.
  final bool letter;

  /// Null: as its columns fit better.
  final bool? lying;

  /// Made smaller, so that all columns are on one page, as long as it can be
  /// read.
  final bool fit;

  /// Drawn above the rows, on the first page.
  final (List<Stroke>, Size)? chart;
}

/// A chart's strokes on a page.
class _PaperPen implements ChartPen {
  _PaperPen(this.s, this.left, this.top, this.k);
  final Sheet s;
  final double left, top, k;

  double x(double v) => left + v * k;
  double y(double v) => s.height - top - v * k;

  @override
  void line(Offset a, Offset b, Color c, {double width = 1}) => s.g
    ..setStrokeColor(_color(c))
    ..setLineWidth(width * k)
    ..setLineDashPattern(const [])
    ..drawLine(x(a.dx), y(a.dy), x(b.dx), y(b.dy))
    ..strokePath();

  @override
  void trace(List<Offset> points, Color c) {
    s.g
      ..saveContext()
      ..setStrokeColor(_color(c))
      ..setLineWidth(2 * k)
      ..setLineJoin(PdfLineJoin.round)
      ..setLineCap(PdfLineCap.round)
      ..moveTo(x(points.first.dx), y(points.first.dy));
    for (final p in points.skip(1)) {
      s.g.lineTo(x(p.dx), y(p.dy));
    }
    s.g
      ..strokePath()
      ..restoreContext();
  }

  @override
  void bar(Rect r, Color c, {required bool lying, required bool negative, bool end = true}) {
    final e = end ? min(4.0, min(r.width, r.height) / 2) * k : 0.0;
    final (a, b, l, t) = (x(r.left), x(r.right), y(r.bottom), y(r.top));
    s.g.setFillColor(_color(c));
    if (e == 0) {
      s.g
        ..drawRect(a, l, b - a, t - l)
        ..fillPath();
      return;
    }
    s.g
      ..drawRRect(a, l, b - a, t - l, e, e)
      ..fillPath();
    // Round at its far end alone.
    lying ? s.g.drawRect(negative ? b - e : a, l, e, t - l) : s.g.drawRect(a, negative ? t - e : l, b - a, e);
    s.g.fillPath();
  }

  @override
  void dot(Offset at, double r, Color c, Color ring) {
    for (final (size, color) in [(r + 2, ring), (r, c)]) {
      s.g
        ..setFillColor(_color(color))
        ..drawEllipse(x(at.dx), y(at.dy), size * k, size * k)
        ..fillPath();
    }
  }

  @override
  void text(Offset at, String text, Color c, double size, {double align = 0, bool strong = false}) {
    final font = s.pen.of(null, strong: strong), points = size * k, known = s.pen.known(font, text);
    s.g
      ..setFillColor(_color(c))
      ..drawString(font, points, known, x(at.dx) - s.pen.wide(font, known, points) * align, y(at.dy + size));
  }
}

/// The letters a page is written with.
Future<List<ByteData>> paperFonts() async => [
  for (final f in const ['NotoSans-Regular', 'NotoSans-SemiBold', 'NotoSans-Italic', 'NotoSansMono-Regular'])
    await _asset('assets/fonts/$f.ttf'),
];

/// Also where this program is a part of another.
Future<ByteData> _asset(String name) async {
  try {
    return await rootBundle.load(name);
  } on Object {
    return rootBundle.load('packages/workbook/$name');
  }
}

Future<Uint8List> sheetPdf(SheetPaper p) async {
  final fonts = await paperFonts();
  return _apart(p, fonts);
}

/// Apart from what called it: nothing of the window is to go along.
Future<Uint8List> _apart(SheetPaper p, List<ByteData> fonts) => carrier.apart(() => SheetDrawing(p, fonts).make());

PdfColor _color(Color c) => PdfColor.fromInt(c.toARGB32() | 0xff000000);

/// A page being written, measured from its top left.
class Sheet {
  Sheet(this.g, this.width, this.height, this.pen);
  final PdfGraphics g;
  final double width, height;
  final Pen pen;

  void fill(double x, double y, double w, double h, PdfColor c) => g
    ..setFillColor(c)
    ..drawRect(x, height - y - h, w, h)
    ..fillPath();

  void line(double x1, double y1, double x2, double y2, PdfColor c, double width, [List<num> dash = const []]) => g
    ..setStrokeColor(c)
    ..setLineWidth(width)
    ..setLineDashPattern(dash)
    ..drawLine(x1, height - y1, x2, height - y2)
    ..strokePath();

  /// Lines of text in a box, cut at its edges.
  void text(
    String s, {
    required double x,
    required double y,
    required double w,
    required double h,
    double size = 8,
    CellLook? look,
    bool right = false,
    bool strong = false,
    PdfColor? color,
    double pad = 0,
    bool wrap = false,
  }) {
    final font = pen.of(look, strong: strong);
    final room = max(0.0, w - 2 * pad);
    final high = size * 1.25;
    final all = pen.lines(font, s, size, room, wrap ? max(1, (h + 0.5) ~/ high) : 1);
    final tall = all.length * high;
    final top = switch (look?.set['valign']) {
      'top' => pad / 2,
      'bottom' => h - tall - pad / 2,
      _ => (h - tall) / 2,
    };
    final align = look?.set['align'] ?? (right ? 'right' : 'left');
    final c = color ?? _ink;
    if (tall > h) {
      g
        ..saveContext()
        ..drawRect(x, height - y - h, w, h)
        ..clipPath();
    }
    for (final (i, l) in all.indexed) {
      final wide = pen.wide(font, l, size);
      final at =
          x +
          pad +
          switch (align) {
            'right' => room - wide,
            'center' => (room - wide) / 2,
            _ => 0,
          };
      // Of the line's height a fifth is below its letters' foot.
      final foot = y + max(0, top) + i * high + high * 0.78;
      g
        ..setFillColor(c)
        ..drawString(font, size, l, at, height - foot);
      if (look?.is_('underline') ?? false) line(at, foot + size * 0.12, at + wide, foot + size * 0.12, c, size / 18);
      if (look?.is_('strike') ?? false) line(at, foot - size * 0.28, at + wide, foot - size * 0.28, c, size / 18);
    }
    if (tall > h) g.restoreContext();
  }
}

/// Its letters, and how wide they are.
class Pen {
  Pen(PdfDocument doc, List<ByteData> fonts) : _fonts = [for (final f in fonts) PdfTtfFont(doc, f)];
  final List<PdfTtfFont> _fonts;

  PdfTtfFont of(CellLook? look, {bool strong = false}) {
    if (strong || (look?.is_('bold') ?? false)) return _fonts[1];
    if (look?.is_('italic') ?? false) return _fonts[2];
    return look?.set['font'] == 'Courier New' ? _fonts[3] : _fonts[0];
  }

  /// With what these letters do not have shown as a box.
  String known(PdfTtfFont f, String s) => String.fromCharCodes([
    for (final r in s.runes) f.isRuneSupported(r) ? r : (f.isRuneSupported(0x25a1) ? 0x25a1 : 0x3f),
  ]);

  double wide(PdfTtfFont f, String s, double size) => s.isEmpty ? 0 : f.stringMetrics(s).advanceWidth * size;

  /// As much of [s] as fits, with … where it is cut.
  String _cut(PdfTtfFont f, String s, double size, double room) {
    if (wide(f, s, size) <= room) return s;
    var (a, b) = (0, s.length);
    while (a < b) {
      final m = (a + b + 1) ~/ 2;
      wide(f, '${s.substring(0, m)}…', size) <= room ? a = m : b = m - 1;
    }
    return a == 0 ? '' : '${s.substring(0, a).trimRight()}…';
  }

  List<String> lines(PdfTtfFont f, String text, double size, double room, int most) {
    if (most == 1) return [_cut(f, known(f, text.replaceAll(RegExp(r'[\n\t]'), ' ')), size, room)];
    final out = <String>[];
    for (final part in text.split('\n')) {
      var now = '';
      for (final word in known(f, part.replaceAll('\t', ' ')).split(' ')) {
        final next = now.isEmpty ? word : '$now $word';
        if (now.isEmpty || wide(f, next, size) <= room) {
          now = next;
        } else {
          out.add(now);
          now = word;
        }
      }
      out.add(now);
    }
    final cut = out.length > most;
    return [for (final (i, l) in out.take(most).indexed) _cut(f, cut && i == most - 1 ? '$l …' : l, size, room)];
  }
}

final _ink = PdfColor.fromInt(0xff1f2328), _quiet = PdfColor.fromInt(0xff59636e);
final _grid = PdfColor.fromInt(0xffd1d9e0), _head = PdfColor.fromInt(0xffeef1f4);

const _margin = 36.0, _under = 24.0;

/// Letters in the window are for a screen; on paper they are smaller.
const _usual = 0.62, _least = 0.4;

class SheetDrawing {
  SheetDrawing(this.p, List<ByteData> fonts) : doc = PdfDocument() {
    pen = Pen(doc, fonts);
  }
  final SheetPaper p;
  final PdfDocument doc;
  late final Pen pen;

  /// Which columns are on a page, for each across.
  List<List<int>> _across(double wide, double k) {
    final first = [for (var c = 0; c < min(p.frozen, p.columns.length); c++) c];
    final held = first.fold(0.0, (w, c) => w + p.columns[c].width * k);
    // Kept columns wider than half a page would leave no room for the others.
    final again = held <= wide / 2 ? first : const <int>[];
    final all = <List<int>>[];
    var now = <int>[], room = wide;
    for (var c = 0; c < p.columns.length; c++) {
      final w = p.columns[c].width * k;
      if (now.isNotEmpty && w > room + 0.01) {
        all.add(now);
        now = [...again];
        room = wide - (again.isEmpty ? 0 : held);
      }
      now.add(c);
      room -= w;
    }
    return [...all, now];
  }

  Future<Uint8List> make() {
    final sum = p.columns.fold(0.0, (w, c) => w + c.width);
    final paper = p.letter ? PdfPageFormat.letter : PdfPageFormat.a4;
    final lying = p.lying ?? sum * _usual > paper.width - 2 * _margin;
    final (width, height) = lying ? (paper.height, paper.width) : (paper.width, paper.height);
    final wide = width - 2 * _margin;
    var k = _usual;
    // One that would be too small to read goes onto several pages instead.
    if (p.fit && sum * k > wide && wide / sum >= _least) k = wide / sum;
    final across = _across(wide, k);
    final row = p.rowHeight * k, head = p.heads ? 26 * k : 0.0;
    // Not over half of the page, so that rows go below it.
    final scale = p.chart == null ? 0.0 : min(wide / p.chart!.$2.width, height * 0.45 / p.chart!.$2.height);
    final drawn = p.chart == null ? 0.0 : p.chart!.$2.height * scale + 12;
    final top = _margin + 24 + drawn;
    final bottom = height - _margin - _under;
    final foot = p.foot.any((f) => f != null);
    int fits(double from) => max(1, ((bottom - from - head) / row).floor());
    final lines = p.rows.length + (foot ? 1 : 0);
    final first = fits(top), next = fits(_margin);
    final down = lines <= first ? 1 : 1 + ((lines - first) / next).ceil();
    final pages = down * across.length;
    var n = 0;
    for (var d = 0; d < down; d++) {
      final from = d == 0 ? 0 : first + (d - 1) * next;
      final to = min(lines, from + (d == 0 ? first : next));
      for (final columns in across) {
        n++;
        final page = PdfPage(doc, pageFormat: PdfPageFormat(width, height));
        final s = Sheet(page.getGraphics(), width, height, pen);
        if (d == 0) s.text(p.title, x: _margin, y: _margin - 6, w: wide, h: 22, size: 13, strong: true);
        if (n == 1 && p.chart != null) {
          final pen = _PaperPen(s, _margin, _margin + 24, scale);
          for (final stroke in p.chart!.$1) {
            stroke(pen);
          }
        }
        _table(s, columns, d == 0 ? top : _margin, from, to, k);
        final y = height - _margin - 10;
        final of = p.page.replaceFirst('{page}', '$n').replaceFirst('{all}', '$pages');
        final under = d == 0 ? p.under : '${p.title} · ${p.under}';
        s
          ..text(under, x: _margin, y: y, w: wide - 80, h: 12, size: 7.5, color: _quiet)
          ..text(of, x: _margin + wide - 80, y: y, w: 80, h: 12, size: 7.5, color: _quiet, right: true);
      }
    }
    return doc.save();
  }

  void _table(Sheet s, List<int> columns, double y, int from, int to, double k) {
    final row = p.rowHeight * k, head = p.heads ? 26 * k : 0.0;
    final xs = [_margin];
    for (final c in columns) {
      // A column wider than the page ends at its edge.
      xs.add(min(xs.last + p.columns[c].width * k, s.width - _margin));
    }
    if (p.heads) s.fill(xs.first, y, xs.last - xs.first, head, _head);
    for (final (i, c) in columns.indexed) {
      if (!p.heads) break;
      final of = p.columns[c];
      s.text(
        of.name,
        x: xs[i],
        y: y,
        w: xs[i + 1] - xs[i],
        h: head,
        size: 13 * k,
        strong: true,
        right: of.right,
        pad: 7 * k,
      );
    }
    final begin = y + head;
    List<CellLook>? looks(int r) => r >= from && r < min(to, p.rows.length) ? p.rows[r].$2 : null;
    for (var r = from; r < to; r++) {
      final at = begin + (r - from) * row;
      if (r == p.rows.length) {
        for (final (i, c) in columns.indexed) {
          final v = p.foot.elementAtOrNull(c);
          if (v == null) continue;
          s.text(
            v,
            x: xs[i],
            y: at,
            w: xs[i + 1] - xs[i],
            h: row,
            size: 13 * k,
            strong: true,
            right: p.columns[c].right,
            pad: 7 * k,
          );
        }
        continue;
      }
      final (cells, look) = p.rows[r];
      for (final (i, c) in columns.indexed) {
        final l = look?.elementAtOrNull(c);
        final (x, w) = (xs[i], xs[i + 1] - xs[i]);
        if (l?.fill(dark: false) case final f?) s.fill(x, at, w, row, _color(f));
        final v = cells.elementAtOrNull(c);
        if (v == null || v.isEmpty || p.merged.any((m) => m.has(r, c))) continue;
        final color = l?.color(dark: false);
        final indent = l == null || l.set['align'] == 'right' ? 0.0 : l.indent * k;
        s.text(
          v,
          x: x + indent,
          y: at,
          w: w - indent,
          h: row,
          size: (l?.size ?? 13) * k,
          look: l,
          right: p.columns[c].right || (l?.is_('number') ?? false),
          color: color == null ? null : _color(color),
          pad: 7 * k,
          wrap: l?.is_('wrap') ?? false,
        );
      }
    }
    CellRange? one(int r, int c) => p.merged.where((m) => m.has(r, c)).firstOrNull;
    // The lines last, over the backgrounds.
    final end = begin + (to - from) * row;
    for (var r = from; r <= to; r++) {
      final at = begin + (r - from) * row;
      s.line(xs.first, at, xs.last, at, _grid, r == p.rows.length && to > r ? 1 : 0.4);
    }
    for (final x in xs) {
      s.line(x, y, x, end, _grid, 0.4);
    }
    s.line(xs.first, y, xs.last, y, _grid, 0.4);
    for (final m in p.merged) {
      final here = [
        for (final (i, c) in columns.indexed)
          if (c >= m.left && c <= m.right) i,
      ];
      if (here.isEmpty || m.bottom < from || m.top >= to || m.top >= p.rows.length) continue;
      final (x, w) = (xs[here.first], xs[here.last + 1] - xs[here.first]);
      final up = begin + (max(m.top, from) - from) * row;
      final high = begin + (min(m.bottom + 1, to) - from) * row - up;
      final (cells, look) = p.rows[m.top];
      final l = look?.elementAtOrNull(m.left);
      s.fill(x, up, w, high, l?.fill(dark: false) == null ? PdfColors.white : _color(l!.fill(dark: false)!));
      for (final (x1, y1, x2, y2) in [
        (x, up, x + w, up),
        (x, up + high, x + w, up + high),
        (x, up, x, up + high),
        (x + w, up, x + w, up + high),
      ]) {
        s.line(x1, y1, x2, y2, _grid, 0.4);
      }
      final v = cells.elementAtOrNull(m.left);
      // On the page where they begin.
      if (v == null || v.isEmpty || m.top < from || columns[here.first] != m.left) continue;
      final color = l?.color(dark: false);
      s.text(
        v,
        x: x,
        y: up,
        w: w,
        h: high,
        size: (l?.size ?? 13) * k,
        look: l,
        right: l?.is_('number') ?? false,
        color: color == null ? null : _color(color),
        pad: 7 * k,
        wrap: l?.is_('wrap') ?? false,
      );
    }
    void edge(Edge? e, double x1, double y1, double x2, double y2) {
      if (e == null) return;
      final c = _color(colorOf(e.color, fill: false, dark: false) ?? const Color(0xff1f2328));
      final dash = switch (e.line) {
        'dashed' => [3, 2],
        'dotted' => [1, 1.5],
        _ => const <num>[],
      };
      s.line(x1, y1, x2, y2, c, e.width * k, dash);
    }

    for (var r = from; r <= min(to, p.rows.length); r++) {
      final at = begin + (r - from) * row;
      final (above, here) = (looks(r - 1), looks(r));
      for (final (i, c) in columns.indexed) {
        final m = p.merged.isEmpty ? null : one(r, c);
        // Between cells that are one there is no line.
        if (m == null || r == m.top || r == from) {
          edge(Edge.wider(above?.elementAtOrNull(c)?.bottom, here?.elementAtOrNull(c)?.top), xs[i], at, xs[i + 1], at);
        }
        if (here == null) continue;
        final before = i == 0 ? null : here.elementAtOrNull(columns[i - 1])?.right;
        if (m == null || c == m.left || i == 0) {
          edge(Edge.wider(before, here.elementAtOrNull(c)?.left), xs[i], at, xs[i], at + row);
        }
        if (i == columns.length - 1) edge(here.elementAtOrNull(c)?.right, xs[i + 1], at, xs[i + 1], at + row);
      }
    }
  }
}
