// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// An open workbook, as the window sees it.
library;

import 'dart:async';

import 'package:flutter/foundation.dart';

import 'core.dart';

/// Pictures and tests wait less.
@visibleForTesting
Duration pause = const Duration(seconds: 2);

/// Somebody else who is in a shared workbook now, on one of their devices, and where.
class Other {
  Other.of(Map<String, dynamic> o)
    : device = o['device'] as String,
      name = o['name'] as String,
      color = o['color'] as int,
      sheet = (o['at'] as Map)['sheet'] as String?,
      row = (o['at'] as Map)['row'] as String?,
      column = (o['at'] as Map)['column'] as String?,
      edits = (o['at'] as Map)['edits'] as bool;
  final String device, name;

  /// The number of their colour.
  final int color;
  final String? sheet, row, column;

  /// They are writing into it.
  final bool edits;
}

/// How a shared workbook stands with its hub.
class Together {
  const Together({
    this.known = false,
    this.online = false,
    this.waiting = 0,
    this.asks = 0,
    this.trouble,
    this.role = '',
    this.others = const [],
  });
  Together.of(Map<String, dynamic> s)
    : this(
        known: true,
        online: s['online'] as bool,
        waiting: s['waiting'] as int,
        asks: s['asks'] as int,
        trouble: s['trouble'] as String?,
        role: s['role'] as String,
        others: [for (final o in s['here'] as List) Other.of((o as Map).cast())],
      );

  /// It was heard of at all.
  final bool known;
  final bool online;

  /// Changes made here that are not there yet, and those not taken there.
  final int waiting, asks;
  final String? trouble;

  /// Who the user is in it.
  final String role;

  /// Who else is in it now.
  final List<Other> others;
}

class Book extends ChangeNotifier {
  Book._(this._number) {
    _read();
    if (sharedAs != null) unawaited(_follow());
  }

  /// A new one, with a sheet of this name if there is one.
  static Book create(String? sheet) => Book._(Core.ask('book.new', {'sheet': sheet}) as int);

  static Future<Book> open(String path, {String? password}) async =>
      Book._(await Core.later('book.open', {'path': path, 'password': password}) as int);

  /// A new one that begins as a template: a file, or one of the program's own.
  static Future<Book> from(String path, {String? password}) async =>
      Book._(await Core.later('book.new', {'path': path, 'password': password}) as int);
  static Book like(String own, String language) =>
      Book._(Core.ask('book.new', {'template': own, 'language': language}) as int);

  /// An earlier state of a file, only to be looked at. [of]: the workbook as
  /// it is now, whose password it may have.
  static Future<Book> earlier(Book of, int at, {String? password}) async => Book._(
    await Core.later('earlier.open', {'path': of.path, 'at': at, 'password': password, 'book': of._number}) as int,
  );

  /// A shared workbook on this computer.
  static Future<Book> shared(String id) async => Book._(await Core.later('share.open', {'id': id}) as int);

  /// Joins one by an invitation.
  static Future<Book> join(String link, {required String person, required String machine}) async =>
      Book._(await Core.later('share.join', {'link': link, 'person': person, 'machine': machine}) as int);

  /// This one shared at the hub that gave [link]: another workbook, this stays.
  Future<Book> share(String link, {required String name, required String person, required String machine}) async =>
      Book._(await askLater('share.bring', {'link': link, 'name': name, 'person': person, 'machine': machine}) as int);

  static bool get keepsEarlier => (Core.ask('desk.settings') as Map)['earlier'] != false;
  static set keepsEarlier(bool on) => Core.ask('desk.set', {'name': 'earlier', 'value': on ? null : false});

  /// The templates the user saved, wherever they are.
  static List<String> get templates =>
      ((Core.ask('desk.settings') as Map)['templates'] as List? ?? const []).cast<String>();
  static set templates(List<String> all) => Core.ask('desk.set', {'name': 'templates', 'value': all});

  /// Goes on with what a killed program left.
  static Future<Book> recover(String left, {String? password}) async =>
      Book._(await Core.later('book.recover', {'left': left, 'password': password}) as int);

  final int _number;
  late Map<String, dynamic> _is;
  Timer? _soon;
  bool _saving = false, _closed = false, _working = false;

