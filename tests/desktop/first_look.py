#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/26 23:00:54.653192
Revised: 2026/12/27 00:42:41.281363

Look at the finished Windows program as a new person would, on a computer that is thrown away afterwards.

It films the first seconds from a cold start, writes a ledger down, closes the app and opens it again: the ledger must
be there, opened with the key Windows itself kept. A release build keeps that key among the person's own secrets, so
this runs only on GitHub's machines, and leaves its pictures in target/first-look for a person to see.

Usage: uv run --no-project --with playwright --with pillow python tests/desktop/first_look.py trebris.exe light|dark
"""

import os
import re
import subprocess
import sys
import time
import winreg
from pathlib import Path

from PIL import ImageGrab
from playwright.sync_api import Page, expect, sync_playwright

from update import WORTH, free_port, write_down

SHOTS = Path(__file__).resolve().parents[2] / "target" / "first-look"
# GitHub's machines run all as an administrator, for whom the web view ignores WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
# and the person's own registry, but not the computer's
WEB_VIEW = r"Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments"
THEMES = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"


def film(name: str, seconds: float) -> None:
    """The whole screen, ten times a second."""
    start, at = time.monotonic(), 0
    while time.monotonic() - start < seconds:
        ImageGrab.grab().save(SHOTS / f"{name}-{at:03}.jpg", quality=70)
        at += 1
        time.sleep(max(0.0, start + at / 10 - time.monotonic()))


def open_app(playwright: object, program: Path, name: str) -> tuple[subprocess.Popen, Page]:
    """Start the program, film it, and find its page."""
    port = free_port()
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, WEB_VIEW) as key:
        winreg.SetValueEx(key, program.name, 0, winreg.REG_SZ, f"--remote-debugging-port={port}")
    process = subprocess.Popen([str(program)])
    film(name, 8)
    deadline = time.monotonic() + 120
    while True:
        try:
            page = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{port}").contexts[0].pages[0]
            page.wait_for_selector(".start h1, main h1", timeout=60_000)
            return process, page
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(1)


def main() -> None:
    """Look at it."""
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("only on GitHub's machines: a release build keeps its key among your own secrets")
    program, scheme = Path(sys.argv[1]).resolve(), sys.argv[2]
    SHOTS.mkdir(parents=True, exist_ok=True)
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, THEMES) as key:
        winreg.SetValueEx(key, "AppsUseLightTheme", 0, winreg.REG_DWORD, int(scheme == "light"))
    os.environ["TREBRIS_DATA_DIR"] = str(SHOTS.parent / f"first-look-{scheme}")
    with sync_playwright() as playwright:
        process, page = open_app(playwright, program, f"{scheme}-first")
        write_down(page)
        ImageGrab.grab().save(SHOTS / f"{scheme}-written.png")
        subprocess.run(["taskkill", "/PID", str(process.pid)], check=True)  # as the window's own close button does
        process.wait(30)
        process, page = open_app(playwright, program, f"{scheme}-again")
        expect(page.locator("main")).to_contain_text(WORTH, timeout=60_000)
        page.locator("aside button").nth(1).click()
        expect(page.locator("main")).to_contain_text(re.compile(r"1[.,]500"), timeout=60_000)
        page.locator("aside button").nth(4).click()
        page.locator(".made").last.scroll_into_view_if_needed()
        ImageGrab.grab().save(SHOTS / f"{scheme}-settings.png")
        process.kill()
    print(f"the {scheme} look is in {SHOTS}")


if __name__ == "__main__":
    main()
