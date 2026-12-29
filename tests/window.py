"""The big window, in a real browser, talking to the real program. Playwright must be installed.

The memory of the panda is a throwaway one, and no page of Windows is opened.
"""

import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
PROGRAM = Path(os.environ.get("VULNAGOTCHI", ROOT / "target" / "release" / "vulnagotchi.exe"))
TODAY = int(time.time() + time.localtime().tm_gmtoff) // 60 // 1440


class Panda:
    def __init__(self, home):
        self.memory = Path(home) / "cerveau.json"
        self.process = subprocess.Popen([PROGRAM, "--sans-panda"], env={**os.environ, "VULNAGOTCHI_HOME": home}, stdout=subprocess.PIPE, text=True)
        self.address = self.process.stdout.readline().strip()

    def tasks(self):
        return json.loads(self.memory.read_text("utf-8"))["tasks"] if self.memory.exists() else []


def go(page, path, title):
    """Another page of the same window: the key was given once, when it opened."""
    page.evaluate("path => { location.hash = `#/${path}`; }", path)
    page.get_by_role("heading", name=title, level=1).wait_for()


def the_ten_rings_are_explained(page, panda):
    page.locator(".rings li").nth(9).wait_for()
    assert page.locator(".rings li").count() == 10
    page.get_by_role("link", name="Pare-feu").click()
    page.get_by_role("heading", name="Pare-feu", level=1).wait_for()
    page.get_by_text("Pare-feu sur les réseaux publics").click()
    page.get_by_text("n’importe quel appareil du même réseau").first.wait_for()
    page.get_by_role("link", name="Tous les anneaux").click()
    page.locator(".rings").wait_for()


def a_sentence_becomes_a_task_at_its_time(page, panda):
    page.get_by_role("link", name="Cerveau").click()
    page.keyboard.press("Tab")
    page.get_by_label("Qu’est-ce que je dois retenir ?").click()
    page.keyboard.type("appeler l'école demain à 14h30")
    page.get_by_text("Je te le rappelle demain à 14 h 30").wait_for()
    assert [page.get_by_role("spinbutton", name=name).inner_text() for name in ("Heure", "Minute")] == ["14", "30"]
    page.keyboard.press("Enter")
    page.locator(".task", has_text="Appeler l'école").wait_for()
    assert panda.tasks()[0]["due"] == (TODAY + 1) * 1440 + 14 * 60 + 30
    assert page.get_by_label("Qu’est-ce que je dois retenir ?").input_value() == ""


def the_clock_has_the_last_word(page, panda):
    go(page, "cerveau", "Dans ma tête")
    page.get_by_label("Qu’est-ce que je dois retenir ?").fill("payer le loyer demain à 9h")
    page.get_by_text("Je te le rappelle demain à 9 h").wait_for()
    page.get_by_role("spinbutton", name="Heure").focus()
    page.keyboard.type("1847")
    page.get_by_role("button", name="Minute suivante").dispatch_event("pointerdown", {"button": 0})
    page.get_by_role("button", name="Minute suivante").dispatch_event("pointerup", {"bubbles": True})
    page.get_by_role("button", name="Une fois").click()
    # The sentence changes afterwards: what was chosen by hand stays.
    page.get_by_label("Qu’est-ce que je dois retenir ?").press_sequentially(" !")
    page.wait_for_timeout(250)
    page.get_by_role("button", name="Retiens-le").click()
    page.locator(".task", has_text="Payer le loyer").wait_for()
    task = panda.tasks()[0]
    assert (task["due"], task["repeat"]) == ((TODAY + 1) * 1440 + 18 * 60 + 48, "jour"), task


def what_cannot_be_remembered_is_said(page, panda):
    go(page, "cerveau", "Dans ma tête")
    page.get_by_role("button", name="Retiens-le").click()
    page.get_by_text("Dis-moi quoi faire").wait_for()
    assert not panda.tasks()


