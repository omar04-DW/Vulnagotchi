"""Takes the pictures of the README and of the guide, and draws the short film.

    python tools/pictures.py [interface] [scenes] [desktop] [film]

The pages come from the demonstration, where everything is invented. `desktop` needs the pictures
that the real panda takes of itself: start the program with VULNAGOTCHI_TRIAL=<folder>, then give
this folder in VULNAGOTCHI_PHOTOS.
"""

import io
import os
import sys
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright
from stage import ROOT, site, stage

OUT = ROOT / "docs" / "images"


def save(picture, name: str, quality: int = 86) -> None:
    picture = Image.open(io.BytesIO(picture)).convert("RGB") if isinstance(picture, bytes) else picture
    picture.save(OUT / f"{name}.webp", quality=quality, method=6)


def interface() -> None:
    with site() as address, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium")
        page = browser.new_page(viewport={"width": 1360, "height": 860}, locale="fr-FR")
        page.goto(f"{address}/docs/demo/index.html")
        page.evaluate("document.querySelector('.demo').remove()")
        page.wait_for_selector("[data-world=on]")
        page.wait_for_timeout(3000)
        save(page.screenshot(), "foret")

        def shot(name, path, wait=2600, do=None):
            page.evaluate("path => { location.hash = path; }", f"#/{path}")
            page.wait_for_timeout(300)
            if do:
                do()
            if name != "reparer":
                page.evaluate("scrollTo(0, 0)")
            page.wait_for_timeout(wait)
            save(page.screenshot(), name)

        shot("reparer", "anneau/6/disque")
        shot("attaques", "attaques")
        shot("attaque", "attaque/video", 3400)
        shot("et-si", "et-si", 3400, lambda: page.get_by_role("button", name="Sans antivirus").click())
        page.get_by_role("button", name="Sans antivirus").click()

        def write():
            page.get_by_label("Qu’est-ce que je dois retenir ?").fill("appeler l’école demain à 14h30")
            page.get_by_text("Je te le rappelle demain à 14 h 30").wait_for()

        shot("cerveau", "cerveau", 3600, write)
        browser.close()


MOODS = {"happy": "content", "calm": "calme", "sick": "malade", "scared": "peur", "asleep": "dort"}


def scenes() -> None:
    """The moods, the baby beside the adult, the cover of the guide and an empty wood."""
    with stage(520, 480, 2) as page:
        for mood, name in MOODS.items():
            rings = [1] * 10 if mood in ("happy", "asleep") else [1, 1, 1, 0.35, 1, 1, 0.35, 1, 1, 1] if mood == "calm" else [1, 0.05, 1, 0.3, 0.05, 1, 0.3, 1, 0.05, 1]
            page.evaluate("([mood, rings]) => { forest.away = 1.02; forest.mood = mood; forest.rings = rings; forest.settle(); forest.run(3); forest.time = Math.floor(forest.time / 12.9) * 12.9 + 1.8; forest.frame(0.03); }", [mood, rings])
            save(portrait(page), f"humeur-{name}")
        page.evaluate("forest.mood = 'happy'; forest.rings = Array(10).fill(1); forest.settle()")
        for growth, name in ((0, "bebe"), (0.5, "jeune"), (1, "adulte")):
            page.evaluate("(growth) => { forest.away = 1.05; forest.growth = growth; forest.age = growth; forest.run(2); forest.time = Math.floor(forest.time / 12.9) * 12.9 + 1.8; forest.frame(0.03); }", growth)
            save(portrait(page), f"age-{name}")
    with stage(794, 1123, 2) as page:
        page.evaluate("forest.away = 1.55; forest.lift = 1.15; forest.run(4); forest.time = Math.floor(forest.time / 12.9) * 12.9 + 1.8; forest.frame(0.03)")
        save(page.screenshot(), "couverture")
    with stage(1000, 560) as page:
        page.evaluate("const draw = forest.renderer.draw.bind(forest.renderer); forest.renderer.draw = (meshes, view) => draw(meshes.slice(1), view); forest.run(1)")
        save(page.screenshot(), "bois")


