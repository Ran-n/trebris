#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/26 20:59:25.805848
Revised: 2026/12/26 21:10:23.527599

Draws the README's pictures again from the sample ledger: `pictures.py <build> <folder of the samples>`.
"""

import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

from walker import Walker, serve

FOLDER = Path(__file__).parents[2] / "media" / "screenshots"


def main() -> None:
    """Open the sample on a computer and on a phone, and take the pictures."""
    build, samples = map(Path, sys.argv[1:])
    url = serve(build)
    FOLDER.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        for width, lang, scheme, file, screens in (
            (1280, "en-GB", "light", "sample.txt", {"overview": 0, "money": 1}),
            (390, "gl-ES", "dark", "sample-gl.txt", {"phone": 0}),
        ):
            me = Walker(browser, url, width=width, lang=lang, scheme=scheme)
            me.page.locator(".start .link").last.click()
            me.restore(samples / file)
            me.page.wait_for_function("!document.querySelector('.toast') && document.querySelector('.app')")
            for name, at in screens.items():
                me.go(at)
                me.page.wait_for_timeout(400)
                me.page.screenshot(path=FOLDER / f"{name}.png")
            me.close()
        browser.close()


if __name__ == "__main__":
    main()
