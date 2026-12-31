// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Charts: drawn once, onto the screen, into a picture or onto paper. The way
/// they are drawn and their colours are of our nucleus workbench 0.8.0
/// (`app/lib/chart.dart`).
library;

import 'dart:math';
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:intl/intl.dart' show NumberFormat;
import 'package:material_ui/material_ui.dart';

enum ChartKind {
  /// One lying bar each, for longer names.
  bars,

  /// One standing bar each.
  columns,

  /// How it went.
  lines,

  /// How much of the whole each is; with several series one bar of parts each.
  shares,
}

class ChartSeries {
  const ChartSeries(this.name, this.values, this.shown);
  final String name;
  final List<double?> values;

  /// The same as they are written.
  final List<String?> shown;
}

class ChartSpec {
  const ChartSpec({
    required this.kind,
    required this.labels,
    required this.series,
    required this.language,
    this.title = '',
    this.at,
  });
  final ChartKind kind;
  final String title, language;

  /// Of each place along the first axis.
  final List<String> labels;
  final List<ChartSeries> series;

  /// Where each is along the first axis of lines, if they are not evenly apart.
  final List<double>? at;

  double whole(int k) => series[k].values.fold(0.0, (s, v) => s + (v ?? 0));
  double line(int i) => series.fold(0.0, (s, one) => s + (one.values[i] ?? 0));

  /// What part of its whole one is: of all, or of its line's.
  double share(int k, int i) {
    final all = series.length > 1 ? line(i) : whole(k);
    return all == 0 ? 0 : (series[k].values[i] ?? 0) / all;
  }

  String percent(double v) =>
      (NumberFormat.percentPattern(language)..maximumFractionDigits = v < 0.1 && v > 0 ? 1 : 0).format(v);
}

/// The order keeps neighbours apart for the colour-blind too; a ninth hue is
/// not made up.
const _light = [0xFF257DE0, 0xFFF47230, 0xFF00B894, 0xFFF2A600, 0xFFEE7FAC, 0xFF008A17, 0xFF6A4CE2, 0xFFEC4647];
const _dark = [0xFF338CED, 0xFFE76624, 0xFF00A888, 0xFFD28E05, 0xFFE24D8B, 0xFF0AAC23, 0xFF9887EF, 0xFFEB6263];
const mostSeries = 8;

class ChartInk {
  const ChartInk(this.series, this.surface, this.text, this.quiet, this.grid, this.axis);
  final List<Color> series;
  final Color surface, text, quiet, grid, axis;

  static ChartInk of(Brightness b) => b == Brightness.dark
      ? ChartInk(
          [for (final c in _dark) Color(c)],
          const Color(0xFF191919),
          const Color(0xFFEFEFEF),
          const Color(0xFF9C9C9C),
          const Color(0xFF303030),
          const Color(0xFF474747),
        )
      : ChartInk(
          [for (final c in _light) Color(c)],
          const Color(0xFFFFFFFF),
          const Color(0xFF191919),
          const Color(0xFF666666),
          const Color(0xFFE7E7E7),
          const Color(0xFFC2C2C2),
        );
}

/// For an axis: 1,284 as it is; 12.9K, 4.2M as the language writes them.
String figure(double v, String language) {
  final a = v.abs();
  if (a >= 1e4) return NumberFormat.compact(locale: language).format(v);
  final digits = a == 0 || a >= 100
      ? 0
      : a >= 1
      ? 2
      : min(6, 2 - (log(a) / ln10).floor());
  return (NumberFormat.decimalPattern(language)..maximumFractionDigits = digits).format(v);
}

/// Clean numbers from [from] to beyond [to], about [n] of them.
List<double> ticksOf(double from, double to, int n) {
  if (!(to > from)) (from, to) = (min(from, 0), max(max(to, 0), min(from, 0) + 1));
  final raw = (to - from) / max(1, n);
  final power = pow(10, (log(raw) / ln10).floor()).toDouble();
  final step = [1.0, 2.0, 2.5, 5.0, 10.0].map((s) => s * power).firstWhere((s) => s >= raw * 0.999);
  final first = (from / step).floor(), last = (to / step - 1e-9).ceil();
  return [for (var i = first; i <= last; i++) i * step];
}

/// Where the drawing goes: a canvas, or a page.
abstract class ChartPen {
  void line(Offset a, Offset b, Color c, {double width = 1});
  void trace(List<Offset> points, Color c);

