/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.631006
+ Revised: 	2026/12/27 02:08:22.977709
*/

//! The app's state: the ledger, the settings and today. Screens read it freely and change it only through
//! [`App::change`] and [`App::set_prefs`], which also keep the change on the device.

use crate::Prefs;
use crate::keeping::{Shelf, Task, run};
use dioxus::prelude::*;
use trebris_clock::{now_ms, now_unix, today};
use trebris_ledger::{Book, Broken, Change, Date};

/// How far opening the ledger got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// Reading it.
    Reading,
    /// Open.
    Open,
    /// Another copy of the app has it.
    InUse,
    /// It is here and its key isn't.
    NoKey,
    /// Something in it was written by a later version.
    Newer,
    /// Anything else.
    Failed,
}

/// The handles every screen gets from the context. Copying it copies the handles, not the state.
#[derive(Clone, Copy, PartialEq)]
pub struct App {
    pub(crate) shelf: Shelf,
    prefs: Signal<Prefs>,
    today: Signal<Date>,
    now: Signal<i64>,
    keeper: Coroutine<Task>,
}

impl App {
    /// Opens the ledger and provides the state to every component below. Call it once, at the root.
    pub fn provide() -> Self {
        let shelf = Shelf {
            book: use_signal(Book::default),
            lines: use_signal(Vec::new),
            opening: use_signal(|| Opening::Reading),
            unsaved: use_signal(|| false),
            writing: use_signal(|| 0),
            cut: use_signal(|| false),
            locale: use_signal(String::new),
        };
        let app = Self {
            shelf,
            prefs: use_signal(Prefs::kept),
            today: use_signal(today),
            now: use_signal(now_unix),
            keeper: use_coroutine(move |tasks| run(tasks, shelf)),
        };
        use_context_provider(|| app)
    }

    /// The state, from any component under the root.
    #[must_use]
    pub fn get() -> Self {
        use_context()
    }

    /// The ledger.
    #[must_use]
    pub fn book(&self) -> ReadSignal<Book> {
        self.shelf.book.into()
    }

    /// The settings.
    #[must_use]
    pub fn prefs(&self) -> ReadSignal<Prefs> {
        self.prefs.into()
    }

    /// How far opening the ledger got.
    #[must_use]
    pub fn opening(&self) -> Opening {
        (self.shelf.opening)()
    }

    /// Whether something couldn't be kept on the device yet.
    #[must_use]
    pub fn is_unsaved(&self) -> bool {
        (self.shelf.unsaved)()
    }

    /// Whether a change isn't on the device yet. The app must not close then.
    #[must_use]
    pub fn is_writing(&self) -> bool {
        (self.shelf.writing)() > 0
    }

    /// Whether the end of the ledger's file was damaged, until the person has read it.
    #[must_use]
    pub fn is_cut(&self) -> bool {
        (self.shelf.cut)()
    }

    /// The person has read that the end was damaged.
    pub fn knows_of_cut(&self) {
        let mut cut = self.shelf.cut;
        cut.set(false);
    }

    /// Today where the person is.
    #[must_use]
    pub fn today(&self) -> Date {
        (self.today)()
    }

    /// The time in Unix seconds, renewed every minute, and when the app comes back to the front.
    #[must_use]
    pub fn now(&self) -> i64 {
        (self.now)()
    }

    /// Whether the ledger holds something a later version wrote.
    #[must_use]
    pub fn meets_newer(&self) -> bool {
        self.opening() == Opening::Newer
    }

    /// Looks at the clock and the calendar again: an app can stay open for days.
    pub fn tick(&self) {
        let mut clock = self.now;
        clock.set(now_unix());
        let mut shown = self.today;
        let now = today();
        if *shown.peek() != now {
            shown.set(now);
        }
    }

    /// Changes the ledger and keeps the change.
    ///
    /// # Errors
    /// The rules it breaks; nothing is changed then.
    pub fn change(&self, change: Change) -> Result<(), Vec<Broken>> {
        let Shelf {
            mut book,
            mut lines,
            mut writing,
            ..
        } = self.shelf;
        let device = self.prefs.peek().device.clone();
        let entry = book.write().accept(change, now_ms(), &device)?;
        let line = entry.to_line().map_err(|_| vec![Broken::Unwritable])?;
        lines.write().push(line.clone());
        writing += 1;
        self.keeper.send(Task::Keep(line));
        Ok(())
    }

    /// Tries to open the ledger again.
    pub fn try_again(&self) {
        self.keeper.send(Task::TryAgain);
    }

    /// The ledger's lines, for a backup.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.shelf.lines.peek().clone()
    }

    /// Goes on from the lines of a backup. A ledger that can't be opened is put aside for them, whole; one that has
    /// something in it is never replaced.
    ///
    /// # Errors
    /// How far opening them got, when they can't be used or kept; nothing is changed then.
    pub async fn restore(&self, lines: Vec<String>) -> Result<(), Opening> {
        crate::keeping::read(&lines)?;
        if !self.shelf.book.peek().is_empty() {
            return Err(Opening::InUse);
        }
        let (tell, told) = futures_channel::oneshot::channel();
        self.keeper.send(Task::Restore(lines, tell));
        match told.await {
            Ok(true) => Ok(()),
            _ => Err(Opening::Failed),
        }
    }

    /// Changes the settings and keeps them.
    pub fn set_prefs(&self, change: impl FnOnce(&mut Prefs)) {
        let mut prefs = self.prefs;
        change(&mut prefs.write());
        prefs.peek().keep();
    }
}