def a_task_can_be_done_moved_and_forgotten(page, panda):
    go(page, "cerveau", "Dans ma tête")
    field = page.get_by_label("Qu’est-ce que je dois retenir ?")
    for text in ("arroser la plante", "lire <b>un</b> livre"):
        field.fill(text)
        page.keyboard.press("Enter")
        page.locator(".task", has_text=text[1:]).wait_for()
    # What a person writes is only ever text.
    assert page.locator(".task b").count() == 0
    row = page.locator(".group .task", has_text="rroser la plante")
    if not row.get_by_role("button", name="C’est fait").count():
        row.locator(".row").click()
    row.get_by_role("button", name="C’est fait").click()
    page.get_by_text("Déjà faites, 1").click()
    page.get_by_role("button", name="Remettre").click()
    row.locator(".row").click()
    row.get_by_role("button", name="Dans 10 min").click()
    page.get_by_text("dans 10 min", exact=True).first.wait_for()
    row.locator(".row").click()
    row.get_by_role("button", name="Oublier").click()
    page.get_by_role("dialog").get_by_role("button", name="Annuler").click()
    assert len(panda.tasks()) == 2
    row.get_by_role("button", name="Oublier").click()
    page.get_by_role("dialog").get_by_role("button", name="Oublier").click()
    row.wait_for(state="detached")
    assert len(panda.tasks()) == 1


def the_world_follows_the_pages(page, panda):
    page.wait_for_selector("[data-world=on]", timeout=15_000)
    go(page, "cerveau", "Dans ma tête")
    page.get_by_label("Qu’est-ce que je dois retenir ?").fill("dormir demain à 22h")
    page.keyboard.press("Enter")
    page.locator(".task").wait_for()
    seen = lambda: page.evaluate("[world.goal, world.brain?.tasks.length ?? 0]")
    end = time.time() + 15
    while seen() != [1, 1]:
        assert time.time() < end, seen()
        page.wait_for_timeout(100)
    page.get_by_role("link", name="Forêt").click()
    page.wait_for_timeout(200)
    assert seen()[0] == 0


def a_still_picture_stops_working(page, panda):
    """Without a graphics card the processor paints: it must not paint the same picture for ever."""
    page.emulate_media(reduced_motion="reduce")
    page.reload()
    page.wait_for_selector("[data-world=on]", timeout=15_000)
    page.evaluate("window.painted = 0; const step = world.step.bind(world); world.step = (dt) => { painted += 1; step(dt); }; 0")
    def rest():
        end = time.time() + 12
        while page.evaluate("world.left > 0"):
            assert time.time() < end, "it never rests"
            page.wait_for_timeout(100)
    page.wait_for_timeout(3000)
    rest()
    before = page.evaluate("painted")
    page.wait_for_timeout(1500)
    # Three pictures at most for each change, and the computer may change meanwhile.
    assert page.evaluate("world.still") and page.evaluate("painted") - before <= 6
    go(page, "attaque/vol", "Le PC volé")
    page.wait_for_timeout(300)
    rest()
    assert page.evaluate("painted") > before
    assert page.evaluate("world.forest.siege.show") == 1
    go(page, "cerveau", "Dans ma tête")
    page.wait_for_timeout(300)
    rest()
    assert page.evaluate("world.where") == 1


def the_head_is_asked_again(page, panda):
    """The program can stop just before the head is loaded: no error, and it comes the next time."""
    page.route("**/brain/scene.js", lambda route: route.abort())
    page.reload()
    page.wait_for_selector("[data-world=on]", timeout=15_000)
    go(page, "cerveau", "Dans ma tête")
    page.wait_for_timeout(3000)
    assert page.evaluate("[world.goal, world.brain]") == [0, None]
    page.unroute("**/brain/scene.js")
    go(page, "", re.compile(r"inquiète|peur|bien ici"))
    go(page, "cerveau", "Dans ma tête")
    end = time.time() + 12
    while page.evaluate("world.goal") != 1:
        assert time.time() < end, "the head never comes"
        page.wait_for_timeout(100)


