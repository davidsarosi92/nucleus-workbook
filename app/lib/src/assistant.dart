// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The assistant in the program, beside the sheet; and what any assistant
/// proposed, which the user accepts or declines.
library;

import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../l10n/words.dart';
import 'agents.dart';
import 'book.dart';
import 'columns.dart';
import 'core.dart';
import 'dialogs.dart';

typedef Json = Map<String, dynamic>;

/// What the window knows of assistants and one workbook.
class Helper extends ChangeNotifier {
  Helper(this.book) {
    if (!there) return;
    _clock = Timer.periodic(const Duration(seconds: 1), (_) => look());
    look();
  }

  /// Not of a program without them, nor of an earlier state.
  bool get there => Assistants.there && book.earlierOf == null;

  final Book book;
  Timer? _clock, _often;
  bool _gone = false;

  /// How many changes wait for the user.
  int waiting = 0;

  Json talk = const {'said': <Object>[], 'busy': false, 'used': 0};
  bool get busy => talk['busy'] as bool;

  /// One from outside may propose at any time.
  void look() {
    if (_gone || book.working) return;
    final n = book.ask('proposals.count') as int;
    if (n == waiting) return;
    waiting = n;
    notifyListeners();
  }

  void hear() {
    if (_gone) return;
    talk = book.ask('ai.talk') as Json;
    look();
    notifyListeners();
  }

  /// Asks the assistant; [at] is what the user looks at.
  Future<CoreError?> say(String text, Json? at) async {
    _often = Timer.periodic(const Duration(milliseconds: 300), (_) => hear());
    try {
      final done = book.askBeside('ai.say', {'text': text, 'at': at});
      await Future<void>.delayed(const Duration(milliseconds: 30));
      hear();
      await done;
      return null;
    } on CoreError catch (e) {
      return e;
    } finally {
      _often?.cancel();
      hear();
    }
  }

  void stop() {
    book.ask('ai.stop');
    hear();
  }

  void forget() {
    book.ask('ai.forget');
    hear();
  }

  @override
  void dispose() {
    _gone = true;
    _clock?.cancel();
    _often?.cancel();
    super.dispose();
  }
}

/// Tells that something waits, above the sheet.
class ProposalsBar extends StatelessWidget {
  const ProposalsBar({super.key, required this.helper});
  final Helper helper;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), colors = ColorScheme.of(context);
    return ListenableBuilder(
      listenable: helper,
      builder: (context, _) => helper.waiting == 0
          ? const SizedBox.shrink()
          : Material(
              color: colors.tertiaryContainer,
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
                child: Row(
                  children: [
                    Expanded(
                      child: Text(words.aiWaits(helper.waiting), style: TextStyle(color: colors.onTertiaryContainer)),
                    ),
                    TextButton(onPressed: () => showProposals(context, helper), child: Text(words.aiReview)),
                  ],
                ),
              ),
            ),
    );
  }
}

Future<void> showProposals(BuildContext context, Helper helper) => showDialog<void>(
  context: context,
  builder: (_) => _Proposals(helper: helper),
);

class _Proposals extends StatefulWidget {
  const _Proposals({required this.helper});
  final Helper helper;

  @override
  State<_Proposals> createState() => _ProposalsState();
}

class _ProposalsState extends State<_Proposals> {
  late List<Json> _all = _ask();
  late final _chosen = {
    for (final i in _all)
      if (i['gone'] != true) i['id'] as int,
  };

  /// What went wrong with one of them.
  (int?, String)? _wrong;
  bool _busy = false;
  int _stale = 0;

  Book get book => widget.helper.book;

  List<Json> _ask() => (book.ask('proposals.show', {'language': book.language}) as List).cast();

  void _tick(Json item, bool on) {
    void add(int id) {
      if (!_chosen.add(id)) return;
      final i = _all.where((i) => i['id'] == id).firstOrNull;
      (i?['needs'] as List?)?.cast<int>().forEach(add);
    }

    void leave(int id) {
      _chosen.remove(id);
      for (final i in _all) {
        if ((i['needs'] as List).contains(id) && _chosen.contains(i['id'])) leave(i['id'] as int);
      }
    }

    setState(() => (on ? add : leave)(item['id'] as int));
  }

