#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/26 20:59:25.747927
Revised: 2026/12/27 02:08:23.377857

Walks the web app like a person: `flow.py <build> <folder of the samples> [part]`, all parts at once without one.

keep: a month of money kept from nothing, changed, deleted, undone and still there after a reload.
back: a backup saved, a second tab refused, and the file opened on a new device, with wrong codes and files on the way.
look: every screen of five years, in both languages and themes, at seven widths, with nothing sticking out.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import Browser, sync_playwright

from walker import CODE, Walker, serve

# the browser forgets the ledger's key and nothing else
LOSE_KEY = """() => new Promise((resolve, reject) => {
  const open = indexedDB.open('trebris-keys');
  open.onsuccess = () => {
    const change = open.result.transaction('keys', 'readwrite');
    change.objectStore('keys').clear();
    change.oncomplete = () => { open.result.close(); resolve(); };
  };
  open.onerror = () => reject(open.error);
})"""
WIDTHS = (320, 360, 390, 768, 1024, 1280, 1920)


def begin(me: Walker) -> None:
    """Start from nothing, with two accounts."""
    page = me.page
    me.speak("Galego")
    me.speak("English")
    lines = page.locator(".acc-line")
    lines.nth(0).locator("input").nth(0).fill("Blue bank")
    lines.nth(0).locator("input").nth(1).fill("1,500.50")
    lines.nth(2).locator("input").nth(1).fill("80")
    lines.nth(1).locator("button").click()
    page.keyboard.press("Tab")
    me.press("Start")
    me.says("1,581 €")


def spends(me: Walker) -> None:
    """Pay something from the wallet, with a subcategory and a tag that didn't exist."""
    page = me.page
    me.add("Spent")
    page.locator(".amt input").fill("12.30")
    me.press("Save")
    me.says("Choose a category.")
    me.press("Transport")
    me.press("Bus and metro")
    page.locator(".pick button", has_text="Wallet").click()
    page.locator(".chips input").fill("Paris 2026")
    page.locator(".chips input").press("Enter")
    page.locator(".chips button.on", has_text="Paris 2026").wait_for()
    me.press("Save and add another")
    # the tag stays for the next payment of the same trip
    page.locator(".amt input").fill("30")
    me.press("Food")
    page.locator(".amt input").press("Enter")
    me.closed()
    me.part("Summary")
    me.has("Wallet", "37.70 €")
    me.part("Tags")
    me.says("Paris 2026 cost you")
    me.says("42 €")


def moves(me: Walker) -> None:
    """Receive a salary that repeats, and move some of it: moving isn't spending."""
    page = me.page
    me.add("Received")
    page.locator(".amt input").fill("2000")
    me.press("Salary")
    me.fill("Repeats", "Every month")
    me.press("Save")
    me.closed()
    me.add("Moved")
    page.locator(".amt input").fill("100")
    picks = page.locator(".pick")
    picks.nth(0).get_by_role("radio").filter(has_text="Blue bank").click()
    picks.nth(1).get_by_role("radio").filter(has_text="Wallet").click()
    me.press("Save")
    me.closed()
    me.part("Summary")
    me.has("Blue bank", "3,400.50 €")
    me.has("Wallet", "137.70 €")
    me.says("1,958 €")
    me.go(0)
    me.says("Coming up")
    me.says("26 January 2027")


def changes(me: Walker) -> None:
    """Correct a payment, delete it, and take the deletion back."""
    page = me.page
    me.part("History")
    page.locator(".row button.t", has_text="Bus and metro").click()
    page.locator(".amt input").fill("15")
    me.press("Save")
    me.closed()
    me.part("Summary")
    me.has("Wallet", "135.00 €")
    me.part("History")
    page.locator(".row button.t", has_text="Bus and metro").click()
    me.press("Delete")
    me.closed()
    me.part("Summary")
    me.has("Wallet", "150.00 €")
    page.locator(".toast button").click()
    page.wait_for_function("[...document.querySelectorAll('.accs .num')].some(e => e.innerText.startsWith('135'))")
    me.part("History")
    page.locator(".srch input").fill("paris")
    me.says("2 movements")
    page.locator(".srch input").fill("nothing like it")
    me.says("Nothing matches")


