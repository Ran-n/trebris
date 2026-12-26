/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:24:50.413504
+ Revised: 	2026/12/26 21:10:15.543134
*/

//! One test for every rule of `docs/data-model.md`.

use crate::made::{account, asset, book, broken, category, day, dec, event, home, mortgage, moved, purchase, tag};
use trebris_ledger::{
    AccountKind, AssetId, AssetKind, Broken, CardInfo, CardItem, CategoryId, Change, Done, Estimate, Event, EventId,
    EventKind, FlowKind, Goal, GoalId, GoalKind, Key, MetalForm, MetalItem, Paid, Period, Place, Posting, Price,
    Recurring, RecurringId, Share, ShareForm, TagId,
};

const SOUND: Vec<Broken> = Vec::new();

fn train() -> CategoryId {
    CategoryId::new("train")
}

fn price(asset: &str, in_asset: &str, figure: &str) -> Price {
    Price {
        asset: AssetId::new(asset),
        in_asset: AssetId::new(in_asset),
        source: trebris_ledger::BY_HAND.into(),
        on: day("2026-08-10"),
        price: dec(figure),
    }
}

fn rent() -> Recurring {
    Recurring {
        id: RecurringId::new("pass"),
        name: "Train pass".into(),
        account: trebris_ledger::AccountId::new("bank"),
        asset: AssetId::new("EUR"),
        category: train(),
        party: None,
        about: None,
        every: 1,
        period: Period::Month,
        first_due_on: day("2026-01-01"),
        ends_on: None,
        amounts: [(day("2026-01-01"), dec("-40"))].into(),
    }
}

#[test]
fn a_payment_a_move_and_a_mortgaged_flat_are_sound() {
    let paid = event("e1", vec![moved("bank", "EUR", "-30.91").sorted(train())]);
    let shifted = event("e2", vec![moved("bank", "EUR", "-200"), moved("online", "EUR", "200")]);
    let bought = event("e3", purchase());
    let monthly = event(
        "e4",
        vec![
            moved("bank", "EUR", "-287.48"),
            moved("mortgage", "EUR", "287.48"),
            moved("bank", "EUR", "-252").sorted(train()).about(AssetId::new("flat")),
        ],
    );
    assert_eq!(broken(&Change::put(paid).and(shifted).and(bought).and(monthly)), SOUND);
}

#[test]
fn an_event_needs_an_amount_and_none_may_be_zero() {
    assert_eq!(broken(&Change::put(event("e", vec![]))), [Broken::NoPostings]);
    let nothing = event("e", vec![moved("bank", "EUR", "0").sorted(train())]);
    assert_eq!(broken(&Change::put(nothing)), [Broken::ZeroAmount]);
}

#[test]
fn amounts_are_no_finer_than_the_smallest_step() {
    let too_fine = event("e", vec![moved("bank", "EUR", "-1.005").sorted(train())]);
    assert_eq!(
        broken(&Change::put(too_fine)),
        [Broken::TooManyDecimals(AssetId::new("EUR"))]
    );
    let padded = event("e", vec![moved("bank", "EUR", "-1.500").sorted(train())]);
    assert_eq!(broken(&Change::put(padded)), SOUND);
    let too_much = event("e", vec![moved("bank", "EUR", "-1000000000001").sorted(train())]);
    assert_eq!(broken(&Change::put(too_much)), [Broken::Senseless("amount")]);
}

#[test]
fn what_moves_adds_up_to_nothing_in_each_asset() {
    let lost = event("e", vec![moved("bank", "EUR", "-200"), moved("online", "EUR", "199")]);
    assert_eq!(
        broken(&Change::put(lost)),
        [Broken::MovesDontAddUp(AssetId::new("EUR"))]
    );
    let turned = event("e", vec![moved("bank", "EUR", "-200"), moved("online", "USD", "200")]);
    let both = [
        Broken::MovesDontAddUp(AssetId::new("EUR")),
        Broken::MovesDontAddUp(AssetId::new("USD")),
    ];
    assert_eq!(broken(&Change::put(turned)), both);
}