  Future<void> _do(Future<void> Function() what) async {
    setState(() {
      _busy = true;
      _wrong = null;
    });
    try {
      await what();
    } on CoreError catch (e) {
      if (mounted) _wrong = (e.values['item'] as int?, told(Words.of(context), e));
    }
    widget.helper.look();
    if (!mounted) return;
    setState(() {
      _busy = false;
      _all = _ask();
      _chosen.retainWhere((id) => _all.any((i) => i['id'] == id));
    });
    if (_all.isEmpty) Navigator.pop(context);
  }

  Future<void> _accept() => _do(() async {
    final done = await book.actLater('proposals.accept', {'ids': _chosen.toList()}) as Json;
    _stale = (done['stale'] as List).length;
  });

  Future<void> _decline(List<int> ids) => _do(() async => book.ask('proposals.decline', {'ids': ids}));

  String _title(Words words, Json i) {
    final column = '${i['column'] ?? ''}', row = i['row'] as int? ?? 0;
    return switch (i['what']) {
      'sheet' => words.propSheet,
      'column' => words.propColumn(kindName(words, i['kind'] as String).toLowerCase()),
      'rename' => words.propRename,
      'rules' => words.propRules(column),
      'formula' => words.propFormula(column),
      'below' => words.propBelow(column),
      'cell' => row == 0 ? column : words.propCell(column, row),
      'row' => words.propRow,
      _ => words.propGone(row),
    };
  }

  String _rules(Words words, Json rules) => [
    if (rules['required'] == true) words.propRequired,
    if (rules['min'] case final String v) '≥ $v',
    if (rules['max'] case final String v) '≤ $v',
    if (rules['choices'] case final List c when c.isNotEmpty) c.join(', '),
  ].join(' · ');

  Widget _item(BuildContext context, Json i) {
    final words = Words.of(context), theme = TextTheme.of(context), colors = ColorScheme.of(context);
    final gone = i['gone'] == true, id = i['id'] as int;
    final values = (i['values'] as List?)?.cast<List>().map((v) => '${v[0]}: ${v[1]}').join(' · ');
    final (was, is_) = switch (i['what']) {
      'rules' => (_rules(words, i['was'] as Json), _rules(words, i['rules'] as Json)),
      'row' => (null, values),
      'gone' => (values, null),
      _ => (i['was'] as String?, i['value'] as String?),
    };
    final gives = [for (final g in (i['gives'] as List? ?? const []).cast<Map>()) '${g['value'] ?? g['why'] ?? ''}'];
    final more = [
      if (i['what'] == 'column') ...[?i['formula'] as String?, ?_text(_rules(words, i['rules'] as Json))],
      if (gives.isNotEmpty) words.propGives(gives.join(' · ')),
      if (gone) words.propStale,
      if (_wrong case (final at, final text) when at == id) text,
    ];
    return CheckboxListTile(
      controlAffinity: .leading,
      contentPadding: EdgeInsets.zero,
      dense: true,
      value: _chosen.contains(id),
      onChanged: _busy || gone ? null : (on) => _tick(i, on!),
      title: Text(_title(words, i), style: theme.bodySmall),
      subtitle: Column(
        crossAxisAlignment: .start,
        children: [
          Text.rich(
            TextSpan(
              children: [
                if (was != null && was.isNotEmpty)
                  TextSpan(
                    text: was,
                    style: TextStyle(color: colors.onSurfaceVariant, decoration: TextDecoration.lineThrough),
                  ),
                if (was != null && was.isNotEmpty && is_ != null) const TextSpan(text: '  →  '),
                if (is_ != null || i['what'] != 'gone') TextSpan(text: is_ ?? words.propEmpty),
              ],
            ),
            style: theme.bodyMedium,
            maxLines: 4,
            overflow: .ellipsis,
          ),
          for (final m in more)
            Text(
              m,
              style: theme.bodySmall?.copyWith(color: gone || _wrong?.$1 == id ? colors.error : null),
              maxLines: 3,
              overflow: .ellipsis,
            ),
        ],
      ),
    );
  }

