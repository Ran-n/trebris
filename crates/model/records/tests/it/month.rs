/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:04.494669
+ Revised: 	2026/12/26 21:10:18.173565
*/

//! A month of money: payments, income, moves, corrections and what repeats.

use crate::{Desk, bank, date, dec, eur, wallet};
use trebris_figures::{Values, coming};
use trebris_ledger::{AccountId, AccountKind, Change, EventId, Period, RecurringId, Tag, TagId};
use trebris_records::{
    Moved, Sort, Written, account, again, balance_of, corrected, deleted_account, deleted_event, is_unused, moved,
    newest_first, opened, repeating, reversed, stopped, written,
};

fn form(desk: &Desk, event: &str, category: &str, amount: &str) -> Written {
    Written {
        event: EventId::new(event),
        on: date("2026-12-10"),
        amount: dec(amount),
        currency: eur(),
        account: bank(),
        category: desk.category(category),
        title: String::new(),
        tags: [].into(),
    }
}

fn in_bank(desk: &Desk) -> trebris_ledger::Decimal {
    balance_of(&desk.book, &bank(), &eur(), date("2026-12-31"))
}

#[test]
fn a_payment_leaves_and_an_income_comes_in() {
    let mut desk = Desk::new();
    let fuel = form(&desk, "e1", "Car fuel", "52.40");
    desk.put(Change::put(written(&desk.book, fuel)));
    let salary = form(&desk, "e2", "Salary", "2000");
    desk.put(Change::put(written(&desk.book, salary)));
    assert_eq!(in_bank(&desk), dec("2947.60"));
    let values = Values::new(&desk.book, eur());
    let lines = newest_first(&values);
    assert_eq!(lines[0].sort, Sort::Received(desk.category("Salary")));
    assert_eq!(
        (lines[1].sort.clone(), lines[1].amount),
        (Sort::Spent(desk.category("Car fuel")), dec("-52.40"))
    );
    assert_eq!(lines[1].category(), Some(&desk.category("Car fuel")));
}

#[test]
fn changing_a_payment_keeps_what_the_form_does_not_show() {
    let mut desk = Desk::new();
    let paid = form(&desk, "e1", "Coffee", "3");
    let mut event = written(&desk.book, paid.clone());
    event.note = "with milk".into();
    desk.put(Change::put(event));
    let changed = Written {
        amount: dec("4"),
        title: " Two coffees ".into(),
        ..paid
    };
    desk.put(Change::put(written(&desk.book, changed)));
    let event = &desk.book.events()[&EventId::new("e1")];
    assert_eq!(
        (event.note.as_str(), event.title.as_str()),
        ("with milk", "Two coffees")
    );
    assert_eq!(in_bank(&desk), dec("996"));
}

#[test]
fn a_move_is_no_spending() {
    let mut desk = Desk::new();
    let form = Moved {
        event: EventId::new("m"),
        on: date("2026-12-05"),
        amount: dec("100"),
        currency: eur(),
        from: bank(),
        to: wallet(),
    };
    desk.put(Change::put(moved(&desk.book, form)));
    assert_eq!(
        balance_of(&desk.book, &wallet(), &eur(), date("2026-12-05")),
        dec("150")
    );
    let values = Values::new(&desk.book, eur());
    let line = &newest_first(&values)[0];
    assert_eq!(
        (&line.account, &line.sort, line.amount),
        (&bank(), &Sort::Moved(wallet()), dec("100"))
    );
    assert!(line.touches(&bank()) && line.touches(&wallet()) && !line.touches(&AccountId::new("other")));
    let days = date("2026-12-01")..=date("2026-12-31");
    assert!(trebris_figures::flows(&values, &days).is_empty());
}

#[test]
fn a_balance_is_set_right_by_the_difference() {
    let mut desk = Desk::new();
    let right = |desk: &Desk, there_is| corrected(&desk.book, "k", date("2026-12-20"), (bank(), eur(), dec(there_is)));
    assert_eq!(right(&desk, "1000"), None);
    let event = right(&desk, "980.5").expect("a correction");
    desk.put(Change::put(event));
    assert_eq!(in_bank(&desk), dec("980.5"));
    let line = newest_first(&Values::new(&desk.book, eur())).remove(0);
    assert_eq!((line.sort, line.amount), (Sort::Corrected, dec("-19.5")));
}