def makes(me: Walker) -> None:
    """Make an account, a category with one inside, and a tag; an account's balance is corrected."""
    page = me.page
    me.part("Summary")
    me.press("New account")
    me.fill("Name", "Red bank")
    me.fill("In it now", "200")
    me.press("Create")
    me.closed()
    me.part("Summary")
    me.has("Red bank", "200.00 €")
    me.part("Categories")
    me.press("New category")
    me.fill("Name", "Pets")
    page.locator(".icons button").nth(2).click()
    page.locator(".ask input").press("Enter")
    me.closed()
    page.locator(".hb button", has_text="Pets").click()
    me.press("New subcategory")
    me.fill("Name", "Vet")
    me.press("Create")
    me.closed()
    me.says("Vet")
    page.locator(".hb button", has_text="Pets").click()
    page.locator(".about-row button").click()
    me.press("Delete")
    me.closed()
    page.locator(".hb button", has_text="Pets").wait_for(state="detached")
    me.part("Tags")
    me.press("New tag")
    me.fill("Name", "paris 2026")
    me.press("Create")
    me.says("That name is taken.")
    me.fill("Name", "Party")
    me.press("Create")
    me.closed()
    me.says("Party cost you")
    page.locator(".about-row button").click()
    me.press("Delete")
    me.closed()
    page.locator(".tl button", has_text="Party").wait_for(state="detached")


def owns(me: Walker) -> None:
    """Have a home with its loan, buy shares, set a price and sell some."""
    page = me.page
    me.add("Bought")
    me.press("Property")
    me.fill("Name", "Home")
    page.locator(".amt input").fill("150000")
    page.locator(".check input").check()
    me.press("Save")
    me.closed()
    me.add("Bought")
    me.press("Shares")
    me.fill("Name", "World fund")
    me.fill("How many", "10")
    page.locator(".amt input").fill("1000")
    me.press("Save")
    me.closed()
    me.go(2)
    page.locator("tr", has_text="Home").click()
    me.press("Add its loan")
    me.fill("What you owe now", "90000")
    me.fill("Yearly interest, in percent", "2")
    me.fill("Last payment", "2046-12-01")
    me.press("Save")
    me.closed()
    me.says("40 %")
    me.press("Write this month's payment")
    me.press("Save")
    me.closed()
    me.says("Loan paid off")
    page.locator(".toast button").click()
    me.go(2)
    page.locator("tr", has_text="World fund").click()
    me.press("Set today's value")
    me.fill("What one is worth", "120")
    me.press("Save")
    me.closed()
    me.press("Sell")
    me.fill("How many", "4")
    me.fill("What you got", "480")
    page.locator(".over .btn").click()
    me.closed()
    me.go(2)
    me.says("720 €")
    me.go(3)
    me.press("New goal")
    me.fill("How much", "100000")
    me.press("Save")
    me.closed()
    me.says("Be worth 100,000 €")


def stays(me: Walker) -> None:
    """Reload: everything and every choice is as it was."""
    page = me.page
    me.go(4)
    me.speak("Galego")
    me.fill_setting("Tema", "Escuro")
    page.locator(".icb").nth(1).click()
    page.reload()
    page.wait_for_selector(".app")
    page.wait_for_selector("html.dark")
    page.locator(".hid").wait_for()
    page.locator(".icb").nth(1).click()
    me.part("Resumo")
    me.has("Blue bank", "2,880.50 €")
    # the payment that was deleted and taken back
    me.has("Wallet", "135.00 €")


def keep(browser: Browser, url: str, _samples: Path) -> None:
    """A month of money, from nothing."""
    me = Walker(browser, url)
    for step in (begin, spends, moves, changes, makes, owns, stays):
        print(" ", step.__name__, flush=True)
        step(me)
    me.close()


