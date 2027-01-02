// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The Rust core, asked in JSON.
library;

import 'dart:convert';

import 'carrier_native.dart' if (dart.library.js_interop) 'carrier_web.dart' as carrier;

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
  static dynamic ask(String command, [Map<String, Object?> request = const {}]) {
    final answer = jsonDecode(carrier.carry(jsonEncode({...request, 'do': command}))) as Map<String, dynamic>;
    if (answer['error'] case final String e) {
      throw CoreError(e, answer['code'] as String, answer['with'] as Map<String, dynamic>);
    }
    return answer['ok'];
  }

  /// The same beside the window, which goes on meanwhile: for what may take
  /// long.
  static Future<dynamic> later(String command, [Map<String, Object?> request = const {}]) =>
      carrier.apart(() async => ask(command, request));

  /// The version of the nucleus built in.
  static String engineVersion() => ask('engine.version') as String;

  /// The parts the core was put together from.
  static List<String> parts() => (ask('parts') as List).cast<String>();
}
