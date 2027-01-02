#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only

"""Makes the program for a browser, in app/build/web: files any web server gives out.

    python3 tools/web.py          the whole
    python3 tools/web.py core     only the core, for `flutter run -d chrome`
"""

import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGET = "wasm32-wasip1"


def run(*command, folder=ROOT):
    # Windows finds `flutter.bat` only by its whole path.
    subprocess.run([shutil.which(command[0]) or command[0], *command[1:]], cwd=folder, check=True, env=os.environ)


run("cargo", "build", "--locked", "--profile", "web", "-p", "workbook-library", "--target", TARGET)
core = ROOT / "target" / TARGET / "web" / "workbook.wasm"
run("node", "tools/web_core.mjs", str(core))
shutil.copyfile(core, ROOT / "app/web/workbook.wasm")
if sys.argv[1:] != ["core"]:
    run(sys.executable, "tools/notices.py", "app/assets/notices/NOTICES.txt")
    run("flutter", "build", "web", "--release", "--no-web-resources-cdn", folder=ROOT / "app")
    # Flutter puts Roboto in to fall back to, without its notice: ours do for that.
    out = ROOT / "app/build/web/assets"
    fonts = json.loads((out / "FontManifest.json").read_text())
    for f in fonts:
        if f["family"] == "Roboto":
            f["fonts"] = [{"asset": "assets/fonts/NotoSans-Regular.ttf"}]
    (out / "FontManifest.json").write_text(json.dumps(fonts))
    (out / "fonts/fallback/Roboto-Regular.ttf").unlink()
    shutil.copyfile(ROOT / "LICENSE", ROOT / "app/build/web/LICENSE")
    shutil.copyfile(ROOT / "THIRD_PARTY.md", ROOT / "app/build/web/THIRD_PARTY.md")