def portrait(page) -> Image.Image:
    """Only the panda, and a little of the wood around it."""
    return Image.open(io.BytesIO(page.screenshot())).convert("RGB").crop((180, 170, 780, 640))


def raw(path: Path) -> Image.Image:
    """The panda writes its pictures as they are given to Windows: the colours are already dimmed by the transparency."""
    size = tuple(int(part) for part in path.stem.split("-")[-1].split("x"))
    dim = Image.frombuffer("RGBa", size, path.read_bytes(), "raw", "BGRa", 0, 1).convert("RGBA")
    return dim.crop(dim.getchannel("A").point(lambda value: 255 if value > 8 else 0).getbbox())


def desktop() -> None:
    folder = Path(os.environ["VULNAGOTCHI_PHOTOS"])

    def photo(number, kind, name):
        picture = raw(next(folder.glob(f"{number:03}-{kind}-*.raw")))
        picture.save(OUT / f"{name}.webp", quality=92, method=6)
        return picture

    photo(6, "panda", "panda-assis")
    photo(23, "panda", "panda-mange")
    photo(26, "panda", "panda-marche")
    pet = photo(49, "panda", "panda-salue")
    photo(41, "bulle", "bulle-menu")
    photo(55, "bulle", "bulle-reglages")
    talk = photo(47, "bulle", "bulle-heure")
    with site() as address, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium")
        page = browser.new_page(viewport={"width": 1000, "height": 560})
        page.goto(f"{address}/tools/desktop.html")
        # It sits on the top edge of the window, and its bubble ends just above its head.
        left, bottom = 300, 402
        for name, picture, kind, x, y in (("panda-salue", pet, "pet", left, bottom - pet.height), ("bulle-heure", talk, "talk", left + pet.width // 2 - talk.width // 2 - 8, bottom - pet.height - talk.height + 6)):
            page.evaluate("([name, kind, x, y]) => new Promise((done) => { const image = new Image(); image.className = kind; image.src = `../docs/images/${name}.webp`; Object.assign(image.style, { left: `${x}px`, top: `${y}px` }); image.onload = done; document.body.append(image); })", [name, kind, x, y])
        save(page.screenshot(), "bureau", 90)
        browser.close()


def film() -> None:
    """Drawn picture by picture, so that it is smooth whatever the speed of the computer: it is
    stroked, an attack breaks on its walls of light, then it grows up."""
    rate, pictures = 16, []
    with stage(800, 450) as page:
        page.evaluate("forest.run(4); forest.time = 25.8")
        for index in range(int(rate * 10.5)):
            page.evaluate("""([time, step]) => {
              forest.pointer = time < 3 ? [Math.sin(time * 2.4) * 0.5, 0.25] : [0, 0];
              if (time > 0.8 && time < 2.4) forest.pet(step * 1.6);
              forest.attack = time > 3 && time < 7.4 ? { id: 'film', walls: [false, true, true], focus: null } : null;
              forest.wide = 8.6;
              forest.growth = time > 7.6 ? 1 : 0;
              for (let part = 0; part < 2; part++) { forest.time += step / 2; forest.frame(step / 2); }
            }""", [index / rate, 1 / rate])
            pictures.append(Image.open(io.BytesIO(page.screenshot())).convert("RGB"))
    # The end melts into the beginning, so that the loop has no jump.
    for index in range(10):
        pictures[-10 + index] = Image.blend(pictures[-10 + index], pictures[0], (index + 1) / 11)
    pictures[0].save(OUT / "film.webp", save_all=True, append_images=pictures[1:], duration=round(1000 / rate), loop=0, quality=62, method=4)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for task in (interface, scenes, desktop, film):
        if len(sys.argv) < 2 or task.__name__ in sys.argv[1:]:
            task()