  /// The sheet that is to be seen next.
  String? show;

  /// How values are typed and shown: the window's language.
  String get language => _language;
  String _language = 'en';
  set language(String l) {
    if (l == _language) return;
    _language = l;
    // Formulas are described in it.
    if (!_closed && !_working) _read();
  }

  /// Much is being changed beside the window: nothing is asked until it is
  /// done, as the answer would have to wait too.
  bool get working => _working;

  /// Why it could not be saved by itself; it is not tried again until the
  /// user has done something about it.
  CoreError? trouble;

  Map<String, dynamic> get _file => _is['file'] as Map<String, dynamic>;
  String? get path => _file['path'] as String?;

  /// Of which file, and when, if it is an earlier state.
  (String, int)? get earlierOf => switch (_file['earlier']) {
    {'path': final String path, 'at': final int at} => (path, at),
    _ => null,
  };

  /// What it is called, if it is shared: then it has no file.
  String? get sharedAs => (_file['shared'] as Map?)?['name'] as String?;
  bool get readOnly => _file['read_only'] as bool;

  /// Who the user is in it, if it is shared.
  String? get role => (_file['shared'] as Map?)?['role'] as String?;

  /// Why, and since when, it is not shared any more: a copy, to be looked at.
  (String, int)? get over => switch ((_file['shared'] as Map?)?['over']) {
    {'what': final String what, 'at': final int at} => (what, at),
    _ => null,
  };

  /// Whether the user may add rows by the form.
  bool get adds => !readOnly || over == null && role == 'contributor';

  /// Whether nothing goes to the others and comes from them for now.
  bool get paused => (_file['shared'] as Map?)?['paused'] == true;
  set paused(bool on) => act('share.pause', {'on': on});
  bool get unsaved => _file['unsaved'] as bool;
  bool get hasPassword => _file['password'] as bool;
  bool get recovered => _file['recovered'] as bool;
  bool get saving => _saving;
  List<Map<String, dynamic>> get sheets => (_is['sheets'] as List).cast();

  /// Looks with a name.
  List<Map<String, dynamic>> get named => (_is['named'] as List).cast();

  /// What would be undone and redone, by the change's name.
  String? get undoes => _is['undo'] as String?;
  String? get redoes => _is['redo'] as String?;

  static bool get savesItself => (Core.ask('desk.settings') as Map)['save_itself'] != false;
  static set savesItself(bool on) => Core.ask('desk.set', {'name': 'save_itself', 'value': on ? null : false});

  dynamic ask(String command, [Map<String, Object?> request = const {}]) =>
      Core.ask(command, {...request, 'book': _number});

  void _read() {
    // The core does not know the user's clock, and summer time may begin.
    Core.ask('desk.clock', {'ahead': DateTime.now().timeZoneOffset.inMinutes});
    _is = ask('book.describe', {'language': _language}) as Map<String, dynamic>;
  }

  /// After anything that may have changed it.
  void changed() {
    if (_closed || _working) return;
    _read();
    _soon?.cancel();
    if (unsaved && path != null && trouble == null && savesItself) _soon = Timer(pause, _saveItself);
    notifyListeners();
  }

  /// Makes a change; the ids of what is new.
  List<String> change(Map<String, Object?> what) {
    final done = ask('book.change', {'change': what}) as Map<String, dynamic>;
    changed();
    return (done['new'] as List).cast();
  }

  /// Does something that may change it.
  dynamic act(String command, [Map<String, Object?> request = const {}]) {
    final done = ask(command, request);
    changed();
    return done;
  }

  /// Asked beside the window, which goes on working with the workbook meanwhile.
  Future<dynamic> askBeside(String command, Map<String, Object?> request) =>
      Core.later(command, {...request, 'book': _number});

  Future<dynamic> askLater(String command, Map<String, Object?> request) async {
    _soon?.cancel();
    _working = true;
    notifyListeners();
    try {
      return await Core.later(command, {...request, 'book': _number});
    } finally {
      _working = false;
      changed();
    }
  }

  /// The same as [act] beside the window.
  Future<dynamic> actLater(String command, Map<String, Object?> request) => askLater(command, request);

