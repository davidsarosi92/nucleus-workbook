#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

# Installs the packages just made as a user would, starts the app each time
# and sees that it stays up. For the release workflow: on a machine of its
# own, as it installs system-wide and removes again.
#
#   bash packaging/try.sh <folder with the packages and SHA256SUMS>
set -euo pipefail

from=$1
here=$(cd "$(dirname "$0")" && pwd)
NUCLEUS_WORKBOOK_DATA=$(mktemp -d)
export NUCLEUS_WORKBOOK_DATA

stays() { # what, command…
  local what=$1 pid i
  shift
  "$@" & pid=$!
  for i in $(seq 1 12); do
    sleep 1
    kill -0 $pid 2>/dev/null || { echo "$what: it ended after $i s" >&2; exit 1; }
  done
  # It got as far as making its own store.
  [ -n "$(ls -A "$NUCLEUS_WORKBOOK_DATA")" ] || { echo "$what: nothing in its data folder" >&2; exit 1; }
  kill $pid
  wait $pid 2>/dev/null || true
  echo "$what: runs"
}

# The hub alone, out of its archive: it answers, and gives a link.
serves() { # its archive
  local at hub
  at=$(mktemp -d)
  case $1 in
  # Windows's own tar reads it; Git's shell there has no unzip.
  *.zip) "$SYSTEMROOT/System32/tar.exe" -xf "$(cygpath -w "$1")" -C "$(cygpath -w "$at")" ;;
  *) tar -xzf "$1" -C "$at" ;;
  esac
  hub=$(ls -d "$at"/nucleus-workbook-hub-*/nucleus-workbook-hub*)
  "$hub" --folder "$at/data" state > "$at/state.txt" || { echo "the hub does not answer" >&2; exit 1; }
  [ -s "$(dirname "$hub")/NOTICES.txt" ] || { echo "the hub's archive has no notices" >&2; exit 1; }
  echo "nucleus-workbook-hub: runs"
}
serves "$(ls "$from"/nucleus-workbook-hub-*)"

case $(uname -s) in
Darwin)
  WORKBOOK_DOWNLOAD_URL=$from sh "$here/install.sh"
  stays install.sh "$HOME/Applications/Nucleus Workbook.app/Contents/MacOS/workbook"
  at=$(mktemp -d)
  hdiutil attach -quiet -nobrowse -mountpoint "$at" "$from"/*.dmg
  codesign --verify --deep --strict "$at/Nucleus Workbook.app"
  stays .dmg "$at/Nucleus Workbook.app/Contents/MacOS/workbook"
  hdiutil detach -quiet "$at" ;;
Linux)
  WORKBOOK_DOWNLOAD_URL=$from sh "$here/install.sh"
  stays install.sh xvfb-run -a "$HOME/.local/bin/nucleus-workbook"
  sudo apt-get install -y "$from"/*.deb
  stays .deb xvfb-run -a nucleus-workbook
  sudo apt-get remove -y nucleus-workbook
  [ ! -e /opt/nucleus-workbook ] || { echo ".deb: left something in /opt" >&2; exit 1; }
  rpm -qlp "$from"/*.rpm > "$NUCLEUS_WORKBOOK_DATA/rpm.txt"
  grep -qx /opt/nucleus-workbook/workbook-update "$NUCLEUS_WORKBOOK_DATA/rpm.txt" ;;
*)
  NUCLEUS_WORKBOOK_DATA=$(cygpath -w "$NUCLEUS_WORKBOOK_DATA")
  WORKBOOK_DOWNLOAD_URL=$(cygpath -w "$from") powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$here/install.ps1")"
  app="$LOCALAPPDATA/Programs/Nucleus Workbook"
  grep -q msi "$app/installed-by"
  [ -e "$app/workbook-update.exe" ]
  stays .msi "$app/workbook.exe"
  # Again over itself, as an update does; then removed.
  WORKBOOK_DOWNLOAD_URL=$(cygpath -w "$from") powershell -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$here/install.ps1")"
  powershell -NoProfile -Command "\$p = Start-Process msiexec -Wait -PassThru -ArgumentList '/x', '$(cygpath -w "$(ls "$from"/*.msi)")', '/quiet', '/norestart'; exit \$p.ExitCode"
  [ ! -e "$app/workbook.exe" ] || { echo ".msi: the app is there after its removal" >&2; exit 1; }
  (cd "$from" && powershell -NoProfile -Command "Expand-Archive -Path (Get-Item nucleus-workbook-[0-9]*.zip) -DestinationPath zip")
  stays .zip "$from/zip/nucleus-workbook/workbook.exe" ;;
esac
