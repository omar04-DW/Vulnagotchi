"""Builds docs/demo: the real interface, with an invented computer behind it.

The words of the panda come from the program itself, which must be built first. Nothing that it
saw on this computer is kept: only the fields listed below.
"""

import json
import os
import shutil
import subprocess
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "demo"
PROGRAM = Path(os.environ.get("VULNAGOTCHI", ROOT / "target" / "release" / "vulnagotchi.exe"))
CHECK = ("id", "ring", "title", "why", "say", "pirate", "steps", "change", "minutes", "restart")
BANNER = '  <p class="demo">Démonstration : cet ordinateur est inventé. <a href="https://github.com/omar04-DW/Vulnagotchi">Le vrai programme</a></p>\n</body>'


def once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, old
    return text.replace(old, new)


def ask(address: str, path: str, body=None):
    site, key = address.split("/#cle=")
    request = urllib.request.Request(f"{site}/api/{path}", None if body is None else json.dumps(body).encode(), {"X-Panda": key.rstrip("/")})
    return json.load(urllib.request.urlopen(request, timeout=10))


def knowledge() -> str:
    with tempfile.TemporaryDirectory(prefix="vulnagotchi-demo-") as home:
        panda = subprocess.Popen([PROGRAM, "--sans-panda"], env={**os.environ, "VULNAGOTCHI_HOME": home}, stdout=subprocess.PIPE, text=True)
        try:
            address = panda.stdout.readline().strip()
            health = {"checks": []}
            while not health["checks"]:
                health = ask(address, "state")["health"]
        finally:
            panda.kill()
            panda.wait()
    checks = [{name: check[name] for name in CHECK} for check in health["checks"]]
    attacks = [{**{name: attack[name] for name in ("id", "title", "start", "goal")}, "walls": [{name: wall[name] for name in ("act", "holds", "needs")} for wall in attack["walls"]]} for attack in health["attacks"]]
    lines = "\n".join(f"export const {name} = {json.dumps(value, ensure_ascii=False, indent=1)};" for name, value in (("RINGS", health["rings"]), ("CHECKS", checks), ("ATTACKS", attacks)))
    return f"// Written by tools/demo.py, from src/advice.rs, src/attacks.rs and src/checks.rs.\n{lines}\n"


def main() -> None:
    shutil.rmtree(OUT, ignore_errors=True)
    shutil.copytree(ROOT / "ui", OUT)
    for path in (ROOT / "tools" / "demo").iterdir():
        shutil.copy(path, OUT / path.name)
    (OUT / "knowledge.js").write_text(knowledge(), encoding="utf-8", newline="\n")
    page = (OUT / "index.html").read_text(encoding="utf-8")
    page = once(page, "</body>", BANNER)
    page = once(page, "</head>", """  <link rel="stylesheet" href="demo.css">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'">
  <meta name="description" content="Essaie Vulnagotchi dans ton navigateur, avec un ordinateur inventé.">
</head>""")
    (OUT / "index.html").write_text(page, encoding="utf-8", newline="\n")
    print(f"docs/demo: {sum(1 for path in OUT.rglob('*') if path.is_file())} files")


if __name__ == "__main__":
    main()
