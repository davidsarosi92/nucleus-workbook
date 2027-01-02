// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Questions, and errors in the user's language.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';

/// What the user is told of an error.
String told(Words words, CoreError e) => toldBy(words, e.code, e.values, e.message);

String toldBy(Words words, String code, Map<String, dynamic> values, String message) => switch (code) {
  'not_a_workbook' => words.errNotAWorkbook,
  'newer' => words.errNewer,
  'wrong_password' => words.errWrongPassword,
  'damaged' => words.errDamaged,
  'not_found' => words.errNotFound,
  'not_known' => words.errNotKnown,
  'page_over' => words.errPageOver,
  'not_allowed' => words.errNotAllowed,
  'disk_full' => words.errDiskFull,
  'disk' => words.errDisk(message),
  'not_only_data' => words.errNotOnlyData,
  'changed_outside' => words.errChangedOutside,
  'open_elsewhere' => words.errOpenElsewhere,
  'read_only' => words.errReadOnly,
  'role' => words.errRole,
  'not_shared' || 'not_shared_now' => words.errNotShared,
  'not_a_number' => words.errNotANumber,
  'not_a_date' => words.errNotADate,
  'not_a_moment' => words.errNotAMoment,
  'not_a_truth' => words.errNotATruth,
  'required' => words.errRequired,
  'too_small' => words.errTooSmall(limit(words, values)),
  'too_large' => words.errTooLarge(limit(words, values)),
  'not_in_list' => words.errNotInList,
  'not_there' => words.errNotThere('${values['value']}', '${values['sheet']}', '${values['name']}'),
  'needs_whole' => words.errNeedsWhole(words.localeName == 'hu' ? 'Rendelések[Összeg]' : 'Orders[Total]'),
  'other_sheet' => words.errOtherSheet,
  'no_name' => words.errNoName,
  'long_name' => words.errLongName(values['limit'] as int),
  'name_taken' => words.errNameTaken('${values['name']}'),
  'its_rows' => words.errItsRows,
  'its_key' => words.errItsKey,
  'no_key' => words.errNoKey,
  'from_source' => words.errFromSource,
  'update_unreachable' => words.errUpdateUnreachable,
  'update_none' => words.errUpdateNone,
  'update_moved' => words.errUpdateMoved,
  'update' => words.errUpdate(message),
  'unreachable' => words.errUnreachable,
  'no_file' => words.errNoFile,
  'login_refused' => words.errLoginRefused,
  'needs_password' => words.errNeedsPassword,
  'no_database' => words.errNoDatabase,
  'no_table' => words.errNoTable,
  'no_right' => words.errNoRight,
  'not_secure' => words.errNotSecure,
  'database_said' => words.errDatabaseSaid('${values['said']}'),
  'no_keychain' => words.errNoKeychain,
  'source_rows' => words.errSourceRows(values['limit'] as int),
  'not_agreed' => words.srcNotAgreed,
  'too_far' => words.errTooFar,
  'too_many_columns' => words.errTooManyColumns(values['limit'] as int),
  'too_many_choices' => words.errTooManyChoices(values['limit'] as int),
  'locked_cells' => words.errLocked(values['count'] as int),
  'too_many_cells' => words.errTooManyCells(values['limit'] as int),
  'nothing_common' => words.errNothingCommon,
  'same_sheet' => words.errSameSheet,
  'not_excel' => words.errNotExcel,
  'old_excel' => words.errOldExcel,
  'not_json' => words.errNotJson(values['line'] as int),
  'too_many_rows' => words.errTooManyRows('${values['name']}', values['limit'] as int),
  'rule_does_not_fit' => words.errRule,
  'computed' => words.errComputed('${values['name'] ?? ''}'),
  'no_value' => words.errNoValue('${values['why']}'),
  'circle' => words.errCircle((values['names'] as List? ?? const []).join(' → ')),
  'wrong_type' => words.errWrongType(_type(words, values['needs']), _type(words, values['is'])),
  'mixed_types' => words.errMixed(_type(words, values['one']), _type(words, values['other'])),
  'no_column' => words.errColumnGone,
  'needs_sum' => words.errNeedsSum,
  'rows_twice' => words.errRowsTwice,
  'one_column' => words.errOneColumn,
  'formula_long' => words.errFormulaLong,
  'formula_ends' => words.errFormulaEnds,
  'semicolon' => words.errSemicolon,
  'unexpected' => words.errUnexpected,
  'formula_deep' => words.errFormulaDeep,
  'open_text' => words.errOpenText,
  'open_name' => words.errOpenName,
  'open_bracket' => words.errOpenBracket,
  'number_long' => words.errNumberLong,
  'cannot_come_back' => words.errCannotComeBack,
  'open_brace' => words.errOpenBrace('{…}'),
  'page_size' => words.errPageSize,
  'page_long' => words.errPageLong,
  'too_many_groups' => words.errTooManyGroups(values['limit'] as int),
  'too_many_across' => words.errTooManyAcross(values['count'] as int, values['limit'] as int),
  'is_a_summary' => words.errIsASummary,
  'shared_before' => words.errSharedBefore,
  'shows_nothing' => words.errShowsNothing,
  'no_cells_here' => words.errNoCellsHere(words.localeName == 'hu' ? '=Ár * Mennyiség' : '=Price * Quantity'),
  'no_cell' => words.errNoCell,
  'is_free' => words.errIsFree,
  'only_free' => words.errOnlyFree,
  'no_columns' => words.errNoColumnsYet,
  'no_condition' => words.errNoCondition,
  'formula_kind' => words.errFormulaKind('${values['name']}'),
  'no_such_name' => words.errNoSuchName('${values['name']}') + _like(words, values),
  'elsewhere' => words.errElsewhere,
  'no_such_function' => words.errNoSuchFunction('${values['name']}') + _like(words, values),
  'arguments' => values['few'] == true ? words.errArgumentsFew : words.errArgumentsMany,
  'ai_key' => words.errAiKey('${values['why'] ?? ''}'),
  'ai_paid' => words.errAiPaid,
  'ai_no_model' => words.errAiNoModel('${values['why'] ?? ''}'),
  'ai_busy' => words.errAiBusy('${values['why'] ?? ''}'),
  'ai_limit' => words.errAiLimit,
  'ai_unreachable' => words.errAiUnreachable('${values['why'] ?? ''}'),
  'ai_refused' => words.errAiRefused,
  'ai_cut' => words.errAiCut,
  'ai_turns' => words.errAiTurns,
  'ai_stopped' => words.errAiStopped,
  'ai_address' => words.errAiAddress,
  'ai_nobody' => words.errAiNobody,
  'ai_not_let' => words.errAiNotLet,
  'ai_answering' => words.errAiAnswering,
  'ai_failed' => words.errAiFailed('${values['why'] ?? ''}'),
  'not_a_link' => words.errNotALink,
  'invitation_used' => words.errInvitationUsed,
  'invitation_late' => words.errInvitationLate,
  'invitation_unknown' => words.errInvitationUnknown,
  'hub_unreachable' => words.errHubUnreachable,
  'not_owner' => words.errNotOwner,
  'last_owner' => words.errLastOwner,
  'port' => words.errPort,
  'hub' || 'not_shared' || 'no_person' || 'no_device' || 'hub_in_use' || 'sync' => words.errHub(message),
  'hub_disk' => words.errHubDisk,
  'shared' => words.errShared,
  'needs_another' => words.errNeedsAnother,
  _ => words.errOther(message),
};

