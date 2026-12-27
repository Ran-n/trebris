#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/26 20:59:25.777543
Revised: 2026/12/27 02:10:11.265776

What every walk through the web app uses: the build served, a browser on a fixed day, and the checks of a screen.
"""

import functools
import http.server
import re
import threading
from pathlib import Path

from playwright.sync_api import Browser, ConsoleMessage, Page, expect

# the sample ledger's last day, and the code that opens its file: crates/app/sample prints both
TODAY = "2026-12-26"
CODE = "48KEH G0754 GX5PN 5M2M3 0Z3N7 1NB7X"
PHONE = 800
# a wait ends as soon as it is met, so a long limit costs nothing; a PC busy with other work needs it
PATIENCE_MS = 120_000
expect.set_options(timeout=PATIENCE_MS)

# how much wider the page is than the window, and what sticks out of it
OVERFLOW = """() => {
  const width = document.documentElement.clientWidth;
  const out = [...document.querySelectorAll('.app *, .start *, .over *')].filter(e => {
    const box = e.getBoundingClientRect();
    return box.width && box.right > width + 1 && !e.closest('svg');
  });
  return [document.documentElement.scrollWidth - width, out.slice(0, 3).map(e => e.outerHTML.slice(0, 120))];
}"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    """Serves the build without a line per request."""

    def log_message(self, *_args: object) -> None:
        """Say nothing."""


class Server(http.server.ThreadingHTTPServer):
    """Lets a page ask for all its files at once: the usual queue of 5 refuses some on a busy PC, and it stays blank."""

    request_queue_size = 128


def host(folder: Path) -> tuple[Server, str]:
    """Serve `folder` on a free port; gives the server, which can be shut down, and its address."""
    server = Server(("127.0.0.1", 0), functools.partial(Quiet, directory=str(folder)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def serve(folder: Path) -> str:
    """Serve `folder` until the script ends."""
    return host(folder)[1]


class Walker:
    """A person with their own browser profile, whose app complains nowhere."""

    def __init__(self, browser: Browser, url: str, width: int = 1280, lang: str = "en-GB", scheme: str = "light"):
        """Open the app in a new profile."""
        size = {"width": width, "height": 860}
        self.context = browser.new_context(viewport=size, locale=lang, color_scheme=scheme, accept_downloads=True)
        self.context.set_default_timeout(PATIENCE_MS)
        self.url, self.complaints = url, []
        self.page = self.open()

    def open(self) -> Page:
        """Open the app in another tab."""
        page = self.context.new_page()
        page.clock.set_fixed_time(f"{TODAY}T12:00:00")
        page.on("console", self.hear)
        page.on("pageerror", lambda error: self.complaints.append(str(error)))
        page.goto(self.url)
        page.wait_for_selector(".start, .app, .plain h1")
        return page

    def hear(self, message: ConsoleMessage) -> None:
        """Keep what the app complains of: not dx's reload socket, nor the missing tab icon."""
        text = f"{message.text} {message.location.get('url', '')}"
        if message.type in ("error", "warning") and "_dioxus" not in text and "favicon.ico" not in text:
            self.complaints.append(text)

    def close(self) -> None:
        """Leave, and fail if the app complained."""
        self.context.close()
        assert not self.complaints, self.complaints

    def is_phone(self) -> bool:
        """Whether the menu is at the foot."""
        return self.page.viewport_size["width"] <= PHONE

    def go(self, at: int) -> None:
        """Go to a screen by its place in the menu: 0 overview, 1 money, 2 owned, 3 analysis, 4 you."""
        if self.is_phone() and at == 4:
            self.page.locator(".icb.ph:visible").click()
        else:
            menu = "nav" if self.is_phone() else "aside"
            self.page.locator(f"{menu} button:not(.add)").nth(at).click()

    def part(self, name: str) -> None:
        """Open a part of the money screen."""
        self.go(1)
        self.page.locator(".sub button", has_text=name).click()

    def add(self, kind: str) -> None:
        """Open the sheet to add something."""
        self.page.locator(("nav" if self.is_phone() else "aside") + " .add").click()
        self.press(kind, role="tab")

    def press(self, name: str, role: str = "button") -> None:
        """Press what is on top with this name."""
        top = self.page.locator(".over").last if self.page.locator(".over").count() else self.page
        top.get_by_role(role, name=name, exact=True).first.click()

    def fill(self, label: str, value: str) -> None:
        """Write in a field of the dialog on top."""
        field = (
            self.page.locator(".over").last.locator("label.field").filter(has=self.page.get_by_text(label, exact=True))
        )
        box = field.locator("input, select")
        if box.evaluate("e => e.tagName") == "SELECT":
            box.select_option(label=value)
        else:
            box.fill(value)

    def fill_setting(self, label: str, value: str) -> None:
        """Choose something on the settings screen."""
        field = self.page.locator("main label.field").filter(has=self.page.get_by_text(label, exact=True))
        field.locator("select").select_option(label=value)

    def speak(self, name: str) -> None:
        """Change the language: the button with the flag opens the list, and Escape closes it changing nothing."""
        button, options = self.page.locator(".lang > button").first, self.page.locator(".langs [role=option]")
        before = button.get_attribute("aria-label")
        button.click()
        expect(self.page.locator(".langs [aria-selected=true]")).to_be_focused()
        expect(options.locator("img.flag")).to_have_count(options.count())
        self.page.keyboard.press("Escape")
        expect(options).to_have_count(0)
        expect(button).to_be_focused()
        expect(button).to_have_attribute("aria-label", before)
        button.click()
        options.filter(has_text=name).click()
        expect(options).to_have_count(0)
        expect(button).to_have_attribute("aria-label", re.compile(name))

    def says(self, text: str) -> None:
        """Wait until this is on the screen."""
        self.page.get_by_text(re.compile(re.escape(text).replace(r"\ ", r"\s"))).locator(
            "visible=true"
        ).first.wait_for()

    def closed(self) -> None:
        """Wait until no sheet or dialog is open."""
        self.page.wait_for_function("!document.querySelector('.over')")

    def has(self, account: str, amount: str) -> None:
        """Wait until the money screen says this is in an account."""
        figure = self.page.locator(".accs button", has_text=account).first.locator(".num")
        expect(figure).to_have_text(re.compile(re.escape(amount).replace(r"\ ", r"\s")))

    def fits(self, where: str) -> None:
        """Fail if anything sticks out of the window."""
        self.page.wait_for_timeout(120)
        wider, out = self.page.evaluate(OVERFLOW)
        assert wider <= 0 and not out, f"{where} at {self.page.viewport_size['width']}: {wider} {out}"

    def restore(self, file: Path, code: str = CODE) -> None:
        """Choose a backup file in the dialog and write its code."""
        with self.page.expect_file_chooser() as chooser:
            self.page.locator(".ask button.field").click()
        chooser.value.set_files(file)
        self.page.locator(".ask input").fill(code)
        self.page.locator(".ask .btn").click()
