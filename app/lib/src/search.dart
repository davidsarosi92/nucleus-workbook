// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The bar for finding and replacing.
library;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'sheets.dart';

class SearchBarRow extends StatefulWidget {
  const SearchBarRow({super.key, required this.sheet, required this.readOnly, required this.close});

  /// The one seen now.
  final SheetViewState? Function() sheet;
  final bool readOnly;
  final VoidCallback close;

  @override
  State<SearchBarRow> createState() => SearchBarRowState();
}

class SearchBarRowState extends State<SearchBarRow> {
  final _text = TextEditingController(), _with = TextEditingController();
  final _focus = FocusNode();
  bool _exact = false, _whole = false;
  String _said = '';

  Map<String, Object?> get _sought => {'text': _text.text, 'exact': _exact, 'whole': _whole};

  void focus() {
    _focus.requestFocus();
    _text.selection = TextSelection(baseOffset: 0, extentOffset: _text.text.length);
  }

  @override
  void dispose() {
    _text.dispose();
    _with.dispose();
    _focus.dispose();
    super.dispose();
  }

  Future<void> _next({bool back = false}) async {
    if (_text.text.isEmpty) return;
    final found = await widget.sheet()?.search(_sought, back: back);
    if (mounted) setState(() => _said = found == false ? Words.of(context).notFound : '');
  }

  Future<void> _replace({required bool all}) async {
    if (_text.text.isEmpty) return;
    final n = await widget.sheet()?.replace(_sought, _with.text, all: all);
    if (n == null || !mounted) return;
    if (!all) return _next();
    setState(() => _said = Words.of(context).replaced(n));
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    Widget field(TextEditingController c, String label, VoidCallback done, {FocusNode? focus}) => SizedBox(
      width: 190,
      child: TextField(
        controller: c,
        focusNode: focus,
        autofocus: focus != null,
        onEditingComplete: done,
        decoration: InputDecoration(hintText: label, isDense: true),
      ),
    );
    Widget toggle(String label, bool on, void Function(bool) set) => FilterChip(
      label: Text(label),
      selected: on,
      visualDensity: VisualDensity.compact,
      onSelected: (v) => setState(() => set(v)),
    );
    return CallbackShortcuts(
      bindings: {const SingleActivator(LogicalKeyboardKey.escape): widget.close},
      // A press on its buttons leaves the keyboard in the text.
      child: TextFieldTapRegion(
        child: Material(
          color: ColorScheme.of(context).surfaceContainerHigh,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
            child: Row(
              children: [
                Expanded(
                  child: Wrap(
                    spacing: 8,
                    runSpacing: 4,
                    crossAxisAlignment: .center,
                    children: [
                      field(_text, words.find, _next, focus: _focus),
                      IconButton(
                        onPressed: () => _next(back: true),
                        icon: const Icon(Icons.keyboard_arrow_up, size: 18),
                        tooltip: words.findBack,
                        visualDensity: VisualDensity.compact,
                      ),
                      IconButton(
                        onPressed: _next,
                        icon: const Icon(Icons.keyboard_arrow_down, size: 18),
                        tooltip: words.findNext,
                        visualDensity: VisualDensity.compact,
                      ),
                      toggle(words.findExact, _exact, (v) => _exact = v),
                      toggle(words.findWhole, _whole, (v) => _whole = v),
                      if (!widget.readOnly) ...[
                        field(_with, words.replaceWith, () => _replace(all: false)),
                        TextButton(onPressed: () => _replace(all: false), child: Text(words.replace)),
                        TextButton(onPressed: () => _replace(all: true), child: Text(words.replaceAll)),
                      ],
                      Text(_said),
                    ],
                  ),
                ),
                IconButton(
                  onPressed: widget.close,
                  icon: const Icon(Icons.close, size: 18),
                  tooltip: words.closeSearch,
                  visualDensity: VisualDensity.compact,
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
