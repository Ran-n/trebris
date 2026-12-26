/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:24:50.368231
+ Revised: 	2026/12/26 19:24:50.368231
*/

//! The log's format. These lines were written by the first version and may never change: a change that breaks one
//! breaks people's books.

use crate::made::{account, asset, book, dec, event, home, moved, purchase};
use trebris_ledger::{AccountKind, AssetKind, Book, CategoryId, Change, EntryError, EventId, Key, TagId};

fn line(change: Change) -> String {
    let mut book = book();
    let entry = book.accept(change, 1_766_770_000_000, "phone").expect("a sound change");
    entry.to_line().expect("a line")
}

const PAYMENT: &str = r#"{"v":1,"at":1766770000000,"device":"phone","seq":1,"put":[{"event":{"id":"e","on":"2026-08-10","title":"Airport train","tags":["paris"],"postings":[{"account":"bank","asset":"EUR","amount":"-30.91","category":"train"}]}}]}"#;
const PURCHASE: &str = r#"{"v":1,"at":1766770000000,"device":"phone","seq":1,"put":[{"event":{"id":"e","on":"2026-08-10","postings":[{"account":"bank","asset":"EUR","amount":"-36000","exchange":1},{"account":"mortgage","asset":"EUR","amount":"-144000","exchange":1},{"account":"things","asset":"flat","amount":"1","exchange":1}]}}]}"#;
const HELD: &str = r#"{"v":1,"at":1766770000000,"device":"phone","seq":1,"put":[{"asset":{"id":"GBP","name":"GBP","decimals":2,"kind":"currency"}},{"asset":{"id":"studio","name":"studio","decimals":6,"kind":"property","about":{"used_as":"home"}}},{"account":{"id":"wallet","kind":"cash","name":"wallet"}}]}"#;
const DROPPED: &str =
    r#"{"v":1,"at":1766770000000,"device":"phone","seq":1,"drop":[{"tag":"paris"},{"category":"train"}]}"#;

#[test]
fn lines_are_written_as_the_first_version_wrote_them() {
    let mut paid = event(
        "e",
        vec![moved("bank", "EUR", "-30.91").sorted(CategoryId::new("train"))],
    );
    paid.title = "Airport train".into();
    paid.tags.insert(TagId::new("paris"));
    assert_eq!(line(Change::put(paid)), PAYMENT);
    assert_eq!(line(Change::put(event("e", purchase()))), PURCHASE);
    let held = Change::put(asset("GBP", 2, AssetKind::Currency))
        .and(asset("studio", 6, home()))
        .and(account("wallet", AccountKind::Cash));
    assert_eq!(line(held), HELD);
    let dropped = Change::drop(Key::Tag(TagId::new("paris"))).without(Key::Category(CategoryId::new("train")));
    assert_eq!(line(dropped), DROPPED);
}

#[test]
fn lines_of_the_first_version_can_be_read() {
    for line in [PAYMENT, PURCHASE, HELD, DROPPED] {
        book().replay(line).unwrap_or_else(|err| panic!("{err}: {line}"));
    }
    let mut book = book();
    book.replay(PAYMENT).expect("a good line");
    assert_eq!(book.events()[&EventId::new("e")].postings[0].amount, dec("-30.91"));
}

#[test]
fn a_later_format_says_so_and_a_damaged_line_too() {
    let newer = Book::default().replay(r#"{"v":2,"something":"else"}"#);
    assert!(matches!(newer, Err(EntryError::Newer(2))));
    let cut_short = Book::default().replay(&PAYMENT[..60]);
    assert!(matches!(cut_short, Err(EntryError::Damaged(_))));
}
