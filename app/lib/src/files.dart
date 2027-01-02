// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Files, and what the system hands over to be opened.
library;

import 'dart:io';

import 'package:file_selector/file_selector.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'carrier_native.dart' if (dart.library.js_interop) 'carrier_web.dart' as carrier;
import 'core.dart';

/// The extension of a workbook's file.
const extension = 'ncwb';

/// And of a template's.
const template = 'ncwt';

/// What other programs' files that can be read are called.
const others = ['xlsx', 'xlsm', 'csv', 'tsv', 'txt', 'json', 'jsonl'];

/// Opens a page of ours in the browser.
void browse(String url) => carrier.browse(url);

/// Whether commands are given with ⌘, not with Ctrl.
bool get withCommand => defaultTargetPlatform == .macOS || defaultTargetPlatform == .iOS;

bool exists(String path) => carrier.exists(path);

/// Whole, or as it was before.
Future<void> writeWhole(String path, Uint8List bytes) => carrier.write(path, bytes);

/// The system's own dialogs; a test puts others in their place.
class Files {
  const Files();
  static Files of = const Files();

  /// The program's own folder holds the workbooks, and there is one window: on
  /// a phone, in a browser.
  bool get pocket => false;

  /// What is in that folder, the last one first.
  List<(String path, DateTime at)> kept() => const [];

  /// Where a file from elsewhere is worked on.
  Future<String> taken(String path) async => path;

  /// A file that is not a workbook was written at a path of [toSave].
  Future<void> given(String path) async {}

  /// [own]: workbooks too, not only other programs' files.
  Future<String?> toOpen(String kind, {bool own = true}) async {
    final group = XTypeGroup(
      label: kind,
      extensions: [
        if (own) ...[extension, template],
        ...others,
      ],
      uniformTypeIdentifiers: [
        if (own) 'org.nucleusdb.workbook.file',
        'org.openxmlformats.spreadsheetml.sheet',
        'org.openxmlformats.spreadsheetml.sheet.macroenabled',
        'public.comma-separated-values-text',
        'public.tab-separated-values-text',
        'public.plain-text',
        'public.json',
      ],
    );
    return (await openFile(acceptedTypeGroups: [group]))?.path;
  }

  Future<String?> toSave(String name, [String as = extension]) async =>
      (await getSaveLocation(suggestedName: '$name.$as'))?.path;

  /// What is only to be printed, until the workbook is closed.
  static final _printed = <Directory>[];

  /// Opens a PDF in the system's reader, which prints it.
  Future<void> print(String name, Uint8List pdf) async {
    // A folder only this user can look into.
    final folder = await Directory.systemTemp.createTemp('nucleus-workbook');
    _printed.add(folder);
    final file = File('${folder.path}/$name.pdf');
    await file.writeAsBytes(pdf, flush: true);
    if (Platform.isMacOS) {
      await Process.run('open', [file.path]);
    } else if (Platform.isWindows) {
      await Process.run('explorer', [file.path]);
    } else {
      await Process.run('xdg-open', [file.path]);
    }
  }

  /// They hold what is in the workbook, without its password.
  static void forgetPrinted() {
    for (final folder in _printed) {
      try {
        folder.deleteSync(recursive: true);
      } on FileSystemException {
        // The reader still has it: the system clears it away.
      }
    }
    _printed.clear();
  }

  /// Another window: a program of its own.
  Future<void> window([String? path]) =>
      Process.start(Platform.resolvedExecutable, [?path], mode: ProcessStartMode.detached);
}

/// On a phone and in a browser: workbooks are in the program's own folder, and
/// what is for elsewhere is handed over.
class Pocket extends Files {
  Pocket(this.folder, this.passing);
  final String folder, passing;

  /// Asks for a name; the window has the words.
  Future<String?> Function(String name, bool Function(String) taken)? ask;

  /// A file's path with a name that is free: "name", "name 2"…
  String _free(String folder, String name) {
    final dot = name.lastIndexOf('.');
    final (start, end) = dot < 1 ? (name, '') : (name.substring(0, dot), name.substring(dot));
    for (var n = 1; ; n++) {
      final path = '$folder/$start${n == 1 ? '' : ' $n'}$end';
      if (!carrier.exists(path)) return path;
    }
  }

