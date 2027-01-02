// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The window: the first page, or the workbook open in it.
library;

import 'dart:async';
import 'dart:io';
import 'dart:ui' show AppExitResponse, AppExitType;

import 'package:flutter/foundation.dart' show ValueListenable, kIsWeb;
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'about.dart';
import 'agents.dart';
import 'app.dart';
import 'book.dart';
import 'changes.dart';
import 'compare.dart';
import 'core.dart';
import 'dialogs.dart';
import 'exchange.dart';
import 'files.dart';
import 'formula.dart';
import 'paper.dart' show sheetPdf;
import 'print.dart';
import 'share.dart';
import 'sheets.dart';
import 'states.dart';
import 'unsent.dart';
import 'updates.dart';

class DeskPage extends StatefulWidget {
  const DeskPage({super.key, required this.parts, required this.args, required this.updates});
  final List<WorkbookPart> parts;
  final List<String> args;
  final Channel updates;

  @override
  State<DeskPage> createState() => _DeskPageState();
}

class _DeskPageState extends State<DeskPage> {
  Book? book;

  /// The workbook as it is now, while an earlier state of it is looked at.
  Book? present;
  var sheets = GlobalKey<SheetsPageState>();
  bool busy = false;
  List<String> recent = const [], templates = const [];

  /// On a phone and in a browser: the workbooks there are.
  List<(String, DateTime)> kept = const [];
  List<Map<String, dynamic>> left = const [];
  List<Map<String, dynamic>> shared = const [];
  Timer? hub;
  late final updates = Updates(widget.updates);
  late final AppLifecycleListener life;

  Words get words => Words.of(context);
  String get language => Localizations.localeOf(context).languageCode == 'hu' ? 'hu' : 'en';

