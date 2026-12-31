// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The bar that tells and sets how the selected cells look.
library;

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'dialogs.dart';
import 'looks.dart';
import 'rules.dart';
import 'sheets.dart';

class FormatBar extends StatelessWidget {
  const FormatBar({super.key, required this.sheet});
  final SheetViewState sheet;

  @override
  Widget build(BuildContext context) =>
      ListenableBuilder(listenable: sheet.selected, builder: (context, _) => _bar(context));

  Widget _bar(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final (style, from) = sheet.selected.value;
    final dark = colors.brightness == Brightness.dark;

    /// What it is, and which level that comes from.
    String told(String name, String label) => switch (from[name]) {
      'book' => words.lookFrom(label, words.levelBook),
      'sheet' => words.lookFrom(label, words.levelSheet),
      'column' => words.lookFrom(label, words.levelColumn),
      'row' => words.lookFrom(label, words.levelRow),
      'condition' => words.lookFrom(label, words.levelCondition),
      _ => label,
    };
    Widget icon(IconData i, String tip, VoidCallback? press, {bool on = false, Color? under}) => IconButton(
      onPressed: press,
      isSelected: on,
      tooltip: tip,
      visualDensity: VisualDensity.compact,
      style: on ? IconButton.styleFrom(backgroundColor: colors.secondaryContainer) : null,
      icon: under == null
          ? Icon(i, size: 18)
          : Column(
              mainAxisSize: .min,
              children: [
                Icon(i, size: 15),
                Container(width: 16, height: 3, color: under),
              ],
            ),
    );
    Widget toggle(String name, IconData i, String label) =>
        icon(i, told(name, label), () => sheet.toggle(name), on: style[name] == 'true');
    Widget menu(IconData i, String tip, List<Widget> items, {Color? under, bool on = false}) => MenuAnchor(
      menuChildren: items,
      builder: (context, c, _) => icon(i, tip, () => c.isOpen ? c.close() : c.open(), under: under, on: on),
    );
    Widget item(String label, Map<String, String?> set, {bool on = false, TextStyle? as}) => MenuItemButton(
      leadingIcon: SizedBox(width: 18, child: on ? const Icon(Icons.check, size: 16) : null),
      onPressed: () => sheet.format(set),
      child: Text(label, style: as),
    );
    Widget choices(
      String name,
      IconData i,
      String label,
      List<(String?, String)> all, {
      TextStyle Function(String)? as,
    }) => menu(i, told(name, label), [
      for (final (value, text) in all)
        item(text, {name: value}, on: style[name] == value, as: value == null ? null : as?.call(value)),
    ]);
    Widget color(String name, IconData i, String label) => menu(i, told(name, label), [
      _Colors(fill: name == 'fill', now: style[name], pick: (v) => sheet.format({name: v})),
    ], under: colorOf(style[name], fill: name == 'fill', dark: dark) ?? colors.outlineVariant);
    const sides = ['border_top', 'border_right', 'border_bottom', 'border_left'];
    Map<String, String?> borders(String? v) => {for (final s in sides) s: v};
    final book = sheet.book;
    final named = book.named;
    final now = named.where((n) => n['id'] == style['named']).firstOrNull;
    // The look alone, without what can be done with the cell.
    Map<String, Object?> only() => {
      for (final e in style.entries)
        if (!const {'locked', 'hidden', 'formula_hidden', 'left_out', 'named'}.contains(e.key)) e.key: e.value,
    };
    Future<void> give(String name, Map<String, Object?> look) async {
      final id = (book.change({'what': 'set_named', 'name': name, 'style': look}) as List).first as String;
      await sheet.format({'named': id});
    }

    Widget act(String label, VoidCallback press) =>
        MenuItemButton(leadingIcon: const SizedBox(width: 18), onPressed: press, child: Text(label));
    final decimals = int.tryParse(style['decimals'] ?? '');
    final line = VerticalDivider(width: 12, indent: 8, endIndent: 8, color: colors.outlineVariant);
    return Material(
      color: colors.surfaceContainerLow,
      child: SizedBox(
        height: 38,
        width: double.infinity,
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          padding: const EdgeInsets.symmetric(horizontal: 8),
          child: Row(
            children: [
              menu(Icons.style_outlined, told('named', words.styles), on: now != null, [
                for (final n in named)
                  item(
                    n['name'] as String,
                    {'named': n['id'] as String},
                    on: n == now,
                    as: CellLook((n['style'] as Map).cast()).text(dark: dark),
                  ),
                for (final (name, look) in readyLooks(words))
                  if (!named.any((n) => (n['name'] as String).toLowerCase() == name.toLowerCase()))
                    MenuItemButton(
                      leadingIcon: const SizedBox(width: 18),
                      onPressed: () => give(name, look),
                      child: Text(name, style: CellLook(look).text(dark: dark)),
                    ),
                const Divider(height: 8),
                if (now != null) item(words.styleNone, const {'named': null}),
                act(
                  words.styleNew,
                  () => askName(context, title: words.styleName, had: '', take: (name) => give(name, only())),
                ),
                if (now != null) ...[
                  act(
                    words.styleChange(now['name'] as String),
                    () => book.change({'what': 'set_named', 'id': now['id'], 'name': now['name'], 'style': only()}),
                  ),
                  act(
                    words.styleDelete(now['name'] as String),
                    () => book.change({'what': 'delete_named', 'id': now['id']}),
                  ),
                ],
              ]),
              if (!sheet.free)
                icon(
                  Icons.rule,
                  words.conditions,
                  () => askConditions(context, sheet),
                  on: (sheet.now['conditions'] as List).isNotEmpty,
                ),
              line,
              toggle('bold', Icons.format_bold, words.bold),
              toggle('italic', Icons.format_italic, words.italic),
              toggle('underline', Icons.format_underlined, words.underline),
              toggle('strike', Icons.format_strikethrough, words.strike),
              choices('font', Icons.font_download_outlined, words.font, [
                (null, words.asAbove),
                for (final f in const ['Arial', 'Georgia', 'Times New Roman', 'Verdana', 'Courier New']) (f, f),
              ], as: (f) => TextStyle(fontFamily: f)),
              choices('size', Icons.format_size, words.size, [
                (null, words.asAbove),
                for (final n in const [9, 11, 13, 16, 20, 24, 32]) ('$n', '$n'),
              ]),
              color('color', Icons.format_color_text, words.textColor),
              color('fill', Icons.format_color_fill, words.fill),
              line,
              choices('align', Icons.format_align_left, words.align, [
                (null, words.alignByKind),
                ('left', words.alignLeft),
                ('center', words.alignCenter),
                ('right', words.alignRight),
              ]),
              choices('valign', Icons.vertical_align_center, words.valign, [
                ('top', words.valignTop),
                (null, words.valignMiddle),
                ('bottom', words.valignBottom),
              ]),
              toggle('wrap', Icons.wrap_text, words.wrap),
              menu(Icons.height, words.rowHeight, [
                for (var n = 1; n <= 5; n++)
                  MenuItemButton(
                    leadingIcon: SizedBox(
                      width: 18,
                      child: sheet.lines == n ? const Icon(Icons.check, size: 16) : null,
                    ),
                    onPressed: () => sheet.setLines(n),
                    child: Text(words.linesHigh(n)),
                  ),
              ]),
              menu(Icons.border_all, words.borders, [
                item(words.borderNone, borders(null)),
                item(words.borderAll, borders('thin')),
                if (sheet.free) ...[
                  act(words.borderAround, () => sheet.frame('thin')),
                  act(words.borderAroundThick, () => sheet.frame('medium')),
                ],
                item(words.borderTop, {'border_top': 'thin'}),
                item(words.borderBottom, {'border_bottom': 'thin'}),
                item(words.borderBottomThick, {'border_bottom': 'medium'}),
                item(words.borderBottomDouble, {'border_bottom': 'double'}),
                item(words.borderLeft, {'border_left': 'thin'}),
                item(words.borderRight, {'border_right': 'thin'}),
                item(words.borderDashed, borders('dashed')),
              ]),
              if (sheet.free)
                icon(
                  Icons.merge_type,
                  sheet.anyMerged ? words.unmergeCells : words.mergeCells,
                  () => sheet.merge(apart: sheet.anyMerged),
                  on: sheet.anyMerged,
                ),
              line,
              icon(
                Icons.exposure_minus_1,
                words.fewerDecimals,
                () => sheet.format({'decimals': '${math.max(0, (decimals ?? 1) - 1)}'}),
              ),
              icon(
                Icons.exposure_plus_1,
                words.moreDecimals,
                () => sheet.format({'decimals': '${math.min(15, (decimals ?? 1) + 1)}'}),
              ),
              toggle('grouped', Icons.more_horiz, words.grouped),
              choices('unit', Icons.attach_money, words.unit, [
                (null, words.asAbove),
                ('%', '%'),
                ('Ft', 'Ft'),
                ('€', '€'),
                (r'$', r'$'),
                ('£', '£'),
              ]),
              choices('dates', Icons.calendar_today, words.dates, [
                (null, words.asAbove),
                ('numeric', sheet.dateAs('numeric')),
                ('long', sheet.dateAs('long')),
                ('weekday', sheet.dateAs('weekday')),
                ('month', sheet.dateAs('month')),
              ]),
              line,
              toggle('locked', style['locked'] == 'true' ? Icons.lock : Icons.lock_open, words.locked),
              menu(
                Icons.shield_outlined,
                words.protection,
                on: const ['hidden', 'formula_hidden', 'left_out'].any((s) => style[s] == 'true'),
                [
                  for (final (name, label) in [
                    ('left_out', words.switchLeftOut),
                    ('hidden', words.switchHidden),
                    ('formula_hidden', words.switchFormulaHidden),
                  ])
                    item(label, {name: style[name] == 'true' ? 'false' : 'true'}, on: style[name] == 'true'),
                  Padding(
                    padding: const EdgeInsets.fromLTRB(12, 6, 12, 8),
                    child: SizedBox(
                      width: 280,
                      child: Text(words.switchNote, style: TextStyle(fontSize: 12, color: colors.onSurfaceVariant)),
                    ),
                  ),
                ],
              ),
              icon(Icons.format_clear, words.clearLooks, sheet.clearLooks),
            ],
          ),
        ),
      ),
    );
  }
}

