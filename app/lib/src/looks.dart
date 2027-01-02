// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// How cells look: the colours with their light and dark forms, and what the
/// core tells of a cell in the form the grid paints by.
library;

import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/painting.dart';

/// A page would fetch its letters from a server of Google's: it brings its own.
/// Null: the system's.
const String? letters = kIsWeb ? 'Noto Sans' : null;

/// Of each colour: as a background and as a text on the light window, and the
/// same on the dark one.
const palette = <String, (Color, Color, Color, Color)>{
  'gray': (Color(0xffe3e5e8), Color(0xff5b626b), Color(0xff3c4148), Color(0xffb4bbc4)),
  'brown': (Color(0xffefe2d6), Color(0xff7a4a20), Color(0xff4d3622), Color(0xffd9ab82)),
  'red': (Color(0xfffbd9d6), Color(0xffb3261e), Color(0xff5c2320), Color(0xffff9d94)),
  'orange': (Color(0xffffe0c2), Color(0xffa84a00), Color(0xff5e3510), Color(0xffffb273)),
  'yellow': (Color(0xfffff1b0), Color(0xff7a5f00), Color(0xff524410), Color(0xffe9cf5a)),
  'green': (Color(0xffd3efd3), Color(0xff1e6b2b), Color(0xff1f4a27), Color(0xff8bd694)),
  'teal': (Color(0xffcdeeed), Color(0xff00686a), Color(0xff114a4b), Color(0xff72d2d1)),
  'blue': (Color(0xffd6e6fb), Color(0xff1a5fb4), Color(0xff1f3d61), Color(0xff94c1fb)),
  'purple': (Color(0xffe7dcf8), Color(0xff6b3fa8), Color(0xff412d61), Color(0xffc9aaf5)),
  'pink': (Color(0xfffbd8e8), Color(0xffa6215f), Color(0xff5c2340), Color(0xffff9fc8)),
};

Color? colorOf(String? value, {required bool fill, required bool dark}) {
  if (value == null || value == 'none') return null;
  if (palette[value] case (final a, final b, final c, final d)) return dark ? (fill ? c : d) : (fill ? a : b);
  final n = value.length == 7 ? int.tryParse(value.substring(1), radix: 16) : null;
  return n == null ? null : Color(0xff000000 | n);
}

/// The line on one side of a cell.
class Edge {
  const Edge(this.line, this.color);
  final String line;
  final String? color;
  double get width => switch (line) {
    'medium' => 2,
    'thick' || 'double' => 3,
    _ => 1,
  };

  static Edge? of(String? v) {
    if (v == null || v.startsWith('none')) return null;
    final at = v.indexOf(' ');
    return at < 0 ? Edge(v, null) : Edge(v.substring(0, at), v.substring(at + 1));
  }

  /// Of two on the same edge the wider; of equals the first.
  static Edge? wider(Edge? a, Edge? b) => a == null || b != null && b.width > a.width ? b : a;
}

class CellLook {
  CellLook(this.set)
    : top = Edge.of(set['border_top']),
      right = Edge.of(set['border_right']),
      bottom = Edge.of(set['border_bottom']),
      left = Edge.of(set['border_left']);

  /// By property, as the core tells it.
  final Map<String, String> set;
  final Edge? top, right, bottom, left;

  bool is_(String name) => set[name] == 'true';

  /// For a text elsewhere that shows it.
  TextStyle text({required bool dark}) => TextStyle(
    color: color(dark: dark),
    backgroundColor: fill(dark: dark),
    fontWeight: is_('bold') ? FontWeight.w700 : null,
    fontStyle: is_('italic') ? FontStyle.italic : null,
  );
  double get size => double.tryParse(set['size'] ?? '') ?? 13;
  double get indent => 10 * (double.tryParse(set['indent'] ?? '') ?? 0);
  Color? fill({required bool dark}) => colorOf(set['fill'], fill: true, dark: dark);

  /// Of the text; on a background of one's own what can be read there.
  Color? color({required bool dark}) {
    if (colorOf(set['color'], fill: false, dark: dark) case final own?) return own;
    final f = set['fill'];
    if (f == null || !f.startsWith('#')) return null;
    return fill(dark: dark)!.computeLuminance() > 0.36 ? const Color(0xff1a1c1e) : const Color(0xfff2f3f5);
  }
}
