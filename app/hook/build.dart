// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

// Builds the Rust core for the target and puts it into the app.
//
// A program built on this one has a library of its own, with its parts in
// it, and names that in its pubspec:
//
//     hooks:
//       user_defines:
//         workbook:
//           workspace: ../          # where its Cargo.toml is
//           crate: my-library       # its [lib] is named `workbook` too

import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

String triple(CodeConfig c) => switch ((c.targetOS, c.targetArchitecture)) {
  (OS.macOS, Architecture.arm64) => 'aarch64-apple-darwin',
  (OS.macOS, Architecture.x64) => 'x86_64-apple-darwin',
  (OS.linux, Architecture.x64) => 'x86_64-unknown-linux-gnu',
  (OS.linux, Architecture.arm64) => 'aarch64-unknown-linux-gnu',
  (OS.windows, Architecture.x64) => 'x86_64-pc-windows-msvc',
  (final os, final arch) => throw UnsupportedError('no core for $os on $arch'),
};

void main(List<String> args) => build(args, (input, output) async {
  if (!input.config.buildCodeAssets) return;
  final code = input.config.code;
  final target = triple(code);
  final own = input.userDefines.path('workspace');
  final root = own == null ? input.packageRoot.resolve('../') : Directory.fromUri(own).uri;
  final crate = input.userDefines['crate'] as String? ?? 'workbook-library';
  final env = <String, String>{};
  if (code.targetOS == OS.macOS) {
    env['MACOSX_DEPLOYMENT_TARGET'] = '11.0';
    // Flutter runs hooks with a bare environment: the C compiler finds no SDK in it.
    final sdk = await Process.run('/usr/bin/xcrun', ['--sdk', 'macosx', '--show-sdk-path']);
    if (sdk.exitCode == 0) env['SDKROOT'] = (sdk.stdout as String).trim();
  }
  final cargo = '${Platform.environment['HOME'] ?? Platform.environment['USERPROFILE']}/.cargo/bin/cargo';
  final r = await Process.run(
    File(cargo).existsSync() ? cargo : 'cargo',
    ['build', '--release', '--locked', '-p', crate, '--target', target],
    workingDirectory: root.toFilePath(),
    environment: env,
  );
  if (r.exitCode != 0) throw Exception('cargo: ${r.stderr}');
  final file = root.resolve('target/$target/release/${code.targetOS.dylibFileName('workbook')}');
  output.assets.code.add(
    CodeAsset(package: input.packageName, name: 'core', linkMode: DynamicLoadingBundled(), file: file),
  );
  output.dependencies.addAll([
    root.resolve('Cargo.lock'),
    root.resolve('Cargo.toml'),
    for (final f in Directory.fromUri(root.resolve('crates/')).listSync(recursive: true).whereType<File>())
      if (f.path.endsWith('.rs') || f.path.endsWith('.toml')) f.uri,
  ]);
});
