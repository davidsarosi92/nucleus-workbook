// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Sharing a workbook, joining one, and who it is shared with.
library;

import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'changes.dart';
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';

/// What the program can do of it, if the parts for it are built in.
abstract final class Sharing {
  static final bool there = Core.parts().toSet().contains('share');

  /// Whether others can come to this computer: a phone is not always there for them.
  static final bool hosts = there && Core.parts().contains('hub');

  /// Whether [s] is an invitation, whatever is in it.
  static bool isLink(String s) => s.trimLeft().startsWith('nucleus-workbook://');

  /// The shared workbooks on this computer.
  static List<Map<String, dynamic>> get all => there ? (Core.ask('share.list') as List).cast() : const [];

  /// This computer's hub goes on as long as any window is open: whoever ran
  /// it may have been closed.
  static Timer? watch() {
    if (!hosts) return null;
    void wake() => unawaited(
      Core.later('hub.wake').then(
        (_) {},
        onError: (Object _) {
          // What is wrong with it is told where it is looked at.
        },
      ),
    );
    wake();
    return Timer.periodic(const Duration(seconds: 10), (_) => wake());
  }

  static Future<dynamic> hub(Map<String, Object?> ask) => Core.later('hub.ask', {'ask': ask});

  /// What the user is called, as they said the last time.
  static String get name => (Core.ask('desk.settings') as Map)['name'] as String? ?? '';
  static set name(String n) => Core.ask('desk.set', {'name': 'name', 'value': n});

  /// What others see this computer called. A test says another.
  static String machine = Ground.machine;
}

/// How a workbook is to be shared.
class ShareAs {
  const ShareAs(this.name, this.person, this.link);
  final String name, person;

  /// An invitation of another computer's hub; null: this one's.
  final String? link;
}

Future<ShareAs?> askShare(BuildContext context, String name) => showDialog<ShareAs>(
  context: context,
  builder: (context) => _Share(name: name),
);

/// Asks for an invitation and who comes; [link] if there is one already.
Future<(String link, String person)?> askJoin(BuildContext context, [String link = '']) => showDialog<(String, String)>(
  context: context,
  builder: (context) => _Join(link: link),
);

class _Share extends StatefulWidget {
  const _Share({required this.name});
  final String name;

  @override
  State<_Share> createState() => _ShareState();
}

/// What a link is for, or null if it is none.
String? _what(String link) {
  try {
    return (Core.ask('share.link', {'link': link}) as Map)['what'] as String;
  } on CoreError {
    return null;
  }
}

class _ShareState extends State<_Share> {
  late final name = TextEditingController(text: widget.name);
  final person = TextEditingController(text: Sharing.name), link = TextEditingController();
  bool here = Sharing.hosts;

  bool get fine =>
      name.text.trim().isNotEmpty && person.text.trim().isNotEmpty && (here || _what(link.text) == 'share');

  @override
  void dispose() {
    name.dispose();
    person.dispose();
    link.dispose();
    super.dispose();
  }

  void done() {
    if (fine) Navigator.pop(context, ShareAs(name.text.trim(), person.text.trim(), here ? null : link.text));
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    void typed(String _) => setState(() {});
    return AlertDialog(
      title: Text(words.shareTitle),
      scrollable: true,
      content: SizedBox(
        width: 480,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            Text(words.shareText),
            TextField(
              controller: name,
              onChanged: typed,
              decoration: InputDecoration(labelText: words.shareName),
            ),
            TextField(
              controller: person,
              autofocus: true,
              onChanged: typed,
              onSubmitted: (_) => done(),
              decoration: InputDecoration(labelText: words.sharePerson),
            ),
            if (Sharing.hosts)
              RadioGroup<bool>(
                groupValue: here,
                onChanged: (v) => setState(() => here = v!),
                child: Column(
                  children: [
                    RadioListTile(
                      contentPadding: EdgeInsets.zero,
                      value: true,
                      title: Text(words.shareHere),
                      subtitle: Text(words.shareHereText),
                    ),
                    RadioListTile(
                      contentPadding: EdgeInsets.zero,
                      value: false,
                      title: Text(words.shareThere),
                      subtitle: Text(words.shareThereText),
                    ),
                  ],
                ),
              ),
            if (!here)
              TextField(
                controller: link,
                onChanged: typed,
                decoration: InputDecoration(
                  labelText: words.shareLink,
                  errorText: link.text.isNotEmpty && _what(link.text) != 'share' ? words.errNotALink : null,
                ),
              ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: fine ? done : null, child: Text(words.share)),
      ],
    );
  }
}

class _Join extends StatefulWidget {
  const _Join({required this.link});
  final String link;

