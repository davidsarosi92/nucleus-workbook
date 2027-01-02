// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A form is arranged here: which columns are in it, in what order, and under
/// what words.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';
import 'dialogs.dart';
import 'sheets.dart';

typedef Json = Map<String, dynamic>;

Future<void> arrangeForm(BuildContext context, SheetViewState sheet) => showDialog<void>(
  context: context,
  barrierDismissible: false,
  builder: (_) => _Arranged(sheet: sheet),
);

/// A field while it is arranged.
class _Field {
  _Field(this.column, this.name, {required this.needed, this.there = true, Json own = const {}})
    : heading = TextEditingController(text: own['heading'] as String? ?? ''),
      label = TextEditingController(text: own['label'] as String? ?? ''),
      help = TextEditingController(text: own['help'] as String? ?? '');
  final String column, name;

  /// A new row cannot be without it.
  final bool needed;
  bool there;
  bool open = false;
  final TextEditingController heading, label, help;

  Json get form => {
    'column': column,
    for (final (n, c) in [('heading', heading), ('label', label), ('help', help)])
      if (c.text.trim().isNotEmpty) n: c.text.trim(),
  };

  void dispose() {
    for (final c in [heading, label, help]) {
      c.dispose();
    }
  }
}

class _Arranged extends StatefulWidget {
  const _Arranged({required this.sheet});
  final SheetViewState sheet;

  @override
  State<_Arranged> createState() => _ArrangedState();
}

class _ArrangedState extends State<_Arranged> {
  late final List<_Field> _fields;
  String? _wrong;

  @override
  void initState() {
    super.initState();
    final now = widget.sheet.now, all = (now['columns'] as List).cast<Json>();
    final own = ((now['form'] as Json?)?['fields'] as List?)?.cast<Json>();
    final by = {for (final c in all) c['id'] as String: c};
    _Field of(Json c, {bool there = true, Json own = const {}}) => _Field(
      c['id'] as String,
      c['name'] as String,
      needed: c['formula'] == null && (c['rules'] as Json?)?['required'] == true,
      there: there,
      own: own,
    );
    _fields = [
      for (final f in own ?? const <Json>[]) of(by.remove(f['column'])!, own: f),
      for (final c in by.values) of(c, there: own == null),
    ];
  }

  @override
  void dispose() {
    for (final f in _fields) {
      f.dispose();
    }
    super.dispose();
  }

  void _keep(Json? form) {
    try {
      widget.sheet.book.change({'what': 'set_form', 'sheet': widget.sheet.now['id'], 'form': form});
      Navigator.pop(context);
    } on CoreError catch (e) {
      setState(() => _wrong = told(Words.of(context), e));
    }
  }

  void _move(int from, int to) => setState(() => _fields.insert(to, _fields.removeAt(from)));

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    Widget words_(TextEditingController c, String label) => TextField(
      controller: c,
      decoration: InputDecoration(labelText: label, isDense: true),
    );
    return AlertDialog(
      title: Text(words.formArrange),
      content: SizedBox(
        width: 520,
        height: 460,
        child: Column(
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            Text(words.formArrangeText, style: TextStyle(color: colors.onSurfaceVariant)),
            Expanded(
              child: ReorderableListView(
                buildDefaultDragHandles: false,
                onReorderItem: _move,
                children: [
                  for (final (i, f) in _fields.indexed)
                    Column(
                      key: ValueKey(f.column),
                      crossAxisAlignment: .stretch,
                      children: [
                        Row(
                          children: [
                            ReorderableDragStartListener(
                              index: i,
                              child: const Padding(
                                padding: EdgeInsets.all(8),
                                child: Icon(Icons.drag_indicator, size: 18),
                              ),
                            ),
                            Checkbox(
                              value: f.there || f.needed,
                              semanticLabel: f.name,
                              onChanged: f.needed ? null : (v) => setState(() => f.there = v ?? false),
                            ),
                            Expanded(child: Text(f.name, overflow: .ellipsis)),
                            IconButton(
                              tooltip: words.formUp,
                              icon: const Icon(Icons.arrow_upward, size: 18),
                              onPressed: i == 0 ? null : () => _move(i, i - 1),
                            ),
                            IconButton(
                              tooltip: words.formDown,
                              icon: const Icon(Icons.arrow_downward, size: 18),
                              onPressed: i + 1 == _fields.length ? null : () => _move(i, i + 1),
                            ),
                            IconButton(
                              tooltip: words.formWords(f.name),
                              icon: Icon(f.open ? Icons.expand_less : Icons.expand_more, size: 18),
                              onPressed: () => setState(() => f.open = !f.open),
                            ),
                          ],
                        ),
                        if (f.open)
                          Padding(
                            padding: const EdgeInsets.fromLTRB(40, 0, 8, 12),
                            child: Column(
                              spacing: 8,
                              children: [
                                words_(f.label, words.formLabel),
                                words_(f.help, words.formHelp),
                                words_(f.heading, words.formHeading),
                              ],
                            ),
                          ),
                      ],
                    ),
                ],
              ),
            ),
            if (_wrong case final w?) Text(w, style: TextStyle(color: colors.error)),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => _keep(null), child: Text(words.formUsual)),
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(
          onPressed: () => _keep({
            'fields': [
              for (final f in _fields)
                if (f.there || f.needed) f.form,
            ],
          }),
          child: Text(words.ok),
        ),
      ],
    );
  }
}
