#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/27 02:20:36.662720
Revised: 2026/12/27 02:20:49.385725

Let a published version update itself to the newest one from the real download sites, on a computer that is thrown
away afterwards. It is the only check of the whole way: the forges, their files and the release key.

A portable copy and an installed one of the older version each start with a new ledger, find the newer version by
themselves, are told to update, and start again as it with the ledger still there. A release build keeps its key among
the person's own secrets, so this runs only on GitHub's machines. Its pictures are left in target/real-update.

Usage: uv run --no-project --with blake3 --with pillow --with playwright python \
           tests/desktop/real_update.py 0.2.0   (the older version)
"""

import os
import subprocess
import sys
import time
import urllib.request
import winreg
from pathlib import Path

from first_look import WEB_VIEW
from playwright.sync_api import Page, expect, sync_playwright

from update import WORTH, free_port, write_down

SCRATCH = Path(__file__).resolve().parents[2] / "target" / "real-update"
FILES = "https://github.com/Ran-n/trebris/releases"


def newest() -> str:
    """The newest version's number, from the address its page leads to."""
    with urllib.request.urlopen(f"{FILES}/latest", timeout=60) as page:
        return page.url.rsplit("/v", 1)[1]


def fetch(version: str, form: str, to: Path) -> Path:
    """The Windows file of `version`, saved as `to`."""
    to.parent.mkdir(parents=True, exist_ok=True)
    urllib.request.urlretrieve(f"{FILES}/download/v{version}/trebris-{version}-windows-x86_64-{form}.exe", to)
    return to


def says(program: Path) -> str:
    """The version of the program on the disk; empty between the old file leaving and the new one coming."""
    try:
        command = [str(program), "--version"]
        return subprocess.run(command, capture_output=True, text=True, check=False, timeout=30).stdout.strip()
    except OSError:
        return ""


def page_of(playwright: object, port: int) -> Page:
    """The app's page, once its web view answers."""
    deadline = time.monotonic() + 120
    while True:
        try:
            return playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{port}").contexts[0].pages[0]
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(1)


def check(playwright: object, program: Path, name: str, wanted: str) -> None:
    """One copy, from its first start to the first start of the new version."""
    port = free_port()
    with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, WEB_VIEW) as key:
        winreg.SetValueEx(key, program.name, 0, winreg.REG_SZ, f"--remote-debugging-port={port}")
    env = os.environ | {"TREBRIS_DATA_DIR": str(SCRATCH / f"data-{name}")}
    began = time.monotonic()
    subprocess.Popen([str(program)], env=env)
    page = page_of(playwright, port)
    write_down(page)
    news = page.locator(".news")
    expect(news).to_contain_text(wanted, timeout=180_000)  # 0.2.0 looks a minute after its start
    print(f"{name}: offered after {time.monotonic() - began:.0f} s", flush=True)
    page.screenshot(path=str(SCRATCH / f"{name}-offered.png"))
    news.get_by_role("button").first.click()
    deadline = time.monotonic() + 180
    while says(program) != f"Trebris {wanted}":
        if time.monotonic() > deadline:
            page.screenshot(path=str(SCRATCH / f"{name}-stuck.png"))
            raise SystemExit(f"{name}: the program never became {wanted}")
        time.sleep(1)
    time.sleep(5)  # the old copy's web view lets go of the port
    page = page_of(playwright, port)
    expect(page.locator(".news")).to_contain_text(wanted, timeout=60_000)
    expect(page.locator("main")).to_contain_text(WORTH, timeout=60_000)
    page.screenshot(path=str(SCRATCH / f"{name}-updated.png"))
    subprocess.run(["taskkill", "/F", "/IM", program.name], check=True)
    print(f"{name}: updated to {wanted}, with its ledger", flush=True)


def main() -> None:
    """Update both kinds of copy."""
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("only on GitHub's machines: a release build keeps its key among your own secrets")
    older, wanted = sys.argv[1], newest()
    if older == wanted:
        raise SystemExit(f"{older} is the newest version")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    setup, folder = fetch(older, "setup", SCRATCH / "setup.exe"), SCRATCH / "installed"
    silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER", f"/DIR={folder}"]
    subprocess.run([str(setup), *silent], check=True)
    with sync_playwright() as playwright:
        check(playwright, fetch(older, "portable", SCRATCH / "portable" / "trebris.exe"), "portable", wanted)
        check(playwright, folder / "trebris.exe", "installed", wanted)


if __name__ == "__main__":
    main()