  /// Round at its far end, if [end].
  void bar(Rect r, Color c, {required bool lying, required bool negative, bool end = true});
  void dot(Offset at, double r, Color c, Color ring);
  void text(Offset at, String s, Color c, double size, {double align = 0, bool strong = false});
}

TextPainter _set(String s, Color c, double size, {bool strong = false}) => TextPainter(
  text: TextSpan(
    text: s,
    style: TextStyle(fontSize: size, color: c, fontWeight: strong ? FontWeight.w600 : FontWeight.w400, height: 1.2),
  ),
  textDirection: TextDirection.ltr,
  maxLines: 1,
  ellipsis: '…',
)..layout();

double _wide(String s, double size) {
  final p = _set(s, Colors.black, size);
  final w = p.width;
  p.dispose();
  return w;
}

/// [s] cut so that it is no wider than [most].
String _cut(String s, double size, double most) {
  if (_wide(s, size) <= most) return s;
  var (lo, hi) = (0, s.length);
  while (lo < hi) {
    final mid = (lo + hi + 1) ~/ 2;
    _wide('${s.substring(0, mid)}…', size) <= most ? lo = mid : hi = mid - 1;
  }
  return lo == 0 ? '' : '${s.substring(0, lo).trimRight()}…';
}

class _CanvasPen implements ChartPen {
  _CanvasPen(this.canvas);
  final Canvas canvas;

  @override
  void line(Offset a, Offset b, Color c, {double width = 1}) => canvas.drawLine(
    a,
    b,
    Paint()
      ..color = c
      ..strokeWidth = width,
  );

  @override
  void trace(List<Offset> points, Color c) => canvas.drawPath(
    Path()..addPolygon(points, false),
    Paint()
      ..color = c
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2
      ..strokeJoin = StrokeJoin.round
      ..strokeCap = StrokeCap.round,
  );

  @override
  void bar(Rect r, Color c, {required bool lying, required bool negative, bool end = true}) {
    final e = Radius.circular(end ? min(4, min(r.width, r.height) / 2) : 0);
    final round = switch ((lying, negative)) {
      (true, false) => BorderRadius.only(topRight: e, bottomRight: e),
      (true, true) => BorderRadius.only(topLeft: e, bottomLeft: e),
      (false, false) => BorderRadius.only(topLeft: e, topRight: e),
      (false, true) => BorderRadius.only(bottomLeft: e, bottomRight: e),
    };
    canvas.drawRRect(round.toRRect(r), Paint()..color = c);
  }

  @override
  void dot(Offset at, double r, Color c, Color ring) => canvas
    ..drawCircle(at, r + 2, Paint()..color = ring)
    ..drawCircle(at, r, Paint()..color = c);

  @override
  void text(Offset at, String s, Color c, double size, {double align = 0, bool strong = false}) {
    final p = _set(s, c, size, strong: strong);
    p.paint(canvas, at - Offset(p.width * align, 0));
    p.dispose();
  }
}

typedef Stroke = void Function(ChartPen pen);

/// Keeps the strokes, to be made with another pen: also where letters cannot
/// be measured.
class _Tape implements ChartPen {
  final strokes = <Stroke>[];

  @override
  void line(Offset a, Offset b, Color c, {double width = 1}) => strokes.add((p) => p.line(a, b, c, width: width));

  @override
  void trace(List<Offset> points, Color c) => strokes.add((p) => p.trace(points, c));

  @override
  void bar(Rect r, Color c, {required bool lying, required bool negative, bool end = true}) =>
      strokes.add((p) => p.bar(r, c, lying: lying, negative: negative, end: end));

  @override
  void dot(Offset at, double r, Color c, Color ring) => strokes.add((p) => p.dot(at, r, c, ring));

  @override
  void text(Offset at, String s, Color c, double size, {double align = 0, bool strong = false}) =>
      strokes.add((p) => p.text(at, s, c, size, align: align, strong: strong));
}

/// A mark, for the pointer: where, of which place and series.
typedef ChartMark = ({Rect at, int i, int series});

const _small = 11.0;