  @override
  State<_Join> createState() => _JoinState();
}

class _JoinState extends State<_Join> {
  late final link = TextEditingController(text: widget.link.trim());
  final person = TextEditingController(text: Sharing.name);

  bool get fine => person.text.trim().isNotEmpty && _what(link.text) == 'join';

  @override
  void dispose() {
    link.dispose();
    person.dispose();
    super.dispose();
  }

  void done() {
    if (fine) Navigator.pop(context, (link.text, person.text.trim()));
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(words.joinTitle),
      content: SizedBox(
        width: 480,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            Text(words.joinText),
            TextField(
              controller: link,
              autofocus: widget.link.isEmpty,
              onChanged: (_) => setState(() {}),
              decoration: InputDecoration(
                labelText: words.shareLink,
                errorText: link.text.isNotEmpty && _what(link.text) != 'join' ? words.errNotALink : null,
              ),
            ),
            TextField(
              controller: person,
              autofocus: widget.link.isNotEmpty,
              onChanged: (_) => setState(() {}),
              onSubmitted: (_) => done(),
              decoration: InputDecoration(labelText: words.sharePerson),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: fine ? done : null, child: Text(words.join)),
      ],
    );
  }
}

/// Who [book] is shared with. Whether it is not shared any more.
Future<bool> showPeople(BuildContext context, Book book) async =>
    await showDialog<bool>(
      context: context,
      builder: (context) => _People(book: book),
    ) ??
    false;

class _People extends StatefulWidget {
  const _People({required this.book});
  final Book book;

  @override
  State<_People> createState() => _PeopleState();
}

class _PeopleState extends State<_People> {
  List<Map<String, dynamic>>? people;

  /// This computer's hub, if the workbook is there.
  Map<String, dynamic>? hub;
  String? id;
  CoreError? wrong;
  bool busy = false;

  /// The link just made, and who it is for.
  (String person, String link)? made;
  bool copied = false;
  final name = TextEditingController();
  String role = 'editor';

  @override
  void initState() {
    super.initState();
    _do(() async {});
  }

  @override
  void dispose() {
    name.dispose();
    super.dispose();
  }

  Future<dynamic> ask(Map<String, Object?> what) => widget.book.askBeside('share.manage', {'ask': what});

