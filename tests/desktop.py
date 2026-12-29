"""Talks to the real panda on the desktop: a double click, a sentence, an exact time, the reminder.

The clicks and the keys are sent to its own windows. While it listens it has the keyboard, as it
would for a person: do not type during the first seconds.
"""

import calendar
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
PROGRAM = Path(os.environ.get("VULNAGOTCHI", ROOT / "target" / "release" / "vulnagotchi.exe"))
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


class Focus(ctypes.Structure):
    _fields_ = [("size", wintypes.DWORD), ("flags", wintypes.DWORD), *((name, wintypes.HWND) for name in ("active", "focus", "capture", "menu", "move", "caret")), ("area", wintypes.RECT)]


def keyboard():
    """The window that receives what is typed on the real keyboard."""
    info = Focus(size=ctypes.sizeof(Focus))
    user32.GetGUIThreadInfo(0, ctypes.byref(info))
    return info.focus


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
        # It keeps its worries for itself, so that the only bubble is the one of the task.
        now = calendar.timegm(time.localtime()) // 60
        (Path(home) / "vie.json").write_text(json.dumps({"born": now, "days": [], "diary": [], "quiet": [], "rest": now + 60}), "utf-8")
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

            def press(window, *keys):
                for key in keys:
                    user32.PostMessageW(window, 0x100, key, 1)
                    user32.PostMessageW(window, 0x101, key, 0xC0000001)

            before = user32.GetForegroundWindow()
            user32.PostMessageW(body, 0x203, 0, 0)
            talk = until(bubble, 5, "no bubble after a double click")
            until(lambda: keyboard() == talk, 2, "Windows does not give it the keyboard")
            print("ok   what is typed goes to the bubble")

            # The sentence, then Tab and the exact time on the numeric keys.
            press(talk, *(ord(letter) for letter in "BOIRE DE LEAU"), 0x09)
            due = int(time.time() // 60) + (1 if time.time() % 60 < 50 else 2)
            clock = time.localtime(due * 60)
            press(talk, *(0x60 + int(digit) for digit in f"{clock.tm_hour:02}{clock.tm_min:02}"), 0x0D)
            read = lambda: json.loads(memory.read_text("utf-8"))["tasks"] if memory.exists() else []
            task = until(read, 5, "the task is not remembered")[0]
            local = calendar.timegm(clock) // 60
            assert task["text"].lower() == "boire de leau" and task["due"] == local and task["done"] is None, (task, local)
            print("ok   it remembers what was typed, at the time of the clock")
            until(lambda: user32.GetForegroundWindow() == before, 3, "the keyboard is not given back")
            print("ok   it gives the keyboard back")

            until(lambda: not bubble(), 8, "it never stops talking")
            until(bubble, 125, "it does not come back")
            late = time.time() - due * 60
            assert -0.1 < late < 1, late
            print(f"ok   it reminds {late:.2f} s after the exact time")
            time.sleep(0.5)
            click(talk, 60, 103)
            until(lambda: read()[0]["done"], 5, "the task is not marked as done")
            print("ok   one click marks it as done")

            until(lambda: not bubble(), 8, "it never stops talking")
            user32.PostMessageW(body, 0x205, 0, 0)
            until(bubble, 5, "no second menu")
            time.sleep(0.3)
            menu = windows(panda.pid)[talk]
            click(talk, 187, 124)
            until(lambda: windows(panda.pid).get(talk, menu) != menu, 5, "it does not say how it feels")
            print("ok   it says how it feels when asked")
            user32.PostMessageW(body, 0x205, 0, 0)
            until(lambda: windows(panda.pid).get(talk) == menu, 5, "no menu over what it says")
            time.sleep(0.3)
            click(talk, 150, 163)
            until(lambda: windows(panda.pid).get(talk, menu) != menu, 5, "no settings")
            time.sleep(0.3)
            tall = windows(panda.pid)[body]
            click(talk, 75, 141)
            until(lambda: windows(panda.pid)[body] < tall, 5, "it does not become smaller")
            assert json.loads((Path(home) / "vie.json").read_text("utf-8"))["size"] == 98
            print("ok   it becomes smaller, and remembers it")
            time.sleep(0.3)
            click(talk, 232, 181)
            until(lambda: body not in windows(panda.pid), 5, "it does not hide")
            # The other button of the mouse, on the icon near the clock.
            user32.PostMessageW(body, 0x8001, 1, 0x205)
            until(lambda: windows(panda.pid).get(talk) == menu and body in windows(panda.pid), 5, "the icon does not call it")
            print("ok   it hides, and comes back when the icon calls it")
            time.sleep(0.3)
            click(talk, 228, 163)
            assert panda.wait(5) == 0
            print("ok   it leaves when asked")
        finally:
            if panda.poll() is None:
                panda.kill()


if __name__ == "__main__":
    main()
