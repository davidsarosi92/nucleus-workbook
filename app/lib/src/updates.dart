// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// A newer version: looked for, told of, downloaded and put in place. What is
/// downloaded is only opened once the core knows it for ours. After nucleus
/// workbench 0.8.0, `app/lib/updates.dart`.
library;

import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data' show BytesBuilder;

import 'package:flutter/foundation.dart';

import 'core.dart';

const home = 'https://github.com/davidsarosi92/nucleus-workbook';

/// Where versions come from, and by whose signature they are known. A program
/// built on this one has one of its own.
class Channel {
  const Channel({required this.server, this.key, this.github});

  /// Asked for `latest/update.json`, and `releases/v…/` for the packages.
  /// Empty: there is none.
  final String server;

  /// The public half of the Ed25519 key its releases are signed with, in
  /// hexadecimal. Null: this program's own, which the core knows. It is
  /// written in the program: never taken from a setting or from the network.
  final String? key;

  /// The repository whose releases are looked at where the server does not answer.
  final String? github;

  static const own = Channel(
    server: String.fromEnvironment('UPDATES', defaultValue: 'https://download.workbook.nucleusdb.org'),
    key: bool.hasEnvironment('UPDATES_KEY') ? String.fromEnvironment('UPDATES_KEY') : null,
    github: 'davidsarosi92/nucleus-workbook',
  );
}

enum UpdateStep { none, looking, offered, coming, ready }

class Updates extends ChangeNotifier {
  Updates(Channel own) : channel = instead ?? own;
  final Channel channel;

  /// Of tests, instead of the program's own.
  @visibleForTesting
  static Channel? instead;

  static final about = Core.ask('update.about') as Map<String, dynamic>;
  static final bool _part = Core.parts().contains('update');
  static String get version => (_part ? about['version'] : Core.ask('program.version')) as String;

  /// Whether this program can be updated at all: its releases have a key.
  bool get there => _part && (channel.key != null || about['known'] == true);

  UpdateStep step = UpdateStep.none;

  /// The newer one.
  String? next;

  /// What went wrong: `unreachable`, or the core's own words.
  CoreError? trouble;

  /// It cannot replace itself, and is downloaded by hand.
  CoreError? byHand;
  int done = 0, total = 0;
  bool _on = true;
  String? _passed;
  DateTime? looked;
  Map<String, dynamic>? _package;
  Timer? _timer;
  HttpClient? _http;
  bool _gone = false;

  /// To be told of on every page: not what was put off.
  bool get told => next != null && step.index >= UpdateStep.offered.index && next != _passed;

  /// It looks by itself, once a day.
  bool get on => _on;
  set on(bool v) {
    _on = v;
    _keep();
    _is(step);
  }

  void _is(UpdateStep s) {
    step = s;
    if (!_gone) notifyListeners();
  }

  void _keep() => Core.ask('desk.set', {
    'name': 'updates',
    'value': {'on': _on, 'passed': _passed, 'looked': looked?.toIso8601String()},
  });

  /// Begins; gives why the last update was not put in place, if it was not.
  Future<String?> start() async {
    if (!there) return null;
    if (((Core.ask('desk.settings') as Map)['updates']) case final Map k) {
      _on = k['on'] != false;
      _passed = k['passed'] as String?;
      looked = DateTime.tryParse('${k['looked']}');
    }
    final failed = await Core.later('update.finish') as String?;
    // Not a developer's build, nor a test, which asks nobody.
    if (!_gone && !kDebugMode) {
      _timer = Timer.periodic(const Duration(hours: 1), (_) => _daily());
      unawaited(_daily());
    }
    return failed;
  }

  Future<void> _daily() async {
    final last = looked;
    if (!_on || step != UpdateStep.none || last != null && DateTime.now().difference(last).inHours.abs() < 24) return;
    // No network: the next time will do.
    await look();
    trouble = null;
  }

  /// Not told of again until there is a newer one.
  void pass() {
    _passed = next;
    _keep();
    _is(step);
  }

  HttpClient _client() => _http = HttpClient()
    ..userAgent = 'nucleus-workbook'
    ..connectionTimeout = const Duration(seconds: 15);

  Future<HttpClientResponse> _ask(HttpClient http, String url) async {
    final r = await (await http.getUrl(Uri.parse(url))).close().timeout(const Duration(seconds: 30));
    if (r.statusCode == 200) return r;
    r.drain<void>().ignore();
    throw HttpException('${r.statusCode}');
  }