  static String? _text(String s) => s.isEmpty ? null : s;

  @override
  Widget build(BuildContext context) {
    final words = Words.of(context), theme = TextTheme.of(context);
    // Under one heading those of one sheet for one reason.
    String head(int i) => [_all[i]['sheet'], _all[i]['who'], ?_text(_all[i]['note'] as String)].join(' · ');
    return AlertDialog(
      title: Text(words.propTitle),
      content: SizedBox(
        width: 640,
        height: 440,
        child: Column(
          crossAxisAlignment: .stretch,
          spacing: 8,
          children: [
            Text(words.propText),
            if (_stale > 0) Text(words.propStaleLeft(_stale)),
            if (_wrong case (final at, final text) when !_all.any((i) => i['id'] == at))
              Text(text, style: TextStyle(color: ColorScheme.of(context).error)),
            Expanded(
              child: ListView.builder(
                itemCount: _all.length,
                itemBuilder: (context, i) => i > 0 && head(i) == head(i - 1)
                    ? _item(context, _all[i])
                    : Column(
                        crossAxisAlignment: .stretch,
                        children: [
                          if (i > 0) const Divider(),
                          Text(head(i), style: theme.titleSmall),
                          _item(context, _all[i]),
                        ],
                      ),
              ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => _decline([for (final i in _all) i['id'] as int]),
          child: Text(words.propDecline),
        ),
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.propLater)),
        FilledButton(
          onPressed: _busy || _chosen.isEmpty || book.readOnly ? null : _accept,
          child: Text(_chosen.length == _all.length ? words.propAll : words.propSome(_chosen.length)),
        ),
      ],
    );
  }
}

/// The assistant beside the sheet.
class AssistantPanel extends StatefulWidget {
  const AssistantPanel({super.key, required this.helper, required this.at, required this.close});
  final Helper helper;

  /// What the user looks at.
  final Json? Function() at;
  final VoidCallback close;

  @override
  State<AssistantPanel> createState() => _AssistantPanelState();
}

class _AssistantPanelState extends State<AssistantPanel> {
  final _text = TextEditingController(), _focus = FocusNode(), _scroll = ScrollController();
  late Json _is = _ask();

  Helper get helper => widget.helper;
  Words get words => Words.of(context);

  Json _ask() => helper.book.ask('ai.settings') as Json;

  @override
  void initState() {
    super.initState();
    helper.hear();
    helper.addListener(_heard);
  }

  @override
  void dispose() {
    helper.removeListener(_heard);
    _text.dispose();
    _focus.dispose();
    _scroll.dispose();
    super.dispose();
  }

