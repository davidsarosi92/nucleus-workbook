#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

# Builds the app for the system it runs on, and packs it.
#
#   bash packaging/package.sh [<out dir>]        (default: dist)
#
#   macOS    nucleus-workbook-<v>-macos-universal.tar.gz, .dmg
#   Linux    nucleus-workbook-<v>-linux-<arch>.tar.gz, and where their tools
#            are, nucleus-workbook_<v>_<arch>.deb, nucleus-workbook-<v>-1.<arch>.rpm
#   Windows  nucleus-workbook-<v>-windows-x86_64.zip, and where WiX v5 is, .msi
#
# and beside each, nucleus-workbook-hub-<v>-<system>: the hub alone, for a
# computer that is always on; it needs neither the app nor a display.
#
# The app takes the .tar.gz, .zip and .msi to replace itself (update.rs), so
# the archives hold one thing each: the app, or its folder nucleus-workbook.
# The .msi, .deb and .rpm leave their name in `installed-by`, by which the app
# knows what is to replace it.
set -euo pipefail
umask 022

root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "${1:-dist}"
out=$(cd "${1:-dist}" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
grep -q "^version: $version+" "$root/app/pubspec.yaml" ||
  { echo "app/pubspec.yaml has another version than $version" >&2; exit 1; }
name=nucleus-workbook
stage=$(mktemp -d)
trap 'rm -r "$stage"' EXIT

helper() { # rust target…
  for t in "$@"; do
    cargo build --release --locked -p workbook-update -p workbook-ai -p workbook-hub --bins --target "$t" --manifest-path "$root/Cargo.toml"
  done
}

hub=nucleus-workbook-hub-$version
hub_alone() { # the program: into its folder, with what goes with it
  mkdir "$stage/$hub"
  cp "$@" "$root/LICENSE" "$root/THIRD_PARTY.md" "$stage/NOTICES.txt" "$stage/$hub/"
}
# What goes beside the app: what puts a new version in its place, what an
# assistant starts, and the hub that starts by itself.
beside="workbook-update workbook-mcp nucleus-workbook-hub"
# The licences of all that is built in; those of Flutter's side the app has.
python=$(command -v python3 || command -v python)
"$python" "$root/tools/notices.py" "$stage/NOTICES.txt"

case $(uname -s) in
Darwin)
  # WORKBOOK_BUILD: more for flutter, e.g. a --dart-define of a test.
  (cd "$root/app" && flutter build macos --release ${WORKBOOK_BUILD:-})
  helper aarch64-apple-darwin x86_64-apple-darwin
  app="$stage/workbook.app"
  cp -R "$root/app/build/macos/Build/Products/Release/workbook.app" "$app"
  for f in $beside; do
    lipo -create -output "$app/Contents/MacOS/$f" "$root"/target/{aarch64,x86_64}-apple-darwin/release/"$f"
    # Not a developer's signature: only so that it is whole, as Apple's chips want.
    codesign --force --sign - "$app/Contents/MacOS/$f"
  done
  cp "$root/LICENSE" "$root/THIRD_PARTY.md" "$stage/NOTICES.txt" "$app/Contents/Resources/"
  for f in workbook $beside; do
    lipo "$app/Contents/MacOS/$f" -verify_arch arm64 x86_64
  done
  hub_alone "$app/Contents/MacOS/nucleus-workbook-hub"
  tar -C "$stage" -czf "$out/$hub-macos-universal.tar.gz" "$hub"
  codesign --force --sign - --preserve-metadata=entitlements "$app"
  codesign --verify --deep --strict "$app"
  tar -C "$stage" -czf "$out/$name-$version-macos-universal.tar.gz" workbook.app
  mkdir "$stage/dmg"
  mv "$app" "$stage/dmg/Nucleus Workbook.app"
  ln -s /Applications "$stage/dmg/Applications"
  # Busy at times on a loaded machine.
  for try in 1 2 3; do
    hdiutil create -quiet -volname "Nucleus Workbook" -srcfolder "$stage/dmg" -fs HFS+ -format UDZO -ov \
      "$out/$name-$version-macos-universal.dmg" && break
    [ "$try" = 3 ] && exit 1
    sleep 5
  done ;;
Linux)
  arch=$(uname -m)
  case $arch in
    x86_64) deb=amd64 dir=x64 ;;
    aarch64) deb=arm64 dir=arm64 ;;
    *) echo "no build for $arch" >&2; exit 1 ;;
  esac
  (cd "$root/app" && flutter build linux --release)
  helper "$arch-unknown-linux-gnu"
  app="$stage/$name"
  cp -R "$root/app/build/linux/$dir/release/bundle" "$app"
  for f in $beside; do cp "$root/target/$arch-unknown-linux-gnu/release/$f" "$app/"; done
  cp "$root/LICENSE" "$root/THIRD_PARTY.md" "$stage/NOTICES.txt" "$app/"
  cp "$root/packaging/icon.svg" "$app/org.nucleusdb.workbook.svg"
  cp "$root"/packaging/linux/org.nucleusdb.workbook.{desktop,xml} "$app/"
  hub_alone "$app/nucleus-workbook-hub"
  tar -C "$stage" -czf "$out/$hub-linux-$arch.tar.gz" "$hub"
  # What a package installs is for every user of the machine.
  hidden=$(find "$app" ! -perm -444)
  [ -z "$hidden" ] || { echo "not readable by all: $hidden" >&2; exit 1; }
  tar -C "$stage" -czf "$out/$name-$version-linux-$arch.tar.gz" "$name"
  files() { # into, by what
    mkdir -p "$1/opt" "$1/usr/bin" "$1/usr/share/applications" "$1/usr/share/icons/hicolor/scalable/apps" "$1/usr/share/mime/packages"
    cp -R "$app" "$1/opt/$name"
    echo "$2" > "$1/opt/$name/installed-by"
    mv "$1/opt/$name/org.nucleusdb.workbook.desktop" "$1/usr/share/applications/"
    mv "$1/opt/$name/org.nucleusdb.workbook.svg" "$1/usr/share/icons/hicolor/scalable/apps/"
    mv "$1/opt/$name/org.nucleusdb.workbook.xml" "$1/usr/share/mime/packages/"
    ln -s "/opt/$name/workbook" "$1/usr/bin/$name"
    ln -s "/opt/$name/nucleus-workbook-hub" "$1/usr/bin/nucleus-workbook-hub"
  }
  summary="A spreadsheet with a real database beneath it"
  if command -v dpkg-deb >/dev/null; then
    files "$stage/deb" deb
    mkdir "$stage/deb/DEBIAN"
    cat > "$stage/deb/DEBIAN/control" <<CONTROL