#[test]
fn an_exchange_takes_one_thing_and_gives_another() {
    let swap = |out: Posting, back: Posting| Change::put(event("e", vec![out.exchanged(1), back.exchanged(1)]));
    assert_eq!(
        broken(&swap(moved("bank", "EUR", "-100"), moved("bank", "USD", "108"))),
        SOUND
    );
    let one_sided = [Broken::OneSidedExchange(1)];
    assert_eq!(
        broken(&swap(moved("bank", "EUR", "-100"), moved("bank", "USD", "-108"))),
        one_sided
    );
    assert_eq!(
        broken(&swap(moved("bank", "EUR", "100"), moved("bank", "USD", "108"))),
        one_sided
    );
    assert_eq!(
        broken(&swap(moved("bank", "EUR", "-100"), moved("online", "EUR", "100"))),
        one_sided
    );
}

#[test]
fn a_fee_is_part_of_its_exchange_and_has_a_category() {
    let fee = moved("bank", "EUR", "-1").exchanged(1).sorted(train());
    let legs = vec![
        moved("bank", "EUR", "-100").exchanged(1),
        moved("bank", "USD", "108").exchanged(1),
        fee,
    ];
    assert_eq!(broken(&Change::put(event("e", legs))), SOUND);
}

#[test]
fn an_opening_stands_alone_and_may_say_what_was_paid() {
    let paid = Paid {
        amount: dec("180000"),
        asset: AssetId::new("EUR"),
        on: None,
    };
    let with_cost = Posting {
        paid: Some(paid),
        ..moved("things", "flat", "1")
    };
    let opening = Event {
        kind: EventKind::Opening,
        ..event("e", vec![moved("bank", "EUR", "4286.40"), with_cost.clone()])
    };
    assert_eq!(broken(&Change::put(opening.clone())), SOUND);
    let sorted = Event {
        postings: vec![moved("bank", "EUR", "10").sorted(train())],
        ..opening.clone()
    };
    assert_eq!(broken(&Change::put(sorted)), [Broken::NotAnOpening]);
    let correction = Event {
        kind: EventKind::Correction,
        ..opening
    };
    assert_eq!(broken(&Change::put(correction)), [Broken::NotAnOpening]);
    let flat = Broken::MovesDontAddUp(AssetId::new("flat"));
    assert_eq!(
        broken(&Change::put(event("e", vec![with_cost]))),
        [Broken::NotAnOpening, flat]
    );
}

#[test]
fn prices_are_above_zero_and_in_something_else() {
    assert_eq!(broken(&Change::put(price("flat", "EUR", "214000"))), SOUND);
    assert_eq!(
        broken(&Change::put(price("flat", "EUR", "0"))),
        [Broken::PriceNotPositive]
    );
    assert_eq!(
        broken(&Change::put(price("EUR", "EUR", "1"))),
        [Broken::PriceInItself(AssetId::new("EUR"))]
    );
}

#[test]
fn categories_have_two_levels_and_names_of_their_own() {
    let under = |parent: &str| Place::Under(CategoryId::new(parent));
    assert_eq!(broken(&Change::put(category("bus", under("transport")))), SOUND);
    assert_eq!(
        broken(&Change::put(category("night", under("train")))),
        [Broken::CategoryTooDeep]
    );
    // Transport can't go under its own Train, nor under itself
    assert_eq!(
        broken(&Change::put(category("transport", under("train")))),
        [Broken::CategoryTooDeep]
    );
    assert_eq!(
        broken(&Change::put(category("transport", under("transport")))),
        [Broken::CategoryTooDeep]
    );
    let mut again = category("again", Place::Top(FlowKind::Spending));
    again.name = " TRANSPORT ".into();
    assert_eq!(broken(&Change::put(again)), [Broken::NameTaken("TRANSPORT".into())]);
}