  int _many = 0;
  void _heard() {
    if (!mounted) return;
    setState(() {});
    final n = (helper.talk['said'] as List).length;
    if (n == _many) return;
    _many = n;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (_scroll.hasClients) _scroll.jumpTo(_scroll.position.maxScrollExtent);
    });
  }

  Future<void> _say() async {
    final text = _text.text.trim();
    if (text.isEmpty || helper.busy) return;
    _text.clear();
    final e = await helper.say(text, widget.at());
    if (!mounted) return;
    setState(() => _is = _ask());
    if (e != null) await tell(context, e);
  }

  Future<void> _allow(bool yes) async {
    try {
      helper.book.ask('ai.allow', {'yes': yes});
    } on CoreError catch (e) {
      await tell(context, e);
    }
    if (mounted) setState(() => _is = _ask());
  }

  Future<void> _settings() async {
    await showDialog<void>(
      context: context,
      builder: (_) => _Settings(is_: _is),
    );
    if (mounted) setState(() => _is = _ask());
  }

  Widget _said(Json s) {
    final theme = TextTheme.of(context), colors = ColorScheme.of(context);
    return switch (s['from']) {
      'user' => Align(
        alignment: .centerRight,
        child: Container(
          margin: const EdgeInsets.only(left: 32),
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
          decoration: BoxDecoration(color: colors.secondaryContainer, borderRadius: BorderRadius.circular(8)),
          child: SelectableText(s['text'] as String),
        ),
      ),
      'assistant' => SelectableText(s['text'] as String),
      'step' => Text(
        [
          s['ok'] == true ? didText(words, s['tool'] as String, s['count'] as int) : words.aiDidNot,
          if (s['asked'] case final String a when a.isNotEmpty) a,
        ].join(' · '),
        style: theme.bodySmall?.copyWith(color: colors.onSurfaceVariant),
      ),
      _ => Text(
        toldBy(words, s['code'] as String, {'why': s['why']}, '${s['why']}'),
        style: TextStyle(color: s['code'] == 'ai_stopped' ? colors.onSurfaceVariant : colors.error),
      ),
    };
  }

  /// Until it can be asked: what is to be done first.
  Widget _before(String text, String action, VoidCallback act, {List<Widget> more = const []}) => ListView(
    padding: const EdgeInsets.all(16),
    children: [
      Text(text),
      const SizedBox(height: 12),
      Align(
        alignment: .centerLeft,
        child: FilledButton(onPressed: act, child: Text(action)),
      ),
      ...more,
    ],
  );

  String _where(Json provider) => switch (Uri.tryParse(provider['address'] as String)?.host) {
    'api.anthropic.com' => 'Anthropic',
    'api.openai.com' => 'OpenAI',
    final host => host ?? '',
  };

  Widget _body() {
    final provider = _is['provider'] as Json?, here = _is['here'] == true;
    if (provider == null) return _before(words.aiSetUpText, words.aiSetUp, _settings);
    if (_is['allowed'] != true) {
      return _before(here ? words.aiLetHere : words.aiLetThere(_where(provider)), words.aiLet, () => _allow(true));
    }
    final said = (helper.talk['said'] as List).cast<Json>();
    return Column(
      crossAxisAlignment: .stretch,
      children: [
        Expanded(
          child: ListView(
            controller: _scroll,
            padding: const EdgeInsets.all(12),
            children: [
              if (said.isEmpty) ...[
                Text(words.aiCan),
                const SizedBox(height: 8),
                for (final (label, text) in [
                  (words.aiDoAsk, words.aiSayAsk),
                  (words.aiDoFormula, words.aiSayFormula),
                  (words.aiDoExplain, words.aiSayExplain),
                  (words.aiDoTidy, words.aiSayTidy),
                  (words.aiDoFill, words.aiSayFill),
                  (words.aiDoBuild, words.aiSayBuild),
                ])
                  Align(
                    alignment: .centerLeft,
                    child: ActionChip(
                      label: Text(label),
                      onPressed: () {
                        _text.value = TextEditingValue(
                          text: text,
                          selection: TextSelection.collapsed(offset: text.length),
                        );
                        _focus.requestFocus();
                      },
                    ),
                  ),
              ],
              for (final s in said) Padding(padding: const EdgeInsets.only(bottom: 10), child: _said(s)),
              if (helper.busy) const LinearProgressIndicator(minHeight: 2),
              if (helper.waiting > 0 && !helper.busy)
                Align(
                  alignment: .centerLeft,
                  child: FilledButton.tonal(
                    onPressed: () => showProposals(context, helper),
                    child: Text(words.aiReviewCount(helper.waiting)),
                  ),
                ),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 0, 12, 4),
          child: TextField(
            controller: _text,
            focusNode: _focus,
            minLines: 1,
            maxLines: 5,
            keyboardType: TextInputType.text,
            textInputAction: TextInputAction.send,
            onSubmitted: (_) {
              unawaited(_say());
              _focus.requestFocus();
            },
            decoration: InputDecoration(
              hintText: words.aiAsk,
              isDense: true,
              border: const OutlineInputBorder(),
              suffixIcon: helper.busy
                  ? IconButton(onPressed: helper.stop, icon: const Icon(Icons.stop), tooltip: words.aiStop)
                  : IconButton(onPressed: _say, icon: const Icon(Icons.send, size: 18), tooltip: words.aiSend),
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(12, 0, 12, 8),
          child: Text(
            [
              provider['model'],
              if (here)
                words.aiHere
              else if (_is['limit'] case final int l)
                words.aiUsedOf(_is['used'] as int, l)
              else
                words.aiUsed(_is['used'] as int),
            ].join(' · '),
            style: TextTheme.of(context).bodySmall,
          ),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final ready = _is['provider'] != null && _is['allowed'] == true;
    return Material(
      color: ColorScheme.of(context).surfaceContainerLow,
      child: SizedBox(
        width: 340,
        child: Column(
          crossAxisAlignment: .stretch,
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 4, 4),
              child: Row(
                children: [
                  Expanded(child: Text(words.aiPanel, style: TextTheme.of(context).titleSmall)),
                  if ((helper.talk['said'] as List).isNotEmpty)
                    IconButton(
                      onPressed: helper.forget,
                      icon: const Icon(Icons.restart_alt, size: 18),
                      tooltip: words.aiAnew,
                      visualDensity: VisualDensity.compact,
                    ),
                  if (ready)
                    IconButton(
                      onPressed: () => _allow(false),
                      icon: const Icon(Icons.visibility_off_outlined, size: 18),
                      tooltip: words.aiLetNot,
                      visualDensity: VisualDensity.compact,
                    ),
                  IconButton(
                    onPressed: _settings,
                    icon: const Icon(Icons.tune, size: 18),
                    tooltip: words.aiSettings,
                    visualDensity: VisualDensity.compact,
                  ),
                  IconButton(
                    onPressed: widget.close,
                    icon: const Icon(Icons.close, size: 18),
                    tooltip: words.close,
                    visualDensity: VisualDensity.compact,
                  ),
                ],
              ),
            ),
            const Divider(height: 1),
            Expanded(child: _body()),
          ],
        ),
      ),
    );
  }
}

/// Who answers.
class _Settings extends StatefulWidget {
  const _Settings({required this.is_});
  final Json is_;

  @override
  State<_Settings> createState() => _SettingsState();
}

enum _Who {
  claude('claude', 'https://api.anthropic.com/v1', 'claude-opus-5-6'),
  openai('chat', 'https://api.openai.com/v1', ''),
  here('chat', 'http://localhost:11434/v1', ''),
  other('chat', 'https://', '');

  const _Who(this.dialect, this.address, this.model);
  final String dialect, address, model;
}

class _SettingsState extends State<_Settings> {
  late _Who _who;
  final _address = TextEditingController(), _key = TextEditingController();
  final _model = TextEditingController(), _limit = TextEditingController();
  bool _keep = true, _busy = false;
  List<String> _models = const [];
  String? _wrong;

  Words get words => Words.of(context);

  @override
  void initState() {
    super.initState();
    final p = widget.is_['provider'] as Json?;
    _who = p == null
        ? _Who.claude
        : p['dialect'] == 'claude'
        ? _Who.claude
        : widget.is_['here'] == true
        ? _Who.here
        : p['address'] == _Who.openai.address
        ? _Who.openai
        : _Who.other;
    _address.text = p?['address'] as String? ?? _who.address;
    _model.text = p?['model'] as String? ?? _who.model;
    _limit.text = '${widget.is_['limit'] ?? ''}';
  }

  @override
  void dispose() {
    for (final c in [_address, _key, _model, _limit]) {
      c.dispose();
    }
    super.dispose();
  }

  Json get _provider => {'dialect': _who.dialect, 'address': _address.text, 'model': _model.text.trim()};

  Future<void> _do(Future<void> Function() what) async {
    setState(() {
      _busy = true;
      _wrong = null;
    });
    try {
      await what();
    } on CoreError catch (e) {
      if (mounted) _wrong = told(words, e);
    }
    if (mounted) setState(() => _busy = false);
  }

  Future<void> _load() => _do(() async {
    final all = await Core.later('ai.models', {'provider': _provider, 'key': _key.text}) as List;
    if (!mounted) return;
    _models = all.cast();
    if (_models.isNotEmpty && !_models.contains(_model.text)) _model.text = _models.first;
  });

  Future<void> _save() => _do(() async {
    Core.ask('ai.set', {'provider': _provider, 'key': _key.text, 'keep': _keep});
    Core.ask('ai.limit', {'limit': int.tryParse(_limit.text)});
    Navigator.pop(context);
  });

  @override
  Widget build(BuildContext context) {
    final had = widget.is_['key'] == true && (widget.is_['provider'] as Json?)?['address'] == _address.text;
    return AlertDialog(
      title: Text(words.aiSettings),
      scrollable: true,
      content: SizedBox(
        width: 480,
        child: Column(
          mainAxisSize: .min,
          crossAxisAlignment: .stretch,
          spacing: 12,
          children: [
            RadioGroup<_Who>(
              groupValue: _who,
              onChanged: (w) => setState(() {
                _who = w!;
                _address.text = w.address;
                _model.text = w.model;
                _key.clear();
                _models = const [];
                _wrong = null;
              }),
              child: Column(
                children: [
                  for (final (w, name, about) in [
                    (_Who.claude, 'Claude', words.aiWhoClaude),
                    (_Who.openai, 'OpenAI', words.aiWhoOpenai),
                    (_Who.here, words.aiWhoHere, words.aiWhoHereText),
                    (_Who.other, words.aiWhoOther, words.aiWhoOtherText),
                  ])
                    RadioListTile(
                      value: w,
                      title: Text(name),
                      subtitle: Text(about),
                      dense: true,
                      contentPadding: EdgeInsets.zero,
                    ),
                ],
              ),
            ),
            if (_who == .here || _who == .other)
              TextField(
                controller: _address,
                decoration: InputDecoration(labelText: words.aiAddress, border: const OutlineInputBorder()),
                onChanged: (_) => setState(() {}),
              ),
            if (_who != .here) ...[
              TextField(
                controller: _key,
                obscureText: true,
                decoration: InputDecoration(
                  labelText: words.aiKey,
                  helperText: had ? words.aiKeyHad : null,
                  border: const OutlineInputBorder(),
                ),
              ),
              CheckboxListTile(
                value: _keep,
                onChanged: (on) => setState(() => _keep = on!),
                title: Text(words.aiKeyKeep),
                dense: true,
                controlAffinity: .leading,
                contentPadding: EdgeInsets.zero,
              ),
            ],
            Row(
              spacing: 8,
              children: [
                Expanded(
                  child: TextField(
                    controller: _model,
                    decoration: InputDecoration(labelText: words.aiModel, border: const OutlineInputBorder()),
                    onChanged: (_) => setState(() {}),
                  ),
                ),
                if (_models.isEmpty)
                  OutlinedButton(onPressed: _busy ? null : _load, child: Text(words.aiModels))
                else
                  MenuAnchor(
                    menuChildren: [
                      for (final m in _models)
                        MenuItemButton(onPressed: () => setState(() => _model.text = m), child: Text(m)),
                    ],
                    builder: (_, c, _) => OutlinedButton(
                      onPressed: () => c.isOpen ? c.close() : c.open(),
                      child: Text(words.aiModelsPick),
                    ),
                  ),
              ],
            ),
            if (_who != .here)
              TextField(
                controller: _limit,
                keyboardType: TextInputType.number,
                inputFormatters: [FilteringTextInputFormatter.digitsOnly],
                decoration: InputDecoration(
                  labelText: words.aiLimit,
                  helperText: words.aiLimitText,
                  helperMaxLines: 3,
                  border: const OutlineInputBorder(),
                ),
              ),
            if (_wrong case final w?) Text(w, style: TextStyle(color: ColorScheme.of(context).error)),
          ],
        ),
      ),
      actions: [
        if (widget.is_['provider'] != null)
          TextButton(
            onPressed: () {
              Core.ask('ai.set', {'provider': null, 'key': null});
              Navigator.pop(context);
            },
            child: Text(words.aiOff),
          ),
        TextButton(onPressed: () => Navigator.pop(context), child: Text(words.cancel)),
        FilledButton(onPressed: _busy || _model.text.trim().isEmpty ? null : _save, child: Text(words.ok)),
      ],
    );
  }
}
