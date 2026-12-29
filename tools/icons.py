"""Draws the three faces of the icon near the clock, from ui/icon.svg. Playwright and Pillow must be installed.

Each .ico file holds every size that Windows asks for, drawn at that size and not shrunk.
"""

import io
import struct
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
DOT = '<circle cx="25.500" cy="25.500" r="6.500" fill="{}" stroke="#16110d" stroke-width="1.500"/></svg>'
FACES = {"bien": None, "inquiet": "#f0a042", "peur": "#ff5a3c"}


def main():
    picture = (ROOT / "ui" / "icon.svg").read_text("utf-8")
    (ROOT / "icons").mkdir(exist_ok=True)
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium")
        page = browser.new_page()
        for name, color in FACES.items():
            drawn = picture if color is None else picture.replace("</svg>", DOT.format(color))
            pictures = []
            for size in SIZES:
                page.set_viewport_size({"width": size, "height": size})
                page.set_content(f"<style>body{{margin:0}}svg{{display:block;width:{size}px;height:{size}px}}</style>{drawn}")
                out = io.BytesIO()
                Image.open(io.BytesIO(page.screenshot(omit_background=True))).save(out, "PNG", optimize=True)
                pictures.append(out.getvalue())
            place = 6 + 16 * len(SIZES)
            head = struct.pack("<3H", 0, 1, len(SIZES))
            for size, data in zip(SIZES, pictures):
                head += struct.pack("<4B2H2I", size % 256, size % 256, 0, 0, 1, 32, len(data), place)
                place += len(data)
            (ROOT / "icons" / f"{name}.ico").write_bytes(head + b"".join(pictures))
        browser.close()


if __name__ == "__main__":
    main()
