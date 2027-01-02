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
  (OS.iOS, Architecture.arm64) =>
    c.iOS.targetSdk == IOSSdk.iPhoneSimulator ? 'aarch64-apple-ios-sim' : 'aarch64-apple-ios',
  (OS.iOS, Architecture.x64) => 'x86_64-apple-ios',
  (OS.android, Architecture.arm64) => 'aarch64-linux-android',
  (OS.android, Architecture.x64) => 'x86_64-linux-android',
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
  if (code.targetOS == OS.iOS) {
    final from = code.iOS.deploymentVersion;
    env['IPHONEOS_DEPLOYMENT_TARGET'] = '${from.major}.${from.minor}';
    final sdk = await Process.run('/usr/bin/xcrun', ['--sdk', code.iOS.targetSdk.type, '--show-sdk-path']);
    if (sdk.exitCode == 0) env['SDKROOT'] = (sdk.stdout as String).trim();
  }
  if (code.targetOS == OS.android) {
    final tools = File.fromUri(code.cCompiler!.compiler).parent.path, name = target.replaceAll('-', '_');
    final end = Platform.isWindows ? '.cmd' : '';
    final clang = '$tools/$target${code.android.targetNdkApi}-clang';
    env['CC_$name'] = '$clang$end';
    env['CXX_$name'] = '$clang++$end';
    env['AR_$name'] = code.cCompiler!.archiver.toFilePath();
    env['CARGO_TARGET_${name.toUpperCase()}_LINKER'] = '$clang$end';
    // Newer phones load only what is laid out for pages of 16 KB.
    env['CARGO_TARGET_${name.toUpperCase()}_RUSTFLAGS'] = '-C link-arg=-Wl,-z,max-page-size=16384';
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
