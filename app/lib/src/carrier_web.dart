// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// What carries requests to the core in a browser, where it is in the page
/// (`web/workbook.js`). Elsewhere it is `carrier_native.dart`.
library;

import 'dart:convert';
import 'dart:js_interop';
import 'dart:typed_data';

extension type _Core(JSObject _) implements JSObject {
  external JSPromise<JSString> begin(String name, String source);
  external JSUint8Array call(JSUint8Array request);
  external JSArray<JSString> list(String folder);
  external double changed(String path);
  external bool exists(String path);
  external void write(String path, JSUint8Array bytes);
  external void remove(String path);
  external void give(String path, String name);
  external void show(String path);
  external set onkept(JSFunction? told);
}

@JS('workbookCore')
external _Core get _core;

@JS('open')
external void _open(String url, String target, String how);

String carry(String request) {
  final JSUint8Array answer;
  try {
    answer = _core.call(utf8.encode(request).toJS);
  } on Object catch (e) {
    return jsonEncode({'error': '$e', 'code': 'page_over', 'with': <String, Object?>{}});
  }
  return utf8.decode(answer.toDart);
}

/// There is nothing beside a page. It is let show first that it works.
Future<T> apart<T>(Future<T> Function() what) => Future.delayed(const Duration(milliseconds: 32), what);

const bool pocket = true;

Future<Map<String, String>> folders() async => const {
  'files': '/files',
  'data': '/data',
  'passing': '/tmp',
  'machine': 'browser',
};

Future<String?> begin() async {
  try {
    final how = (await _core.begin('nucleus-workbook', 'workbook.wasm').toDart).toDart;
    return how == 'ready' ? null : how;
  } on Object catch (e) {
    return '$e';
  }
}

void onKept(void Function(String? why) told) => _core.onkept = ((JSString? why) => told(why?.toDart)).toJS;

String machine() => 'browser';

bool exists(String path) => _core.exists(path);

List<(String path, DateTime at)> inside(String folder) => [
  for (final n in _core.list(folder).toDart)
    ('$folder/${n.toDart}', DateTime.fromMillisecondsSinceEpoch(_core.changed('$folder/${n.toDart}').toInt())),
];

void remove(String path) => _core.remove(path);

Future<void> write(String path, Uint8List bytes) async => _core.write(path, bytes.toJS);

Future<void> give(String path) async => _core.give(path, path.split('/').last);

Future<void> show(String path) async => _core.show(path);

void browse(String url) => _open(url, '_blank', 'noopener');

Future<String?> notices() async => null;
