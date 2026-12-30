// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Questions, and errors in the user's language.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';

/// What the user is told of an error.
String told(Words words, CoreError e) => switch (e.code) {
  'not_a_workbook' => words.errNotAWorkbook,
  'newer' => words.errNewer,
  'wrong_password' => words.errWrongPassword,
  'damaged' => words.errDamaged,
  'not_found' => words.errNotFound,
  'not_allowed' => words.errNotAllowed,
  'disk_full' => words.errDiskFull,
  'disk' => words.errDisk(e.message),
  'not_only_data' => words.errNotOnlyData,
  'changed_outside' => words.errChangedOutside,
  'open_elsewhere' => words.errOpenElsewhere,
  'read_only' => words.errReadOnly,
  _ => words.errOther(e.message),
};

Future<void> tell(BuildContext context, CoreError e) => showDialog<void>(
  context: context,
  builder: (context) => AlertDialog(
    content: ConstrainedBox(constraints: const BoxConstraints(maxWidth: 440), child: Text(told(Words.of(context), e))),
    actions: [FilledButton(onPressed: () => Navigator.pop(context), child: Text(Words.of(context).ok))],
  ),
);

/// Asks; null if it was left without an answer. The last answer is the one
/// most will want.
Future<T?> choose<T>(BuildContext context, String title, String text, List<(String, T)> answers) => showDialog<T>(
  context: context,
  builder: (context) => AlertDialog(
    title: Text(title),
    content: ConstrainedBox(constraints: const BoxConstraints(maxWidth: 440), child: Text(text)),
    actions: [
      TextButton(onPressed: () => Navigator.pop(context), child: Text(Words.of(context).cancel)),
      for (final (label, value) in answers)
        value == answers.last.$2
            ? FilledButton(autofocus: true, onPressed: () => Navigator.pop(context, value), child: Text(label))
            : TextButton(onPressed: () => Navigator.pop(context, value), child: Text(label)),
    ],
  ),
);

/// Asks for a password; [twice] for a new one.
Future<String?> askPassword(BuildContext context, {required String title, bool twice = false, bool wrong = false}) =>
    showDialog<String>(
      context: context,
      builder: (context) => _Password(title: title, twice: twice, wrong: wrong),
    );

class _Password extends StatefulWidget {
  const _Password({required this.title, required this.twice, required this.wrong});
  final String title;
  final bool twice, wrong;

  @override
  State<_Password> createState() => _PasswordState();
}

class _PasswordState extends State<_Password> {
  final first = TextEditingController(), second = TextEditingController();
  bool get fine => first.text.isNotEmpty && (!widget.twice || first.text == second.text);

  @override
  void dispose() {
    first.dispose();
    second.dispose();
    super.dispose();
  }

  void done() {
    if (fine) Navigator.pop(context, first.text);
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    final differ = widget.twice && second.text.isNotEmpty && first.text != second.text;
    return AlertDialog(
      title: Text(widget.title),
      content: SizedBox(
        width: 380,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .start,
          spacing: 12,
          children: [
            TextField(
              controller: first,
              autofocus: true,
              obscureText: true,
              onChanged: (_) => setState(() {}),
              onSubmitted: (_) => widget.twice ? FocusScope.of(context).nextFocus() : done(),
              decoration: InputDecoration(
                labelText: words.password,
                errorText: widget.wrong && first.text.isEmpty ? words.errWrongPassword : null,
              ),
            ),
            if (widget.twice) ...[
              TextField(
                controller: second,
                obscureText: true,
                onChanged: (_) => setState(() {}),
                onSubmitted: (_) => done(),
                decoration: InputDecoration(
                  labelText: words.passwordAgain,
                  errorText: differ ? words.passwordsDiffer : null,
                ),
              ),
              Text(words.passwordWarning),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: fine ? done : null, child: Text(words.ok)),
      ],
    );
  }
}
