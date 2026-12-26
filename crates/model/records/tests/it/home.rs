/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:01.507876
+ Revised: 	2026/12/26 21:10:18.072975
*/

//! Things and the loans that pay for them.

use crate::{Desk, bank, date, dec, eur};
use trebris_figures::{Values, holdings, own_part, standings};
use trebris_ledger::{
    AccountId, AccountKind, AssetId, AssetKind, Broken, Category, CategoryId, Change, Decimal, EventId, FlowKind,
    Place, Property, PropertyUse, Share, ShareForm,
};
use trebris_records::{
    Borrowed, Bought, INTEREST, LoanPayment, Payment, Piece, Sold, Sort, borrowed, bought, deleted_asset,
    deleted_event, metal, newest_first, next_payment, paid_loan, piece, price, sold, thing, things_account,
};

fn fund() -> AssetKind {
    AssetKind::Share(Share {
        isin: String::new(),
        form: ShareForm::Fund,
    })
}

fn buys(event: &str, amount: &str, cost: &str) -> Bought {
    Bought {
        event: EventId::new(event),
        on: date("2026-12-03"),
        asset: AssetId::new("fund"),
        amount: dec(amount),
        kept_in: AccountId::new("broker"),
        payment: Payment::From(bank()),
        cost: Some((dec(cost), eur())),
    }
}

fn worth(desk: &Desk, on: &str) -> Decimal {
    standings(&Values::new(&desk.book, eur()), &[date(on)])[0].worth()
}

/// Two and a half of a fund bought for 300 €.
fn with_fund() -> Desk {
    let mut desk = Desk::new();
    let (broker, is_new) = things_account(&desk.book, &fund(), ("broker", "Broker"));
    assert!(is_new);
    let bought = bought(buys("b", "2.5", "300"));
    let buy = Change::put(thing("fund", " World fund ", fund())).and(broker);
    desk.put(buy.and(bought));
    desk
}

#[test]
fn what_was_bought_is_worth_what_it_cost_until_a_price_says_more() {
    let mut desk = with_fund();
    assert!(
        !things_account(&desk.book, &fund(), ("x", "X")).1,
        "the second one goes to the same place"
    );
    assert_eq!(worth(&desk, "2026-12-03"), dec("1050"));
    let now = price(
        &AssetId::new("fund"),
        date("2026-12-20"),
        dec("2.5"),
        (dec("350"), eur()),
    );
    desk.put(Change::put(now.expect("a price")));
    let held = &holdings(&Values::new(&desk.book, eur()), date("2026-12-20"))[0];
    assert_eq!(
        (held.worth, held.cost.paid, held.one),
        (dec("350"), dec("300"), Some(dec("140")))
    );
}

#[test]
fn selling_changes_a_thing_back_into_money() {
    let mut desk = with_fund();
    let form = |amount| Sold {
        event: EventId::new("s"),
        on: date("2026-12-21"),
        asset: AssetId::new("fund"),
        amount: dec(amount),
        got: (dec("140"), eur()),
        into: bank(),
    };
    assert_eq!(sold(&desk.book, form("3")), None, "nobody sells more than there is");
    let sale = sold(&desk.book, form("1")).expect("a sale");
    desk.put(Change::put(sale));
    assert_eq!(
        trebris_records::balance_of(&desk.book, &bank(), &eur(), date("2026-12-21")),
        dec("840")
    );
    let lines = newest_first(&Values::new(&desk.book, eur()));
    assert_eq!(
        (&lines[0].sort, lines[0].amount),
        (&Sort::Sold(AssetId::new("fund")), dec("140"))
    );
    assert_eq!(
        (&lines[1].sort, lines[1].amount),
        (&Sort::Bought(AssetId::new("fund")), dec("-300"))
    );
}