/// Draws [s] into [size]; its marks.
List<ChartMark> _draw(ChartPen pen, Size size, ChartSpec s, ChartInk ink, {int? over}) {
  final marks = <ChartMark>[];
  final n = s.labels.length;
  if (n == 0 || s.series.isEmpty || size.width < 80 || size.height < 60) return marks;
  var top = 8.0;
  if (s.title.isNotEmpty) {
    pen.text(Offset(12, top), _cut(s.title, 14, size.width - 24), ink.text, 14, strong: true);
    top += 24;
  }
  if (s.series.length > 1) {
    var x = 12.0;
    for (final (k, one) in s.series.indexed) {
      final name = _cut(one.name, _small, size.width - 48);
      final w = _wide(name, _small) + 34;
      if (x > 12 && x + w > size.width) {
        x = 12;
        top += 18;
      }
      s.kind == ChartKind.lines
          ? pen.line(Offset(x, top + 7), Offset(x + 12, top + 7), ink.series[k], width: 2)
          : pen.bar(Rect.fromLTWH(x, top + 2, 10, 10), ink.series[k], lying: false, negative: false);
      pen.text(Offset(x + 17, top), name, ink.quiet, _small);
      x += w;
    }
    top += 22;
  }
  final values = [
    for (final one in s.series)
      for (final v in one.values)
        if (v != null && v.isFinite) v,
  ];
  if (values.isEmpty) return marks;
  final low = values.reduce(min), high = values.reduce(max);
  Color toned(int k, int i) => over == i ? Color.lerp(ink.series[k], ink.text, 0.2)! : ink.series[k];

  if (s.kind == ChartKind.bars || s.kind == ChartKind.shares) {
    final parts = s.kind == ChartKind.shares && s.series.length > 1;
    String told(int k, int i) => s.kind == ChartKind.shares ? s.percent(s.share(k, i)) : s.series[k].shown[i] ?? '';
    final names = min(size.width * 0.38, s.labels.fold<double>(0, (w, l) => max(w, _wide(l, _small + 1))) + 12);
    var ends = 0.0;
    if (!parts) {
      for (var k = 0; k < s.series.length; k++) {
        for (var i = 0; i < n; i++) {
          ends = max(ends, _wide(told(k, i), _small));
        }
      }
    }
    final left = 12 + names, width = max(10.0, size.width - left - 16 - ends);
    final from = parts ? 0.0 : min(0.0, low), to = parts ? 1.0 : max(max(0.0, high), from + 1e-9);
    double x(double v) => left + (v - from) / (to - from) * width;
    final across = parts ? 1 : s.series.length;
    final slot = min(34.0 * across, (size.height - top - 8) / n);
    final gap = min(8.0, slot * 0.3), thick = min(24.0, (slot - gap) / across);
    for (var i = 0; i < n; i++) {
      final y = top + i * slot;
      if (slot >= 12) {
        final label = _cut(s.labels[i], _small + 1, names - 10);
        pen.text(Offset(left - 10, y + slot / 2 - 8), label, ink.text, _small + 1, align: 1);
      }
      if (parts) {
        var begin = 0.0;
        final last = s.series.lastIndexWhere((one) => (one.values[i] ?? 0) > 0);
        for (var k = 0; k < s.series.length; k++) {
          final part = s.share(k, i);
          if (part <= 0) continue;
          final a = x(begin), b = x(begin + part) - (k == last ? 0 : 2);
          final r = Rect.fromLTRB(a, y + gap / 2, max(b, a + 0.5), y + gap / 2 + thick);
          pen.bar(r, toned(k, i), lying: true, negative: false, end: k == last);
          begin += part;
        }
        marks.add((at: Rect.fromLTWH(0, y, size.width, slot), i: i, series: 0));
        continue;
      }
      for (final (k, one) in s.series.indexed) {
        final v = one.values[i];
        if (v == null || !v.isFinite) continue;
        final a = x(0), b = x(v), at = y + gap / 2 + k * thick;
        final r = Rect.fromLTRB(min(a, b), at, max(max(a, b), min(a, b) + 1), at + max(1, thick - 2));
        pen.bar(r, toned(k, i), lying: true, negative: v < 0);
        if (thick >= 12) pen.text(Offset(r.right + 5, at + (thick - 2) / 2 - 7), told(k, i), ink.quiet, _small);
        marks.add((at: Rect.fromLTRB(0, at, size.width, at + thick), i: i, series: k));
      }
    }
    pen.line(Offset(x(0), top), Offset(x(0), top + n * slot), ink.axis);
    return marks;
  }

  // Columns stand on zero; a line may leave it, when it is far from it.
  final near = low <= 0 || s.kind != ChartKind.lines || low < (high - low) * 2;
  final ticks = ticksOf(near ? min(0, low) : low, max(near ? 0 : low, high), max(2, (size.height / 60).floor()));
  String tick(double t) => figure(t, s.language);
  final left = 14 + ticks.fold<double>(0, (w, t) => max(w, _wide(tick(t), _small)));
  final right = size.width - 16;
  top += 6;
  final bottom = size.height - 26;
  if (bottom - top < 20) return marks;
  double y(double v) => bottom - (v - ticks.first) / (ticks.last - ticks.first) * (bottom - top);
  for (final t in ticks) {
    pen.line(Offset(left, y(t)), Offset(right, y(t)), t == 0 ? ink.axis : ink.grid);
    pen.text(Offset(left - 6, y(t) - 7), tick(t), ink.quiet, _small, align: 1);
  }
  final slot = (right - left) / n;
  final at = s.kind == ChartKind.lines ? s.at : null;
  double middle(int i) {
    if (s.kind != ChartKind.lines || n == 1) return left + (i + 0.5) * slot;
    final part = at == null || at.last <= at.first ? i / (n - 1) : (at[i] - at.first) / (at.last - at.first);
    return left + 4 + part * (right - left - 8);
  }

  // As many names as fit without touching.
  var free = double.negativeInfinity;
  for (var i = 0; i < n; i++) {
    final name = _cut(s.labels[i], _small, max(70, slot - 6));
    final w = _wide(name, _small);
    final to = middle(i).clamp(w / 2 + 2, max(w / 2 + 2, size.width - w / 2 - 2)).toDouble();
    if (to - w / 2 < free) continue;
    free = to + w / 2 + 10;
    pen.text(Offset(to, bottom + 6), name, ink.quiet, _small, align: 0.5);
  }
  if (s.kind == ChartKind.columns) {
    final group = min(slot * 0.75, 24.0 * s.series.length), thick = group / s.series.length;
    for (var i = 0; i < n; i++) {
      for (final (k, one) in s.series.indexed) {
        final v = one.values[i];
        if (v == null || !v.isFinite) continue;
        final from = middle(i) - group / 2 + k * thick, zero = y(0), to = y(v);
        final w = max(1.0, thick > 5 && s.series.length > 1 ? thick - 2 : thick);
        final r = Rect.fromLTRB(from, min(zero, to), from + w, max(max(zero, to), min(zero, to) + 1));
        pen.bar(r, toned(k, i), lying: false, negative: v < 0);
      }
      marks.add((at: Rect.fromLTRB(middle(i) - slot / 2, top, middle(i) + slot / 2, bottom), i: i, series: 0));
    }
    return marks;
  }
  if (over != null) pen.line(Offset(middle(over), top), Offset(middle(over), bottom), ink.axis);
  for (final (k, one) in s.series.indexed) {
    var part = <Offset>[];
    void end() {
      if (part.isEmpty) return;
      part.length == 1 ? pen.dot(part.single, 3, ink.series[k], ink.surface) : pen.trace(part, ink.series[k]);
      part = [];
    }

    for (var i = 0; i < n; i++) {
      final v = one.values[i];
      v == null || !v.isFinite ? end() : part.add(Offset(middle(i), y(v)));
    }
    end();
    if (over case final i? when one.values[i] != null) {
      pen.dot(Offset(middle(i), y(one.values[i]!)), 4, ink.series[k], ink.surface);
    }
  }
  for (var i = 0; i < n; i++) {
    final from = i == 0 ? left : (middle(i - 1) + middle(i)) / 2;
    final to = i == n - 1 ? right : (middle(i) + middle(i + 1)) / 2;
    marks.add((at: Rect.fromLTRB(from, top, to, bottom), i: i, series: 0));
  }
  return marks;
}

