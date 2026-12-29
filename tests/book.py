"""The guide as a book (docs/index.html), in Chromium: buttons, keys, hand, links and phone."""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
from stage import site as serve  # noqa: E402

# Is something drawn on the canvas of the leaf?
DRAWN = """() => {
  const canvas = document.querySelector('.book canvas');
  const copy = Object.assign(document.createElement('canvas'), { width: 60, height: 40 });
  copy.getContext('2d').drawImage(canvas, 0, 0, 60, 40);
  return copy.getContext('2d').getImageData(0, 0, 60, 40).data.some((value) => value);
}"""


def shows(page, text):
    page.wait_for_function("(text) => document.getElementById('where').textContent === text && !document.querySelector('.turning')", arg=text, timeout=15_000)


def buttons_and_keys_turn_the_pages(open_book):
    page = open_book()
    shows(page, "Page 1 sur 12")
    assert page.get_by_label("Page précédente").is_disabled()
    page.get_by_label("Page suivante").click()
    shows(page, "Pages 2 et 3 sur 12")
    page.keyboard.press("ArrowRight")
    shows(page, "Pages 4 et 5 sur 12")
    page.keyboard.press("ArrowLeft")
    shows(page, "Pages 2 et 3 sur 12")
    page.keyboard.press("End")
    shows(page, "Page 12 sur 12")
    assert page.get_by_label("Page suivante").is_disabled()


def a_hand_can_pull_let_go_and_click(open_book):
    page = open_book("#page-4")
    shows(page, "Pages 4 et 5 sur 12")
    page.mouse.move(1000, 400)
    page.mouse.down()
    page.mouse.move(900, 400, steps=4)
    assert page.locator(".turning").count() == 1
    page.wait_for_timeout(100)
    page.mouse.move(901, 400)
    page.mouse.up()
    shows(page, "Pages 4 et 5 sur 12")
    page.mouse.move(1000, 400)
    page.mouse.down()
    page.mouse.move(420, 400, steps=8)
    page.mouse.up()
    shows(page, "Pages 6 et 7 sur 12")
    page.mouse.click(400, 400)
    shows(page, "Pages 4 et 5 sur 12")


def the_leaf_is_really_drawn(open_book):
    page = open_book()
    assert page.evaluate(f"async () => {{ const {{ pose }} = await import('/docs/book/book.js'); await pose(4, 6, 0.4); return ({DRAWN})(); }}")


def the_contents_lead_to_their_page(open_book):
    page = open_book("#page-2")
    page.get_by_role("link", name="Lui confier tes tâches").click()
    shows(page, "Pages 8 et 9 sur 12")
    page.evaluate("location.hash = '#page-12'")
    shows(page, "Page 12 sur 12")
    assert page.locator(".left a").get_attribute("href") == "https://github.com/omar04-DW/Vulnagotchi"


def a_phone_shows_one_page(open_book):
    page = open_book(viewport={"width": 390, "height": 780})
    shows(page, "Page 1 sur 12")
    box = page.locator(".right img").bounding_box()
    assert box["x"] >= 0 and abs(box["x"] * 2 + box["width"] - 390) <= 2, box
    page.get_by_label("Page suivante").click()
    shows(page, "Page 2 sur 12")
    page.mouse.click(60, 400)
    shows(page, "Page 1 sur 12")
    wide = page.evaluate("document.documentElement.scrollWidth")
    assert wide <= 390, f"the page is {wide} px wide"
    page.get_by_role("button", name="Agrandir").click()
    large = page.locator(".right img").bounding_box()
    assert large["x"] >= 0 and large["width"] > 700, large


def calm_readers_get_no_animation(open_book):
    page = open_book(reduced_motion="reduce")
    page.keyboard.press("ArrowRight")
    shows(page, "Pages 2 et 3 sur 12")
    page.get_by_role("button", name="Agrandir").click()
    assert page.locator(".left img").bounding_box()["width"] > 700
    assert page.locator("#stage").evaluate("(node) => node.scrollHeight > node.clientHeight")


TESTS = [value for value in list(globals().values()) if callable(value) and getattr(value, "__code__", None) and value.__code__.co_varnames[:1] == ("open_book",)]


def main() -> None:
    failed = 0
    with serve() as site, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium", args=["--enable-unsafe-swiftshader"])
        for test in TESTS:
            errors = []
            contexts = []

            def open_book(hash="", viewport=None, **options):
                contexts.append(browser.new_context(viewport=viewport or {"width": 1280, "height": 800}, **options))
                page = contexts[-1].new_page()
                page.set_default_timeout(15_000)
                page.on("pageerror", lambda error: errors.append(str(error)))
                page.on("console", lambda message: errors.append(message.text) if message.type == "error" else None)
                page.goto(f"{site}/docs/index.html{hash}")
                page.wait_for_selector("html[data-ready]")
                return page

            try:
                test(open_book)
                assert not errors, errors
                print(f"ok    {test.__name__}")
            except Exception as error:  # noqa: BLE001
                failed += 1
                print(f"FAIL  {test.__name__}: {type(error).__name__} {error}\n      {errors}")
            for context in contexts:
                context.close()
        browser.close()
    print(f"book: {len(TESTS) - failed} passed, {failed} failed")
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