  @override
  void initState() {
    super.initState();
    life = AppLifecycleListener(
      onExitRequested: () async => await leave() ? AppExitResponse.exit : AppExitResponse.cancel,
    );
    Handed.later((path) => book == null && !busy || Files.of.pocket ? open(path) : Files.of.window(path));
    if (Files.of case final Pocket p) p.ask = (name, taken) => askFileName(context, name, taken);
    Ground.trouble.addListener(redraw);
    if (Assistants.there) Assistants.begin();
    hub = Sharing.watch();
    look();
    unawaited(_updates());
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      final files = await Handed.atStart(widget.args);
      if (!mounted || files.isEmpty) return;
      if (!Files.of.pocket) files.skip(1).forEach(Files.of.window);
      await open(files.first);
    });
  }

  @override
  void dispose() {
    life.dispose();
    Ground.trouble.removeListener(redraw);
    hub?.cancel();
    updates.dispose();
    book?.dispose();
    present?.dispose();
    super.dispose();
  }

  Future<void> _updates() async {
    if (updates.there && Sharing.there) unawaited(Core.later('hub.renew').then((_) {}, onError: (_) {}));
    final failed = await updates.start();
    if (failed != null && mounted) await tell(context, CoreError(failed, 'update'));
  }

  /// Ends the program, asking as always where work would be lost; the new
  /// version is then put in its place and started.
  Future<void> restart() async {
    if (updates.step != UpdateStep.ready || !await leave()) return;
    try {
      updates.takeOver();
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
      return;
    }
    await ServicesBinding.instance.exitApplication(AppExitType.required);
  }

  /// What the first page shows.
  Future<void> look() async {
    recent = (Core.ask('desk.recent') as List).cast<String>().where(exists).toList();
    kept = Files.of.kept();
    templates = Book.templates.where(exists).toList();
    shared = Sharing.all;
    final all = (await Core.later('desk.left') as List).cast<Map<String, dynamic>>();
    if (mounted) setState(() => left = all);
  }

  void take(Book? b, {bool keep = false}) {
    if (!mounted) {
      // The window was closed meanwhile. What would be lost stays among what was left.
      if (b != null) unawaited(b.close().then((_) {}, onError: (_) {}).whenComplete(b.dispose));
      return;
    }
    book?.removeListener(redraw);
    if (!keep) book?.dispose();
    b?.addListener(redraw);
    b?.mayMove = () => mounted && (ModalRoute.of(context)?.isCurrent ?? true);
    setState(() {
      book = b;
      sheets = GlobalKey();
    });
    if (b == null) unawaited(look());
  }

  void redraw() => setState(() {});

  /// Does what may take long or fail: only one at a time.
  Future<bool> run(Future<void> Function() what) async {
    if (busy) return false;
    setState(() => busy = true);
    try {
      await what();
      return true;
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
      return false;
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  /// Whether this window is free for another workbook. Where there is one
  /// window, the workbook in it is closed first.
  Future<bool> _free([String? path]) async {
    if (book == null) return true;
    if (Files.of.pocket) return await leave() && mounted;
    await Files.of.window(path);
    return false;
  }

  Future<void> create() async {
    if (!await _free()) return;
    await run(() async => take(Book.create(words.sheetName(1))));
  }

  Future<void> open([String? path]) async {
    path ??= await _toOpen(words.workbookFiles);
    if (path == null || !mounted || !await _free(path)) return;
    if (Sharing.isLink(path)) return join(path);
    path = await Files.of.taken(path);
    if (isTemplate(path)) {
      await run(() => withPassword(nameOf(path!), (p) => Book.from(path!, password: p)));
      return;
    }
    if (!isOurs(path)) return bring(path);
    await run(() => withPassword(nameOf(path!), (p) => Book.open(path!, password: p)));
  }

  Future<String?> _toOpen(String kind, {bool own = true}) async {
    try {
      return await Files.of.toOpen(kind, own: own);
    } on CoreError catch (e) {
      if (mounted) await tell(context, e);
      return null;
    }
  }

  /// A copy for elsewhere: another program, or the computer's own folders.
  Future<void> give([String? path]) async {
    final b = book;
    if (path == null) {
      if (b == null || (b.unsaved || b.path == null) && !await save()) return;
      path = b.path;
    }
    if (path != null) await Files.of.given(path);
  }

  Future<void> delete(String path) async {
    final sure = await choose(context, words.fileDeleteTitle(nameOf(path)), words.fileDeleteText, [
      (words.fileDelete, true),
    ]);
    if (sure != true) return;
    (Files.of as Pocket).delete(path);
    await look();
  }

  Future<void> join([String link = '']) async {
    if (!Sharing.there) return;
    final how = await askJoin(context, link);
    if (how == null) return;
    await run(() async {
      Sharing.name = how.$2;
      take(await Book.join(how.$1, person: how.$2, machine: Sharing.machine));
    });
  }

  /// The workbook goes on as a shared one; its file stays as it is.
  Future<void> share() async {
    final b = book!;
    if (sheets.currentState?.sheet?.grid.finish() == false) return;
    final how = await askShare(context, title(b));
    if (how == null || !mounted) return;
    if (b.unsaved && b.path != null && !await save()) return;
    await run(() async {
      Sharing.name = how.person;
      var link = how.link;
      if (link == null) {
        await Sharing.hub({'do': 'set', 'open': true});
        link = await Sharing.hub({'do': 'link', 'own': true}) as String;
      }
      // Closed before it began: then it is not shared.
      if (!mounted) return;
      final now = await b.share(link, name: how.name, person: how.person, machine: Sharing.machine);
      take(now, keep: true);
      if (!mounted) return;
      await WidgetsBinding.instance.endOfFrame;
      await b.close(lose: true);
      b.dispose();
    });
    if (mounted && book?.sharedAs != null) await people();
  }

  Future<void> people() async {
    await showPeople(context, book!);
  }

  Future<void> changes() => showChanges(context, book!, go: (s, r, c) => sheets.currentState?.toCell(s, r, c));

  /// What somebody may do who does not do everything, or that it is over.
  Widget _limits(Book b) => switch (b.over) {
    (final what, final at) => _Notice(
      text: what == 'ended' ? words.overEnded(momentOf(context, at)) : words.overOut(momentOf(context, at)),
      action: words.saveAs,
      onAction: () => save(under: true),
    ),
    _ => _Notice(
      text: b.sharedAs == null
          ? words.errReadOnly
          : b.adds
          ? words.mayAdd
          : words.mayRead,
      action: b.adds ? words.formNew : words.saveAs,
      onAction: b.adds ? () => sheets.currentState?.newRow() : () => save(under: true),
    ),
  };

  Future<void> forgetShared(Map<String, dynamic> one) async {
    final sure = await choose(context, words.sharedForgetTitle(one['name'] as String), words.sharedForgetText, [
      (words.sharedForget, true),
    ]);
    if (sure != true) return;
    await run(() async => Core.ask('share.forget', {'id': one['id']}));
    await look();
  }

  /// Takes another program's file into the workbook, or into a new one. The
  /// file itself is not touched.
  Future<void> bring([String? path]) async {
    path ??= await _toOpen(words.otherFiles, own: false);
    if (path == null || !mounted) return;
    final how = await askImport(context, path, language, words.columnName, book: book);
    if (how == null || !mounted) return Core.ask('file.forget');
    await run(() async {
      final to = book ?? Book.create(null);
      try {
        final done = await to.actLater('book.import', {'path': path, 'how': how}) as Map;
        to.show = [...done['new'] as List, ...done['there'] as List].first as String;
        if (book == null) {
          take(to);
        } else {
          to.changed();
        }
      } on CoreError {
        if (book == null) {
          await to.close(lose: true);
          to.dispose();
        }
        rethrow;
      }
    });
  }

  /// Saves the workbook without its data, to begin others with.
  Future<void> saveTemplate() async {
    final b = book!;
    if (sheets.currentState?.sheet?.grid.finish() == false) return;
    final path = await Files.of.toSave(b.path == null ? words.untitled : nameOf(b.path!), template);
    if (path == null) return;
    await run(() async {
      await b.askLater('book.save_template', {'path': path});
      Book.templates = [path, ...Book.templates.where((t) => t != path)];
    });
  }

  Future<void> earlier() async {
    final b = book!;
    if (sheets.currentState?.sheet?.grid.finish() == false) return;
    final asked = await askEarlier(context, b);
    if (asked == null || !mounted) return;
    final (at, compare) = asked;
    if (compare) {
      return _beside(b, nameOf(b.path!), (p) => Book.earlier(b, at, password: p), momentOf(context, at));
    }
    if (b.unsaved && !await save()) return;
    await run(() async {
      final state = await unlocked(nameOf(b.path!), (p) => Book.earlier(b, at, password: p));
      if (state == null) return;
      take(state, keep: true);
      setState(() => present = b);
    });
  }

  /// The workbook compared with another file, which is only read.
  Future<void> compare() async {
    final b = book!;
    if (sheets.currentState?.sheet?.grid.finish() == false) return;
    final path = await _toOpen(words.workbookFiles);
    if (path == null || !mounted) return;
    await _beside(b, nameOf(path), (p) => Book.open(path, password: p), nameOf(path));
  }

  Future<void> _beside(Book b, String name, Future<Book> Function(String?) how, String then) async {
    Book? other;
    await run(() async => other = await unlocked(name, how));
    if (other == null) return;
    if (mounted) await showDifferences(context, b, other!, then);
    await other!.close(lose: true);
    other!.dispose();
  }

  /// From an earlier state to the workbook as it is.
  Future<void> toPresent() async {
    final state = book!, now = present!;
    present = null;
    // Not seen any more before it is closed: else it would still be asked.
    take(now, keep: true);
    await WidgetsBinding.instance.endOfFrame;
    await state.close();
    state.dispose();
  }

  /// The file becomes what it was then.
  Future<void> goBack() async {
    final (path, at) = book!.earlierOf!;
    final sure = await choose(context, words.statesBackTitle, words.statesBackText, [(words.statesBack, true)]);
    if (sure != true || !mounted) return;
    await run(() async {
      await toPresent();
      final now = book!;
      take(null, keep: true);
      await WidgetsBinding.instance.endOfFrame;
      await now.close();
      now.dispose();
      Core.ask('earlier.go_back', {'path': path, 'at': at});
      await withPassword(nameOf(path), (p) => Book.open(path, password: p));
    });
  }

  /// The sheet as it is seen, as PDF: saved, or opened to be printed.
  Future<void> paper({required bool print}) async {
    final b = book!, seen = sheets.currentState?.sheet, summary = sheets.currentState?.summary;
    final named = seen?.name ?? summary?.name;
    if (named == null || seen?.grid.finish() == false) return;
    final r = seen?.grid.range;
    final part = r != null && (r.top != r.bottom || r.left != r.right);
    final plan = await askPaper(context, named, print: print, part: part);
    if (plan == null || !mounted) return;
    final name = (plan.title.isEmpty ? named : plan.title).replaceAll(RegExp(r'[\\/:*?"<>|]'), ' ');
    final path = print ? null : await Files.of.toSave(name, 'pdf');
    if (!mounted || !print && path == null) return;
    await run(() async {
      final pdf = seen != null
          ? await paperOf(context, seen, plan, title(b))
          : await sheetPdf(summary!.paper(plan, title(b)));
      try {
        path == null ? await Files.of.print(name, pdf) : await writeWhole(path, pdf);
        if (path != null) await Files.of.given(path);
      } on IOException catch (e) {
        throw CoreError(e is FileSystemException ? e.osError?.message ?? e.message : '$e', 'io');
      }
    });
  }

  String title(Book b) => switch (b.earlierOf?.$1 ?? b.path) {
    final String p => nameOf(p),
    _ => b.sharedAs ?? words.untitled,
  };

  Future<void> export() async {
    final b = book!, seen = sheets.currentState?.sheet;
    final sheet = seen?.name ?? sheets.currentState?.summary?.name;
    if (sheet == null || seen?.grid.finish() == false) return;
    final what = await askExport(context, sheet: sheet, narrowed: seen?.narrowed ?? false, summary: seen == null);
    if (what == null || !mounted) return;
    final name = what.kind == 'excel' ? (b.path == null ? words.untitled : nameOf(b.path!)) : sheet;
    final path = await Files.of.toSave(name.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' '), what.extension);
    if (path == null) return;
    await run(() async {
      final one = what.kind == 'excel' ? const <String, Object?>{} : {'view': seen!.view, 'all': what.all};
      final done = await b.askLater('book.export', {
        'path': path,
        'what': {
          'kind': what.kind,
          ...one,
          if (what.kind == 'csv') 'separator': what.separator,
          if (what.kind == 'excel' || what.kind == 'csv') 'language': b.language,
        },
      }) as Map;
      await Files.of.given(path);
      final notes = done['notes'] as Map;
      final text = [
        if (notes['rounded'] case final int n) words.exportRounded(n),
        if (notes['cut'] case final int n) words.exportCut(n),
      ];
      if (text.isNotEmpty && mounted) {
        await showDialog<void>(
          context: context,
          builder: (context) => AlertDialog(
            content: SizedBox(width: 400, child: Text(text.join('\n\n'))),
            actions: [FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.ok))],
          ),
        );
      }
    });
  }

  Future<void> recover(Map<String, dynamic> one) =>
      run(() => withPassword(leftName(one), (p) => Book.recover(one['id'] as String, password: p)));

  /// Opens, and asks for the password as long as one is needed.
  Future<void> withPassword(String name, Future<Book> Function(String?) how) async {
    if (await unlocked(name, how) case final b?) take(b);
  }

  Future<Book?> unlocked(String name, Future<Book> Function(String?) how) async {
    String? password;
    while (true) {
      try {
        return await how(password);
      } on CoreError catch (e) {
        if (e.code != 'locked' && e.code != 'wrong_password' || !mounted) rethrow;
        password = await askPassword(context, title: words.passwordOf(name), wrong: e.code == 'wrong_password');
        if (password == null) return null;
      }
    }
  }

  String leftName(Map<String, dynamic> one) => switch (one['path']) {
    final String p => nameOf(p),
    _ => words.untitled,
  };

  Future<void> forget(Map<String, dynamic> one) async {
    final sure = await choose(context, words.forgetTitle(leftName(one)), words.forgetText, [(words.forget, true)]);
    if (sure != true) return;
    await run(() async => Core.ask('desk.forget', {'left': one['id']}));
    await look();
  }

  Future<bool> save({bool under = false}) async {
    final b = book!;
    // Every change of a shared one is kept as it is made.
    if (b.sharedAs != null && !under) return true;
    String? to;
    if (under || b.path == null || b.readOnly) {
      to = await Files.of.toSave(title(b));
      if (to == null) return false;
    }
    var over = false;
    while (true) {
      try {
        await b.save(to: to, over: over);
        // An earlier state that became a file of its own.
        await present?.close();
        present?.dispose();
        present = null;
        return true;
      } on CoreError catch (e) {
        if (!mounted) return false;
        if (e.code != 'changed_outside') {
          await tell(context, e);
          return false;
        }
        final how = await choose(context, words.changedTitle(nameOf(b.path!)), words.errChangedOutside, [
          (words.overwrite, 'over'),
          (words.saveAs, 'as'),
        ]);
        if (how == null) return false;
        if (how == 'as') return save(under: true);
        over = true;
      }
    }
  }

  /// Before the workbook is closed: whether it may be.
  Future<bool> leave() async {
    final b = book;
    if (b == null) return true;
    if (busy || b.working) return false;
    if (present != null) {
      await toPresent();
      return leave();
    }
    var lose = false;
    if (b.unsaved) {
      if (b.path != null && Book.savesItself && b.trouble == null) {
        if (!await save()) return false;
      } else {
        final name = b.path == null ? words.untitled : nameOf(b.path!);
        final how = await choose(context, words.leaveTitle(name), words.leaveText, [
          (words.dontSave, false),
          (words.save, true),
        ]);
        if (how == null) return false;
        if (how && !await save()) return false;
        lose = !how;
      }
    }
    return run(() async {
      await b.close(lose: lose);
      Files.forgetPrinted();
      take(null);
    });
  }

  Future<void> password() async {
    final b = book!;
    if (b.hasPassword) {
      final off = await choose(context, words.passwordHas, words.passwordHasText, [
        (words.passwordOff, true),
        (words.passwordChange, false),
      ]);
      if (off == null) return;
      if (off) {
        await run(() => b.setPassword(null));
        return;
      }
    }
    if (!mounted) return;
    final p = await askPassword(context, title: words.passwordNew, twice: true);
    if (p != null) await run(() => b.setPassword(p));
  }

  @override
  Widget build(BuildContext context) {
    final b = book;
    b?.language = language;
    SingleActivator key(LogicalKeyboardKey k, {bool shift = false}) =>
        SingleActivator(k, meta: withCommand, control: !withCommand, shift: shift);
    // A phone has no keys, and a browser keeps some of them for itself.
    SingleActivator? shown(SingleActivator a) => Files.of is Pocket ? null : a;
    final can = !busy;
    return CallbackShortcuts(
      bindings: {
        key(.keyN): create,
        key(.keyO): open,
        if (b != null && can) ...{
          key(.keyS): save,
          key(.keyS, shift: true): () => save(under: true),
          key(.keyP): () => paper(print: true),
          key(.keyW): leave,
        },
      },
      child: Focus(
        autofocus: true,
        child: Scaffold(
          body: SafeArea(
            bottom: !kIsWeb,
            child: Column(
              children: [
                _Bar(
                  title: b == null ? words.appName : title(b),
                  undo: b == null || b.readOnly || b.working
                      ? null
                      : (b.undoes == null ? null : b.undo, b.redoes == null ? null : b.redo),
                  state: b == null
                      ? null
                      : b.readOnly && b.sharedAs == null
                      ? words.readOnly
                      : b.saving
                      ? words.saving
                      : b.sharedAs != null
                      ? null
                      : b.unsaved || b.path == null
                      ? words.notSaved
                      : words.saved,
                  together: b?.sharedAs == null ? null : b!.together,
                  sheets: b?.sheets ?? const [],
                  go: (o) => sheets.currentState?.toCell(o.sheet!, o.row ?? '', o.column),
                  menu: [
                    MenuItemButton(
                      onPressed: can ? create : null,
                      shortcut: shown(key(.keyN)),
                      child: Text(words.create),
                    ),
                    MenuItemButton(onPressed: can ? open : null, shortcut: shown(key(.keyO)), child: Text(words.open)),
                    if (b == null && Sharing.there)
                      MenuItemButton(onPressed: can ? join : null, child: Text(words.joinMenu)),
                    if (b != null) ...[
                      const Divider(height: 8),
                      MenuItemButton(
                        onPressed: can && !b.readOnly && b.sharedAs == null ? save : null,
                        shortcut: shown(key(.keyS)),
                        child: Text(words.save),
                      ),
                      MenuItemButton(
                        onPressed: can ? () => save(under: true) : null,
                        shortcut: shown(key(.keyS, shift: true)),
                        child: Text(words.saveAs),
                      ),
                      if (Files.of.pocket)
                        MenuItemButton(
                          onPressed: can && b.sharedAs == null ? give : null,
                          child: Text(kIsWeb ? words.giveDownload : words.giveSend),
                        ),
                      MenuItemButton(onPressed: can ? saveTemplate : null, child: Text(words.templateSave)),
                      MenuItemButton(
                        onPressed: can && b.path != null && !b.readOnly ? earlier : null,
                        child: Text(words.statesMenu),
                      ),
                      if (Sharing.there && b.sharedAs != null) ...[
                        if (b.over == null && b.role == 'owner')
                          MenuItemButton(onPressed: can ? people : null, child: Text(words.peopleMenu)),
                        if (b.over == null && !b.readOnly)
                          MenuItemButton(onPressed: can ? changes : null, child: Text(words.changesMenu)),
                        if (b.over == null)
                          SubmenuButton(
                            menuChildren: [
                              CheckboxMenuButton(
                                value: Book.tellsWhere,
                                onChanged: can
                                    ? (on) {
                                        setState(() => Book.tellsWhere = on!);
                                        if (on!) {
                                          sheets.currentState?.sheet?.tellWhere();
                                        } else {
                                          b.here(const {});
                                        }
                                      }
                                    : null,
                                child: Text(words.presenceMenu),
                              ),
                              CheckboxMenuButton(
                                value: b.paused,
                                onChanged: can ? (on) => b.paused = on! : null,
                                child: Text(words.pauseMenu),
                              ),
                            ],
                            child: Text(words.liveMenu),
                          ),
                      ] else if (Sharing.there)
                        MenuItemButton(onPressed: can && !b.readOnly ? share : null, child: Text(words.shareMenu)),
                      MenuItemButton(onPressed: can ? compare : null, child: Text(words.diffMenu)),
                      CheckboxMenuButton(
                        value: Book.savesItself,
                        onChanged: (on) {
                          Book.savesItself = on!;
                          b.changed();
                        },
                        child: Text(words.saveItself),
                      ),
                      MenuItemButton(
                        onPressed: can && !b.readOnly && b.sharedAs == null ? password : null,
                        child: Text(words.passwordMenu),
                      ),
                      if (Assistants.there && b.earlierOf == null)
                        MenuItemButton(
                          onPressed: can ? () => showAssistants(context, b) : null,
                          child: Text(words.aiMenu),
                        ),
                      const Divider(height: 8),
                      MenuItemButton(onPressed: can && !b.readOnly ? bring : null, child: Text(words.importMenu)),
                      MenuItemButton(onPressed: can ? export : null, child: Text(words.exportMenu)),
                      MenuItemButton(onPressed: can ? () => paper(print: false) : null, child: Text(words.paperPdf)),
                      MenuItemButton(
                        onPressed: can ? () => paper(print: true) : null,
                        shortcut: shown(key(.keyP)),
                        child: Text(words.paperPrint),
                      ),
                      const Divider(height: 8),
                      MenuItemButton(
                        onPressed: can ? leave : null,
                        shortcut: shown(key(.keyW)),
                        child: Text(words.close),
                      ),
                    ],
                  ],
                ),
                if (busy || (b?.working ?? false)) const LinearProgressIndicator(minHeight: 2),
                ListenableBuilder(
                  listenable: updates,
                  builder: (context, _) {
                    if (!updates.told) return const SizedBox.shrink();
                    final (label, act) = ways(words, updates, restart).last;
                    return _Notice(
                      text: standingOf(words, updates),
                      action: label,
                      onAction: act,
                      more: updates.step == UpdateStep.offered ? (words.updateNotNow, updates.pass) : null,
                    );
                  },
                ),
                if (Ground.trouble.value case final why?)
                  _Notice(text: words.notKept(why), action: words.giveDownload, onAction: b == null ? null : give),
                if (b?.trouble case final e?)
                  _Notice(text: words.notSavedItself(told(words, e)), action: words.saveNow, onAction: save),
                if (b?.earlierOf case (_, final at)?)
                  _Notice(
                    text: words.statesNotice(momentOf(context, at)),
                    action: words.statesBack,
                    onAction: busy ? null : goBack,
                    more: (words.statesNow, busy ? null : () => run(toPresent)),
                  )
                else if (b != null && b.readOnly)
                  _limits(b),
                Expanded(
                  child: b == null ? _first() : SheetsPage(key: sheets, book: b),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _first() => Center(
    child: SingleChildScrollView(
      padding: const EdgeInsets.all(32),
      child: SizedBox(
        width: 560,
        child: Column(
          crossAxisAlignment: .start,
          spacing: 12,
          children: [
            Text(words.appName, style: TextTheme.of(context).headlineMedium),
            Wrap(
              spacing: 12,
              runSpacing: 8,
              children: [
                FilledButton.icon(
                  onPressed: busy ? null : create,
                  icon: const Icon(Icons.add),
                  label: Text(words.newWorkbook),
                ),
                OutlinedButton.icon(
                  onPressed: busy ? null : open,
                  icon: const Icon(Icons.folder_open),
                  label: Text(words.open),
                ),
                if (Sharing.there)
                  OutlinedButton.icon(
                    onPressed: busy ? null : join,
                    icon: const Icon(Icons.group_add_outlined),
                    label: Text(words.join),
                  ),
              ],
            ),
            const SizedBox(height: 12),
            Text(words.templates, style: TextTheme.of(context).titleMedium),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final (own, name, icon) in [
                  ('stock', words.templateStock, Icons.inventory_2_outlined),
                  ('orders', words.templateOrders, Icons.receipt_long_outlined),
                  ('working_time', words.templateTime, Icons.schedule),
                  ('money', words.templateMoney, Icons.payments_outlined),
                  ('tasks', words.templateTasks, Icons.task_alt),
                ])
                  ActionChip(
                    avatar: Icon(icon),
                    label: Text(name),
                    onPressed: busy ? null : () => run(() async => take(Book.like(own, language))),
                  ),
                for (final path in templates)
                  InputChip(
                    avatar: const Icon(Icons.description_outlined),
                    label: Text(nameOf(path)),
                    tooltip: path,
                    onPressed: busy ? null : () => open(path),
                    // Only from here: the file stays.
                    deleteButtonTooltipMessage: words.templateForget,
                    onDeleted: () => setState(() {
                      Book.templates = [...Book.templates.where((t) => t != path)];
                      templates = [...templates.where((t) => t != path)];
                    }),
                  ),
              ],
            ),
            if (shared.isNotEmpty) ...[
              const SizedBox(height: 12),
              Text(words.sharedTitle, style: TextTheme.of(context).titleMedium),
              for (final one in shared)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.group_outlined),
                  title: Text(one['name'] as String),
                  trailing: IconButton(
                    onPressed: busy ? null : () => forgetShared(one),
                    icon: const Icon(Icons.close, size: 18),
                    tooltip: words.sharedForget,
                  ),
                  onTap: busy ? null : () => run(() async => take(await Book.shared(one['id'] as String))),
                ),
            ],
            if (left.isNotEmpty) ...[
              const SizedBox(height: 12),
              Text(words.leftTitle, style: TextTheme.of(context).titleMedium),
              Text(words.leftText),
              for (final one in left)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.restore_page_outlined),
                  title: Text(leftName(one)),
                  subtitle: Text(words.leftAt(DateTime.fromMillisecondsSinceEpoch((one['at'] as int) * 1000))),
                  trailing: Row(
                    mainAxisSize: .min,
                    spacing: 8,
                    children: [
                      TextButton(onPressed: busy ? null : () => forget(one), child: Text(words.forget)),
                      FilledButton.tonal(onPressed: busy ? null : () => recover(one), child: Text(words.recover)),
                    ],
                  ),
                ),
            ],
            if (kept.isNotEmpty) ...[
              const SizedBox(height: 12),
              Text(kIsWeb ? words.filesInBrowser : words.filesHere, style: TextTheme.of(context).titleMedium),
              if (kIsWeb) Text(words.filesInBrowserText),
              for (final (path, at) in kept)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: Icon(isTemplate(path) ? Icons.description_outlined : Icons.table_chart_outlined),
                  title: Text(nameOf(path)),
                  subtitle: Text(words.leftAt(at)),
                  onTap: busy ? null : () => open(path),
                  trailing: MenuAnchor(
                    menuChildren: [
                      MenuItemButton(
                        onPressed: () => give(path),
                        child: Text(kIsWeb ? words.giveDownload : words.giveSend),
                      ),
                      MenuItemButton(onPressed: () => delete(path), child: Text(words.fileDelete)),
                    ],
                    builder: (context, menu, _) => IconButton(
                      onPressed: busy ? null : () => menu.isOpen ? menu.close() : menu.open(),
                      icon: const Icon(Icons.more_vert),
                      tooltip: words.formMore,
                    ),
                  ),
                ),
            ] else if (recent.isNotEmpty && !Files.of.pocket) ...[
              const SizedBox(height: 12),
              Text(words.recent, style: TextTheme.of(context).titleMedium),
              for (final path in recent.take(8))
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.table_chart_outlined),
                  title: Text(nameOf(path)),
                  subtitle: Text(File(path).parent.path, overflow: .ellipsis),
                  onTap: busy ? null : () => open(path),
                ),
            ],
            for (final p in widget.parts) ?p.onStart?.call(context),
            const SizedBox(height: 12),
            Wrap(
              spacing: 8,
              children: [
                TextButton(
                  onPressed: () => browse('$home/blob/main/docs/${language == 'hu' ? 'guide.hu.md' : 'guide.md'}'),
                  child: Text(words.guide),
                ),
                TextButton(
                  onPressed: () => showAboutThis(context, updates, restart: restart),
                  child: Text(words.aboutThis),
                ),
              ],
            ),
          ],
        ),
      ),
    ),
  );
}