/// As it is on paper: light.
List<Stroke> chartStrokes(ChartSpec s, Size size) {
  final tape = _Tape();
  _draw(tape, size, s, ChartInk.of(Brightness.light));
  return tape.strokes;
}

/// [scale] times as many dots as [size] has.
Future<Uint8List> chartPng(ChartSpec s, Size size, {double scale = 2}) async {
  final (r, ink) = (ui.PictureRecorder(), ChartInk.of(Brightness.light));
  final canvas = Canvas(r)
    ..scale(scale)
    ..drawRect(Offset.zero & size, Paint()..color = ink.surface);
  _draw(_CanvasPen(canvas), size, s, ink);
  final picture = r.endRecording();
  final image = await picture.toImage((size.width * scale).round(), (size.height * scale).round());
  final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
  picture.dispose();
  image.dispose();
  return bytes!.buffer.asUint8List();
}

class Chart extends StatefulWidget {
  const Chart(this.spec, {super.key, this.onTap});
  final ChartSpec spec;

  /// Of the place tapped.
  final void Function(int i)? onTap;

  @override
  State<Chart> createState() => _ChartState();
}

class _ChartState extends State<Chart> {
  List<ChartMark> _marks = [];
  int? _over;
  Offset _at = Offset.zero;

  void _point(Offset p) {
    final near = [
      for (final m in _marks)
        if (m.at.contains(p)) m,
    ];
    final i = near.isEmpty ? null : near.first.i;
    if (i == null && _over == null) return;
    setState(() {
      _over = i;
      _at = p;
    });
  }

