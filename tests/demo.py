"""The demonstration (docs/demo) thinks like the real program, and its pages work.

The program must be built first. VULNAGOTCHI gives another place for it.
"""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
from demo import CHECK, PROGRAM, ask  # noqa: E402
from stage import site as serve  # noqa: E402

SENTENCES = """Appeler l’école demain à 14h
rappelle-moi d'envoyer mon CV à Thales vendredi à 9h30
Demain matin acheter du pain
sortir les poubelles ce soir
dîner chez Sam à 8h ce soir
boire de l'eau dans 20 minutes
sortir le gâteau dans une demi-heure
train dans 1h30
rendez-vous le 12 à 15h
dentiste le 3 mars à 11 heures
Anniversaire de Lina le 1er février
impôts 12/05/2028
réunion 7/1 à 8:15
vacances dans 2 semaines
bilan dans 3 mois
arroser les plantes tous les jours à 18h
réviser en semaine à 20h
piscine chaque mercredi à 14h
loyer chaque mois
poubelles tous les lundis soir
déjeuner à midi
dormir à minuit
acheter 3 tomates
le chat
demain
n’oublie pas de payer 50 euros samedi prochain
Il faut appeler maman aujourd'hui
Appeler le 06 12 34 56 78
finir le rapport avant le 31/12
pense à sortir après-demain vers 7h
film ce mercredi à 21 h 05
Rendre 2 livres lundi, à 10h
31 février manger
cours jeudi après-midi
rappel 25h
""".strip().splitlines()


def same(real, played, what):
    assert real == played, f"{what}\n  program: {json.dumps(real, ensure_ascii=False)}\n  demo:    {json.dumps(played, ensure_ascii=False)}"


def sentences_are_read_like_the_program(open_demo, address):
    page = open_demo()
    for sentence in SENTENCES:
        now = ask(address, "state")["now"]
        real = ask(address, "understand", {"sentence": sentence})
        if ask(address, "state")["now"] != now:
            now, real = now + 1, ask(address, "understand", {"sentence": sentence})
        same(real, page.evaluate("async ([sentence, now]) => (await import('./when.js')).understand(sentence, now)", [sentence, now]), sentence)


def attacks_and_repairs_are_the_same(open_demo, address):
    page = open_demo()
    ids = [check["id"] for check in ask(address, "state")["health"]["checks"]]
    for step in (0, 2, 3, 5, 7):
        ask(address, "pretend", {"list": [{"id": id, "fixed": index % 2 == 0} for index, id in enumerate(ids) if step and index % step == 0]})
        real = ask(address, "state")["health"]
        played = page.evaluate("async (checks) => { const { ATTACKS } = await import('./knowledge.js'); const { think } = await import('./link.js'); return think(checks); }", real["checks"])
        same(real["repairs"], played["repairs"], f"repairs, one check out of {step}")
        same(real["attacks"], played["attacks"], f"attacks, one check out of {step}")


def nothing_of_this_computer_is_kept(open_demo, address):
    page = open_demo()
    fields = page.evaluate("async () => { const { CHECKS, ATTACKS } = await import('./knowledge.js'); return [[...new Set(CHECKS.flatMap(Object.keys))], [...new Set(ATTACKS.flatMap(({ walls }) => walls.flatMap(Object.keys)))]]; }")
    same(list(CHECK), fields[0], "fields of the checks")
    same(["act", "holds", "needs"], fields[1], "fields of the walls")


def the_pages_work_without_the_program(open_demo, address):
    page = open_demo()
    assert "inventé" in page.locator(".demo").inner_text()
    for hash, title in (("#/attaques", "attaque"), ("#/et-si", "si"), ("#/cerveau", "dans ma tête"), ("#/anneau/2", "")):
        page.evaluate("(hash) => { location.hash = hash; }", hash)
        page.wait_for_timeout(500)
        assert title in page.locator("#page").inner_text().lower(), hash
    page.evaluate("location.hash = '#/cerveau'")
    page.locator("#page input").first.fill("Appeler Lina demain à 14h")
    page.get_by_text("Je te le rappelle demain à 14 h").wait_for()
    page.keyboard.press("Enter")
    page.locator(".task", has_text="Appeler Lina").wait_for()


def every_shape_is_painted_on_its_outside(open_demo, address):
    """The back of the fur is never painted: an eyelid sewn the wrong way round would be invisible."""
    page = open_demo()
    wrong = page.evaluate("""async () => {
      const { panda } = await import('./forest/panda.js');
      const { points, normals, index, skin } = panda(0.5).fur;
      const at = (list, place) => [0, 1, 2].map((axis) => list[place * 3 + axis]);
      const bones = {};
      for (let place = 0; place < index.length; place += 3) {
        const [a, b, c] = [0, 1, 2].map((corner) => at(points, index[place + corner]));
        const [u, v] = [b.map((value, axis) => value - a[axis]), c.map((value, axis) => value - a[axis])];
        const side = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        const bone = skin[index[place] * 3];
        bones[bone] = (bones[bone] ?? 0) + Math.sign(at(normals, index[place]).reduce((sum, value, axis) => sum + value * side[axis], 0));
      }
      return Object.entries(bones).filter(([, sum]) => sum <= 0).map(([bone]) => bone);
    }""")
    assert not wrong, f"bones seen from the inside: {wrong}"


TESTS = [every_shape_is_painted_on_its_outside, sentences_are_read_like_the_program, attacks_and_repairs_are_the_same, nothing_of_this_computer_is_kept, the_pages_work_without_the_program]


def main() -> None:
    failed = 0
    with tempfile.TemporaryDirectory() as home, serve() as site, sync_playwright() as playwright:
        panda = subprocess.Popen([PROGRAM, "--sans-panda"], env={**os.environ, "VULNAGOTCHI_HOME": home}, stdout=subprocess.PIPE, text=True)
        address = panda.stdout.readline().strip()
        while not ask(address, "state")["health"]["checks"]:
            pass
        browser = playwright.chromium.launch(channel="chromium", args=["--enable-unsafe-swiftshader"])
        for test in [test for test in TESTS if len(sys.argv) < 2 or test.__name__ in sys.argv[1:]]:
            errors = []
            pages = []

            def open_demo():
                page = browser.new_page(viewport={"width": 1280, "height": 800}, locale="fr-FR")
                pages.append(page)
                page.set_default_timeout(15_000)
                page.on("pageerror", lambda error: errors.append(str(error)))
                page.on("console", lambda message: errors.append(message.text) if message.type == "error" else None)
                page.goto(f"{site}/docs/demo/index.html")
                page.locator("#page h1").first.wait_for()
                return page

            try:
                test(open_demo, address)
                assert not errors, errors
                print(f"ok    {test.__name__}")
            except Exception as error:
                failed += 1
                print(f"FAIL  {test.__name__}: {error}\n      {errors}")
            for page in pages:
                page.close()
        browser.close()
        panda.kill()
        panda.wait()
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