#[test]
fn a_tag_has_a_name_nobody_else_has() {
    assert_eq!(broken(&Change::put(tag("t", " "))), [Broken::NoName]);
    assert_eq!(
        broken(&Change::put(tag("t", "paris 2026"))),
        [Broken::NameTaken("paris 2026".into())]
    );
    assert_eq!(broken(&Change::put(tag("paris", "Paris, summer"))), SOUND);
}

#[test]
fn only_loans_have_terms_and_they_make_sense() {
    assert_eq!(
        broken(&Change::put(account("l", AccountKind::Loan))),
        [Broken::LoanTerms]
    );
    let bank = trebris_ledger::Account {
        kind: AccountKind::Bank,
        ..mortgage()
    };
    assert_eq!(broken(&Change::put(bank)), [Broken::LoanTerms]);
    let with = |change: fn(&mut trebris_ledger::Loan)| {
        let mut account = mortgage();
        change(account.loan.as_mut().expect("terms"));
        broken(&Change::put(account))
    };
    assert_eq!(
        with(|terms| terms.ends_on = terms.starts_on),
        [Broken::EndsBeforeItBegins]
    );
    assert_eq!(
        with(|terms| terms.ends_on = day("4046-01-01")),
        [Broken::Senseless("ends_on")],
        "a mistyped year"
    );
    assert_eq!(with(|terms| terms.payment_day = 32), [Broken::Senseless("payment_day")]);
    assert_eq!(with(|terms| terms.rates.clear()), [Broken::Senseless("rate")]);
}

#[test]
fn an_account_is_not_put_away_before_it_opens() {
    let mut shut = account("shut", AccountKind::Bank);
    (shut.opened_on, shut.archived_on) = (Some(day("2026-02-01")), Some(day("2026-01-01")));
    assert_eq!(broken(&Change::put(shut)), [Broken::EndsBeforeItBegins]);
}

#[test]
fn metal_weighs_something_and_is_made_of_a_metal() {
    let bar = |change: fn(&mut MetalItem)| {
        let mut item = MetalItem {
            metal: AssetId::new("AU"),
            form: MetalForm::Bar,
            weight_g: dec("50"),
            purity: dec("0.9999"),
            certifier: "Mint".into(),
            certificate_no: "7".into(),
            market_percent: dec("100"),
        };
        change(&mut item);
        broken(&Change::put(asset("bar", 0, AssetKind::MetalItem(item))))
    };
    assert_eq!(bar(|_| ()), SOUND);
    assert_eq!(
        bar(|item| item.metal = AssetId::new("EUR")),
        [Broken::Senseless("metal")]
    );
    assert_eq!(bar(|item| item.weight_g = dec("0")), [Broken::Senseless("weight")]);
    assert_eq!(bar(|item| item.purity = dec("1.01")), [Broken::Senseless("purity")]);
    assert_eq!(
        bar(|item| item.market_percent = dec("0")),
        [Broken::Senseless("market_percent")]
    );
}

#[test]
fn a_property_with_an_area_has_some() {
    let AssetKind::Property(mut flat) = home() else {
        unreachable!()
    };
    flat.area_m2 = Some(dec("0"));
    let flat = asset("flat", 6, AssetKind::Property(flat));
    assert_eq!(broken(&Change::put(flat)), [Broken::Senseless("area")]);
}

#[test]
fn a_copy_is_of_a_card() {
    let copy = CardItem {
        card: Some(AssetId::new("EUR")),
        ..CardItem::default()
    };
    assert_eq!(
        broken(&Change::put(asset("copy", 0, AssetKind::CardItem(copy)))),
        [Broken::Senseless("card")]
    );
}