  Widget _told(ChartInk ink, int i) {
    final s = widget.spec, shares = s.kind == ChartKind.shares;
    return Column(
      mainAxisSize: .min,
      crossAxisAlignment: .start,
      children: [
        Text(
          s.labels[i],
          maxLines: 2,
          overflow: .ellipsis,
          style: TextStyle(fontSize: 11, color: ink.quiet),
        ),
        for (final (k, one) in s.series.indexed)
          if (one.shown[i] case final shown?)
            Row(
              mainAxisSize: .min,
              spacing: 6,
              children: [
                Container(width: 10, height: 2, color: ink.series[k]),
                Text(
                  shares ? '$shown (${s.percent(s.share(k, i))})' : shown,
                  style: TextStyle(fontSize: 12, fontWeight: .w600, color: ink.text),
                ),
                Flexible(
                  child: Text(
                    one.name,
                    maxLines: 1,
                    overflow: .ellipsis,
                    style: TextStyle(fontSize: 12, color: ink.quiet),
                  ),
                ),
              ],
            ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final ink = ChartInk.of(Theme.of(context).brightness);
    final s = widget.spec;
    if (_over != null && _over! >= s.labels.length) _over = null;
    return LayoutBuilder(
      builder: (context, box) => MouseRegion(
        cursor: widget.onTap != null && _over != null ? SystemMouseCursors.click : MouseCursor.defer,
        onHover: (e) => _point(e.localPosition),
        onExit: (_) => setState(() => _over = null),
        child: GestureDetector(
          behavior: .opaque,
          onTapDown: (d) => _point(d.localPosition),
          onTap: () => _over == null ? null : widget.onTap?.call(_over!),
          child: Stack(
            children: [
              Positioned.fill(
                child: Semantics(
                  label: '${s.title} ${s.series.map((x) => x.name).join(', ')}',
                  child: CustomPaint(painter: _ChartPainter(s, ink, _over, (m) => _marks = m)),
                ),
              ),
              if (_over case final i?)
                Positioned(
                  left: _at.dx < box.maxWidth / 2 ? _at.dx + 14 : null,
                  right: _at.dx < box.maxWidth / 2 ? null : box.maxWidth - _at.dx + 14,
                  top: _at.dy < box.maxHeight / 2 ? _at.dy + 10 : null,
                  bottom: _at.dy < box.maxHeight / 2 ? null : box.maxHeight - _at.dy + 10,
                  child: IgnorePointer(
                    child: ConstrainedBox(
                      constraints: BoxConstraints(maxWidth: max(60, min(320, max(_at.dx, box.maxWidth - _at.dx) - 18))),
                      child: Material(
                        elevation: 3,
                        color: ink.surface,
                        borderRadius: BorderRadius.circular(6),
                        child: Padding(
                          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
                          child: _told(ink, i),
                        ),
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _ChartPainter extends CustomPainter {
  _ChartPainter(this.spec, this.ink, this.over, this.drawn);
  final ChartSpec spec;
  final ChartInk ink;
  final int? over;
  final void Function(List<ChartMark>) drawn;

  @override
  void paint(Canvas canvas, Size size) => drawn(_draw(_CanvasPen(canvas), size, spec, ink, over: over));

  @override
  bool shouldRepaint(_ChartPainter old) => old.spec != spec || old.over != over || old.ink.surface != ink.surface;
}