Package: $name
Version: $version
Architecture: $deb
Maintainer: nucleus <nucleus@users.noreply.github.com>
Section: utils
Priority: optional
Depends: libgtk-3-0t64 | libgtk-3-0, libstdc++6
Homepage: https://github.com/davidsarosi92/nucleus-workbook
Description: $summary
 Workbooks of a million rows, formulas, forms, summaries, Excel files, and
 working together through a computer of your own.
CONTROL
    dpkg-deb --root-owner-group -Zxz --build "$stage/deb" "$out/${name}_${version}_$deb.deb" >/dev/null
  else
    echo "no dpkg-deb, no .deb" >&2
  fi
  if command -v rpmbuild >/dev/null; then
    files "$stage/rpm-files" rpm
    cat > "$stage/$name.spec" <<SPEC
Name: $name
Version: $version
Release: 1
Summary: $summary
License: AGPL-3.0-only
URL: https://github.com/davidsarosi92/nucleus-workbook
Requires: gtk3, libstdc++
AutoReqProv: no
%define debug_package %{nil}
%define __strip /bin/true
%define __brp_check_rpaths %{nil}
%global _build_id_links none
%description
Workbooks of a million rows, formulas, forms, summaries, Excel files, and
working together through a computer of your own.
%install
cp -a $stage/rpm-files/. %{buildroot}/
%files
/opt/$name
/usr/bin/$name
/usr/bin/nucleus-workbook-hub
/usr/share/applications/org.nucleusdb.workbook.desktop
/usr/share/icons/hicolor/scalable/apps/org.nucleusdb.workbook.svg
/usr/share/mime/packages/org.nucleusdb.workbook.xml
SPEC
    rpmbuild -bb --quiet --target "$arch" --define "_topdir $stage/rpm" --define "_rpmformat 4" "$stage/$name.spec"
    mv "$stage/rpm/RPMS/$arch/$name-$version-1.$arch.rpm" "$out/"
  else
    echo "no rpmbuild, no .rpm" >&2
  fi ;;
MINGW* | MSYS*)
  (cd "$root/app" && flutter build windows --release)
  helper x86_64-pc-windows-msvc
  app="$stage/$name"
  cp -R "$root/app/build/windows/x64/runner/Release" "$app"
  for f in $beside; do cp "$root/target/x86_64-pc-windows-msvc/release/$f.exe" "$app/"; done
  cp "$root/THIRD_PARTY.md" "$stage/NOTICES.txt" "$app/"
  cp "$root/LICENSE" "$app/LICENSE.txt"
  # A fresh Windows has no Visual C++ runtime: it goes beside the app.
  vs=$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -property installationPath)
  crt=$(ls -d "$(cygpath "$vs")"/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT | sort -V | tail -1)
  cp "$crt"/{msvcp140,vcruntime140,vcruntime140_1}.dll "$app/"
  zip="$name-$version-windows-x86_64.zip"
  (cd "$stage" && powershell -NoProfile -Command "Compress-Archive -Path '$name' -DestinationPath '$zip'")
  mv "$stage/$zip" "$out/"
  hub_alone "$app/nucleus-workbook-hub.exe" "$crt"/{vcruntime140,vcruntime140_1}.dll
  zip="$hub-windows-x86_64.zip"
  (cd "$stage" && powershell -NoProfile -Command "Compress-Archive -Path '$hub' -DestinationPath '$zip'")
  mv "$stage/$zip" "$out/"
  if command -v wix >/dev/null; then
    printf msi > "$app/installed-by"
    "$python" - "$root/LICENSE" "$stage/license.rtf" <<'PY'
import sys
t = open(sys.argv[1], encoding="utf-8").read()
for c in "\\{}":
    t = t.replace(c, "\\" + c)
t = "".join(c if ord(c) < 128 else f"\\u{ord(c)}?" for c in t)
open(sys.argv[2], "w").write(r"{\rtf1\ansi{\fonttbl{\f0 Tahoma;}}\fs16 " + t.replace("\n", "\\par\n") + "}")
PY
    wix build -arch x64 -pdbtype none -ext WixToolset.UI.wixext \
      -d "Version=$version" -d "Stage=$(cygpath -w "$app")" -d "License=$(cygpath -w "$stage/license.rtf")" \
      "$(cygpath -w "$root/packaging/windows/workbook.wxs")" \
      -o "$(cygpath -w "$out/$name-$version-windows-x86_64.msi")"
  else
    echo "no wix, no .msi" >&2
  fi ;;
*) echo "no packaging for $(uname -s)" >&2; exit 1 ;;
esac
ls -l "$out"
