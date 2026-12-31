#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

"""Formatting, lints and tests, those beside each other that can be.

    python3 tools/check.py            all of it
    python3 tools/check.py --quick    without the app's window
"""

import os
import pathlib
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = ROOT / "app"
DEVICE = {"darwin": "macos", "win32": "windows"}.get(sys.platform, "linux")

# Each row is done in its order; the rows beside each other. The long ones begin
# only when nothing was found by the short ones.
FORMAT = [("cargo fmt --all --check", ROOT)]
RUST = [
    ("cargo clippy --locked --workspace --all-targets -- -D warnings", ROOT),
    ("cargo clippy --locked -p workbook-library --no-default-features --all-targets -- -D warnings", ROOT),
    ("cargo test --locked --workspace", ROOT),
    ("cargo test --locked -p workbook-library --no-default-features", ROOT),
]
FLUTTER = [
    ("flutter pub get --enforce-lockfile", APP),
    ("flutter gen-l10n", APP),  # `row` fails if what it makes is not what was there
    ("dart format -l 120 --output none --set-exit-if-changed "
     "lib/main.dart lib/workbook.dart lib/src hook integration_test", APP),
    ("flutter analyze", APP),
]
# The pictures are of one system's window, so that they are alike: all of them are
# made anew on a Mac with every check, or some would show the window of long ago.
PICTURES = ROOT / "docs/screenshots"
SHOTS = f" --dart-define=SHOTS={PICTURES}" if DEVICE == "macos" and not os.environ.get("CI") else ""
# A test that hangs is to be told, not waited for.
WINDOW = [
    # The other program of a test of the window.
    ("cargo build --locked -p workbook-sources --example shop", ROOT),
    (f"flutter test integration_test/app_test.dart -d {DEVICE} --timeout 120s{SHOTS}", APP),
]
OTHER = [
    (f"{sys.executable} scripts/cla.py selftest", ROOT),
    (f"{sys.executable} tools/third_party.py check", ROOT),
    (f"{sys.executable} tools/provenance.py", ROOT),
    (f"{sys.executable} tools/guide.py", ROOT),
]


def made():
    """What is made of the texts: kept in the repository, as a program built on this one does not make it."""
    return {f.name: f.read_text(encoding="utf-8") for f in (APP / "lib/l10n").glob("words*.dart")}


def row(steps):
    before = made()  # `pub get` makes them too
    for command, where in steps:
        start = time.time()
        words = command.split()
        words[0] = shutil.which(words[0]) or words[0]
        r = subprocess.run(words, cwd=where, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           text=True, encoding="utf-8", errors="replace")
        print(f"{'ok  ' if r.returncode == 0 else 'FAIL'} {time.time() - start:6.1f} s  {command}", flush=True)
        if r.returncode:
            print(r.stdout, flush=True)
            return False
        if "gen-l10n" in command and made() != before:
            print("FAIL app/lib/l10n/words*.dart were out of date, and are made anew: commit them", flush=True)
            return False
    return True


def stale(since):
    """Says which pictures no test made since: they show what is no more."""
    old = sorted(p.name for p in PICTURES.glob("*.png") if p.stat().st_mtime < since) if SHOTS else []
    if old:
        print(f"FAIL docs/screenshots: no test makes {', '.join(old)}", flush=True)
    return not old


def main():
    start = time.time()
    # Alone: on a new machine it installs the toolchain, which two cannot do at once.
    if not row([("cargo --version", ROOT)]):
        sys.exit(1)
    with ThreadPoolExecutor() as pool:
        long = [RUST] + ([] if "--quick" in sys.argv[1:] else [WINDOW])
        good = all(list(pool.map(row, [FORMAT, FLUTTER, OTHER]))) and all(list(pool.map(row, long)))
        if good and "--quick" not in sys.argv[1:]:
            good = stale(start)
    sys.exit(0 if good else 1)


main()
