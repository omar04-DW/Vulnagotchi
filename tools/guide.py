"""Prints docs/guide/guide.html to docs/guide-utilisation.pdf.
The pictures come from tools/pictures.py. The same pages also become the book of docs/index.html, and the short film shown in the README."""

import io
import json
import math
import sys
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from stage import site as serve  # noqa: E402

OUT = ROOT / "docs" / "guide-utilisation.pdf"
BOOK = ROOT / "docs" / "book"
FILM = ROOT / "docs" / "images" / "livre.webp"

# A block that leaves its page would be cut without a word.
OVERFLOW = """() => [...document.querySelectorAll('.sheet:not(.cover)')].flatMap((sheet, index) => {
  const box = sheet.getBoundingClientRect();
  const low = Math.max(...[...sheet.children].map((node) => node.getBoundingClientRect().bottom)) - box.top;
  const wide = [...sheet.querySelectorAll('p, h1, h2, h3, li, dd, code')].some((node) => node.scrollWidth > node.clientWidth + 1 && getComputedStyle(node).display !== 'inline');
  const limit = box.height - 64;
  return low > limit || wide ? [`page ${index + 2}: ${Math.round(low - limit)} px too long${wide ? ', text too wide' : ''}`] : [];
})"""


# What a picture loses: the words, for screen readers, and the links.
CONTENT = """() => {
  const sheets = [...document.querySelectorAll('.sheet')];
  return sheets.map((sheet) => {
    const page = sheet.getBoundingClientRect();
    const percent = (value, whole) => Math.round(value / whole * 10000) / 100;
    return {
      text: sheet.innerText.replace(/\\s+/g, ' ').trim(),
      links: [...sheet.querySelectorAll('a')].map((link) => {
        const box = link.getBoundingClientRect();
        const inside = link.getAttribute('href').startsWith('#');
        return {
          to: inside ? sheets.indexOf(document.querySelector(link.hash)) + 1 : link.href,
          label: link.firstChild.textContent,
          box: [percent(box.left - page.left, page.width), percent(box.top - page.top, page.height), percent(box.width, page.width), percent(box.height, page.height)],
        };
      }),
    };
  });
}"""


def lighter(route) -> None:
    """A PDF keeps a JPEG as it is, but unfolds a WebP: the same guide would weigh six times more."""
    picture = Image.open(ROOT / "docs" / "images" / route.request.url.rsplit("/", 1)[1])
    if picture.mode != "RGB":
        return route.continue_()
    out = io.BytesIO()
    picture.save(out, "JPEG", quality=88)
    route.fulfill(body=out.getvalue(), content_type="image/jpeg")


def save_pages(page) -> None:
    (BOOK / "pages").mkdir(parents=True, exist_ok=True)
    for index in range(page.locator(".sheet").count()):
        picture = Image.open(io.BytesIO(page.locator(".sheet").nth(index).screenshot())).convert("RGB")
        picture.save(BOOK / "pages" / f"{index + 1:02}.webp", quality=88, method=6)
    content = json.dumps(page.evaluate(CONTENT), ensure_ascii=False, indent=2)
    (BOOK / "pages.js").write_text(f"// Written by tools/guide.py, from docs/guide/guide.html.\nexport const PAGES = {content};\n", encoding="utf-8", newline="\n")


def film(browser, site) -> None:
    """The book opens and a few pages turn. A still moment is one picture that lasts."""
    page = browser.new_page(viewport={"width": 960, "height": 620})
    page.goto(f"{site}/docs/index.html")
    page.wait_for_selector("html[data-ready]")
    page.evaluate("document.querySelectorAll('header, footer').forEach((bar) => { bar.style.visibility = 'hidden'; })")
    pictures, times = [], []

    def shot(start, end, turn, time):
        page.evaluate("async ([start, end, turn]) => (await import('/docs/book/book.js')).pose(start, end, turn)", [start, end, turn])
        pictures.append(Image.open(io.BytesIO(page.screenshot(clip={"x": 60, "y": 40, "width": 840, "height": 540}))).convert("RGB"))
        times.append(time)

    stops = [1, 2, 6, 8, 12]
    for start, end in zip(stops, stops[1:]):
        shot(start, end, 0, 1500)
        for index in range(1, 18):
            shot(start, end, (1 - math.cos(math.pi * index / 18)) / 2, 55)
    shot(stops[-1], stops[-1], 0, 1500)
    pictures[0].save(FILM, save_all=True, append_images=pictures[1:], duration=times, loop=0, quality=72, method=4)
    page.close()


def main() -> None:
    with serve() as site, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium", args=["--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 794, "height": 1123}, device_scale_factor=2, reduced_motion="reduce", locale="fr-FR")
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.route("**/docs/images/*.webp", lighter)
        page.goto(f"{site}/docs/guide/guide.html")
        page.wait_for_function("[...document.images].every((image) => image.complete && image.naturalWidth)")
        problems = errors + page.evaluate(OVERFLOW)
        page.pdf(path=OUT, prefer_css_page_size=True, print_background=True, tagged=True, outline=True)
        save_pages(page)
        sheets = page.locator(".sheet").count()
        film(browser, site)
        browser.close()
    print(f"{OUT.relative_to(ROOT)}: {sheets} pages, {OUT.stat().st_size // 1024} KB")
    if problems:
        sys.exit("\n".join(problems))


if __name__ == "__main__":
    main()
