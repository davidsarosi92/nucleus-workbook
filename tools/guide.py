# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

"""Whether what the guides say in bold is what the program says, in both languages, and their pictures are there."""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
wrong = []
for name, language in [("guide.md", "en"), ("guide.hu.md", "hu")]:
    guide = (ROOT / "docs" / name).read_text(encoding="utf-8")
    words = json.loads((ROOT / f"app/lib/l10n/app_{language}.arb").read_text(encoding="utf-8"))
    says = {v for k, v in words.items() if not k.startswith("@")}
    # The line on what bold means has some too.
    for bold in re.findall(r"\*\*(.+?)\*\*", guide.split("\n## ", 1)[1], re.S):
        for w in " ".join(bold.split()).split(" › "):
            if w not in says:
                wrong.append(f"{name}: the program does not say “{w}”")
    for picture in re.findall(r"!\[.*?\]\((.+?)\)", guide):
        if not (ROOT / "docs" / picture).exists():
            wrong.append(f"{name}: there is no {picture}")
print("\n".join(wrong) or "The guides say what the program says.")
sys.exit(bool(wrong))