#[test]
fn something_already_there_takes_no_money() {
    let mut desk = Desk::new();
    let (things, _) = things_account(&desk.book, &AssetKind::Other, ("things", "Things"));
    let form = Bought {
        kept_in: things.id.clone(),
        payment: Payment::LongAgo,
        ..buys("b", "1", "80")
    };
    desk.put(
        Change::put(thing("fund", "Guitar", AssetKind::Other))
            .and(things)
            .and(bought(form)),
    );
    assert_eq!(worth(&desk, "2026-12-03"), dec("1130"));
    let line = newest_first(&Values::new(&desk.book, eur())).remove(0);
    assert_eq!(
        (line.sort, line.amount),
        (Sort::Opening(Some(AssetId::new("fund"))), dec("80"))
    );
}

#[test]
fn a_gift_costs_nothing() {
    let mut desk = Desk::new();
    let (things, _) = things_account(&desk.book, &AssetKind::Other, ("things", "Things"));
    let form = Bought {
        kept_in: things.id.clone(),
        cost: None,
        ..buys("b", "1", "0")
    };
    desk.put(
        Change::put(thing("fund", "Ring", AssetKind::Other))
            .and(things)
            .and(bought(form)),
    );
    assert_eq!(worth(&desk, "2026-12-03"), dec("1050"));
}

#[test]
fn a_piece_of_metal_follows_the_price_of_a_gram() {
    let mut desk = Desk::new();
    let gold = metal("gold", "Gold");
    let kind = piece(Piece {
        metal: gold.id.clone(),
        weight_g: dec("10"),
        purity: dec("0.5"),
        is_certified: false,
    });
    let (things, _) = things_account(&desk.book, &kind, ("things", "Things"));
    let gram = price(&gold.id, date("2026-12-03"), Decimal::ONE, (dec("100"), eur())).expect("a price");
    let form = Bought {
        kept_in: things.id.clone(),
        payment: Payment::LongAgo,
        ..buys("b", "2", "500")
    };
    let change = Change::put(gold)
        .and(thing("fund", "Old rings", kind))
        .and(things)
        .and(gram)
        .and(bought(form));
    desk.put(change);
    assert_eq!(
        worth(&desk, "2026-12-03"),
        dec("1900"),
        "two of 10 g at 50 %, raw at 85 %: 850"
    );
}

fn with_home() -> Desk {
    let mut desk = Desk::new();
    let kind = AssetKind::Property(Property {
        address: String::new(),
        used_as: PropertyUse::Home,
        area_m2: None,
    });
    let (things, _) = things_account(&desk.book, &kind, ("things", "Things"));
    let form = Bought {
        asset: AssetId::new("flat"),
        kept_in: things.id.clone(),
        payment: Payment::LongAgo,
        ..buys("b", "1", "180000")
    };
    desk.put(
        Change::put(thing("flat", "My flat", kind))
            .and(things)
            .and(bought(form)),
    );
    let loan = Borrowed {
        ids: (AccountId::new("loan"), EventId::new("o9")),
        name: "Mortgage".into(),
        pays_for: AssetId::new("flat"),
        owed: (dec("120000"), eur()),
        yearly_rate: dec("2.4"),
        ends_on: date("2046-12-01"),
        payment_day: 1,
    };
    desk.put(borrowed(loan, date("2026-12-03")));
    desk
}

#[test]
fn paying_a_loan_splits_into_what_is_paid_off_and_what_it_costs() {
    let mut desk = with_home();
    let loan = AccountId::new("loan");
    let next = next_payment(&desk.book, &loan, &eur(), date("2026-12-03")).expect("a payment");
    assert_eq!((next.on, next.interest), (date("2027-01-01"), dec("240")));
    let form = LoanPayment {
        event: EventId::new("p"),
        on: next.on,
        total: next.interest + next.paid_off,
        interest: next.interest,
        currency: eur(),
        from: bank(),
        loan: loan.clone(),
    };
    let before = worth(&desk, "2026-12-31");
    desk.put(paid_loan(&desk.book, form, "Interest"));
    assert_eq!(
        worth(&desk, "2027-01-01"),
        before - dec("240"),
        "only the interest makes anybody poorer"
    );
    let values = Values::new(&desk.book, eur());
    let line = newest_first(&values).remove(0);
    assert_eq!((&line.sort, &line.account), (&Sort::LoanPaid(loan), &bank()));
    assert_eq!(line.amount, -(next.interest + next.paid_off));
    let part = own_part(&values, &AssetId::new("flat"), date("2026-12-03")).expect("a part");
    assert_eq!(part.round_dp(4), dec("0.3333"));
    let interest = trebris_ledger::CategoryId::new(INTEREST);
    assert_eq!(desk.book.categories()[&interest].name, "Interest");
}

