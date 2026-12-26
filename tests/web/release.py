#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/23 17:49:06.779003
Revised: 2026/12/26 23:27:54.689880

Open the web release (target/web-site) as a visitor would, in Playwright's own Chromium: it draws its first screen on
the page's own colour and with its styles, day and night, with its icon and no error. Then its host goes away and it
opens again. Last, a newer build waits while another tab is open.

Usage: uv run --no-project --with playwright python tests/web/release.py [--shots DIR]
"""

import argparse
import shutil
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import Browser, Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))
from walker import host

# counts the frames in which a button is there with the browser's own look
UNSTYLED = """window.unstyled = 0; (function look() {
  const button = document.querySelector('button');
  if (button && getComputedStyle(button).borderTopStyle === 'outset') window.unstyled += 1;
  requestAnimationFrame(look); })()"""
BACKGROUND = {"dark": "rgb(11, 20, 34)", "light": "rgb(243, 245, 248)"}


def visit(browser: Browser, scheme: str, shots: Path | None) -> list[str]:
    """One visitor, whose system is `scheme`; gives what went wrong."""
    server, url = host(ROOT / "target" / "web-site")
    context = browser.new_context(viewport={"width": 412, "height": 915}, color_scheme=scheme, locale="en-GB")
    page, wrong = context.new_page(), []
    page.on("pageerror", lambda error: wrong.append(f"{scheme}: {error}"))
    page.on("requestfailed", lambda r: r.url.startswith(url) and wrong.append(f"{scheme}: {r.url} failed"))
    page.route("**/*.wasm", lambda route: (page.wait_for_timeout(500), route.continue_()))
    page.add_init_script(UNSTYLED)
    wrong += see_first(page, scheme, url)
    if shots:
        page.screenshot(path=str(shots / f"release-{scheme}.png"))
    page.wait_for_function("navigator.serviceWorker.ready.then(() => true)")
    server.shutdown()
    server.server_close()
    page.reload()
    drawn(page)
    if frames := page.evaluate("window.unstyled"):
        wrong.append(f"{scheme}: {frames} frames without styles")
    context.close()
    return wrong


def newer_build(browser: Browser) -> list[str]:
    """A new build never reloads a tab while another opens, and comes once a tab is alone."""
    with tempfile.TemporaryDirectory() as scratch:
        site = Path(scratch) / "site"
        shutil.copytree(ROOT / "target" / "web-site", site)
        server, url = host(site)
        context, wrong = browser.new_context(locale="en-GB"), []
        first = context.new_page()
        first.goto(url)
        drawn(first)
        first.wait_for_function("navigator.serviceWorker.ready.then(() => true)")
        first.reload()
        drawn(first)
        first.evaluate("window.halfWritten = true")
        worker = (site / "sw.js").read_text(encoding="utf-8")
        (site / "sw.js").write_text(worker.replace('{"id": "', '{"id": "newer'), encoding="utf-8")
        first.evaluate("navigator.serviceWorker.getRegistration().then(r => r.update())")
        waiting = "navigator.serviceWorker.getRegistration().then(r => !!r.waiting)"
        first.wait_for_function(waiting)
        second = context.new_page()
        second.goto(url)
        second.wait_for_timeout(4000)
        if not first.evaluate("window.halfWritten") or not first.evaluate(waiting):
            wrong.append("a new build reloaded a tab with another one open")
        second.close()
        first.goto("about:blank")
        first.goto(url)
        first.wait_for_function("caches.keys().then(all => all.length === 1 && all[0].includes('newer'))")
        drawn(first)
        context.close()
        server.shutdown()
        server.server_close()
    return wrong


def see_first(page: Page, scheme: str, url: str) -> list[str]:
    """Open the site for the first time: it has its own colour and styles from the first frame."""
    wrong = []
    page.goto(url, wait_until="commit")
    page.wait_for_function("document.documentElement && document.readyState !== 'loading'")
    colour = page.evaluate("getComputedStyle(document.documentElement).backgroundColor")
    if colour != BACKGROUND[scheme]:
        wrong.append(f"{scheme}: the page is {colour} before the app is drawn")
    drawn(page)
    if frames := page.evaluate("window.unstyled"):
        wrong.append(f"{scheme}: {frames} frames without styles on the first visit")
    return wrong


def drawn(page: Page) -> None:
    """The first screen is there."""
    expect(page.locator(".start h1").first).to_be_visible(timeout=30_000)


def main() -> None:
    """Visit it by night and by day."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--shots", type=Path)
    shots = parser.parse_args().shots
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        wrong = [line for scheme in BACKGROUND for line in visit(browser, scheme, shots)]
        wrong += newer_build(browser)
        browser.close()
    if wrong:
        raise SystemExit("\n".join(wrong))
    print("the web release opens, with and without its host")


if __name__ == "__main__":
    main()