class _Colors extends StatefulWidget {
  const _Colors({required this.fill, required this.now, required this.pick});
  final bool fill;
  final String? now;
  final void Function(String?) pick;

  @override
  State<_Colors> createState() => _ColorsState();
}

class _ColorsState extends State<_Colors> {
  late final _own = TextEditingController(text: widget.now?.startsWith('#') == true ? widget.now : '');

  @override
  void dispose() {
    _own.dispose();
    super.dispose();
  }

  void _pick(String? v) {
    MenuController.maybeOf(context)?.close();
    widget.pick(v);
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final names = {
      'gray': words.gray,
      'brown': words.brown,
      'red': words.red,
      'orange': words.orange,
      'yellow': words.yellow,
      'green': words.green,
      'teal': words.teal,
      'blue': words.blue,
      'purple': words.purple,
      'pink': words.pink,
    };
    return Padding(
      padding: const EdgeInsets.all(12),
      child: SizedBox(
        width: 190,
        child: Column(
          crossAxisAlignment: .start,
          mainAxisSize: .min,
          spacing: 8,
          children: [
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final MapEntry(key: name, value: label) in names.entries)
                  Tooltip(
                    message: label,
                    child: InkWell(
                      onTap: () => _pick(name),
                      child: Container(
                        width: 28,
                        height: 28,
                        decoration: BoxDecoration(
                          color: colorOf(name, fill: widget.fill, dark: colors.brightness == Brightness.dark),
                          border: Border.all(
                            color: name == widget.now ? colors.primary : colors.outlineVariant,
                            width: name == widget.now ? 2 : 1,
                          ),
                        ),
                      ),
                    ),
                  ),
              ],
            ),
            TextField(
              controller: _own,
              decoration: InputDecoration(labelText: words.ownColor, hintText: '#1a5fb4', isDense: true),
              onSubmitted: (v) {
                final t = v.trim().toLowerCase();
                if (RegExp(r'^#[0-9a-f]{6}$').hasMatch(t)) _pick(t);
              },
            ),
            TextButton(onPressed: () => _pick(null), child: Text(words.asAbove)),
          ],
        ),
      ),
    );
  }
}
