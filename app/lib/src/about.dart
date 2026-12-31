// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Which version this is, what is built into it, and whether there is a newer one.
library;

import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'core.dart';
import 'dialogs.dart';
import 'updates.dart';

/// Opens a page of ours in the browser.
void browse(String url) {
  final (program, arguments) = Platform.isMacOS
      ? ('/usr/bin/open', [url])
      : Platform.isWindows
      ? ('rundll32', ['url.dll,FileProtocolHandler', url])
      : ('xdg-open', [url]);
  Process.run(program, arguments).ignore();
}

bool _noticed = false;

/// What the package has beside the program: `NOTICES.txt`, of the core's parts.
/// The window's own parts Flutter knows.
void _notices() {
  if (_noticed) return;
  _noticed = true;
  final beside = File(Platform.resolvedExecutable).parent;
  final file = File('${Platform.isMacOS ? '${beside.parent.path}/Resources' : beside.path}/NOTICES.txt');
  LicenseRegistry.addLicense(() async* {
    if (!file.existsSync()) return;
    final parts = (await file.readAsString()).split(RegExp(r'^-{80}$', multiLine: true));
    for (final p in parts.skip(1)) {
      final text = p.trim(), end = text.indexOf('\n\n');
      if (end < 0) continue;
      yield LicenseEntryWithLineBreaks(text.substring(0, end).split('\n'), text.substring(end + 2));
    }
  });
}

/// What there is to do about a newer version, by how far it is.
List<(String, VoidCallback)> ways(Words words, Updates u, VoidCallback restart) => switch (u.step) {
  UpdateStep.offered => [
    (words.updateNews, () => browse(u.page)),
    u.byHand == null ? (words.updateGet, u.fetch) : (words.updateByHand, () => browse(u.page)),
  ],
  UpdateStep.coming => [(words.updateStop, u.stop)],
  UpdateStep.ready => [(words.updateRestart, restart)],
  _ => const [],
};

String standingOf(Words words, Updates u) => switch (u.step) {
  UpdateStep.coming => words.updateComing(u.next!, u.total == 0 ? 0 : u.done * 100 ~/ u.total),
  UpdateStep.ready => words.updateReady(u.next!),
  _ => u.trouble == null ? words.updateOut(u.next!) : told(words, u.trouble!),
};

Future<void> showAboutThis(BuildContext context, Updates updates, {required VoidCallback restart}) => showDialog<void>(
  context: context,
  builder: (context) => _About(updates: updates, restart: restart),
);

class _About extends StatefulWidget {
  const _About({required this.updates, required this.restart});
  final Updates updates;
  final VoidCallback restart;
  @override
  State<_About> createState() => _AboutState();
}

class _AboutState extends State<_About> {
  bool _asked = false;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: widget.updates,
    builder: (context, _) {
      final words = Words.of(context), u = widget.updates, theme = Theme.of(context);
      return AlertDialog(
        title: Text(words.appName),
        content: SizedBox(
          width: 440,
          child: Column(
            mainAxisSize: .min,
            crossAxisAlignment: .start,
            spacing: 8,
            children: [
              SelectableText('${words.aboutVersion(Updates.version)}\n${words.engine(Core.engineVersion())}'),
              Text(words.aboutFree),
              Wrap(
                children: [
                  TextButton(onPressed: () => browse(home), child: Text(words.aboutSource)),
                  TextButton(onPressed: () => browse('$home/issues'), child: Text(words.aboutProblem)),
                  TextButton(
                    onPressed: () {
                      _notices();
                      showLicensePage(
                        context: context,
                        applicationName: words.appName,
                        applicationVersion: Updates.version,
                        applicationLegalese: '© 2026 Dávid Sárosi. AGPL-3.0-only',
                      );
                    },
                    child: Text(words.aboutLicences),
                  ),
                ],
              ),
              if (u.there) ...[
                const Divider(),
                SwitchListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text(words.updateOn),
                  subtitle: Text(words.updateOnText),
                  value: u.on,
                  onChanged: (on) => u.on = on,
                ),
                if (u.next != null)
                  Text(
                    standingOf(words, u),
                    style: u.trouble == null ? null : TextStyle(color: theme.colorScheme.error),
                  )
                else if (u.trouble case final e?)
                  Text(told(words, e), style: TextStyle(color: theme.colorScheme.error))
                else if (_asked && u.step == UpdateStep.none)
                  Text(words.updateNewest),
                if (u.byHand case final e? when u.step == UpdateStep.offered) Text(told(words, e)),
                if (u.step == UpdateStep.coming) LinearProgressIndicator(value: u.total == 0 ? null : u.done / u.total),
                Wrap(
                  spacing: 8,
                  children: [
                    if (u.next == null)
                      OutlinedButton(
                        onPressed: u.step == UpdateStep.looking
                            ? null
                            : () async {
                                await u.look();
                                if (mounted) setState(() => _asked = true);
                              },
                        child: Text(words.updateLook),
                      ),
                    for (final (label, act) in ways(words, u, () {
                      Navigator.pop(context);
                      widget.restart();
                    }))
                      OutlinedButton(onPressed: act, child: Text(label)),
                  ],
                ),
              ],
            ],
          ),
        ),
        actions: [TextButton(onPressed: () => Navigator.pop(context), child: Text(words.close))],
      );
    },
  );
}
