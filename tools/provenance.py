#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

"""Whether the records of where things come from agree with the tree (PROVENANCE.md)."""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HOLDER = "Dávid Sárosi"
CODE = {".rs", ".dart", ".py"}
# Listed in THIRD_PARTY.md by their folder.
FOREIGN = ("app/android/", "app/ios/", "app/linux/", "app/macos/", "app/web/", "app/windows/", "app/assets/fonts/")
MADE = re.compile(r"app/lib/l10n/words\w*\.dart$")
# Speak of licences without being under another's.
ABOUT = {"LICENSE", "REUSE.toml", "THIRD_PARTY.md", "CLA.md", "tools/provenance.py"}
# Put together, so that `reuse` does not take them for this file's own.
HEADER = "SPDX-License-" + "Identifier: "
NOTICE = re.compile(r"(?:Copyright\s*(?:\(c\)|©|\d{4})|SPDX-File" + r"CopyrightText:).*", re.I)
DOCUMENTS = ["README.md", "PLAN.md", "DOCS.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md", "CLA.md", "AUTHORS",
             "CLAUDE.md", "PROVENANCE.md", "ACKNOWLEDGEMENTS.md", "THIRD_PARTY.md", "LICENSE"]


def tracked():
    out = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                         cwd=ROOT, check=True, capture_output=True).stdout.decode()
    return [f for f in out.split("\0") if f and (ROOT / f).is_file()]


def read(name):
    return (ROOT / name).read_text(encoding="utf-8")


def wrong():
    for d in DOCUMENTS:
        if not (ROOT / d).is_file():
            yield f"{d} is missing"
    third = read("THIRD_PARTY.md")
    for folder in FOREIGN:
        if f"`{folder}`" not in third:
            yield f"THIRD_PARTY.md does not list {folder}"
    for f in tracked():
        path = ROOT / f
        if f.startswith((*FOREIGN, "LICENSES/")):
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        if path.suffix in CODE and not MADE.search(f) and HEADER not in "\n".join(text.splitlines()[:4]):
            yield f"{f} has no SPDX header"
        if f not in ABOUT:
            for line in NOTICE.findall(text):
                if HOLDER not in line:
                    yield f"{f} has another holder's notice: {line.strip()[:80]}"
        if path.suffix == ".md":
            for link in re.findall(r"\]\((?!https?:|#|mailto:)([^)#]+)", text):
                if not (path.parent / link).exists():
                    yield f"{f} points to {link}, which is not there"
    # The plan and what is built in name the same nucleus.
    tags = set(re.findall(r'davidsarosi92/nucleus", tag = "v([\d.]+)"', read("Cargo.toml")))
    if len(tags) != 1:
        yield f"Cargo.toml names several nucleus releases, or none: {sorted(tags)}"
    elif f"pinned to its tag, `v{next(iter(tags))}` now" not in read("PLAN.md"):
        yield f"PLAN.md §19 does not say that nucleus is at v{next(iter(tags))}"
    plan = read("PLAN.md")
    for section in set(re.findall(r"§(\d+(?:\.\d+)?)", read("ACKNOWLEDGEMENTS.md"))):
        if not re.search(rf"^(?:## {re.escape(section)}\. |\*\*{re.escape(section)} )", plan, re.M):
            yield f"ACKNOWLEDGEMENTS.md speaks of §{section}, which PLAN.md does not have"


found = list(wrong())
print("\n".join(found) or "the records agree")
sys.exit(1 if found else 0)
