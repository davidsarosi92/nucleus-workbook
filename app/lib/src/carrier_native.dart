// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// What carries requests to the core, and the window's own way to files: on
/// computers and phones. In a browser it is `carrier_web.dart`.
library;

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:isolate';

import 'package:ffi/ffi.dart';
import 'package:flutter/services.dart' show MethodChannel, Uint8List;

const _asset = 'package:workbook/core';

@Native<Pointer<Uint8> Function(Pointer<Uint8>, Size, Pointer<Size>)>(assetId: _asset, symbol: 'workbook_call')
external Pointer<Uint8> _call(Pointer<Uint8> request, int length, Pointer<Size> out);

@Native<Void Function(Pointer<Uint8>, Size)>(assetId: _asset, symbol: 'workbook_free')
external void _free(Pointer<Uint8> data, int length);

/// A request in JSON, and its answer.
String carry(String request) => using((arena) {
  final bytes = utf8.encode(request);
  final q = arena<Uint8>(bytes.length)..asTypedList(bytes.length).setAll(0, bytes);
  final length = arena<Size>();
  final a = _call(q, bytes.length, length);
  try {
    return utf8.decode(a.asTypedList(length.value));
  } finally {
    _free(a, length.value);
  }
});

/// Does it beside the window, which goes on meanwhile.
Future<T> apart<T>(Future<T> Function() what) => Isolate.run(what);

/// A phone: one window, and files in the program's own folder.
final bool pocket = Platform.isIOS || Platform.isAndroid;

const _channel = MethodChannel('workbook/files');

/// The program's folders on a phone: `files`, `data`, `passing`; and what the phone is called, `machine`.
Future<Map<String, String>> folders() async {
  final all = (await _channel.invokeMapMethod<String, String>('folders'))!;
  // What was passing the last time.
  final passing = Directory(all['passing']!);
  if (passing.existsSync()) passing.deleteSync(recursive: true);
  for (final name in ['files', 'data', 'passing']) {
    Directory(all[name]!).createSync(recursive: true);
  }
  return all;
}

/// Gets the core ready; why it cannot be, if so.
Future<String?> begin() async => null;

/// Told when what was done cannot be kept, and with null when it can again.
void onKept(void Function(String? why) told) {}

String machine() => Platform.localHostname.replaceFirst(RegExp(r'\.local$'), '');

bool exists(String path) => File(path).existsSync();

/// The files in a folder, and when each was written.
List<(String path, DateTime at)> inside(String folder) => [
  // Named as the program names them: by it a file in the folder is known, and Windows would put a \ before the name.
  for (final f in Directory(folder).listSync().whereType<File>())
    ('$folder/${f.path.split(Platform.pathSeparator).last}', f.lastModifiedSync()),
];

void remove(String path) => File(path).deleteSync();

/// Whole, or as it was before.
Future<void> write(String path, Uint8List bytes) async {
  final part = File('$path.part');
  try {
    await part.writeAsBytes(bytes, flush: true);
    await part.rename(path);
  } on FileSystemException {
    if (part.existsSync()) part.deleteSync();
    rethrow;
  }
}

/// Hands a file to the user's other programs.
Future<void> give(String path) => _channel.invokeMethod('give', path);

/// Shows a PDF where it can be printed.
Future<void> show(String path) => _channel.invokeMethod('give', path);

/// Opens a page of ours in the browser.
void browse(String url) {
  if (pocket) return _channel.invokeMethod<void>('browse', url).ignore();
  final (program, arguments) = Platform.isMacOS
      ? ('/usr/bin/open', [url])
      : Platform.isWindows
      ? ('rundll32', ['url.dll,FileProtocolHandler', url])
      : ('xdg-open', [url]);
  Process.run(program, arguments).ignore();
}

/// The notices of the core's parts, which a package has beside the program:
/// `NOTICES.txt`. Null: it has none there.
Future<String?> notices() async {
  final beside = File(Platform.resolvedExecutable).parent;
  final file = File('${Platform.isMacOS ? '${beside.parent.path}/Resources' : beside.path}/NOTICES.txt');
  return file.existsSync() ? file.readAsString() : null;
}
