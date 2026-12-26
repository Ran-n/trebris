/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:24:50.323972
+ Revised: 	2026/12/26 19:24:50.323972
*/

//! The log: what comes back after a restart, and what two devices agree on.

use crate::made::{book, event, moved, tag};
use trebris_ledger::{Book, CategoryId, Change, Entry, EventId, Key, Tag, TagId};

fn lines(entries: &[Entry]) -> Vec<String> {
    entries.iter().map(|entry| entry.to_line().expect("a line")).collect()
}

fn named(book: &Book, id: &str) -> Option<String> {
    book.tags().get(&TagId::new(id)).map(|tag: &Tag| tag.name.clone())
}

fn spend(id: &str, amount: &str) -> Change {
    Change::put(event(
        id,
        vec![moved("bank", "EUR", amount).sorted(CategoryId::new("train"))],
    ))
}

/// A start, and what a computer and a phone each wrote after it without hearing of the other.
fn two_devices() -> Vec<String> {
    let mut pc = Book::default();
    let start = book();
    let first = pc.accept(rows(&start), 1_000, "pc").expect("the start");
    let mut phone = pc.clone();
    let on_pc = [
        pc.accept(Change::put(tag("paris", "Paris")), 5_000, "pc")
            .expect("a name"),
        pc.accept(spend("a", "-10"), 6_000, "pc").expect("a payment"),
    ];
    let on_phone = [
        phone
            .accept(Change::put(tag("paris", "Paris, August")), 7_000, "phone")
            .expect("a later name"),
        phone.accept(spend("b", "-20"), 7_500, "phone").expect("a payment"),
    ];
    let all = std::iter::once(first).chain(on_pc).chain(on_phone);
    lines(&all.collect::<Vec<_>>())
}

fn rows(book: &Book) -> Change {
    Change {
        put: book.rows().collect(),
        drop: Vec::new(),
    }
}

fn replayed<'a>(lines: impl IntoIterator<Item = &'a String>) -> Book {
    let mut book = Book::default();
    for line in lines {
        book.replay(line).expect("a good line");
    }
    book
}

#[test]
fn the_lines_make_the_same_book_again() {
    let mut book = Book::default();
    let start = book.accept(rows(&self::book()), 1_000, "pc").expect("the start");
    let paid = book.accept(spend("a", "-10"), 2_000, "pc").expect("a payment");
    let gone = book
        .accept(Change::drop(Key::Event(EventId::new("a"))), 3_000, "pc")
        .expect("a removal");
    assert_eq!(replayed(&lines(&[start, paid, gone])), book);
    assert!(book.events().is_empty());
}

#[test]
fn devices_agree_whatever_order_the_lines_come_in() {
    let lines = two_devices();
    let straight = replayed(&lines);
    assert_eq!(replayed(lines.iter().rev()), straight);
    assert_eq!(replayed(lines.iter().chain(&lines)), straight);
    // both payments are kept, and of the two names the later one
    assert_eq!(straight.events().len(), 2);
    assert_eq!(named(&straight, "paris").as_deref(), Some("Paris, August"));
}

#[test]
fn a_late_change_does_not_bring_back_what_was_dropped() {
    let mut book = book();
    let old = book
        .clone()
        .accept(Change::put(tag("paris", "Old")), 2_000, "phone")
        .expect("a name");
    book.accept(Change::drop(Key::Tag(TagId::new("paris"))), 3_000, "pc")
        .expect("a removal");
    book.replay(&old.to_line().expect("a line")).expect("a good line");
    assert_eq!(named(&book, "paris"), None);
}

#[test]
fn a_clock_set_back_does_not_undo_what_comes_after() {
    let mut book = book();
    book.accept(Change::put(tag("paris", "First")), 9_000, "pc")
        .expect("a name");
    let later = book
        .accept(Change::put(tag("paris", "Second")), 10, "pc")
        .expect("a name");
    assert_eq!(later.stamp.at, 9_001);
    assert_eq!(named(&book, "paris").as_deref(), Some("Second"));
}

#[test]
fn a_refused_change_leaves_no_trace() {
    let mut book = book();
    let before = book.clone();
    assert!(book.accept(spend("a", "0"), 2_000, "pc").is_err());
    assert_eq!(book, before);
}

#[test]
fn a_missing_or_altered_line_is_noticed() {
    let lines = two_devices();
    assert!(replayed(&lines).gaps().is_empty());
    let without_one = lines.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, line)| line);
    assert_eq!(replayed(without_one).gaps(), ["pc"]);
    let altered: Vec<_> = lines.iter().map(|line| line.replace("\"Paris\"", "\"Rome\"")).collect();
    assert_eq!(replayed(&altered).gaps(), ["pc"]);
}
