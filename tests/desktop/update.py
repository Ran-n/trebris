#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:46:20.306671
Revised: 2026/12/27 02:18:04.662110

Update the real Windows app to a newer version, as a person would, from a release served on this computer.

It builds the app twice in debug (as it is, and as 9.9.9), since only a debug build takes a test key and another place
to ask. Then, for a portable copy and for an installed one: the app starts, finds 9.9.9 by itself seconds later, is
told to update, closes, and the new version starts and says so. The ledger written down before
is there after. First, the same file signed by a stranger is refused and the program stays. No window is shown,
and nothing outside target/update-test is touched but the installer's record, which is taken away again; it refuses to
run where Trebris is installed.

Usage: uv run --no-project --with blake3 --with playwright python tests/desktop/update.py [--built]
(--built: use the last run's two builds)
"""

import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path += [str(ROOT / "packaging"), str(ROOT / "packaging" / "windows"), str(ROOT / "tests")]
from appended_assets import append
from build import find_iscc, pack
from forge import NEWER, Forge, new_key
from release_files import version
from test_installer import clean_up, record, uninstall, wait_until

APP = ROOT / "crates" / "app" / "trebris"
BUILT = ROOT / "target" / "dx" / "trebris" / "debug" / "windows" / "app"
SCRATCH = ROOT / "target" / "update-test"
IN_BANK, IN_WALLET, WORTH = "1500", "80.50", re.compile(r"1[.,]581")
OFFERED_MS = 60_000  # the first check comes two seconds after the start; the rest is for a busy computer


def free_port() -> int:
    """A port nothing listens on."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def build(of: str) -> None:
    """The app in debug as version `of`, one file with its assets inside."""
    env = os.environ | ({} if of == version() else {"TREBRIS_TEST_VERSION": of})
    shutil.rmtree(BUILT, ignore_errors=True)
    subprocess.run(["dx", "build", "--platform", "desktop"], cwd=APP, check=True, env=env)
    program = SCRATCH / f"{of}.exe"
    shutil.copyfile(BUILT / "trebris.exe", program)
    append(program, BUILT / "assets")


def newer_release() -> Forge:
    """The newer version's portable program and installer, on a forge."""
    folder = SCRATCH / "forge"
    folder.mkdir()
    portable, setup = (folder / f"trebris-{NEWER}-windows-x86_64-{form}.exe" for form in ("portable", "setup"))
    shutil.copyfile(SCRATCH / f"{NEWER}.exe", portable)
    pack(find_iscc(), portable, (NEWER, setup))
    return Forge([portable, setup])


class Copy:
    """One copy of the app, with its own data, seen through its web view's debug port."""

    def __init__(self, folder: Path, forge: Forge, key: str) -> None:
        """Say where it is, whom it asks and which key it trusts."""
        self.program, self.port = folder / "trebris.exe", free_port()
        self.data = SCRATCH / f"data-{folder.name}"
        self.keys = SCRATCH / f"keys-{folder.name}"  # never among the person's own secrets
        self.keys.mkdir(parents=True, exist_ok=True)
        self.env = os.environ | {
            "TREBRIS_HIDDEN_WINDOW": "1",
            "TREBRIS_DATA_DIR": str(self.data),
            "TREBRIS_UPDATE_DIR": str(self.data / "downloads"),
            "TREBRIS_RELEASE_TARGET": "windows-x86_64",
            "TREBRIS_UPDATE_SOURCES": forge.sources,
            "TREBRIS_UPDATE_KEY": key,
            "TREBRIS_TEST_KEYS": str(self.keys),
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": f"--remote-debugging-port={self.port}",
        }

    def start(self) -> None:
        """Start it."""
        subprocess.Popen([str(self.program)], env=self.env)

    def says(self) -> str:
        """The version of the program on the disk; empty between the old file leaving and the new one coming."""
        command = [str(self.program), "--version"]
        try:
            return subprocess.run(command, capture_output=True, text=True, check=True, timeout=30).stdout.strip()
        except OSError:
            return ""

    def running(self) -> bool:
        """Whether a copy runs from this folder."""
        script = f"(Get-Process trebris -EA SilentlyContinue | ? Path -eq '{self.program}' | Measure-Object).Count"
        command = ["powershell", "-NoProfile", "-Command", script]
        return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip() != "0"

    def stop(self) -> None:
        """End it, and wait until it has."""
        script = f"Get-Process trebris -EA SilentlyContinue | ? Path -eq '{self.program}' | Stop-Process -Force"
        subprocess.run(["powershell", "-NoProfile", "-Command", script], check=False)
        wait_until(lambda: not self.running())


def window_of(playwright: object, copy: Copy) -> Page:
    """The app's page, once its web view answers."""
    deadline = time.monotonic() + 60
    while True:
        try:
            browser = playwright.chromium.connect_over_cdp(f"http://127.0.0.1:{copy.port}")
            return browser.contexts[0].pages[0]
        except Exception:
            if time.monotonic() > deadline:
                raise
            time.sleep(0.5)


def write_down(page: Page) -> None:
    """Begin a ledger with two accounts."""
    lines = page.locator(".acc-line")
    lines.nth(0).locator("input").nth(1).fill(IN_BANK)
    lines.nth(2).locator("input").nth(1).fill(IN_WALLET)
    page.locator("form button[type=submit]").click()
    expect(page.locator("main")).to_contain_text(WORTH, timeout=60_000)


def hold_back(page: Page, copy: Copy) -> None:
    """While a payment is being written the new version waits, and it starts when told."""
    page.evaluate("for (const b of ['.news .btn', 'aside .add']) document.querySelector(b).click()")
    wait_until(lambda: copy.says() == f"Trebris {NEWER}")
    page.wait_for_timeout(2000)
    expect(page.locator(".over")).to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator(".over")).to_have_count(0)
    # the app closes under this click, so nobody waits for it
    page.evaluate("setTimeout(() => document.querySelector('.news button').click(), 200)")