/// What was likely meant.
String _like(Words words, Map<String, dynamic> values) =>
    values['like'] == null ? '' : ' ${words.didYouMean('${values['like']}')}';

/// What a part of a formula is, within a sentence.
String _type(Words words, Object? name) => switch (name) {
  'nothing' => words.typeNothing,
  'text' || 'choice' => words.typeText,
  'number' => words.typeNumber,
  'date' => words.typeDate,
  'moment' => words.typeMoment,
  'truth' => words.typeTruth,
  _ => '$name',
};

/// A limit in the user's language.
String limit(Words words, Map<String, dynamic> v) =>
    Core.ask('value.show', {'language': words.localeName, 'kind': v['kind'], 'value': v['limit']}) as String;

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

/// Asks for a name until [take] takes it.
Future<void> askName(
  BuildContext context, {
  required String title,
  required String had,
  required void Function(String) take,
}) => showDialog<void>(
  context: context,
  builder: (context) => _Name(title: title, had: had, take: take),
);

class _Name extends StatefulWidget {
  const _Name({required this.title, required this.had, required this.take});
  final String title, had;
  final void Function(String) take;

  @override
  State<_Name> createState() => _NameState();
}

class _NameState extends State<_Name> {
  late final name = TextEditingController.fromValue(
    TextEditingValue(
      text: widget.had,
      selection: TextSelection(baseOffset: 0, extentOffset: widget.had.length),
    ),
  );
  final focus = FocusNode();
  String? wrong;