/// The top of the window: the menu, the workbook's name, and whether it is
/// saved.
class _Bar extends StatelessWidget {
  const _Bar({
    required this.title,
    required this.state,
    required this.menu,
    this.undo,
    this.together,
    this.sheets = const [],
    this.go,
  });
  final String title;
  final String? state;
  final List<Widget> menu;

  /// How it stands with the others, if it is shared.
  final ValueListenable<Together>? together;
  final List<Map<String, dynamic>> sheets;

  /// Goes where somebody else is.
  final void Function(Other)? go;

  /// Taking back, and doing again; each null if there is nothing.
  final (VoidCallback?, VoidCallback?)? undo;

  static const _most = 6;

  /// Who else is here: their letters in their colour.
  Widget _badge(BuildContext context, Other o) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    final sheet = sheets.where((s) => s['id'] == o.sheet).firstOrNull?['name'] as String?;
    final letters = [
      for (final w in o.name.split(RegExp(r'\s+')).where((w) => w.isNotEmpty).take(2)) w.characters.first,
    ];
    return Tooltip(
      message: sheet == null
          ? o.name
          : o.edits
          ? words.hereWrites(o.name, sheet)
          : words.hereAt(o.name, sheet),
      child: InkWell(
        customBorder: const CircleBorder(),
        onTap: sheet == null ? null : () => go?.call(o),
        child: CircleAvatar(
          radius: 14,
          backgroundColor: columnColor(o.color, dark: colors.brightness == Brightness.dark),
          foregroundColor: colors.surface,
          child: Text(letters.join().toUpperCase(), style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600)),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => Material(
    color: ColorScheme.of(context).surfaceContainer,
    child: SizedBox(
      height: 44,
      child: Row(
        children: [
          const SizedBox(width: 8),
          MenuAnchor(
            menuChildren: menu,
            builder: (context, c, _) =>
                TextButton(onPressed: () => c.isOpen ? c.close() : c.open(), child: Text(Words.of(context).file)),
          ),
          if (undo case (final undo, final redo)) ...[
            IconButton(
              onPressed: undo,
              icon: const Icon(Icons.undo, size: 18),
              tooltip: Words.of(context).undo,
              visualDensity: VisualDensity.compact,
            ),
            IconButton(
              onPressed: redo,
              icon: const Icon(Icons.redo, size: 18),
              tooltip: Words.of(context).redo,
              visualDensity: VisualDensity.compact,
            ),
          ],
          const SizedBox(width: 12),
          Expanded(
            child: Row(
              children: [
                Flexible(
                  child: Text(title, overflow: .ellipsis, style: TextTheme.of(context).titleSmall),
                ),
                if (state case final s?) ...[
                  const SizedBox(width: 12),
                  Text(s, style: TextStyle(color: ColorScheme.of(context).onSurfaceVariant)),
                ] else if (together case final t?) ...[
                  const SizedBox(width: 12),
                  ValueListenableBuilder(
                    valueListenable: t,
                    builder: (context, is_, _) => Text(
                      standing(Words.of(context), is_),
                      style: TextStyle(color: ColorScheme.of(context).onSurfaceVariant),
                    ),
                  ),
                ],
              ],
            ),
          ),
          if (together case final t?) ...[
            ValueListenableBuilder(
              valueListenable: t,
              builder: (context, is_, _) => Row(
                spacing: 4,
                children: [
                  for (final o in is_.others.take(_most)) _badge(context, o),
                  if (is_.others.length > _most)
                    Tooltip(
                      message: [for (final o in is_.others.skip(_most)) o.name].join(', '),
                      child: Text('+${is_.others.length - _most}'),
                    ),
                ],
              ),
            ),
            const SizedBox(width: 12),
          ],
        ],
      ),
    ),
  );
}

/// Something the user has to know, as long as it is so.
class _Notice extends StatelessWidget {
  const _Notice({required this.text, required this.action, required this.onAction, this.more});
  final String text, action;
  final VoidCallback? onAction;
  final (String, VoidCallback?)? more;

  @override
  Widget build(BuildContext context) => Material(
    color: ColorScheme.of(context).tertiaryContainer,
    child: Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
      child: Row(
        children: [
          Expanded(
            child: Text(text, style: TextStyle(color: ColorScheme.of(context).onTertiaryContainer)),
          ),
          if (more case (final label, final act)?) TextButton(onPressed: act, child: Text(label)),
          TextButton(onPressed: onAction, child: Text(action)),
        ],
      ),
    ),
  );
}