#[test]
fn two_assets_never_share_what_the_world_names_them_by() {
    let fund = |id: &str, isin: &str| {
        let form = ShareForm::Fund;
        asset(
            id,
            4,
            AssetKind::Share(Share {
                isin: isin.into(),
                form,
            }),
        )
    };
    let twice = Change::put(fund("a", "IE00B4L5Y983")).and(fund("b", "IE00B4L5Y983"));
    assert_eq!(
        broken(&twice),
        [
            Broken::SameThing(AssetId::new("b")),
            Broken::SameThing(AssetId::new("a"))
        ]
    );
    assert_eq!(broken(&Change::put(fund("a", "")).and(fund("b", ""))), SOUND);
    let card = |id: &str, variant: &str| {
        let info = CardInfo {
            game: "Dragons".into(),
            set_code: "D1".into(),
            number: "4".into(),
            variant: variant.into(),
        };
        asset(id, 0, AssetKind::Card(info))
    };
    assert_eq!(broken(&Change::put(card("a", "")).and(card("b", ""))).len(), 2);
    assert_eq!(
        broken(&Change::put(card("a", "")).and(card("b", "first edition"))),
        SOUND
    );
}

#[test]
fn repeating_money_repeats_and_ends_after_it_begins() {
    let with = |change: fn(&mut Recurring)| {
        let mut row = rent();
        change(&mut row);
        broken(&Change::put(row))
    };
    assert_eq!(with(|_| ()), SOUND);
    assert_eq!(with(|row| row.every = 0), [Broken::Senseless("every")]);
    assert_eq!(with(|row| row.amounts.clear()), [Broken::NoPostings]);
    assert_eq!(
        with(|row| row.ends_on = Some(day("2025-12-31"))),
        [Broken::EndsBeforeItBegins]
    );
}

#[test]
fn an_event_fulfils_one_due_date() {
    let paid = event("e", vec![moved("bank", "EUR", "-40").sorted(train())]);
    let done = |due: &str| Done {
        recurring: RecurringId::new("pass"),
        due_on: day(due),
        event: EventId::new("e"),
    };
    let once = Change::put(rent()).and(paid).and(done("2026-08-01"));
    assert_eq!(broken(&once), SOUND);
    assert_eq!(broken(&once.and(done("2026-09-01"))), [Broken::FulfilledTwice]);
}

#[test]
fn a_goal_is_for_something() {
    let goal = Goal {
        id: GoalId::new("g"),
        name: String::new(),
        kind: GoalKind::Own(AssetId::new("boat")),
        target: dec("0"),
        due_on: None,
    };
    let boat = Broken::Missing(Key::Asset(AssetId::new("boat")));
    assert_eq!(
        broken(&Change::put(goal)),
        [boat, Broken::NoName, Broken::Senseless("target")]
    );
}

#[test]
fn nothing_goes_while_something_uses_it() {
    let mut book = book();
    let mut trip = event("e", vec![moved("bank", "EUR", "-30").sorted(train())]);
    trip.tags.insert(TagId::new("paris"));
    book.accept(Change::put(trip), 2_000, "pc").expect("a sound event");
    let used = [
        Key::Tag(TagId::new("paris")),
        Key::Category(train()),
        Key::Category(CategoryId::new("transport")),
        Key::Account(trebris_ledger::AccountId::new("bank")),
        Key::Asset(AssetId::new("EUR")),
        Key::Asset(AssetId::new("flat")),
    ];
    for key in used {
        assert_eq!(book.check(&Change::drop(key.clone())), [Broken::Missing(key)]);
    }
    // together with what used it, it may go
    let all = Change::drop(Key::Event(EventId::new("e"))).without(Key::Tag(TagId::new("paris")));
    assert_eq!(book.check(&all), SOUND);
}

#[test]
fn a_new_shape_of_an_asset_is_checked_against_its_past() {
    let mut book = book();
    let paid = event("e", vec![moved("bank", "EUR", "-0.50").sorted(train())]);
    book.accept(Change::put(paid), 2_000, "pc").expect("a sound event");
    let coarse = Change::put(asset("EUR", 0, AssetKind::Currency));
    assert_eq!(book.check(&coarse), [Broken::TooManyDecimals(AssetId::new("EUR"))]);
}

#[test]
fn a_drift_is_of_an_asset() {
    let drift = Estimate {
        asset: AssetId::new("car"),
        from: day("2026-01-01"),
        yearly_percent: dec("-9"),
    };
    assert_eq!(
        broken(&Change::put(drift)),
        [Broken::Missing(Key::Asset(AssetId::new("car")))]
    );
}
