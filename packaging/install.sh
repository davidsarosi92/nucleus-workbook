#!/bin/sh
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

# Installs nucleus workbook on Linux or macOS, for the user alone:
#
#   curl -fsSL https://download.workbook.nucleusdb.org/install.sh | sh
#
# The release's archive, its SHA-256 checked against the release's SHA256SUMS,
# goes to ~/Applications on macOS; on Linux to ~/.local/opt/nucleus-workbook,
# with a command in ~/.local/bin and an entry in the menu. It updates itself
# from then on. Run again, it puts the newest in place of what is there; the
# workbooks and settings are elsewhere and stay.
#
#   WORKBOOK_VERSION        a version (0.5.0) instead of the newest
#   WORKBOOK_INSTALL        the folder to install into
#   WORKBOOK_DOWNLOAD_URL   where the archives and SHA256SUMS are: a mirror,
#                            or a folder made by packaging/package.sh
set -eu

repo=davidsarosi92/nucleus-workbook
# Our own server, SPACES_URL of docs/releasing.md.
mirror=https://download.workbook.nucleusdb.org

say() { printf '%s\n' "$*" >&2; }
fail() { say "install.sh: $*"; exit 1; }

case $(uname -s) in
  Linux)
    case $(uname -m) in
      x86_64 | amd64) suffix=-linux-x86_64.tar.gz ;;
      *) fail "no package for $(uname -m): build it from source, as README.md tells" ;;
    esac
    install=${WORKBOOK_INSTALL:-$HOME/.local/opt}
    into="$install/nucleus-workbook" ;;
  Darwin)
    suffix=-macos-universal.tar.gz
    install=${WORKBOOK_INSTALL:-$HOME/Applications}
    into="$install/Nucleus Workbook.app" ;;
  *) fail "no package for $(uname -s); on Windows, install.ps1" ;;
esac

if command -v curl >/dev/null 2>&1; then
  download() { curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1"; }
elif command -v wget >/dev/null 2>&1; then
  download() { wget -q -O "$2" "$1"; }
else
  download() { fail "needs curl or wget"; }
fi
fetch() {
  case $1 in
    /*) cp "$1" "$2" ;;
    *) download "$1" "$2" ;;
  esac
}
if command -v sha256sum >/dev/null 2>&1; then
  sha256() { sha256sum "$1" | cut -d ' ' -f 1; }
elif command -v shasum >/dev/null 2>&1; then
  sha256() { shasum -a 256 "$1" | cut -d ' ' -f 1; }
else
  fail "needs sha256sum or shasum"
fi

tmp=$(mktemp -d)
trap 'rm -r "$tmp"' EXIT
trap 'exit 1' INT TERM

# The mirror first, then GitHub's release.
base=
sums() { [ -n "$1" ] && fetch "$1/SHA256SUMS" "$tmp/SHA256SUMS" 2>/dev/null && base=$1; }
if [ -n "${WORKBOOK_DOWNLOAD_URL:-}" ]; then
  sums "${WORKBOOK_DOWNLOAD_URL%/}" || true
elif [ -n "${WORKBOOK_VERSION:-}" ]; then
  v=v${WORKBOOK_VERSION#v}
  sums "${mirror:+$mirror/releases/$v}" || sums "https://github.com/$repo/releases/download/$v" || true
elif ! sums "${mirror:+$mirror/latest}"; then
  # Previews are not what GitHub calls its latest: the first of the list is.
  download "https://api.github.com/repos/$repo/releases?per_page=1" "$tmp/list" 2>/dev/null || true
  v=$(sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' "$tmp/list" 2>/dev/null | head -1)
  [ -z "$v" ] || sums "https://github.com/$repo/releases/download/$v" || true
fi
[ -n "$base" ] || fail "could not download the release's SHA256SUMS"

line=$(grep -E " [ *]nucleus-workbook-[0-9][^ ]*$(printf '%s' "$suffix" | sed 's/\./\\./g')\$" "$tmp/SHA256SUMS" | head -1) ||
  fail "the release has no package *$suffix"
sum=${line%% *}
file=${line##* }
file=${file#\*}
version=${file#nucleus-workbook-}
version=${version%"$suffix"}

say "downloading nucleus workbook $version"
fetch "$base/$file" "$tmp/$file" || fail "could not download $base/$file"
[ "$(sha256 "$tmp/$file")" = "$sum" ] || fail "$file does not match its SHA-256 in SHA256SUMS"

mkdir -p "$tmp/new" "$install"
tar -C "$tmp/new" -xzf "$tmp/$file"
# Unpacked beside its place, so that it takes it in one step; an app that runs
# keeps its files until it is quit.
next="$install/.nucleus-workbook-new.$$"
mv "$tmp/new/"* "$next"
if [ -e "$into" ]; then mv "$into" "$tmp/old"; fi
if ! mv "$next" "$into"; then
  [ ! -e "$tmp/old" ] || mv "$tmp/old" "$into"
  fail "could not write $into"
fi
say "installed nucleus workbook $version: $into"

if [ "$(uname -s)" = Darwin ]; then
  say "open it from ~/Applications, or: open \"$into\""
  exit 0
fi

mkdir -p "$HOME/.local/bin"
ln -sf "$into/workbook" "$HOME/.local/bin/nucleus-workbook"
share=${XDG_DATA_HOME:-$HOME/.local/share}
mkdir -p "$share/applications" "$share/icons/hicolor/scalable/apps" "$share/mime/packages"
cp "$into/org.nucleusdb.workbook.svg" "$share/icons/hicolor/scalable/apps/"
sed "s|^Exec=.*|Exec=\"$into/workbook\" %u|" "$into/org.nucleusdb.workbook.desktop" \
  > "$share/applications/org.nucleusdb.workbook.desktop"
cp "$into/org.nucleusdb.workbook.xml" "$share/mime/packages/"
# So that a workbook and an invitation open in it; where they are missing, only from its window.
update-mime-database "$share/mime" 2>/dev/null || true
update-desktop-database "$share/applications" 2>/dev/null || true
command -v ldconfig >/dev/null 2>&1 && ! ldconfig -p 2>/dev/null | grep -q libgtk-3.so.0 &&
  say "it needs GTK 3, which seems to be missing: libgtk-3-0 (Debian, Ubuntu), gtk3 (Fedora, Arch)"
say "start it from the menu, or: $HOME/.local/bin/nucleus-workbook"
