// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The window: the first page, or the workbook open in it.
library;

import 'dart:async';
import 'dart:io';
import 'dart:ui' show AppExitResponse;

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'app.dart';
import 'book.dart';
import 'core.dart';
import 'dialogs.dart';
import 'exchange.dart';
import 'files.dart';
import 'sheets.dart';

class DeskPage extends StatefulWidget {
  const DeskPage({super.key, required this.parts, required this.args});
  final List<WorkbookPart> parts;
  final List<String> args;

  @override
  State<DeskPage> createState() => _DeskPageState();
}

class _DeskPageState extends State<DeskPage> {
  Book? book;
  var sheets = GlobalKey<SheetsPageState>();
  bool busy = false;
  List<String> recent = const [], templates = const [];
  List<Map<String, dynamic>> left = const [];
  late final AppLifecycleListener life;

  Words get words => Words.of(context);
  String get language => Localizations.localeOf(context).languageCode == 'hu' ? 'hu' : 'en';

  @override
  void initState() {
    super.initState();
    life = AppLifecycleListener(
      onExitRequested: () async => await leave() ? AppExitResponse.exit : AppExitResponse.cancel,
    );
    Handed.later((path) => book == null && !busy ? open(path) : Files.of.window(path));
    look();
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      final files = await Handed.atStart(widget.args);
      if (!mounted || files.isEmpty) return;
      files.skip(1).forEach(Files.of.window);
      await open(files.first);
    });
  }

  @override
  void dispose() {
    life.dispose();
    book?.dispose();
    super.dispose();
  }

  /// What the first page shows.
  Future<void> look() async {
    recent = (Core.ask('desk.recent') as List).cast<String>().where((p) => File(p).existsSync()).toList();
    templates = Book.templates.where((p) => File(p).existsSync()).toList();
    final all = (await Core.later('desk.left') as List).cast<Map<String, dynamic>>();
    if (mounted) setState(() => left = all);
  }

  void take(Book? b) {
    book?.removeListener(redraw);
    book?.dispose();
    b?.addListener(redraw);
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

  Future<void> create() async {
    if (book != null) return Files.of.window();
    await run(() async => take(Book.create(words.sheetName(1))));
  }

  Future<void> open([String? path]) async {
    path ??= await Files.of.toOpen(words.workbookFiles);
    if (path == null || !mounted) return;
    if (book != null) return Files.of.window(path);
    if (isTemplate(path)) {
      await run(() => withPassword(nameOf(path!), (p) => Book.from(path!, password: p)));
      return;
    }
    if (!isOurs(path)) return bring(path);
    await run(() => withPassword(nameOf(path!), (p) => Book.open(path!, password: p)));
  }

  /// Takes another program's file into the workbook, or into a new one. The
  /// file itself is not touched.
  Future<void> bring([String? path]) async {
    path ??= await Files.of.toOpen(words.otherFiles, own: false);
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

  Future<void> export() async {
    final b = book!, seen = sheets.currentState?.sheet;
    if (seen == null || seen.grid.finish() == false) return;
    final sheet = seen.name;
    final what = await askExport(context, sheet: sheet, narrowed: seen.narrowed);
    if (what == null || !mounted) return;
    final name = what.kind == 'excel' ? (b.path == null ? words.untitled : nameOf(b.path!)) : sheet;
    final path = await Files.of.toSave(name.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' '), what.extension);
    if (path == null) return;
    await run(() async {
      final one = what.kind == 'excel' ? const <String, Object?>{} : {'view': seen.view, 'all': what.all};
      final done = await b.askLater('book.export', {
        'path': path,
        'what': {
          'kind': what.kind,
          ...one,
          if (what.kind == 'csv') 'separator': what.separator,
          if (what.kind == 'excel' || what.kind == 'csv') 'language': b.language,
        },
      }) as Map;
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
    String? password;
    while (true) {
      try {
        return take(await how(password));
      } on CoreError catch (e) {
        if (e.code != 'locked' && e.code != 'wrong_password' || !mounted) rethrow;
        password = await askPassword(context, title: words.passwordOf(name), wrong: e.code == 'wrong_password');
        if (password == null) return;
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
    String? to;
    if (under || b.path == null || b.readOnly) {
      to = await Files.of.toSave(b.path == null ? words.untitled : nameOf(b.path!));
      if (to == null) return false;
    }
    var over = false;
    while (true) {
      try {
        await b.save(to: to, over: over);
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
    final command = Platform.isMacOS;
    SingleActivator key(LogicalKeyboardKey k, {bool shift = false}) =>
        SingleActivator(k, meta: command, control: !command, shift: shift);
    final can = !busy;
    return CallbackShortcuts(
      bindings: {
        key(.keyN): create,
        key(.keyO): open,
        if (b != null && can) ...{
          key(.keyS): save,
          key(.keyS, shift: true): () => save(under: true),
          key(.keyW): leave,
        },
      },
      child: Focus(
        autofocus: true,
        child: Scaffold(
          body: Column(
            children: [
              _Bar(
                title: b == null ? words.appName : (b.path == null ? words.untitled : nameOf(b.path!)),
                undo: b == null || b.readOnly || b.working
                    ? null
                    : (b.undoes == null ? null : b.undo, b.redoes == null ? null : b.redo),
                state: b == null
                    ? null
                    : b.readOnly
                    ? words.readOnly
                    : b.saving
                    ? words.saving
                    : b.unsaved || b.path == null
                    ? words.notSaved
                    : words.saved,
                menu: [
                  MenuItemButton(onPressed: can ? create : null, shortcut: key(.keyN), child: Text(words.create)),
                  MenuItemButton(onPressed: can ? open : null, shortcut: key(.keyO), child: Text(words.open)),
                  if (b != null) ...[
                    const Divider(height: 8),
                    MenuItemButton(
                      onPressed: can && !b.readOnly ? save : null,
                      shortcut: key(.keyS),
                      child: Text(words.save),
                    ),
                    MenuItemButton(
                      onPressed: can ? () => save(under: true) : null,
                      shortcut: key(.keyS, shift: true),
                      child: Text(words.saveAs),
                    ),
                    MenuItemButton(onPressed: can ? saveTemplate : null, child: Text(words.templateSave)),
                    CheckboxMenuButton(
                      value: Book.savesItself,
                      onChanged: (on) {
                        Book.savesItself = on!;
                        b.changed();
                      },
                      child: Text(words.saveItself),
                    ),
                    MenuItemButton(onPressed: can && !b.readOnly ? password : null, child: Text(words.passwordMenu)),
                    const Divider(height: 8),
                    MenuItemButton(onPressed: can && !b.readOnly ? bring : null, child: Text(words.importMenu)),
                    MenuItemButton(onPressed: can ? export : null, child: Text(words.exportMenu)),
                    const Divider(height: 8),
                    MenuItemButton(onPressed: can ? leave : null, shortcut: key(.keyW), child: Text(words.close)),
                  ],
                ],
              ),
              if (busy || (b?.working ?? false)) const LinearProgressIndicator(minHeight: 2),
              if (b?.trouble case final e?)
                _Notice(text: words.notSavedItself(told(words, e)), action: words.saveNow, onAction: save),
              if (b != null && b.readOnly)
                _Notice(text: words.errReadOnly, action: words.saveAs, onAction: () => save(under: true)),
              Expanded(
                child: b == null ? _first() : SheetsPage(key: sheets, book: b),
              ),
            ],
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
            Row(
              spacing: 12,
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
            if (recent.isNotEmpty) ...[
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
            Text(words.engine(Core.engineVersion()), style: TextTheme.of(context).bodySmall),
          ],
        ),
      ),
    ),
  );
}

/// The top of the window: the menu, the workbook's name, and whether it is
/// saved.
class _Bar extends StatelessWidget {
  const _Bar({required this.title, required this.state, required this.menu, this.undo});
  final String title;
  final String? state;
  final List<Widget> menu;

  /// Taking back, and doing again; each null if there is nothing.
  final (VoidCallback?, VoidCallback?)? undo;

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
          Flexible(
            child: Text(title, overflow: .ellipsis, style: TextTheme.of(context).titleSmall),
          ),
          if (state case final s?) ...[
            const SizedBox(width: 12),
            Text(s, style: TextStyle(color: ColorScheme.of(context).onSurfaceVariant)),
          ],
        ],
      ),
    ),
  );
}

/// Something the user has to know, as long as it is so.
class _Notice extends StatelessWidget {
  const _Notice({required this.text, required this.action, required this.onAction});
  final String text, action;
  final VoidCallback onAction;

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
          TextButton(onPressed: onAction, child: Text(action)),
        ],
      ),
    ),
  );
}
