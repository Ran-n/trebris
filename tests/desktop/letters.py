#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 22:18:39.155068
Revised: 2026/12/26 23:00:54.736756

Type quickly in the real Windows app, and find every letter there.

The app hears of a letter a moment after the page has it. Whatever it writes back must not undo the letters typed since,
which the web app, where both are one program, can't show. No window is shown.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/letters.py [--built]
(--built: use the last debug build)
"""

import shutil
import subprocess
import sys
from types import SimpleNamespace

from playwright.sync_api import Page, expect, sync_playwright

from update import APP, BUILT, SCRATCH, Copy, window_of

NAME, AMOUNT, TIMES = "quick brown fox jumps over", "123456.78", 5


def type_everything(page: Page) -> None:
    """Fill the first account's line, as many times as asked."""
    for at, text in enumerate((NAME, AMOUNT)):
        field = page.locator(".acc-line").first.locator("input").nth(at)
        for _ in range(TIMES):
            field.click()
            page.keyboard.press("Control+A")
            page.keyboard.press("Delete")
            page.keyboard.type(text)
            page.wait_for_timeout(300)  # for whatever comes back late
            expect(field).to_have_value(text)
    page.locator("form button[type=submit]").click()
    page.locator("aside button").nth(1).click()
    expect(page.locator("main")).to_contain_text(NAME, timeout=60_000)


def main() -> None:
    """Build the app and type in it."""
    if "--built" not in sys.argv[1:]:
        subprocess.run(["dx", "build", "--platform", "desktop"], cwd=APP, check=True)
    shutil.rmtree(SCRATCH / "data-app", ignore_errors=True)
    copy = Copy(BUILT, SimpleNamespace(sources="http://127.0.0.1:9/a|http://127.0.0.1:9/b"), "")
    try:
        with sync_playwright() as playwright:
            copy.start()
            page = window_of(playwright, copy)
            type_everything(page)
    finally:
        copy.stop()
    print("every letter typed is there")


if __name__ == "__main__":
    main()