  @override
  bool get pocket => true;

  @override
  List<(String, DateTime)> kept() =>
      carrier.inside(folder).where((f) => isOurs(f.$1) || isTemplate(f.$1)).toList()
        ..sort((a, b) => b.$2.compareTo(a.$2));

  @override
  Future<String?> toOpen(String kind, {bool own = true}) async {
    // By its name only: these systems do not know a workbook's.
    final file = await openFile(acceptedTypeGroups: [const XTypeGroup()]);
    if (file == null) return null;
    final name = fileName(file.name);
    final known = [
      ...others,
      if (own) ...[extension, template],
    ].any((e) => name.toLowerCase().endsWith('.$e'));
    if (!known) throw CoreError('no file of a known kind', 'not_known');
    final path = _free(passing, name);
    await carrier.write(path, await file.readAsBytes());
    return path;
  }

  @override
  Future<String> taken(String path) async {
    if (!(isOurs(path) || isTemplate(path)) || path.startsWith('$folder/')) return path;
    final own = _free(folder, fileName(path));
    await carrier.write(own, await XFile(path).readAsBytes());
    return own;
  }

  @override
  Future<String?> toSave(String name, [String as = extension]) async {
    final clean = name.replaceAll(RegExp(r'[\\/:*?"<>|]'), ' ').trim();
    if (as != extension && as != template) return _free(passing, '$clean.$as');
    final chosen = await ask?.call(clean, (n) => carrier.exists('$folder/$n.$as'));
    return chosen == null ? null : '$folder/$chosen.$as';
  }

  @override
  Future<void> given(String path) => carrier.give(path);

  void delete(String path) => carrier.remove(path);

  @override
  Future<void> print(String name, Uint8List pdf) async {
    final path = _free(passing, '$name.pdf');
    await carrier.write(path, pdf);
    await carrier.show(path);
  }

  @override
  Future<void> window([String? path]) => throw UnsupportedError('there is one window');
}

/// What the program needs before its window: on a computer nothing.
abstract final class Ground {
  static bool ready = !carrier.pocket;

  /// Told when a browser cannot keep what was done, and with null when it can.
  static final trouble = ValueNotifier<String?>(null);

  /// Gets it ready; why it cannot be, if so: `busy` if another page is open.
  static Future<String?> begin() async {
    if (await carrier.begin() case final why?) return why;
    final folders = await carrier.folders();
    Core.ask('desk.at', {'folder': folders['data']});
    Files.of = Pocket(folders['files']!, folders['passing']!);
    machine = folders['machine']!;
    carrier.onKept((why) => trouble.value = why);
    ready = true;
    return null;
  }

  /// What others see this computer called.
  static String machine = ready ? carrier.machine() : '';
}

/// Whether a file is a workbook by its name.
bool isOurs(String path) => path.toLowerCase().endsWith('.$extension');

bool isTemplate(String path) => path.toLowerCase().endsWith('.$template');

/// A file's name without its folder.
String fileName(String path) => path.split(defaultTargetPlatform == .windows && !kIsWeb ? RegExp(r'[\\/]') : '/').last;

/// The same without the extension of workbooks.
String nameOf(String path) {
  final name = fileName(path);
  return isOurs(name) || isTemplate(name) ? name.substring(0, name.lastIndexOf('.')) : name;
}

/// The files the system asks this window to open: on macOS and on phones they
/// come to the program that runs already, elsewhere another is started.
abstract final class Handed {
  static const _channel = MethodChannel('workbook/files');

  static Future<List<String>> atStart(List<String> args) async {
    final named = [
      for (final a in args)
        if (!a.startsWith('-')) a,
    ];
    if (kIsWeb || defaultTargetPlatform == .windows || defaultTargetPlatform == .linux) return named;
    return [...named, ...?await _channel.invokeListMethod<String>('atStart')];
  }

  static void later(void Function(String path) open) => _channel.setMethodCallHandler((call) async {
    if (call.method == 'open') open(call.arguments as String);
  });
}
