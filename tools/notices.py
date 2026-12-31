#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

"""Writes the licences and notices of all that is built in, for the packages.

    python3 tools/notices.py <file>

The Rust crates' own files, as they came; the texts in LICENSES/ for the rest.
What Flutter's side brings the app itself has, and shows both.
"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LINE = "-" * 80
NAMES = ("licen", "copying", "copyright", "notice", "unlicense")


def main():
    tree = subprocess.run(
        ["cargo", "tree", "--locked", "--workspace", "-e", "normal", "--target", "all", "--prefix", "none",
         "--format", "{p}"], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout
    used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    about = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT, check=True,
        capture_output=True, text=True, encoding="utf-8").stdout)
    texts, bare = {}, []
    for p in about["packages"]:
        if (p["name"], "v" + p["version"]) not in used or p["name"].startswith("workbook-"):
            continue
        folder = pathlib.Path(p["manifest_path"]).parent
        files = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.lower().startswith(NAMES)]
        name = f"{p['name']} {p['version']} ({p['license'] or 'see its files'})"
        if not files:
            bare.append(f"{name}, by {', '.join(p['authors']) or 'its authors'}: {p['repository'] or ''}")
        for f in files:
            texts.setdefault(f.read_text(encoding="utf-8", errors="replace").strip(), set()).add(name)
    out = ["Nucleus Workbook is under the GNU Affero General Public License 3.0 (LICENSE).\n"
           "This is what is built into it from elsewhere, with the texts of the licences."]
    if bare:
        out.append("Without a text of their own; the texts of their licences are below:\n\n" + "\n".join(sorted(bare)))
    for text, names in sorted(texts.items(), key=lambda x: sorted(x[1])):
        out.append("\n".join(sorted(names)) + "\n\n" + text)
    for f in sorted((ROOT / "LICENSES").glob("*.txt")):
        if not f.name.startswith("AGPL"):
            out.append(f"{f.stem}\n\n" + f.read_text(encoding="utf-8").strip())
    pathlib.Path(sys.argv[1]).write_text(f"\n\n{LINE}\n".join(out) + "\n", encoding="utf-8")


main()
