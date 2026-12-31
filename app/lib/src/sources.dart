// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Sheets that show another workbook's or a database's table: where they are
/// from, and reading them again.
library;

import 'dart:async';

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'columns.dart' show showValue;
import 'core.dart';
import 'dialogs.dart';
import 'files.dart';
import 'states.dart' show momentOf;

typedef Json = Map<String, dynamic>;

/// Where a sheet is from, as one reads it.
String placeOf(Json from) => switch (from['kind']) {
  'book' => fileName(from['path'] as String),
  _ => '${from['table'] ?? ''}, ${from['database']} (${from['host']})',
};

/// Reads the sheets of a workbook again when it is time, and remembers why one
/// could not be.
class Sources extends ChangeNotifier {
  Sources(this.book) {
    _clock = Timer.periodic(const Duration(seconds: 20), (_) => _due());
    // What was read long ago is read again when the workbook is opened.
    scheduleMicrotask(_due);
    book.addListener(_look);
    _look();
  }

  /// Whether the program was built with it.
  static final bool there = Core.parts().contains('sources');

  final Book book;
  late final Timer _clock;
  final _tried = <String, DateTime>{};
  final _wrong = <String, CoreError>{};
  final _reading = <String>{};
  bool _gone = false;

  CoreError? wrong(String sheet) => _wrong[sheet];
  bool reading(String sheet) => _reading.contains(sheet);

  /// How many cells of a sheet wait to be written into its database, and how
  /// many ask something.
  (int, int) waits(String sheet) => _waits[sheet] ?? (0, 0);
  final _waits = <String, (int, int)>{};
  Timer? _soon;

  /// After each change: is there something to send?
  void _look() {
    if (_gone || !there || book.working) return;
    for (final s in book.sheets) {
      if ((s['link'] as Json?)?['work'] != true) continue;
      final id = s['id'] as String;
      final is_ = book.ask('sources.waits', {'sheet': id}) as Json;
      _waits[id] = (is_['waits'] as int, is_['asks'] as int);
    }
    if (book.readOnly) return;
    _soon?.cancel();
    if (_waits.keys.any(_sends)) _soon = Timer(const Duration(milliseconds: 300), _sendAll);
  }

  /// Nothing is sent by itself where the user has to say something first, or
  /// where it has just failed.
  bool _sends(String id) => waits(id).$1 > 0 && !reading(id) && _wrong[id] == null;

  void _sendAll() {
    for (final id in _waits.keys.where(_sends).toList()) {
      unawaited(send(id));
    }
  }

  /// Writes what waits into the database; whether that went.
  Future<bool> send(String sheet, {bool agree = false, String? password, bool keep = false}) async =>
      await _ask('sources.send', sheet, {'agree': agree, 'password': password, 'keep': keep}) != null;

  void _due() {
    if (_gone || !there || book.readOnly || book.working) return;
    // What could not be sent is tried again, unless it is for the user to help.
    for (final id in _waits.keys) {
      if (waits(id).$1 > 0 && !reading(id) && const ['unreachable', 'database_said'].contains(_wrong[id]?.code)) {
        unawaited(send(id));
      }
    }
    final now = DateTime.now();
    for (final s in book.sheets) {
      final link = s['link'] as Json?, id = s['id'] as String;
      final every = link?['every'] as int?;
      if (every == null || reading(id)) continue;
      final read = DateTime.fromMillisecondsSinceEpoch((link!['at'] as int) * 1000);
      final last = _tried[id];
      final since = now.difference(last != null && last.isAfter(read) ? last : read);
      if (since >= Duration(minutes: every)) unawaited(renew(id));
    }
  }

  /// Reads one again; what changed, or null if it could not be read.
  Future<Json?> renew(String sheet, {bool agree = false, String? password, bool keep = false, Json? from}) async {
    _tried[sheet] = DateTime.now();
    // What waits goes first, so that as little as can be is asked about.
    if (waits(sheet).$1 > 0) {
      if (!await send(sheet, agree: agree, password: password, keep: keep)) return null;
    }
    return _ask('sources.renew', sheet, {'agree': agree, 'password': password, 'keep': keep, 'from': from});
  }