  @override
  void dispose() {
    focus.dispose();
    name.dispose();
    super.dispose();
  }

  void done() {
    try {
      widget.take(name.text);
      Navigator.pop(context);
    } on CoreError catch (e) {
      setState(() => wrong = told(Words.of(context), e));
      focus.requestFocus();
    }
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: Text(widget.title),
    content: SizedBox(
      width: 380,
      child: TextField(
        controller: name,
        focusNode: focus,
        autofocus: true,
        onSubmitted: (_) => done(),
        decoration: InputDecoration(errorText: wrong, errorMaxLines: 3),
      ),
    ),
    actions: [
      TextButton(onPressed: () => Navigator.pop(context), child: Text(Words.of(context).cancel)),
      FilledButton(onPressed: done, child: Text(Words.of(context).ok)),
    ],
  );
}

/// A menu at a place on the screen, with a line where null stands; what was
/// chosen.
Future<T?> popup<T>(BuildContext context, Offset at, List<(String, T)?> items) {
  final all = Overlay.of(context).context.findRenderObject()! as RenderBox;
  final here = all.globalToLocal(at);
  return showMenu<T>(
    context: context,
    position: RelativeRect.fromRect(here & Size.zero, Offset.zero & all.size),
    items: [
      for (final i in items)
        if (i case (final label, final value))
          PopupMenuItem<T>(height: 32, value: value, child: Text(label))
        else
          const PopupMenuDivider(height: 8),
    ],
  );
}

/// Asks what a file is to be called; [taken]: whether there is one of a name.
Future<String?> askFileName(BuildContext context, String name, bool Function(String) taken) => showDialog<String>(
  context: context,
  builder: (context) => _FileName(name: name, taken: taken),
);

class _FileName extends StatefulWidget {
  const _FileName({required this.name, required this.taken});
  final String name;
  final bool Function(String) taken;

  @override
  State<_FileName> createState() => _FileNameState();
}

class _FileNameState extends State<_FileName> {
  late final _name = TextEditingController(text: widget.name)
    ..selection = TextSelection(baseOffset: 0, extentOffset: widget.name.length);

  String get _clean => _name.text.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' ').trim();
  bool get _taken => widget.taken(_clean);
  bool get _fine => _clean.isNotEmpty && !_clean.startsWith('.') && !_taken;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  void _done() {
    if (_fine) Navigator.pop(context, _clean);
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(words.saveNameTitle),
      content: SizedBox(
        width: 400,
        child: TextField(
          controller: _name,
          autofocus: true,
          maxLength: 100,
          onChanged: (_) => setState(() {}),
          onSubmitted: (_) => _done(),
          decoration: InputDecoration(
            labelText: words.saveNameLabel,
            errorText: _clean.isNotEmpty && _taken ? words.saveNameTaken : null,
          ),
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: _fine ? _done : null, child: Text(words.save)),
      ],
    );
  }
}