  /// Does something, then looks at how it is.
  Future<void> _do(Future<void> Function() what) async {
    setState(() => busy = true);
    try {
      await what();
      final is_ = await ask({'do': 'people'}) as Map<String, dynamic>;
      final state = await Sharing.hub({'do': 'state'}) as Map<String, dynamic>;
      if (!mounted) return;
      setState(() {
        wrong = null;
        id = is_['book'] as String;
        people = (is_['people'] as List).cast();
        hub = (state['books'] as List).any((b) => (b as Map)['id'] == id) ? state : null;
      });
    } on CoreError catch (e) {
      if (mounted) setState(() => wrong = e);
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  Future<void> _invite(String person, String called) => _do(() async {
    final link = await ask({'do': 'invite', 'person': person}) as String;
    if (mounted) _show(called, link);
  });

  void _show(String person, String link) => setState(() {
    made = (person, link);
    copied = false;
  });

  void _add() {
    final called = name.text.trim();
    if (called.isEmpty || busy) return;
    unawaited(
      _do(() async {
        final person = await ask({'do': 'add', 'name': called, 'role': role}) as String;
        name.clear();
        final link = await ask({'do': 'invite', 'person': person}) as String;
        if (mounted) _show(called, link);
      }),
    );
  }

  Future<void> _drop(String title, Map<String, Object?> what) async {
    final words = Words.of(context);
    if (await choose(context, title, words.dropText, [(words.drop, true)]) == true) await _do(() => ask(what));
  }

  Future<void> _end() async {
    final words = Words.of(context);
    if (await choose(context, words.endTitle, words.endText, [(words.end, true)]) != true) return;
    setState(() => busy = true);
    try {
      await (hub == null ? ask({'do': 'end'}) : Sharing.hub({'do': 'end', 'book': id}));
      if (mounted) Navigator.pop(context, true);
    } on CoreError catch (e) {
      if (mounted) {
        setState(() {
          wrong = e;
          busy = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), small = TextTheme.of(context).bodySmall;
    return AlertDialog(
      title: Text(words.peopleTitle),
      scrollable: true,
      content: SizedBox(
        width: 560,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            if (busy) const LinearProgressIndicator(minHeight: 2),
            if (wrong case final e?) Text(told(words, e), style: TextStyle(color: ColorScheme.of(context).error)),
            for (final p in people ?? const <Map<String, dynamic>>[]) ..._person(words, small, p),
            if (people != null) ...[
              const Divider(),
              Row(
                spacing: 12,
                children: [
                  Expanded(
                    child: TextField(
                      controller: name,
                      onChanged: (_) => setState(() {}),
                      onSubmitted: (_) => _add(),
                      decoration: InputDecoration(labelText: words.inviteWhom),
                    ),
                  ),
                  _RoleButton(role: role, set: busy ? null : (r) => setState(() => role = r)),
                  FilledButton.tonal(
                    onPressed: busy || name.text.trim().isEmpty ? null : _add,
                    child: Text(words.invite),
                  ),
                ],
              ),
              Text(words.inviteText, style: small),
            ],
            if (made case (final person, final link)?)
              Card.filled(
                margin: EdgeInsets.zero,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: .start,
                    spacing: 8,
                    children: [
                      Text(words.inviteMade(person)),
                      FilledButton.icon(
                        onPressed: () {
                          unawaited(Clipboard.setData(ClipboardData(text: link)));
                          setState(() => copied = true);
                        },
                        icon: Icon(copied ? Icons.check : Icons.copy, size: 18),
                        label: Text(copied ? words.inviteCopied : words.inviteCopy),
                      ),
                    ],
                  ),
                ),
              ),
            if (people != null) ...[
              const Divider(),
              if (hub case final h?) Text(words.hubHere(h['port'] as int)),
              if (hub?['trouble'] != null) Text(words.errPort, style: TextStyle(color: ColorScheme.of(context).error)),
              Align(
                alignment: .centerLeft,
                child: TextButton(onPressed: busy ? null : _end, child: Text(words.end)),
              ),
            ],
          ],
        ),
      ),
      actions: [FilledButton(onPressed: () => Navigator.pop(context, false), child: Text(words.close))],
    );
  }

  List<Widget> _person(Words words, TextStyle? small, Map<String, dynamic> p) {
    final id = p['id'] as String, called = p['name'] as String;
    final devices = [
      for (final d in (p['devices'] as List).cast<Map<String, dynamic>>())
        if (d['out'] != true) d,
    ];
    return [
      ListTile(
        contentPadding: EdgeInsets.zero,
        leading: const Icon(Icons.person_outline),
        title: Text(called),
        subtitle: p['invited'] == true ? Text(words.personInvited) : null,
        trailing: Row(
          mainAxisSize: .min,
          children: [
            _RoleButton(
              role: p['role'] as String,
              set: busy
                  ? null
                  : (r) => _do(() async {
                      await ask({'do': 'role', 'person': id, 'role': r});
                    }),
            ),
            IconButton(
              onPressed: busy ? null : () => _invite(id, called),
              icon: const Icon(Icons.add_link),
              tooltip: words.inviteDevice,
            ),
            IconButton(
              onPressed: busy ? null : () => _drop(words.dropPerson(called), {'do': 'drop_person', 'person': id}),
              icon: const Icon(Icons.person_remove_outlined),
              tooltip: words.drop,
            ),
          ],
        ),
      ),
      for (final d in devices)
        Padding(
          padding: const EdgeInsets.only(left: 40),
          child: Row(
            spacing: 8,
            children: [
              const Icon(Icons.computer, size: 16),
              Expanded(child: Text(d['name'] as String, style: small)),
              TextButton(
                onPressed: busy
                    ? null
                    : () => _drop(words.dropPerson(d['name'] as String), {'do': 'drop_device', 'device': d['id']}),
                child: Text(words.drop),
              ),
            ],
          ),
        ),
    ];
  }
}

/// Shows a role, and offers the others with what each may do.
class _RoleButton extends StatelessWidget {
  const _RoleButton({required this.role, required this.set});
  final String role;
  final void Function(String)? set;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return PopupMenuButton<String>(
      tooltip: words.roleSet,
      enabled: set != null,
      initialValue: role,
      onSelected: (r) => r == role ? null : set!(r),
      itemBuilder: (_) => [
        for (final (r, what) in [
          ('owner', words.roleOwnerText),
          ('editor', words.roleEditorText),
          ('contributor', words.roleContributorText),
          ('reader', words.roleReaderText),
        ])
          PopupMenuItem(
            value: r,
            child: ListTile(contentPadding: EdgeInsets.zero, title: Text(roleOf(words, r)), subtitle: Text(what)),
          ),
      ],
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
        child: Row(
          mainAxisSize: .min,
          children: [Text(roleOf(words, role)), const Icon(Icons.arrow_drop_down, size: 18)],
        ),
      ),
    );
  }
}