  /// How it differs from another open one, by sheet.
  Future<List<Map<String, dynamic>>> differences(Book then, int limit) async =>
      (await askBeside('states.compare', {'with': then._number, 'language': _language, 'limit': limit}) as List).cast();

  /// How it stands with the others, if it is shared.
  final together = ValueNotifier(const Together());

  /// Rises when something came from others.
  int came = 0;

  static bool? _tells;

  /// Whether the others see where the user is.
  static bool get tellsWhere => _tells ??= (Core.ask('desk.settings') as Map)['presence'] != false;
  static set tellsWhere(bool on) {
    Core.ask('desk.set', {'name': 'presence', 'value': on ? null : false});
    _tells = on;
  }

  /// The user is there now: a `sheet`, and in it by its `view` the row `at`, the `column`.
  void here(Map<String, Object?> at) {
    if (_closed || _working || sharedAs == null || over != null) return;
    ask('share.here', tellsWhere ? at : const {});
  }

  /// Whether rows may move now. Not while a menu is open: it speaks of rows
  /// by where they were when it was opened.
  bool Function() mayMove = () => true;

  /// The cells something of one's own waits at, by row and column.
  Set<(String, String)> asking = const {};

  /// What of one's own did not get into the shared workbook.
  List<Map<String, dynamic>> unsent() {
    final all = (ask('share.unsent') as List).cast<Map<String, dynamic>>();
    asking = {
      for (final u in all)
        if (u case {'row': final String row, 'column': final String column}) (row, column),
    };
    return all;
  }

  /// Hears of the others for as long as it is open.
  Future<void> _follow() async {
    var seen = 0, wait = 0, asks = 0;
    while (!_closed) {
      try {
        final is_ = await askBeside('share.state', {'seen': seen}) as Map<String, dynamic>;
        if (_closed) return;
        final state = is_['state'] as Map<String, dynamic>;
        seen = is_['version'] as int;
        final was = together.value;
        together.value = Together.of(state);
        final now = together.value;
        // What the user may do is another.
        if (was.role != now.role || was.trouble != now.trouble) changed();
        wait = state['arrived'] as int;
        if (wait > 0) {
          while (_working || !mayMove()) {
            await Future<void>.delayed(const Duration(milliseconds: 50));
            if (_closed) return;
          }
          // Much of it is taken beside the window.
          if (wait > 200000) {
            await askLater('share.take', const {});
          } else if (ask('share.take') == true) {
            came++;
            changed();
          }
        }
        if (asks != together.value.asks && !_working) {
          asks = together.value.asks;
          unsent();
          notifyListeners();
        }
      } on CoreError catch (e) {
        if (_closed) return;
        debugPrint('$e');
        await Future<void>.delayed(const Duration(seconds: 1));
      }
    }
  }

  /// Something in it as it is in the other.
  Future<void> takeBack(Book then, Object what) => actLater('states.take_back', {'with': then._number, 'what': what});

  bool undo() => _took('book.undo');
  bool redo() => _took('book.redo');
  bool _took(String command) {
    final did = ask(command) as bool;
    changed();
    return did;
  }

  Future<void> _saveItself() async {
    if (_closed || _saving || _working) return changed();
    try {
      await save();
    } on CoreError catch (e) {
      trouble = e;
      notifyListeners();
    }
  }

  /// Saves it, to its file or another; [over] what somebody else wrote there.
  Future<void> save({String? to, bool over = false}) async {
    _soon?.cancel();
    _saving = true;
    notifyListeners();
    try {
      await Core.later('book.save', {'book': _number, 'path': to, 'over': over});
      trouble = null;
    } finally {
      _saving = false;
      changed();
    }
  }

  Future<void> setPassword(String? password) async {
    await Core.later('book.password', {'book': _number, 'password': password});
    changed();
  }

  /// Closes it; with [lose] what is not saved is lost.
  Future<void> close({bool lose = false}) async {
    _soon?.cancel();
    await Core.later('book.close', {'book': _number, 'lose': lose});
    _closed = true;
  }

  @override
  void dispose() {
    _soon?.cancel();
    _closed = true;
    together.dispose();
    super.dispose();
  }
}
