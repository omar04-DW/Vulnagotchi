"""Opens the scene alone, for the tools that take pictures of it. Playwright must be installed."""

import threading
from contextlib import contextmanager
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
PAGE = """<!DOCTYPE html><style>html,body{margin:0;height:100%;background:#000}canvas{display:block;width:100%;height:100%}</style><canvas></canvas>
<script type="module">import { Forest } from "/ui/forest/scene.js"; window.forest = new Forest(document.querySelector("canvas")); document.title = "ready";</script>"""


class Handler(SimpleHTTPRequestHandler):
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript"}

    def __init__(self, *arguments):
        super().__init__(*arguments, directory=ROOT)

    def do_GET(self):
        if self.path == "/favicon.ico":
            return self.send_error(404)
        if self.path != "/stage":
            return super().do_GET()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.end_headers()
        self.wfile.write(PAGE.encode())

    def log_message(self, *_):
        pass


class Server(ThreadingHTTPServer):
    # A page asks for all its files at once. With the usual queue of five, a busy computer refuses some.
    request_queue_size = 128


@contextmanager
def site():
    server = Server(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield f"http://127.0.0.1:{server.server_port}"
    finally:
        server.shutdown()


@contextmanager
def stage(width, height, scale=1):
    """Gives a page where `forest` waits. The clock only moves when `frame` is called."""
    with site() as address, sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chromium")
        page = browser.new_page(viewport={"width": width, "height": height}, device_scale_factor=scale)
        page.goto(f"{address}/stage")
        page.wait_for_function("document.title === 'ready'", timeout=15_000)
        page.evaluate("forest.run = (seconds) => { for (let t = 0; t < seconds; t += 1 / 30) { forest.time += 1 / 30; forest.frame(1 / 30); } }")
        yield page
        browser.close()