def remember(copy: Copy, **marks: object) -> None:
    """Leave the marks of an earlier run: a check a moment ago, which puts off nothing."""
    copy.data.mkdir(parents=True, exist_ok=True)
    marks = {"checked_at": int(time.time())} | marks
    (copy.data / "updates.json").write_text(json.dumps(marks), encoding="utf-8")


def check_update(playwright: object, copy: Copy, picture: str) -> None:
    """The copy finds the newer version by itself, updates when told, and starts again as it."""
    # the first screen has no way to the settings, so it offers what was passed over and turned off there
    remember(copy, **({} if picture == "portable" else {"automatic": False, "skipped": NEWER}))
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(f"Trebris {NEWER}", timeout=OFFERED_MS)
    write_down(page)
    page.screenshot(path=str(SCRATCH / f"{picture}-offered.png"))
    if picture == "portable":
        hold_back(page, copy)
    else:
        news.get_by_role("button").first.click()
    wait_until(lambda: copy.says() == f"Trebris {NEWER}")
    time.sleep(3)  # the old copy's web view lets go of the port
    page = window_of(playwright, copy)
    expect(page.locator(".news")).to_contain_text(NEWER, timeout=30_000)
    expect(page.locator("main")).to_contain_text(WORTH)  # the ledger and its key came along
    page.screenshot(path=str(SCRATCH / f"{picture}-updated.png"))
    copy.stop()


def check_refusal(playwright: object, copy: Copy) -> None:
    """A stranger's signature is refused, and the program stays as it was."""
    before = copy.program.read_bytes()
    copy.start()
    page = window_of(playwright, copy)
    news = page.locator(".news")
    expect(news).to_contain_text(NEWER, timeout=OFFERED_MS)
    news.get_by_role("button").first.click()
    expect(news.locator(".pair button")).to_have_count(2, timeout=60_000)
    page.screenshot(path=str(SCRATCH / "refused.png"))
    copy.stop()
    if copy.program.read_bytes() != before:
        raise SystemExit("a file signed by a stranger replaced the program")


def check_stuck(playwright: object, copy: Copy, written: Path) -> None:
    """A ledger that can't be opened, its key gone, leaves an update as the only way on, whatever was chosen before."""
    shutil.copytree(written, copy.data, ignore=shutil.ignore_patterns("webview", "downloads"))
    remember(copy, automatic=False, skipped=NEWER)
    copy.start()
    page = window_of(playwright, copy)
    expect(page.locator(".plain h1")).to_be_visible(timeout=60_000)
    expect(page.locator(".lang.alone .flag")).to_be_visible()
    offered = page.locator(".news .btn")
    expect(offered).to_be_visible(timeout=OFFERED_MS)
    page.screenshot(path=str(SCRATCH / "stuck.png"))
    page.locator(".news .pair button").first.click()  # skip it
    expect(offered).to_have_count(0)
    page.wait_for_timeout(3000)
    expect(offered).to_have_count(0)
    page.locator(".plain .link").first.click()  # check now
    expect(offered).to_be_visible(timeout=OFFERED_MS)
    copy.stop()


def place_portable(name: str) -> Path:
    """A folder with the program as it is now, as a person keeps a portable one."""
    folder = SCRATCH / name
    folder.mkdir()
    shutil.copyfile(SCRATCH / f"{version()}.exe", folder / "trebris.exe")
    return folder


def install() -> Path:
    """The program as it is now, put in place by its installer."""
    folder, setup = SCRATCH / "installed", SCRATCH / "setup.exe"
    pack(find_iscc(), SCRATCH / f"{version()}.exe", (version(), setup))
    silent = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER"]
    subprocess.run([str(setup), *silent, f"/DIR={folder}"], check=True)
    return folder


def prepare() -> None:
    """Empty the scratch folder's own folders and build both versions, unless `--built` says they are."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    for left in SCRATCH.iterdir():
        if left.is_dir():
            shutil.rmtree(left)
    if "--built" not in sys.argv[1:]:
        build(NEWER)
        build(version())


def check_listed() -> None:
    """The installed apps list says the newer version."""
    if (said := (record() or {}).get("DisplayVersion")) != NEWER:
        raise SystemExit(f"the installed apps list says {said}")


def main() -> None:
    """Build, then update each kind of copy."""
    if record() is not None:
        raise SystemExit("Trebris is installed here; not testing beside it")
    prepare()
    ours, stranger = SCRATCH / "release.key", SCRATCH / "stranger.key"
    key, forge, copies = new_key(ours), newer_release(), []
    new_key(stranger)
    try:
        with sync_playwright() as playwright:
            forge.sign(stranger)
            copies.append(Copy(place_portable("refused"), forge, key))
            check_refusal(playwright, copies[-1])
            forge.sign(ours)
            copies.append(Copy(place_portable("portable"), forge, key))
            check_update(playwright, copies[-1], "portable")
            copies.append(Copy(place_portable("stuck"), forge, key))
            check_stuck(playwright, copies[-1], copies[-2].data)
            copies.append(Copy(install(), forge, key))
            check_update(playwright, copies[-1], "installed")
        check_listed()
        uninstall(copies[-1].program.parent)
    finally:
        for copy in copies:
            copy.stop()
        forge.server.shutdown()
        clean_up(SCRATCH / "installed")
    print("both kinds of copy update themselves, and a stranger's file is refused")


if __name__ == "__main__":
    main()