#[test]
fn what_repeats_comes_back_until_it_is_done() {
    let mut desk = Desk::new();
    let rent = form(&desk, "e1", "Rent received", "520");
    let event = written(&desk.book, rent);
    let more = repeating("r", &event, "Rent", Period::Month).expect("it has a category");
    desk.put(more.put.into_iter().fold(Change::put(event), Change::and));
    let due = coming(&desk.book, date("2027-01-31"));
    assert_eq!(due.len(), 1, "the first time is done: {due:?}");
    assert_eq!((due[0].on, due[0].amount), (date("2027-01-10"), dec("520")));
    let done = again(&desk.book, &due[0], &EventId::new("e2"), date("2027-01-12")).expect("it is known");
    desk.put(done);
    assert_eq!(desk.book.done().len(), 2);
    assert!(coming(&desk.book, date("2027-01-31")).is_empty());
    assert!(desk.book.recurring().contains_key(&RecurringId::new("r")));
    assert!(!is_unused(&desk.book, &bank()));
}

#[test]
fn a_tagged_payment_carries_its_tag() {
    let mut desk = Desk::new();
    let tag = Tag {
        id: TagId::new("paris"),
        name: "Paris 2026".into(),
    };
    desk.put(Change::put(tag.clone()));
    let mut paid = form(&desk, "e1", "Hotels", "300");
    paid.tags.insert(tag.id.clone());
    desk.put(Change::put(written(&desk.book, paid)));
    let values = Values::new(&desk.book, eur());
    let flows = trebris_figures::of_tag(&values, &tag.id);
    assert_eq!(
        flows.iter().map(|flow| flow.amount).sum::<trebris_ledger::Decimal>(),
        dec("300")
    );
}

#[test]
fn only_an_account_nobody_used_can_go() {
    let mut desk = Desk::new();
    let old = AccountId::new("old");
    let opening = opened("o3", date("2026-12-01"), (old.clone(), eur(), dec("5")));
    desk.put(Change::put(account("old", AccountKind::Bank, " Old ")).and(opening));
    assert_eq!(desk.book.accounts()[&old].name, "Old");
    assert!(is_unused(&desk.book, &old));
    desk.put(deleted_account(&desk.book, &old));
    assert!(!desk.book.accounts().contains_key(&old) && !desk.book.events().contains_key(&EventId::new("o3")));
}

#[test]
fn deleting_a_payment_makes_it_due_again_and_can_be_taken_back() {
    let mut desk = Desk::new();
    let paid = form(&desk, "e1", "Rent", "400");
    let event = written(&desk.book, paid);
    let more = repeating("r", &event, "Rent", Period::Month).expect("it has a category");
    desk.put(more.put.into_iter().fold(Change::put(event), Change::and));
    let before: Vec<_> = desk.book.rows().collect();
    let gone = deleted_event(&desk.book, &EventId::new("e1")).expect("nothing holds it");
    let back = reversed(&desk.book, &gone);
    desk.put(gone);
    assert_eq!(in_bank(&desk), dec("1000"));
    assert_eq!(coming(&desk.book, date("2026-12-31")).len(), 1, "it is due again");
    desk.put(back);
    assert_eq!(desk.book.rows().collect::<Vec<_>>(), before);
}

#[test]
fn taking_back_something_new_drops_it_and_something_changed_restores_it() {
    let mut desk = Desk::new();
    let first = form(&desk, "e1", "Coffee", "3");
    let add = Change::put(written(&desk.book, first.clone()));
    let back = reversed(&desk.book, &add);
    desk.put(add);
    let dearer = Written {
        amount: dec("9"),
        ..first
    };
    let change = Change::put(written(&desk.book, dearer));
    let as_it_was = reversed(&desk.book, &change);
    desk.put(change);
    desk.put(as_it_was);
    assert_eq!(in_bank(&desk), dec("997"));
    desk.put(back);
    assert_eq!(in_bank(&desk), dec("1000"));
}

#[test]
fn what_repeats_by_mistake_goes_whole() {
    let mut desk = Desk::new();
    let paid = form(&desk, "e1", "Rent", "400");
    let event = written(&desk.book, paid);
    let more = repeating("r", &event, "Rent", Period::Month).expect("it has a category");
    desk.put(more.put.into_iter().fold(Change::put(event), Change::and));
    desk.put(deleted_event(&desk.book, &EventId::new("e1")).expect("nothing holds it"));
    let dues = coming(&desk.book, date("2027-02-28"));
    assert_eq!(dues.len(), 3);
    let later = stopped(&desk.book, &dues[1]).expect("a change");
    desk.put(later);
    assert_eq!(
        coming(&desk.book, date("2027-02-28")),
        dues[..1],
        "the first is still due"
    );
    desk.put(stopped(&desk.book, &dues[0]).expect("a change"));
    assert!(desk.book.recurring().is_empty() && desk.book.done().is_empty());
}
