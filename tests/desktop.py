"""Talks to the real panda on the desktop: right click, a sentence, one real minute, the reminder.

The clicks are sent to its own windows: the mouse and the keyboard of the person are not used.
"""

import ctypes
import json
import os
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROGRAM = ROOT / "target" / "release" / "vulnagotchi.exe"
user32 = ctypes.WinDLL("user32")
user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
WINDOW = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)


def windows(pid):
    """The visible windows of the panda, with their sizes."""
    found = {}

    def add(window, _):
        owner, box = wintypes.DWORD(), wintypes.RECT()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(window):
            user32.GetWindowRect(window, ctypes.byref(box))
            found[window] = (box.right - box.left, box.bottom - box.top)
        return True

    user32.EnumWindows(WINDOW(add), 0)
    return found


def until(ask, seconds, what):
    end = time.time() + seconds
    while time.time() < end:
        if answer := ask():
            return answer
        time.sleep(0.05)
    sys.exit(f"FAIL {what}")


def main():
    with tempfile.TemporaryDirectory(prefix="vulnagotchi-bureau-") as home:
        memory = Path(home) / "cerveau.json"
        panda = subprocess.Popen([PROGRAM], env={**os.environ, "VULNAGOTCHI_HOME": home})
        try:
            zoom = user32.GetDpiForSystem() / 96
            wide = round(292 * zoom) + 2 * round(18 * zoom)
            body = until(lambda: next(iter(windows(panda.pid)), None), 10, "the panda does not come")
            print("ok   it comes to the desktop")
            bubble = lambda: next((window for window, size in windows(panda.pid).items() if size[0] == wide), None)

            def click(window, x, y):
                place = int(y * zoom) << 16 | int(x * zoom)
                for message in (0x200, 0x201, 0x202):
                    user32.PostMessageW(window, message, 0, place)

            user32.PostMessageW(body, 0x205, 0, 0)
            talk = until(bubble, 5, "no menu after a right click")
            time.sleep(0.3)
            click(talk, 60, 82)
            time.sleep(0.5)
            for letter in "boire de l’eau dans 1 minute\r":
                user32.PostMessageW(talk, 0x102, ord(letter), 0)
            read = lambda: json.loads(memory.read_text("utf-8"))["tasks"] if memory.exists() else []
            task = until(read, 5, "the task is not remembered")[0]
            assert task["text"] == "Boire de l’eau" and task["due"] and task["done"] is None, task
            print("ok   it remembers what was typed")

            until(lambda: not bubble(), 8, "it never stops talking")
            until(bubble, 66, "it does not come back after one minute")
            print("ok   it reminds at the right minute")
            time.sleep(0.5)
            click(talk, 60, 103)
            until(lambda: read()[0]["done"], 5, "the task is not marked as done")
            print("ok   one click marks it as done")

            until(lambda: not bubble(), 8, "it never stops talking")
            user32.PostMessageW(body, 0x205, 0, 0)
            until(bubble, 5, "no second menu")
            time.sleep(0.3)
            click(talk, 62, 122)
            assert panda.wait(5) == 0
            print("ok   it leaves when asked")
        finally:
            if panda.poll() is None:
                panda.kill()


if __name__ == "__main__":
    main()
