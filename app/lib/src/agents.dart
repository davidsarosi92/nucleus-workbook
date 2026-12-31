// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Assistants from outside: whether they may read the workbook, how they get
/// here, and what they read.
library;

import 'dart:convert';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'book.dart';
import 'core.dart';
import 'dialogs.dart';
import 'states.dart';

abstract final class Assistants {
  /// A program can be built without them.
  static final bool there = (Core.ask('parts') as List).contains('ai');

  /// The door is open again if a workbook was let earlier.
  static void begin() {
    try {
      Core.ask('agents.tend');
    } on CoreError {
      // Told where they are let.
    }
  }
}

/// What one did, by the tool it used; [n] of whatever it was given.
String didText(Words words, String tool, int n) => switch (tool) {
  'list_workbooks' => words.aiDidBooks,
  'list_functions' => words.aiDidFunctions,
  'describe_workbook' => words.aiDidDescribe,
  'read_rows' => words.aiDidRows(n),
  'compute' => words.aiDidCompute(n),
  'propose_changes' => words.aiDidPropose(n),
  'proposal_status' => words.aiDidStatus,
  _ => words.aiDidExplain,
};

Future<void> showAssistants(BuildContext context, Book book) => showDialog(
  context: context,
  builder: (_) => _Assistants(book: book),
);

class _Assistants extends StatefulWidget {
  const _Assistants({required this.book});
  final Book book;

  @override
  State<_Assistants> createState() => _AssistantsState();
}

class _AssistantsState extends State<_Assistants> {
  late Map<String, dynamic> _is = _ask();

  Map<String, dynamic> _ask() => widget.book.ask('agents.status') as Map<String, dynamic>;

  Future<void> _do(String command, [Map<String, Object?> with_ = const {}]) async {
    try {
      widget.book.ask(command, with_);
    } on CoreError catch (e) {
      await tell(context, e);
    }
    if (mounted) setState(() => _is = _ask());
  }

  static String _claude(String url, String key) =>
      'claude mcp add --scope user --transport http workbook $url --header "Authorization: Bearer $key"';

  static String _others(String url, String key) => const JsonEncoder.withIndent('  ').convert({
    'mcpServers': {
      'workbook': {
        'type': 'http',
        'url': url,
        'headers': {'Authorization': 'Bearer $key'},
      },
    },
  });

  void _say(String text) => ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(text)));

  Widget _way(String name, String Function(String url, String key) text) {
    final way = _is['way'] as Map, url = way['url'] as String;
    final c = ColorScheme.of(context);
    return Column(
      crossAxisAlignment: .stretch,
      children: [
        Row(
          children: [
            Expanded(child: Text(name)),
            TextButton.icon(
              onPressed: () async {
                await Clipboard.setData(ClipboardData(text: text(url, way['key'] as String)));
                if (mounted) _say(Words.of(context).aiCopied);
              },
              icon: const Icon(Icons.copy, size: 16),
              label: Text(Words.of(context).copy),
            ),
          ],
        ),
        Container(
          padding: const EdgeInsets.all(10),
          decoration: BoxDecoration(color: c.surfaceContainerHighest, borderRadius: BorderRadius.circular(6)),
          child: Text(
            text(url, '…'),
            style: const TextStyle(
              fontFamily: 'Menlo',
              fontFamilyFallback: ['Consolas', 'monospace'],
              fontSize: 12,
              height: 1.4,
            ),
          ),
        ),
      ],
    );
  }

  String _did(Words words, Map<String, dynamic> d) =>
      d['ok'] != true ? words.aiDidNot : didText(words, d['tool'] as String, d['count'] as int);

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context);
    final small = TextTheme.of(context).bodySmall;
    final recent = (_is['recent'] as List).cast<Map<String, dynamic>>();
    return AlertDialog(
      title: Text(words.aiTitle),
      scrollable: true,
      content: SizedBox(
        width: 600,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            Text(words.aiText),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(words.aiAllow),
              subtitle: Text(words.aiSent),
              value: _is['allowed'] as bool,
              onChanged: (on) => _do('agents.allow', {'yes': on}),
            ),
            for (final s in (_is['withheld'] as List).cast<Map<String, dynamic>>())
              Text(words.aiWithheld((s['columns'] as List).join(', '), s['sheet'] as String)),
            if (_is['allowed'] == true && _is['way'] != null) ...[
              const SizedBox(height: 4),
              Text(words.aiHow),
              _way(words.aiClaude, _claude),
              _way(words.aiOthers, _others),
              Align(
                alignment: .centerRight,
                child: TextButton(
                  onPressed: () async {
                    await _do('agents.renew');
                    if (mounted) _say(words.aiRenewed);
                  },
                  child: Text(words.aiRenew),
                ),
              ),
            ],
            const Divider(),
            Text(words.aiLog, style: TextTheme.of(context).titleSmall),
            if (recent.isEmpty) Text(words.aiLogNone, style: small),
            for (final d in recent.take(50))
              Column(
                crossAxisAlignment: .start,
                children: [
                  Text('${d['agent']}: ${_did(words, d)}'),
                  Text(
                    [
                      momentOf(context, d['at'] as int),
                      for (final k in ['book', 'asked', 'why'])
                        if (d[k] case final String s when s.isNotEmpty) s,
                    ].join(' · '),
                    style: small,
                    maxLines: 2,
                    overflow: .ellipsis,
                  ),
                ],
              ),
          ],
        ),
      ),
      actions: [FilledButton(onPressed: () => Navigator.pop(context), child: Text(words.close))],
    );
  }
}