  Future<Json?> _ask(String command, String sheet, Map<String, Object?> request) async {
    if (_gone || reading(sheet) || book.working) return null;
    _reading.add(sheet);
    notifyListeners();
    try {
      final done = await book.askBeside(command, {...request, 'sheet': sheet}) as Json;
      _wrong.remove(sheet);
      return done;
    } on CoreError catch (e) {
      _wrong[sheet] = e;
      return null;
    } finally {
      _reading.remove(sheet);
      if (!_gone) {
        book.changed();
        notifyListeners();
      }
    }
  }

  @override
  void dispose() {
    _gone = true;
    book.removeListener(_look);
    _soon?.cancel();
    _clock.cancel();
    super.dispose();
  }
}

/// How often it is read again, by its minutes.
List<(String, int?)> _often(Words words) => [
  (words.srcNever, null),
  for (final n in [1, 5, 15]) (words.srcMinutes(n), n),
  (words.srcHour, 60),
  (words.srcDay, 1440),
];

/// Above a sheet that is from elsewhere: from where, and as of when.
class SourceBar extends StatelessWidget {
  const SourceBar({super.key, required this.sources, required this.sheet});
  final Sources sources;
  final Json sheet;

  Book get book => sources.book;
  String get _id => sheet['id'] as String;
  Json get _link => sheet['link'] as Json;

  void _say(BuildContext context, String text) =>
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));

  Future<void> _renew(BuildContext context, {bool agree = false, Json? from}) async {
    final words = Words.of(context);
    String? password;
    var keep = false;
    for (var again = false; ; again = true) {
      final done = await sources.renew(_id, agree: agree, password: password, keep: keep, from: from);
      if (!context.mounted) return;
      if (done != null) {
        final is_ = done['is'] as Json?;
        final unfit = is_?['unfit'] as int? ?? 0;
        return _say(
          context,
          [
            if (is_ == null || is_['new'] == 0 && is_['changed'] == 0 && is_['gone'] == 0)
              words.srcSame
            else
              words.srcRenewed(is_['new'] as int, is_['changed'] as int, is_['gone'] as int),
            if (unfit > 0) words.srcUnfit(unfit),
          ].join(' '),
        );
      }
      final code = sources.wrong(_id)?.code;
      if (!const ['needs_password', 'login_refused', 'wrong_password'].contains(code)) return;
      final given = await showDialog<(String, bool)>(
        context: context,
        builder: (_) => _AskKey(place: placeOf(from ?? _link['from'] as Json), wrong: again),
      );
      if (given == null || !context.mounted) return;
      (password, keep) = given;
    }
  }

  Future<void> _move(BuildContext context) async {
    final path = await Files.of.toOpen(Words.of(context).workbookFiles);
    if (path == null || !context.mounted) return;
    await _renew(context, agree: true, from: {...(_link['from'] as Json), 'path': path});
  }

  void _act(BuildContext context, String command, [Map<String, Object?> what = const {}]) {
    try {
      book.act(command, {'sheet': _id, ...what});
    } on CoreError catch (e) {
      tell(context, e);
    }
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: sources,
    builder: (context, _) {
      final words = Words.of(context), colors = ColorScheme.of(context);
      final wrong = sources.wrong(_id), reading = sources.reading(_id), waits = sources.waits(_id);
      final when = momentOf(context, (_link['at'] as int) * 1000);
      final from = _link['from'] as Json, every = _link['every'] as int?;
      final asks = wrong?.code == 'not_agreed';
      final can = !book.readOnly && !book.working && !reading;
      return Material(
        color: wrong == null ? colors.secondaryContainer : colors.errorContainer,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
          child: Row(
            spacing: 8,
            children: [
              Icon(wrong == null ? Icons.link : Icons.link_off, size: 18),
              Expanded(
                child: Column(
                  crossAxisAlignment: .start,
                  children: [
                    Text(
                      _link['work'] == true
                          ? words.srcWorkFrom(placeOf(from), when)
                          : words.srcFrom(placeOf(from), when),
                      maxLines: 1,
                      overflow: .ellipsis,
                    ),
                    if (wrong != null) Text(asks ? told(words, wrong) : words.srcStale(told(words, wrong))),
                  ],
                ),
              ),
              if (waits.$1 > 0) Text(words.srcWaits(waits.$1)) else if (reading) Text(words.srcReading),
              if (waits.$2 > 0)
                FilledButton.tonal(
                  onPressed: () => showDialog<void>(
                    context: context,
                    builder: (_) => _Review(sources: sources, sheet: sheet),
                  ),
                  child: Text(words.srcReview(waits.$2)),
                ),
              if (!book.readOnly) ...[
                TextButton(
                  onPressed: can ? () => _renew(context, agree: asks) : null,
                  child: Text(asks ? words.srcAllow : words.srcRefresh),
                ),
                MenuAnchor(
                  menuChildren: [
                    for (final (name, n) in _often(words))
                      MenuItemButton(
                        leadingIcon: Icon(Icons.check, size: 16, color: n == every ? null : Colors.transparent),
                        onPressed: () => _act(context, 'sources.every', {'every': n}),
                        child: Text('${words.srcEvery}: $name'),
                      ),
                    const Divider(height: 8),
                    if (from['kind'] == 'book')
                      MenuItemButton(onPressed: () => _move(context), child: Text(words.srcMove)),
                    MenuItemButton(onPressed: () => _act(context, 'sources.unlink'), child: Text(words.srcUnlink)),
                  ],
                  builder: (context, c, _) => IconButton(
                    tooltip: words.srcMore,
                    icon: const Icon(Icons.more_vert, size: 18),
                    visualDensity: VisualDensity.compact,
                    onPressed: can ? () => c.isOpen ? c.close() : c.open() : null,
                  ),
                ),
              ],
            ],
          ),
        ),
      );
    },
  );
}

