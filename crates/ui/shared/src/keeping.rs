/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:19.631697
+ Revised: 	2026/12/26 23:27:54.094556
*/

//! Keeping the ledger: opening it when the app starts, and then writing every change in order.

use crate::Opening;
use dioxus::prelude::*;
use futures_channel::oneshot::Sender;
use futures_util::StreamExt;
use trebris_ledger::{Book, EntryError};
use trebris_storage::{Store, StoreError};

/// What the keeper is asked to do.
#[derive(Debug)]
pub(crate) enum Task {
    /// Write a line.
    Keep(String),
    /// Open the ledger again.
    TryAgain,
    /// Go on from these lines, and say whether they were kept.
    Restore(Vec<String>, Sender<bool>),
}

/// The ledger, and how it is doing.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Shelf {
    pub book: Signal<Book>,
    /// Every line it is made of.
    pub lines: Signal<Vec<String>>,
    pub opening: Signal<Opening>,
    pub unsaved: Signal<bool>,
    /// How many changes aren't on the disk yet.
    pub writing: Signal<u32>,
    /// Whether the file's end was damaged and cut off.
    pub cut: Signal<bool>,
    /// The system's language and country.
    pub locale: Signal<String>,
}

/// Seconds between two tries at keeping a line the disk refused.
const TRY_AGAIN: &str = "setTimeout(() => dioxus.send(0), 1000);";

/// Opens the store and reads the ledger, and then does what it is asked, in order.
pub(crate) async fn run(mut tasks: UnboundedReceiver<Task>, mut shelf: Shelf) {
    let locale = document::eval("return navigator.language ?? '';")
        .join::<String>()
        .await;
    shelf.locale.set(locale.unwrap_or_default());
    let mut store = open(shelf).await;
    while let Some(task) = tasks.next().await {
        match (task, &mut store) {
            (Task::Keep(line), Some(store)) => {
                keep(store, shelf, &[line]).await;
                shelf.writing -= 1;
            }
            (Task::Restore(lines, told), store) => {
                let is_kept = restore(store, shelf, lines).await;
                // whoever asked may be gone
                let _ = told.send(is_kept);
            }
            (Task::TryAgain, none @ None) => *none = open(shelf).await,
            (Task::Keep(_), None) | (Task::TryAgain, Some(_)) => {}
        }
    }
}

async fn open(mut shelf: Shelf) -> Option<Store> {
    shelf.opening.set(Opening::Reading);
    let opened = Store::open().await.map_err(|err| {
        tracing::error!(%err, "the ledger could not be opened");
        match err {
            StoreError::InUse => Opening::InUse,
            StoreError::NoKey => Opening::NoKey,
            err if err.is_newer() => Opening::Newer,
            _ => Opening::Failed,
        }
    });
    match opened.and_then(|(store, lines)| Ok((store, read(&lines)?, lines))) {
        Ok((store, book, lines)) => {
            shelf.book.set(book);
            shelf.lines.set(lines);
            shelf.cut.set(store.was_cut());
            shelf.opening.set(Opening::Open);
            Some(store)
        }
        Err(trouble) => {
            shelf.opening.set(trouble);
            None
        }
    }
}

/// Goes on from `lines`: in the open ledger, which is empty, or in a new one that takes the place of one that can't be
/// opened. Answers whether they are on the disk; if not, nothing changed.
async fn restore(store: &mut Option<Store>, mut shelf: Shelf, lines: Vec<String>) -> bool {
    let Ok(book) = read(&lines) else { return false };
    let kept = match store {
        Some(store) => store.add(&lines).await,
        None => Store::begin_again(&lines).await.map(|fresh| *store = Some(fresh)),
    };
    if let Err(err) = kept {
        tracing::error!(%err, "the backup could not be kept");
        return false;
    }
    shelf.book.set(book);
    shelf.lines.set(lines);
    shelf.opening.set(Opening::Open);
    true
}

/// Writes `lines`, however often it takes.
async fn keep(store: &mut Store, mut shelf: Shelf, lines: &[String]) {
    while let Err(err) = store.add(lines).await {
        tracing::error!(%err, "a change could not be kept yet");
        shelf.unsaved.set(true);
        let _: Result<i32, _> = document::eval(TRY_AGAIN).recv().await;
    }
    if *shelf.unsaved.peek() {
        shelf.unsaved.set(false);
    }
}

/// The ledger those lines make.
pub(crate) fn read(lines: &[String]) -> Result<Book, Opening> {
    let mut book = Book::default();
    for (at, line) in lines.iter().enumerate() {
        book.replay(line).map_err(|err| {
            tracing::error!(line = at + 1, %err, "a line can't be used");
            match err {
                EntryError::Newer(_) => Opening::Newer,
                EntryError::Damaged(_) => Opening::Failed,
            }
        })?;
    }
    Ok(book)
}
