/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.631006
+ Revised: 	2026/12/26 19:30:06.631006
*/

//! The app's state: the ledger, the settings and today. Screens read it freely and change it only through
//! [`App::change`] and [`App::set_prefs`], which also keep the change on the device.

use crate::Prefs;
use dioxus::prelude::*;
use futures_util::StreamExt;
use trebris_clock::{now_ms, today};
use trebris_ledger::{Book, Broken, Change, Date};
use trebris_storage::{Store, StoreError};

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
    book: Signal<Book>,
    prefs: Signal<Prefs>,
    opening: Signal<Opening>,
    today: Signal<Date>,
    unsaved: Signal<bool>,
    writer: Coroutine<String>,
}

/// Seconds between two tries at keeping a line the disk refused.
const TRY_AGAIN: &str = "setTimeout(() => dioxus.send(0), 1000);";

impl App {
    /// Opens the ledger and provides the state to every component below. Call it once, at the root.
    pub fn provide() -> Self {
        let book = use_signal(Book::default);
        let opening = use_signal(|| Opening::Reading);
        let unsaved = use_signal(|| false);
        let writer = use_coroutine(move |lines| run(lines, book, opening, unsaved));
        let app = Self {
            book,
            prefs: use_signal(Prefs::kept),
            opening,
            today: use_signal(today),
            unsaved,
            writer,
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
        self.book.into()
    }

    /// The settings.
    #[must_use]
    pub fn prefs(&self) -> ReadSignal<Prefs> {
        self.prefs.into()
    }

    /// How far opening the ledger got.
    #[must_use]
    pub fn opening(&self) -> Opening {
        (self.opening)()
    }

    /// Whether something couldn't be kept on the device yet.
    #[must_use]
    pub fn is_unsaved(&self) -> bool {
        (self.unsaved)()
    }

    /// Today where the person is.
    #[must_use]
    pub fn today(&self) -> Date {
        (self.today)()
    }

    /// Looks at the calendar again: an app can stay open for days.
    pub fn tick(&self) {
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
        let mut book = self.book;
        let device = self.prefs.peek().device.clone();
        let entry = book.write().accept(change, now_ms(), &device)?;
        let line = entry.to_line().map_err(|_| vec![Broken::Unwritable])?;
        self.writer.send(line);
        Ok(())
    }

    /// Changes the settings and keeps them.
    pub fn set_prefs(&self, change: impl FnOnce(&mut Prefs)) {
        let mut prefs = self.prefs;
        change(&mut prefs.write());
        prefs.peek().keep();
    }
}

/// Opens the store, reads the ledger, and then writes every line it is sent, in order.
async fn run(
    mut lines: UnboundedReceiver<String>,
    mut book: Signal<Book>,
    mut opening: Signal<Opening>,
    mut unsaved: Signal<bool>,
) {
    let (mut store, kept) = match Store::open().await {
        Ok(opened) => opened,
        Err(err) => {
            tracing::error!(%err, "the ledger could not be opened");
            opening.set(match err {
                StoreError::InUse => Opening::InUse,
                StoreError::NoKey => Opening::NoKey,
                _ => Opening::Failed,
            });
            return;
        }
    };
    match read(&kept) {
        Ok(read) => book.set(read),
        Err(trouble) => {
            opening.set(trouble);
            return;
        }
    }
    opening.set(Opening::Open);
    while let Some(line) = lines.next().await {
        while let Err(err) = store.add(&line).await {
            tracing::error!(%err, "a change could not be kept yet");
            unsaved.set(true);
            let _: Result<i32, _> = document::eval(TRY_AGAIN).recv().await;
        }
        if *unsaved.peek() {
            unsaved.set(false);
        }
    }
}

fn read(lines: &[String]) -> Result<Book, Opening> {
    let mut book = Book::default();
    for (at, line) in lines.iter().enumerate() {
        book.replay(line).map_err(|err| {
            tracing::error!(line = at + 1, %err, "a line can't be used");
            match err {
                trebris_ledger::EntryError::Newer(_) => Opening::Newer,
                trebris_ledger::EntryError::Damaged(_) => Opening::Failed,
            }
        })?;
    }
    Ok(book)
}