def truth(page):
    """What the program itself says, whatever the page shows."""
    return json.loads(page.evaluate("fetch('/api/state', { headers: { 'X-Panda': sessionStorage.getItem('cle') } }).then((answer) => answer.text())"))


def pretend_pc(page, wrong):
    """The page receives the state of an imaginary computer, where only these checks are wrong."""
    page.locator(".rings").wait_for()
    state = truth(page)
    for check in state["health"]["checks"]:
        check["state"] = wrong.get(check["id"], "bon")
    state["health"]["repairs"] = [{"id": name, "helps": 1, "stops": 0} for name in wrong]
    page.route("**/api/stream", lambda route: route.fulfill(status=200, content_type="text/event-stream", body=f"data: {json.dumps(state)}\n\n"))
    page.reload()


def the_panda_reminds_what_to_repair(page, panda):
    pretend_pc(page, {"usb": "conseil", "disque": "faible", "feu-public": "danger"})
    says = page.locator(".says")
    # The danger first, then the rest. An advice is not a worry.
    says.get_by_text("Dehors, la porte de ton PC est grande ouverte").wait_for()
    says.get_by_text("1 sur 2").wait_for()
    says.get_by_role("button", name="Et ensuite ?").click()
    says.get_by_text("Si on me vole, on peut lire tout mon carnet").wait_for()
    says.get_by_role("link", name="Explique-moi").click()
    page.get_by_role("heading", name="Disque chiffré", level=1).wait_for()
    opened = page.locator(".checks details[open]")
    assert opened.count() == 1
    for title in ("À quoi ça sert", "Ce qu’un pirate ferait", "Comment réparer", "Ce qui change pour toi", "Ce que ça arrête"):
        opened.get_by_role("heading", name=title).wait_for()
    assert opened.locator(".steps li").count() == 4


def it_stops_speaking_of_what_is_not_wanted(page, panda):
    page.locator(".rings").wait_for()
    assert truth(page)["health"]["quiet"] == []
    page.evaluate("fetch('/api/hush', { method: 'POST', headers: { 'X-Panda': sessionStorage.getItem('cle') }, body: JSON.stringify({ id: 'usb', quiet: true }) })")
    page.wait_for_timeout(300)
    assert truth(page)["health"]["quiet"] == ["usb"]
    assert json.loads((panda.memory.parent / "vie.json").read_text("utf-8"))["quiet"] == ["usb"]


def every_attack_is_told_step_by_step(page, panda):
    go(page, "attaques", re.compile("jusqu’à moi"))
    attacks = page.locator(".column > .rows > li")
    assert attacks.count() == 12
    page.get_by_role("link", name="Le PC volé").click()
    page.get_by_role("heading", name="Le PC volé", level=1).wait_for()
    assert page.locator(".road > li").count() == 2
    page.get_by_role("link", name="Toutes les attaques").click()
    attacks.first.wait_for()


def imagining_changes_nothing_for_real(page, panda):
    page.locator(".rings").wait_for()
    before = truth(page)["health"]
    diary = (panda.memory.parent / "vie.json").read_text("utf-8")
    go(page, "et-si", "Et si ?")
    page.get_by_role("button", name="Sans pare-feu").click()
    page.get_by_text("Aïe").or_(page.get_by_text("Ça pique un peu")).first.wait_for()
    during = truth(page)["health"]
    assert {one["id"] for one in during["pretend"]} >= {"feu-public"} and during["real"] == before["real"]
    assert next(check for check in during["checks"] if check["id"] == "feu-public")["seen"] == "Imaginé éteint"
    # Everywhere, the page says that it is only imagined.
    go(page, "anneau/1", "Pare-feu")
    page.get_by_text("Tu imagines").wait_for()
    go(page, "et-si", "Et si ?")
    page.locator(".result").get_by_role("button", name="Revenir à la réalité").click()
    page.get_by_text("C’est pour de faux, promis").wait_for()
    assert truth(page)["health"]["checks"] == before["checks"]
    # One by one, and alone again once the window is closed.
    page.locator(".switches summary").first.click()
    page.get_by_role("switch", name="Pare-feu sur les réseaux publics").click()
    page.locator(".result button").wait_for()
    assert [one["id"] for one in truth(page)["health"]["pretend"]] == ["feu-public"]
    key = page.evaluate("sessionStorage.getItem('cle')")
    page.goto("about:blank")
    end = time.time() + 20
    while True:
        answer = page.request.get(panda.address.split("#")[0].rstrip("/") + "/api/state", headers={"X-Panda": key}).json()
        if not answer["health"]["pretend"]:
            break
        assert time.time() < end, "it still imagines"
        time.sleep(0.5)
    assert (panda.memory.parent / "vie.json").read_text("utf-8") == diary