#[test]
fn a_thing_goes_with_all_that_was_about_it() {
    let mut desk = with_home();
    assert_eq!(
        deleted_asset(&desk.book, &AssetId::new("flat")),
        None,
        "a loan still pays for it"
    );
    let now = price(&AssetId::new("fund"), date("2026-12-20"), dec("1"), (dec("9"), eur()));
    let (broker, _) = things_account(&desk.book, &fund(), ("broker", "Broker"));
    desk.put(
        Change::put(thing("fund", "Fund", fund()))
            .and(broker)
            .and(bought(buys("f", "1", "8")))
            .and(now.expect("a price")),
    );
    let gone = deleted_asset(&desk.book, &AssetId::new("fund")).expect("nothing needs it");
    desk.put(gone);
    assert!(!desk.book.assets().contains_key(&AssetId::new("fund")) && desk.book.prices().is_empty());
    assert_eq!(
        trebris_records::balance_of(&desk.book, &bank(), &eur(), date("2026-12-31")),
        dec("1000")
    );
}

#[test]
fn a_thing_goes_with_the_only_event_that_brought_it() {
    let mut desk = with_fund();
    let gone = deleted_event(&desk.book, &EventId::new("b")).expect("nothing holds it");
    desk.put(gone);
    assert!(!desk.book.assets().contains_key(&AssetId::new("fund")));
    assert_eq!(worth(&desk, "2026-12-31"), dec("1050"));
    let desk = with_home();
    assert_eq!(
        deleted_event(&desk.book, &EventId::new("b")),
        None,
        "a loan pays for it"
    );
}

#[test]
fn a_thing_never_goes_below_nothing_on_any_day() {
    let mut desk = with_fund();
    let sells = |event: &str, on: &str| Sold {
        event: EventId::new(event),
        on: date(on),
        asset: AssetId::new("fund"),
        amount: dec("2.5"),
        got: (dec("140"), eur()),
        into: bank(),
    };
    let late = sold(&desk.book, sells("s1", "2026-12-20")).expect("a sale");
    desk.put(Change::put(late));
    let short = [Broken::MoreThanThereWas(AssetId::new("fund"))];
    let early = sold(&desk.book, sells("s2", "2026-12-10")).expect("there is enough that day");
    assert_eq!(desk.book.check(&Change::put(early)), short);
    let without_buying = deleted_event(&desk.book, &EventId::new("b")).expect("a change");
    assert_eq!(desk.book.check(&without_buying), short);
}

#[test]
fn interest_goes_to_the_category_the_person_has_and_counts_as_spent() {
    let mut desk = with_home();
    let own = Category {
        id: CategoryId::new("mine"),
        name: "interest".into(),
        icon: String::new(),
        place: Place::Top(FlowKind::Spending),
    };
    desk.put(Change::put(own.clone()));
    let form = LoanPayment {
        event: EventId::new("p"),
        on: date("2027-01-01"),
        total: dec("500"),
        interest: dec("240"),
        currency: eur(),
        from: bank(),
        loan: AccountId::new("loan"),
    };
    desk.put(paid_loan(&desk.book, form, "Interest"));
    let line = newest_first(&Values::new(&desk.book, eur())).remove(0);
    assert_eq!(line.category(), Some(&own.id));
    assert_eq!(line.cost, Some((own.id, dec("-240"))));
    let past = trebris_figures::paid_so_far(&desk.book, &AccountId::new("loan"));
    assert_eq!((past[0].interest, past[0].paid_off), (dec("240"), dec("260")));
}

#[test]
fn where_things_are_kept_cannot_be_deleted_with_them() {
    let desk = with_home();
    let kept_in = desk
        .book
        .accounts()
        .values()
        .find(|account| account.kind == AccountKind::Things);
    assert!(!trebris_records::is_unused(&desk.book, &kept_in.expect("a place").id));
}
