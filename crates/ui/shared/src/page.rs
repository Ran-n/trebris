/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.925017
+ Revised: 	2026/12/27 02:08:23.013536
*/

//! What the page itself keeps an eye on.

use crate::{App, Theme};
use dioxus::prelude::*;

/// Escape closes what is on top. A second tap in the same place, on something else than the first, was meant for the
/// first: without this it would answer a question nobody has read. A press beside a dialog closes it.
const PAGE: &str = r"if (!window.trebrisPage) {
  window.trebrisPage = true;
  let last = { at: 0, x: 0, y: 0, on: null }, pressed = null;
  const close = () => [...document.querySelectorAll('[data-close]')].pop()?.click();
  addEventListener('keydown', e => { if (e.key === 'Escape') close(); });
  addEventListener('pointerdown', e => { pressed = e.target; }, true);
  addEventListener('click', e => {
    if (e.clientX === 0 && e.clientY === 0) return; // the keyboard
    const on = e.target.closest('button, a, input, select, label') ?? e.target, now = performance.now();
    const near = Math.hypot(e.clientX - last.x, e.clientY - last.y) < 24;
    if (near && now - last.at < 300 && on !== last.on) { e.stopPropagation(); e.preventDefault(); return; }
    last = { at: now, x: e.clientX, y: e.clientY, on };
    // a selection dragged out of the dialog ends here too, but it didn't begin here
    if (e.target.matches('[data-over]') && pressed === e.target) close();
  }, true);
  // what opens over the page takes the keyboard, and gives it back
  const before = [];
  new MutationObserver(changes => {
    for (const change of changes) {
      for (const node of change.addedNodes) if (node.matches?.('[data-over]')) {
        before.push(document.activeElement);
        (node.querySelector('[data-first]') ?? node.querySelector('input:not([type=date]), select, button:not([data-close])'))?.focus();
      }
      for (const node of change.removedNodes) if (node.matches?.('[data-over]')) before.pop()?.focus?.({ preventScroll: true });
    }
  }).observe(document.body, { childList: true, subtree: true });
}";

/// Sets the page up. Call it once, at the root.
pub fn use_page() {
    use_effect(|| {
        document::eval(PAGE);
    });
}

/// Puts the theme and the language on the page's root.
pub fn use_theme() {
    let app = App::get();
    use_effect(move || {
        let theme = match app.prefs().read().theme {
            Theme::System => "",
            Theme::Light => "light",
            Theme::Dark => "dark",
        };
        document::eval(&format!(
            "document.documentElement.className = '{theme}'; document.documentElement.lang = '{}'; window.trebrisBars?.();",
            app.lang().code()
        ));
    });
}

/// Moves the focus to the heading of each new screen, so a screen reader says it and the keyboard goes on from there.
/// The first is left alone.
pub fn use_heading<T: PartialEq + 'static>(view: Signal<T>) {
    let mut is_first = use_hook(|| CopyValue::new(true));
    use_effect(move || {
        view.read();
        if !is_first.replace(false) {
            document::eval(
                "requestAnimationFrame(() => [...document.querySelectorAll('main h1')].find(title => title.getClientRects().length)?.focus({ preventScroll: true }));",
            );
        }
    });
}

/// Two seconds after the start, when the first look for an update is due; every minute; and when the app is in front
/// again, because a phone stops the clock of one that isn't.
const BEAT: &str = "const beat = () => dioxus.send(0);
setTimeout(beat, 2000);
setInterval(beat, 60000);
document.addEventListener('visibilitychange', () => { if (!document.hidden) beat(); });
await new Promise(() => {});";

/// Looks at the clock and the calendar again and again: an app can stay open for days.
pub fn use_ticker() {
    let app = App::get();
    use_future(move || async move {
        let mut beat = document::eval(BEAT);
        while beat.recv::<i32>().await.is_ok() {
            app.tick();
        }
    });
}

/// The phone's status and navigation bars, which the app draws behind: keeps their sizes in `--bar-top` and
/// `--bar-bottom`, and their icons readable. `packaging/android/MainActivity.kt` answers for them; on every other target
/// `TrebrisBars` is missing and nothing happens.
const BARS: &str = "const bars = window.TrebrisBars;
if (bars && !window.trebrisBars) {
  const root = document.documentElement, night = matchMedia('(prefers-color-scheme:dark)');
  const fit = () => {
    root.style.setProperty('--bar-top', bars.top() + 'px');
    root.style.setProperty('--bar-bottom', bars.bottom() + 'px');
  };
  // on a phone the overview and the first screen begin with a navy panel, in both themes: while it is under the status
  // bar, the strip that keeps the page from showing through the clock is navy too
  window.trebrisBars = () => {
    const dark = root.className ? root.className === 'dark' : night.matches;
    const panel = matchMedia('(max-width:800px)').matches && document.querySelector('.lead, .start .art');
    const navy = panel && panel.getBoundingClientRect().bottom > bars.top();
    if (navy) root.style.setProperty('--bar-fill', 'var(--navy)'); else root.style.removeProperty('--bar-fill');
    bars.icons(!dark && !navy, !dark);
  };
  addEventListener('trebrisbars', () => { fit(); window.trebrisBars(); });
  addEventListener('scroll', window.trebrisBars, { passive: true });
  night.addEventListener('change', window.trebrisBars);
  new MutationObserver(window.trebrisBars).observe(document.body, { childList: true, subtree: true });
  fit(); window.trebrisBars();
}";

/// Fits the page between the phone's bars. Call it once, at the root.
pub fn use_bars() {
    use_effect(|| {
        document::eval(BARS);
    });
}