def a_danger_frightens_the_panda(page, panda):
    page.locator(".rings").wait_for()
    state = truth(page)
    for check in state["health"]["checks"]:
        check["state"], check["seen"] = ("danger", "Éteint") if check["id"] == "feu-public" else ("bon", check["seen"])
    page.route("**/api/stream", lambda route: route.fulfill(status=200, content_type="text/event-stream", body=f"data: {json.dumps(state)}\n\n"))
    page.reload()
    page.get_by_role("heading", name="Un danger me fait peur").wait_for()
    page.get_by_text("Pare-feu sur les réseaux publics : éteint").wait_for()


def no_page_scrolls_sideways(page, panda):
    for width in (360, 900, 1280, 600):
        page.set_viewport_size({"width": width, "height": 740})
        for path, title in (("", re.compile("inquiète|peur|bien ici")), ("anneau/5", "Versions encore suivies"), ("attaques", re.compile("jusqu’à moi")), ("attaque/facture", "La fausse facture"), ("et-si", "Et si ?"), ("cerveau", "Dans ma tête"), ("cerveau/souvenirs", "Mes souvenirs")):
            go(page, path, title)
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), (width, path)


def the_window_says_when_the_panda_is_gone(page, panda):
    page.locator(".rings").wait_for()
    panda.process.kill()
    page.get_by_role("heading", name="Il est parti").wait_for(timeout=15_000)
    # The next panda must open a new window, and not bring this one back.
    assert page.title() != "Vulnagotchi"


TESTS = [the_ten_rings_are_explained, a_sentence_becomes_a_task_at_its_time, the_clock_has_the_last_word, what_cannot_be_remembered_is_said, a_task_can_be_done_moved_and_forgotten, the_world_follows_the_pages, a_still_picture_stops_working, the_head_is_asked_again, the_panda_reminds_what_to_repair, it_stops_speaking_of_what_is_not_wanted, every_attack_is_told_step_by_step, imagining_changes_nothing_for_real, a_danger_frightens_the_panda, no_page_scrolls_sideways, the_window_says_when_the_panda_is_gone]


def main():
    failed = 0
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium", args=["--use-angle=d3d11", "--ignore-gpu-blocklist"])
        for test in [test for test in TESTS if not sys.argv[1:] or test.__name__ in sys.argv[1:]]:
            with tempfile.TemporaryDirectory(prefix="vulnagotchi-fenetre-") as home:
                panda = Panda(home)
                page = browser.new_page(viewport={"width": 1280, "height": 800})
                page.set_default_timeout(8000)
                errors = []
                page.on("pageerror", lambda error: errors.append(str(error)))
                try:
                    page.goto(panda.address)
                    test(page, panda)
                    assert not errors, errors
                    print(f"ok   {test.__name__}")
                except Exception as error:
                    failed += 1
                    print(f"FAIL {test.__name__}\n     {str(error)[:900]}\n     {errors}")
                finally:
                    page.close()
                    panda.process.kill()
                    panda.process.wait()
        browser.close()
    sys.exit(failed > 0)


if __name__ == "__main__":
    main()