def loses_key(me: Walker, file: Path, code: str) -> None:
    """The browser lost the key: the ledger stays, and the backup opens in its place."""
    me.page.evaluate(LOSE_KEY)
    me.page.reload()
    me.says("The key to your ledger is missing")
    me.press("I have a backup file")
    me.restore(file, code)
    me.says("1,581 €")
    me.page.reload()
    me.says("1,581 €")
    kept = me.page.evaluate("indexedDB.databases().then(all => all.map(one => one.name))")
    assert any("unopened" in name for name in kept), kept
    # that the ledger couldn't be opened is something the app has to complain of
    me.complaints = [text for text in me.complaints if "could not be opened" not in text]
    me.close()


def back(browser: Browser, url: str, samples: Path) -> None:
    """A backup, there and back."""
    me = Walker(browser, url)
    begin(me)
    second = me.open()
    second.get_by_text("Trebris is already open").wait_for()
    second.close()
    me.go(4)
    me.press("Save a backup")
    me.page.locator(".code span").nth(5).wait_for()
    code = " ".join(me.page.locator(".code span").all_inner_texts())
    me.page.locator(".check input").check()
    with me.page.expect_download() as download, tempfile.TemporaryDirectory() as folder:
        me.press("Save a backup")
        file = Path(folder, "backup.txt")
        download.value.save_as(file)
        assert "Blue" not in file.read_text(encoding="utf-8"), "the backup can be read"
        me.closed()
        # the app makes no new code for the next backup
        me.press("Save a backup")
        me.page.locator(".code span").nth(5).wait_for()
        assert " ".join(me.page.locator(".code span").all_inner_texts()) == code
        me.close()

        other = Walker(browser, url)
        other.press("I have a backup file")
        for wrong, said in ((CODE, "That code doesn't open this file."), (code[:-1] + "?", "mistake in the code")):
            other.restore(file, wrong)
            other.says(said)
        other.restore(file, code.lower().replace(" ", ""))
        other.says("1,581 €")
        other.page.reload()
        other.says("1,581 €")
        loses_key(other, file, code)

    third = Walker(browser, url)
    third.press("I have a backup file")
    with third.page.expect_file_chooser() as chooser:
        third.page.locator(".ask button.field").click()
    chooser.value.set_files(Path(__file__))
    third.says("That isn't a Trebris backup.")
    third.restore(samples / "sample.txt")
    third.says("302,189 €")
    third.close()


def screens(me: Walker) -> None:
    """Every screen and sheet, one after another."""
    page = me.page
    for at in range(5):
        me.go(at)
        me.fits(f"screen {at}")
    for part in range(4):
        me.go(1)
        page.locator(".sub button").nth(part).click()
        me.fits(f"money {part}")
    me.go(2)
    page.locator("tr.go:visible, button.row:visible").first.click()
    me.fits("a thing")
    page.locator(("nav" if me.is_phone() else "aside") + " .add").click()
    for kind in range(4):
        page.locator(".tabs button").nth(kind).click()
        me.fits(f"add {kind}")
    page.keyboard.press("Escape")
    me.closed()


def look(browser: Browser, url: str, samples: Path) -> None:
    """Every screen at every width."""
    for lang, file, scheme in (("en-GB", "sample.txt", "light"), ("gl-ES", "sample-gl.txt", "dark")):
        me = Walker(browser, url, lang=lang, scheme=scheme)
        for width in WIDTHS:
            me.page.set_viewport_size({"width": width, "height": 800})
            me.fits("the first time")
        me.page.locator(".start .link").last.click()
        me.restore(samples / file)
        me.page.locator(".app").wait_for()
        for width in WIDTHS:
            print(" ", lang, width, flush=True)
            me.page.set_viewport_size({"width": width, "height": 800})
            screens(me)
        me.close()


PARTS = {"keep": keep, "back": back, "look": look}


def main() -> int:
    """Run one part, or all of them side by side."""
    build, samples, *part = sys.argv[1:]
    if not part:
        runs = [subprocess.Popen([sys.executable, __file__, build, samples, name]) for name in PARTS]
        return max(run.wait() for run in runs)
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        PARTS[part[0]](browser, serve(Path(build)), Path(samples))
        browser.close()
    print(part[0], "passed", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
