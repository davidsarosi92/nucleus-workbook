// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The Rust core, asked in JSON.
library;

import 'dart:convert';
import 'dart:ffi';
import 'dart:isolate';

import 'package:ffi/ffi.dart';

const _asset = 'package:workbook/core';

@Native<Pointer<Uint8> Function(Pointer<Uint8>, Size, Pointer<Size>)>(assetId: _asset, symbol: 'workbook_call')
external Pointer<Uint8> _call(Pointer<Uint8> request, int length, Pointer<Size> out);

@Native<Void Function(Pointer<Uint8>, Size)>(assetId: _asset, symbol: 'workbook_free')
external void _free(Pointer<Uint8> data, int length);

/// Why the core did not do what it was asked.
class CoreError implements Exception {
  CoreError(this.message, [this.code = 'failed', this.values = const {}]);

  /// In English, for whoever builds the program.
  final String message;

  /// By which the window finds its own words.
  final String code;

  /// What the words need besides.
  final Map<String, dynamic> values;
  @override
  String toString() => message;
}

abstract final class Core {
  /// Carries out [command] with [request]'s values; throws a [CoreError].
  static dynamic ask(String command, [Map<String, Object?> request = const {}]) => using((arena) {
    final bytes = utf8.encode(jsonEncode({...request, 'do': command}));
    final q = arena<Uint8>(bytes.length)..asTypedList(bytes.length).setAll(0, bytes);
    final length = arena<Size>();
    final a = _call(q, bytes.length, length);
    final Map<String, dynamic> answer;
    try {
      answer = jsonDecode(utf8.decode(a.asTypedList(length.value))) as Map<String, dynamic>;
    } finally {
      _free(a, length.value);
    }
    if (answer['error'] case final String e) {
      throw CoreError(e, answer['code'] as String, answer['with'] as Map<String, dynamic>);
    }
    return answer['ok'];
  });

  /// The same beside the window, which goes on meanwhile: for what may take
  /// long.
  static Future<dynamic> later(String command, [Map<String, Object?> request = const {}]) =>
      Isolate.run(() => ask(command, request));

  /// The version of the nucleus built in.
  static String engineVersion() => ask('engine.version') as String;

  /// The parts the core was put together from.
  static List<String> parts() => (ask('parts') as List).cast<String>();
}
