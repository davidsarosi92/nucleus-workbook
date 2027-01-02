// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// Before the window's first page: on a phone its folders are asked for, in a
/// browser the core is fetched and the files it has there. On a computer nothing.
library;

import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'files.dart';

class Beginning extends StatefulWidget {
  const Beginning({super.key, required this.then});
  final WidgetBuilder then;

  @override
  State<Beginning> createState() => _BeginningState();
}

class _BeginningState extends State<Beginning> {
  String? _why;

  @override
  void initState() {
    super.initState();
    if (!Ground.ready) _begin();
  }

  Future<void> _begin() async {
    String? why;
    try {
      why = await Ground.begin();
    } on Object catch (e) {
      why = '$e';
    }
    if (mounted) setState(() => _why = why);
  }

  @override
  Widget build(BuildContext context) {
    if (Ground.ready) return widget.then(context);
    final words = Words.of(context);
    return Scaffold(
      body: Center(
        child: Padding(
          padding: const EdgeInsets.all(32),
          child: switch (_why) {
            null => const CircularProgressIndicator(),
            final why => Column(
              mainAxisSize: .min,
              spacing: 16,
              children: [
                ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 440),
                  child: Text(why == 'busy' ? words.beginBusy : words.beginFailed(why), textAlign: .center),
                ),
                FilledButton(
                  onPressed: () {
                    setState(() => _why = null);
                    _begin();
                  },
                  child: Text(words.beginAgain),
                ),
              ],
            ),
          },
        ),
      ),
    );
  }
}
