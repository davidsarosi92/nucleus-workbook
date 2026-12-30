// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Files, and what the system hands over to be opened.
library;

import 'dart:io';

import 'package:file_selector/file_selector.dart';
import 'package:flutter/services.dart';

/// The extension of a workbook's file.
const extension = 'ncwb';

/// The system's own dialogs; a test puts others in their place.
class Files {
  const Files();
  static Files of = const Files();

  Future<String?> toOpen(String kind) async {
    final group = XTypeGroup(
      label: kind,
      extensions: const [extension],
      uniformTypeIdentifiers: const ['org.nucleusdb.workbook.file'],
    );
    return (await openFile(acceptedTypeGroups: [group]))?.path;
  }

  Future<String?> toSave(String name) async => (await getSaveLocation(suggestedName: '$name.$extension'))?.path;

  /// Another window: a program of its own.
  Future<void> window([String? path]) =>
      Process.start(Platform.resolvedExecutable, [?path], mode: ProcessStartMode.detached);
}

/// A file's name without its folder and extension.
String nameOf(String path) {
  final name = path.split(Platform.isWindows ? RegExp(r'[\\/]') : '/').last;
  return name.endsWith('.$extension') ? name.substring(0, name.length - extension.length - 1) : name;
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
