"""Visit the same station before and after replacing a preview at one origin."""

import hashlib
import http.server
import os
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

old, new = map(Path, sys.argv[1:3])
root = old
direct = "/stations/?collection=us-2027&version=2027.b6.7&station=id106388.par"
fresh = "/stations/?station=id106388.par&version=2027.b6.7&collection=us-2027"


class Preview(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args):
        super().__init__(*args, directory=root)

    def log_message(self, *args):
        pass


def verify(page):
    page.wait_for_selector("#chart svg")
    assert "upper bounds" not in page.inner_text("#cellNote")
    assert not page.is_checked("#whiskers")
    assert not page.locator("#whiskerHelp").evaluate("el => el.open")
    page.check("#whiskers")
    assert page.locator("#chart .whisker").count() == 12
    paths = page.evaluate(
        "performance.getEntriesByType('resource').map(r => new URL(r.name))"
        ".map(u => u.pathname + u.search)"
    )
    for name in (
        "app.js",
        "map.js",
        "atlas.css",
        "catalog.json",
        "comparisons/id106388.par.json",
    ):
        digest = hashlib.sha256((new / name).read_bytes()).hexdigest()
        assert f"/{name}?v={digest}" in paths, name


with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Preview) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}"
    with sync_playwright() as pw:
        browser = pw.chromium.launch(
            executable_path=os.environ.get("CHROMIUM"), args=["--no-proxy-server"]
        )
        page = browser.new_page()
        page.set_default_timeout(8000)
        page.goto(base + direct)
        page.wait_for_selector("#chart svg")
        assert "upper bounds" in page.inner_text("#cellNote")
        root = new
        page.reload()
        verify(page)
        print("Reload of the original station URL passed")
        root = old
        page = browser.new_page()
        page.goto(base + direct)
        page.wait_for_selector("#chart svg")
        assert "upper bounds" in page.inner_text("#cellNote")
        root = new
        page.goto(base + fresh)
        verify(page)
        print("Fresh entry with previous assets cached passed")
        if len(sys.argv) > 3:
            for route in (direct, fresh):
                page.goto(sys.argv[3] + route)
                verify(page)
            print("Both deployed entries passed")
        browser.close()
    server.shutdown()
