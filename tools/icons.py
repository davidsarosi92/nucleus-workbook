# SPDX-FileCopyrightText: 2026 Dávid Sárosi
# SPDX-License-Identifier: AGPL-3.0-only
"""Draws the app's icons and the Windows installer's pictures from
packaging/icon.svg, on a Mac with Pillow. They are kept in the repository:

    python3 tools/icons.py
"""

import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DARK = (18, 63, 41)

with tempfile.TemporaryDirectory() as d:
    subprocess.run(["sips", "-s", "format", "png", "-Z", "1024", ROOT / "packaging/icon.svg", "--out", f"{d}/i.png"],
                   check=True, capture_output=True)
    whole = Image.open(f"{d}/i.png").convert("RGBA").resize((1024, 1024), Image.LANCZOS)
# A Mac's icon has room around it.
mac = Image.new("RGBA", (1024, 1024))
mac.alpha_composite(whole.resize((824, 824), Image.LANCZOS), (100, 100))
for f in (ROOT / "app/macos/Runner/Assets.xcassets/AppIcon.appiconset").glob("*.png"):
    mac.resize(Image.open(f).size, Image.LANCZOS).save(f)
whole.save(ROOT / "app/windows/runner/resources/app_icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])


def put(on, size, at):
    i = whole.resize((size, size), Image.LANCZOS)
    on.paste(i, at, i)


# A phone and a browser cut their own shape out of a full square.
for f in [*(ROOT / "app/ios/Runner/Assets.xcassets/AppIcon.appiconset").glob("*.png"),
          *(ROOT / "app/web/icons").glob("Icon-maskable-*.png")]:
    size = Image.open(f).size[0]
    square = Image.new("RGB", (size, size), whole.getpixel((512, 60))[:3])
    put(square, size, (0, 0))
    square.save(f)
for f in [ROOT / "app/web/favicon.png", *(ROOT / "app/web/icons").glob("Icon-[0-9]*.png"),
          *(ROOT / "app/android/app/src/main/res").glob("mipmap-*dpi/ic_launcher.png")]:
    whole.resize(Image.open(f).size, Image.LANCZOS).save(f)
# An Android's moves over its ground: the middle two thirds are always seen.
ground = Image.new("RGBA", (432, 432))
put(ground, 288, (72, 72))
ground.save(ROOT / "app/android/app/src/main/res/drawable/ic_launcher_front.png")

# The dialogs' top band, and the first and last pages.
banner = Image.new("RGB", (493, 58), "white")
put(banner, 46, (438, 6))
banner.save(ROOT / "packaging/windows/banner.bmp")
dialog = Image.new("RGB", (493, 312), "white")
dialog.paste(DARK, (0, 0, 164, 312))
put(dialog, 128, (18, 92))
dialog.save(ROOT / "packaging/windows/dialog.bmp")
