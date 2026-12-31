// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Files, and what the system hands over to be opened.
library;

import 'dart:io';

import 'package:file_selector/file_selector.dart';
import 'package:flutter/services.dart';

/// The extension of a workbook's file.
const extension = 'ncwb';

/// And of a template's.
const template = 'ncwt';

/// What other programs' files that can be read are called.
const others = ['xlsx', 'xlsm', 'csv', 'tsv', 'txt', 'json', 'jsonl'];

/// The system's own dialogs; a test puts others in their place.
class Files {
  const Files();
  static Files of = const Files();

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

/// Whether a file is a workbook by its name.
bool isOurs(String path) => path.toLowerCase().endsWith('.$extension');

bool isTemplate(String path) => path.toLowerCase().endsWith('.$template');

/// A file's name without its folder.
String fileName(String path) => path.split(Platform.isWindows ? RegExp(r'[\\/]') : '/').last;

/// The same without the extension of workbooks.
String nameOf(String path) {
  final name = fileName(path);
  return isOurs(name) || isTemplate(name) ? name.substring(0, name.lastIndexOf('.')) : name;
}

/// The files the system asks this window to open: on macOS a double click
/// comes to the program that runs already, elsewhere it starts another.
abstract final class Handed {
  static const _channel = MethodChannel('workbook/files');

  static Future<List<String>> atStart(List<String> args) async {
    final named = [
      for (final a in args)
        if (!a.startsWith('-')) a,
    ];
    if (!Platform.isMacOS) return named;
    return [...named, ...?await _channel.invokeListMethod<String>('atStart')];
  }

  static void later(void Function(String path) open) => _channel.setMethodCallHandler((call) async {
    if (call.method == 'open') open(call.arguments as String);
  });
}