/// One's own changes that did not get into the database.
class _Review extends StatelessWidget {
  const _Review({required this.sources, required this.sheet});
  final Sources sources;
  final Json sheet;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: sources,
    builder: (context, _) {
      final book = sources.book, words = Words.of(context), id = sheet['id'] as String;
      final all = (book.ask('sources.questions', {'sheet': id}) as List).cast<Json>();
      final columns = {for (final c in sheet['columns'] as List) (c as Json)['id']: c};
      void answer(List<Json> which, {required bool over}) {
        try {
          book.act('sources.answer', {
            'sheet': id,
            'which': [
              for (final q in which) [q['row'], q['column'], q['now']],
            ],
            'over': over,
          });
        } on CoreError catch (e) {
          tell(context, e);
        }
      }

      String shown(Json q, String which) => switch (q[which]) {
        final String v => showValue(book, columns[q['column']]?['kind'] as String? ?? 'text', v),
        _ => words.srcEmpty,
      };
      return AlertDialog(
        title: Text(words.srcReviewTitle),
        content: SizedBox(
          width: 640,
          height: 380,
          child: Column(
            crossAxisAlignment: .stretch,
            spacing: 12,
            children: [
              Text(words.srcReviewText),
              Expanded(
                child: ListView.separated(
                  itemCount: all.length,
                  separatorBuilder: (_, _) => const Divider(height: 20),
                  itemBuilder: (context, i) {
                    final q = all[i], gone = q['gone'] != null;
                    final theme = TextTheme.of(context);
                    return Column(
                      crossAxisAlignment: .start,
                      spacing: 4,
                      children: [
                        Text('${q['name'] ?? ''} · ${columns[q['column']]?['name'] ?? ''}', style: theme.titleSmall),
                        Text(
                          gone
                              ? words.srcRowGone
                              : q['why'] != null
                              ? words.srcRefused(q['why'] as String)
                              : words.srcFirst,
                          style: theme.bodySmall,
                        ),
                        if (!gone) Text('${words.srcTheirs}: ${shown(q, 'now')}'),
                        Text('${words.srcMine}: ${shown(q, 'mine')}'),
                        if (!book.readOnly)
                          Row(
                            mainAxisAlignment: .end,
                            spacing: 8,
                            children: [
                              TextButton(
                                onPressed: () => answer([q], over: false),
                                child: Text(gone ? words.ok : words.srcLetGo),
                              ),
                              if (!gone)
                                FilledButton.tonal(
                                  onPressed: () => answer([q], over: true),
                                  child: Text(q['why'] != null ? words.srcTryAgain : words.srcOverwrite),
                                ),
                            ],
                          ),
                      ],
                    );
                  },
                ),
              ),
            ],
          ),
        ),
        actions: [
          if (all.length > 1 && !book.readOnly)
            TextButton(onPressed: () => answer(all, over: false), child: Text(words.srcLetGoAll)),
          FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close)),
        ],
      );
    },
  );
}