  Future<String> _get(HttpClient http, String url) async {
    final all = BytesBuilder(copy: false);
    await for (final part in await _ask(http, url)) {
      all.add(part);
      if (all.length > 1 << 20) throw const HttpException('too long');
    }
    return utf8.decode(all.takeBytes());
  }

  static CoreError _why(Object e) => e is CoreError ? e : CoreError('$e', 'update_unreachable');

  /// The newest release's `update.json`; null: there is no release.
  Future<String?> _news(HttpClient http) async {
    if (channel.server.isNotEmpty) {
      try {
        return await _get(http, '${channel.server}/latest/update.json');
      } on Exception {
        if (channel.github == null) rethrow;
      }
    }
    final all = (jsonDecode(
      await _get(http, 'https://api.github.com/repos/${channel.github}/releases?per_page=10'),
    ) as List).cast<Map<String, dynamic>>();
    final tag = all
        .where((r) => r['draft'] != true && (r['assets'] as List).any((a) => (a as Map)['name'] == 'update.json'))
        .map((r) => r['tag_name'] as String)
        .firstOrNull;
    if (tag == null) return null;
    return _get(http, 'https://github.com/${channel.github}/releases/download/${Uri.encodeComponent(tag)}/update.json');
  }

  /// Looks for a newer version. True: there is one.
  Future<bool> look() async {
    if (step != UpdateStep.none && step != UpdateStep.offered) return next != null;
    trouble = null;
    _is(UpdateStep.looking);
    final http = _client();
    try {
      final news = await _news(http);
      looked = DateTime.now();
      _keep();
      final o = news == null
          ? null
          : await Core.later('update.offer', {'news': news, 'key': channel.key}) as Map<String, dynamic>?;
      next = o?['version'] as String?;
      _package = o?['package'] as Map<String, dynamic>?;
      byHand = null;
      if (o != null) {
        try {
          if (_package == null) throw CoreError('no package for this system', 'update_none');
          await Core.later('update.able');
        } on CoreError catch (e) {
          byHand = e;
        }
      }
    } on Exception catch (e) {
      trouble = _why(e);
    } finally {
      http.close(force: true);
      _is(next == null ? UpdateStep.none : UpdateStep.offered);
    }
    return next != null;
  }

  /// Downloads it and makes it ready beside this one.
  Future<void> fetch() async {
    final p = _package;
    if (p == null || step != UpdateStep.offered) return;
    trouble = null;
    done = 0;
    total = p['size'] as int;
    _is(UpdateStep.coming);
    final http = _client();
    final at = await Directory.systemTemp.createTemp('workbook-update');
    try {
      final file = File('${at.path}/${p['name']}'), part = 'v$next/${p['name']}';
      final servers = [
        if (channel.server.isNotEmpty) '${channel.server}/releases/$part',
        if (channel.github case final g?) 'https://github.com/$g/releases/download/$part',
      ];
      late HttpClientResponse answer;
      for (final (i, s) in servers.indexed) {
        try {
          answer = await _ask(http, s);
          break;
        } on Exception {
          if (i == servers.length - 1 || _http == null) rethrow;
        }
      }
      final out = file.openWrite();
      try {
        var shown = DateTime.now();
        await out.addStream(
          answer.timeout(const Duration(minutes: 1)).map((b) {
            done += b.length;
            if (done > total) throw const HttpException('too long');
            if (DateTime.now().difference(shown).inMilliseconds > 100) {
              shown = DateTime.now();
              if (!_gone) notifyListeners();
            }
            return b;
          }),
        );
      } finally {
        await out.close();
      }
      await Core.later('update.prepare', {'path': file.path, 'package': p});
      _is(UpdateStep.ready);
    } on Exception catch (e) {
      // What breaks because it was stopped is not worth telling.
      trouble = _http == null ? null : _why(e);
      _is(UpdateStep.offered);
    } finally {
      http.close(force: true);
      at.delete(recursive: true).ignore();
    }
  }

  void stop() {
    final h = _http;
    _http = null;
    h?.close(force: true);
  }

  /// The program must end next: the new one is then put in its place and started.
  void takeOver() => Core.ask('update.take_over');

  /// The page of the newer version.
  String get page => '$home/releases/tag/v$next';

  @override
  void dispose() {
    _gone = true;
    _timer?.cancel();
    stop();
    super.dispose();
  }
}