/// The password of a place, and whether to keep it.
class _AskKey extends StatefulWidget {
  const _AskKey({required this.place, required this.wrong});
  final String place;
  final bool wrong;

  @override
  State<_AskKey> createState() => _AskKeyState();
}

class _AskKeyState extends State<_AskKey> {
  final _text = TextEditingController();
  bool _keep = false;

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  void _done() => Navigator.pop(context, (_text.text, _keep));

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    return AlertDialog(
      title: Text(words.srcPassword(widget.place)),
      content: SizedBox(
        width: 400,
        child: Column(
          mainAxisSize: .min,
          children: [
            TextField(
              controller: _text,
              autofocus: true,
              obscureText: true,
              onSubmitted: (_) => _done(),
              decoration: InputDecoration(
                labelText: words.password,
                errorText: widget.wrong ? words.errWrongPassword : null,
              ),
            ),
            CheckboxListTile(
              contentPadding: EdgeInsets.zero,
              controlAffinity: .leading,
              value: _keep,
              onChanged: (on) => setState(() => _keep = on!),
              title: Text(words.srcKeep),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: _done, child: Text(words.ok)),
      ],
    );
  }
}

/// Asks where from, and makes a sheet of it.
Future<void> addSource(BuildContext context, Book book) => showDialog<void>(
  context: context,
  builder: (_) => _Add(book: book),
);

class _Add extends StatefulWidget {
  const _Add({required this.book});
  final Book book;

  @override
  State<_Add> createState() => _AddState();
}

class _AddState extends State<_Add> {
  String _kind = 'book', _tls = 'verify';
  final _host = TextEditingController(), _port = TextEditingController(), _database = TextEditingController();
  final _user = TextEditingController(), _password = TextEditingController(), _sought = TextEditingController();
  String? _path;
  bool _keep = false, _busy = false, _asks = false, _work = false;
  int? _every;
  CoreError? _wrong;

  /// What can be shown there, once it is known, and which of it is chosen.
  List<Json>? _all;
  Json? _chosen;

  static const _ports = {'postgres': '5432', 'nucleus': '20035'};

  @override
  void dispose() {
    for (final c in [_host, _port, _database, _user, _password, _sought]) {
      c.dispose();
    }
    super.dispose();
  }

  /// Anything about the place is another: what was there is not known.
  void _other(VoidCallback what) => setState(() {
    what();
    _all = null;
    _chosen = null;
    _wrong = null;
  });

  Json _from([Json? which]) => _kind == 'book'
      ? {'kind': 'book', 'path': _path, 'sheet': which?['id'] ?? '00000000-0000-0000-0000-000000000000'}
      : {
          'kind': _kind,
          'host': _host.text.trim(),
          'port': int.tryParse(_port.text) ?? 0,
          'database': _database.text.trim(),
          'user': _user.text.trim(),
          'tls': _tls,
          'schema': which?['schema'] ?? '',
          'table': which?['name'] ?? '',
        };

  Map<String, Object?> get _key => {'password': _password.text.isEmpty ? null : _password.text, 'keep': _keep};

  bool get _ready =>
      !_busy &&
      (_kind == 'book'
          ? _path != null
          : _host.text.trim().isNotEmpty &&
                _user.text.trim().isNotEmpty &&
                _database.text.trim().isNotEmpty &&
                (int.tryParse(_port.text) ?? 0) > 0 &&
                int.parse(_port.text) < 65536);

  Future<void> _do(Future<void> Function() what) async {
    setState(() {
      _busy = true;
      _wrong = null;
    });
    try {
      await what();
    } on CoreError catch (e) {
      if (mounted) {
        setState(() {
          _wrong = e;
          if (const ['needs_password', 'wrong_password'].contains(e.code)) _asks = true;
        });
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _look() => _do(() async {
    final all = (await Core.later('sources.look', {'from': _from(), ..._key}) as List).cast<Json>();
    if (!mounted) return;
    setState(() {
      _all = all;
      _chosen = all.length == 1 ? all.first : null;
    });
  });

  Future<void> _file() async {
    final path = await Files.of.toOpen(Words.of(context).workbookFiles);
    if (path == null || !mounted) return;
    _other(() {
      _path = path;
      _asks = false;
      _password.clear();
    });
    await _look();
  }

  Future<void> _add() => _do(() async {
    final words = Words.of(context), say = ScaffoldMessenger.of(context), which = _chosen!;
    final done = await widget.book.actLater('sources.add', {
      'from': _from(which),
      ..._key,
      'name': which['name'],
      'every': _every,
      'work': _work && _kind != 'book',
    }) as Json;
    widget.book.show = done['sheet'] as String;
    widget.book.changed();
    final left = (done['left_out'] as List).join(', '), is_ = done['is'] as Json;
    say.showSnackBar(
      SnackBar(
        content: Text(
          [
            words.srcRows(is_['new'] as int),
            if (left.isNotEmpty) words.srcLeftOut(left),
            if (is_['unfit'] as int > 0) words.srcUnfit(is_['unfit'] as int),
          ].join(' '),
        ),
      ),
    );
    if (mounted) Navigator.pop(context);
  });

  Widget _field(TextEditingController c, String label, {bool secret = false, int flex = 1}) => Expanded(
    flex: flex,
    child: TextField(
      controller: c,
      obscureText: secret,
      decoration: InputDecoration(labelText: label),
      onChanged: (_) => _other(() {}),
      onSubmitted: (_) => _ready ? _look() : null,
    ),
  );

  List<Widget> _place(Words words) => [
    if (_kind == 'book') ...[
      Row(
        spacing: 12,
        children: [
          OutlinedButton(onPressed: _busy ? null : _file, child: Text(words.srcChooseFile)),
          if (_path case final p?)
            Expanded(
              child: Tooltip(
                message: p,
                child: Text(fileName(p), maxLines: 1, overflow: .ellipsis),
              ),
            ),
        ],
      ),
      if (_asks) Row(spacing: 12, children: [_field(_password, words.password, secret: true)]),
    ] else ...[
      Row(
        spacing: 12,
        children: [
          _field(_host, words.srcHost, flex: 3),
          _field(_port, words.srcPort),
          _field(_database, words.srcDatabase, flex: 2),
        ],
      ),
      Row(spacing: 12, children: [_field(_user, words.srcUser), _field(_password, words.password, secret: true)]),
      DropdownMenu<String>(
        initialSelection: _tls,
        width: 420,
        onSelected: (t) => _other(() => _tls = t!),
        dropdownMenuEntries: [
          DropdownMenuEntry(value: 'verify', label: words.srcVerify),
          DropdownMenuEntry(value: 'unverified', label: words.srcUnverified),
          DropdownMenuEntry(value: 'off', label: words.srcOff),
        ],
      ),
      if (_tls != 'verify')
        Text(_tls == 'off' ? words.srcPlain : words.srcWeak, style: TextStyle(color: ColorScheme.of(context).error)),
    ],
    if (_kind != 'book' || _asks)
      CheckboxListTile(
        contentPadding: EdgeInsets.zero,
        controlAffinity: .leading,
        visualDensity: VisualDensity.compact,
        value: _keep,
        onChanged: (on) => setState(() => _keep = on!),
        title: Text(words.srcKeep),
      ),
  ];

  List<Widget> _tables(Words words, List<Json> all) {
    final sought = _sought.text.toLowerCase();
    String of(Json t) => switch (t['schema']) {
      final String s when s.isNotEmpty && s != 'public' => '$s.${t['name']}',
      _ => t['name'] as String,
    };
    final some = [
      for (final t in all)
        if (of(t).toLowerCase().contains(sought)) t,
    ];
    final colors = ColorScheme.of(context);
    return [
      Text(_kind == 'book' ? words.srcWhichSheet : words.srcWhich, style: TextTheme.of(context).titleSmall),
      if (all.isEmpty) Text(words.srcNothing),
      if (all.length > 8)
        TextField(
          controller: _sought,
          decoration: InputDecoration(hintText: words.srcSearch, prefixIcon: const Icon(Icons.search, size: 18)),
          onChanged: (_) => setState(() {}),
        ),
      Material(
        shape: RoundedRectangleBorder(
          side: BorderSide(color: colors.outlineVariant),
          borderRadius: BorderRadius.circular(6),
        ),
        clipBehavior: Clip.antiAlias,
        child: SizedBox(
          height: (some.length * 40.0).clamp(0, 200),
          child: ListView.builder(
            itemExtent: 40,
            itemCount: some.length,
            itemBuilder: (_, i) => ListTile(
              dense: true,
              selected: some[i] == _chosen,
              selectedTileColor: colors.secondaryContainer,
              leading: const Icon(Icons.table_rows_outlined, size: 18),
              title: Text(of(some[i])),
              onTap: () => setState(() => _chosen = some[i]),
            ),
          ),
        ),
      ),
      if (_kind != 'book') ...[
        CheckboxListTile(
          contentPadding: EdgeInsets.zero,
          controlAffinity: .leading,
          visualDensity: VisualDensity.compact,
          value: _work,
          onChanged: (on) => setState(() => _work = on!),
          title: Text(words.srcWork),
          subtitle: Text(words.srcWorkText),
        ),
      ],
      Row(
        spacing: 12,
        children: [
          Text(words.srcEvery),
          DropdownMenu<int>(
            initialSelection: _every ?? 0,
            width: 220,
            onSelected: (n) => _every = n == 0 ? null : n,
            dropdownMenuEntries: [for (final (name, n) in _often(words)) DropdownMenuEntry(value: n ?? 0, label: name)],
          ),
        ],
      ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), all = _all;
    return AlertDialog(
      title: Text(words.srcTitle),
      scrollable: true,
      content: SizedBox(
        width: 600,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            Text(words.srcText),
            SegmentedButton<String>(
              segments: [
                ButtonSegment(value: 'book', label: Text(words.srcBook)),
                const ButtonSegment(value: 'postgres', label: Text('PostgreSQL')),
                const ButtonSegment(value: 'nucleus', label: Text('nucleus')),
              ],
              selected: {_kind},
              onSelectionChanged: _busy
                  ? null
                  : (s) => _other(() {
                      _kind = s.first;
                      _asks = false;
                      _keep = false;
                      _password.clear();
                      _port.text = _ports[_kind] ?? '';
                      if (_kind == 'nucleus' && _database.text.isEmpty) _database.text = 'nucleus';
                      if (_kind == 'postgres' && _database.text == 'nucleus') _database.clear();
                    }),
            ),
            ..._place(words),
            if (_wrong case final e?) Text(told(words, e), style: TextStyle(color: ColorScheme.of(context).error)),
            if (all != null) ..._tables(words, all),
            if (_busy) const LinearProgressIndicator(),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        if (all == null)
          FilledButton(onPressed: _ready ? _look : null, child: Text(words.srcConnect))
        else
          FilledButton(onPressed: _busy || _chosen == null ? null : _add, child: Text(words.srcShow)),
      ],
    );
  }
}
