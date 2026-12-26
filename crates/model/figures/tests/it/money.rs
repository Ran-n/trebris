/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.780904
+ Revised: 	2026/12/26 19:35:42.780904
*/

//! Income, spending, categories, tags, months, and money that repeats.

use crate::life::{Life, day, dec, empty, money, on};
use trebris_figures::{
    Forecast, Month, by_category, by_day, coming, flows, inside, month_flows, months_until, of_tag, usual,
};
use trebris_ledger::{
    AccountId, AssetId, CategoryId, Change, Decimal, Done, EventId, EventKind, Period, Recurring, RecurringId, TagId,
};

fn year() -> Life {
    let mut life = empty();
    let spend = |life: &mut Life, when: &str, amount: &str, category: &str, tags: &[&str]| {
        life.event(
            when,
            EventKind::Happened,
            tags,
            vec![on(money("bank", amount), category)],
        );
    };
    life.happened("2026-07-01", vec![on(money("bank", "2000"), "salary")]);
    spend(&mut life, "2026-07-08", "-420", "holidays", &["paris"]);
    spend(&mut life, "2026-07-20", "-60", "fuel", &[]);
    life.happened("2026-08-01", vec![on(money("bank", "2000"), "salary")]);
    spend(&mut life, "2026-08-10", "-30.91", "train", &["paris"]);
    spend(&mut life, "2026-08-10", "-72.92", "food", &["paris"]);
    spend(&mut life, "2026-08-12", "-15", "transport", &[]);
    spend(&mut life, "2026-08-20", "10", "food", &[]);
    life.happened("2026-08-21", vec![money("bank", "-100"), money("wallet", "100")]);
    life
}

const JULY: Month = Month { year: 2026, month: 7 };

fn amounts<K>(totals: &[trebris_figures::Total<K>]) -> Vec<Decimal> {
    totals.iter().map(|total| total.amount).collect()
}

#[test]
fn categories_add_up_with_what_is_under_them() {
    let life = year();
    let flows = flows(&life.values(), &(day("2026-08-01")..=day("2026-08-31")));
    let spent = by_category(&flows);
    let names: Vec<_> = spent.iter().map(|total| total.of.as_str()).collect();
    assert_eq!(names, ["food", "transport"], "a salary and a move are no spending");
    assert_eq!(amounts(&spent), [dec("62.92"), dec("45.91")], "the refund is taken off");
    let parts = inside(&flows, &CategoryId::new("transport"));
    assert_eq!(parts[0].of, Some(CategoryId::new("train")));
    assert_eq!(parts[1].of, None);
    assert_eq!(amounts(&parts), [dec("30.91"), dec("15")]);
}

#[test]
fn a_tag_says_what_a_trip_cost_across_categories_and_months() {
    let life = year();
    let trip = of_tag(&life.values(), &TagId::new("paris"));
    let whole: Decimal = trip.iter().map(|flow| flow.amount).sum();
    assert_eq!(whole, dec("523.83"));
    assert_eq!(by_category(&trip).len(), 3);
    assert_eq!(
        by_day(&trip),
        [(day("2026-07-08"), dec("420")), (day("2026-08-10"), dec("103.83"))]
    );
}

#[test]
fn months_say_what_was_kept_and_what_is_usual() {
    let life = year();
    let flows = flows(&life.values(), &(day("2026-01-01")..=day("2026-12-31")));
    let months = month_flows(&flows, &[JULY, JULY.plus(1), JULY.plus(2)]);
    assert_eq!(months[0].kept(), dec("1520"));
    assert_eq!(months[1].spending, dec("108.83"));
    assert_eq!(months[2].kept(), Decimal::ZERO);
    let usual_in_september = usual(&flows, JULY.plus(2)).expect("two months before it");
    assert_eq!(
        usual_in_september.spending,
        dec("294.415"),
        "months before the first one don't count"
    );
    assert_eq!(usual(&flows, JULY), None);
}

#[test]
fn months_go_over_the_year_and_know_their_days() {
    let december = JULY.plus(5);
    assert_eq!(december.plus(1), Month { year: 2027, month: 1 });
    assert_eq!(JULY.plus(-7), Month { year: 2025, month: 12 });
    assert_eq!(JULY.until(december.plus(1)), 6);
    let leap = Month { year: 2028, month: 2 };
    assert_eq!(leap.last(), day("2028-02-29"));
    assert_eq!(JULY.back(3), [JULY.plus(-2), JULY.plus(-1), JULY]);
}

#[test]
fn steady_saving_reaches_a_goal() {
    let flat = Forecast {
        worth: dec("1000"),
        monthly: dec("100"),
        yearly_percent: dec("0"),
    };
    assert_eq!(flat.months(2), [dec("1000"), dec("1100"), dec("1200")]);
    assert_eq!(months_until(&flat, dec("1950")), Some(10));
    let growing = Forecast {
        yearly_percent: dec("12"),
        ..flat
    };
    assert_eq!(growing.months(2)[2], dec("1221.1"));
    let stuck = Forecast {
        monthly: dec("0"),
        ..flat
    };
    assert_eq!(months_until(&stuck, dec("1950")), None);
}

fn rent(first: &str, period: Period) -> Recurring {
    Recurring {
        id: RecurringId::new("rent"),
        name: "Rent".into(),
        account: AccountId::new("bank"),
        asset: AssetId::new("EUR"),
        category: CategoryId::new("salary"),
        party: None,
        about: None,
        every: 1,
        period,
        first_due_on: day(first),
        ends_on: None,
        amounts: [(day("2026-01-01"), dec("500")), (day("2026-03-01"), dec("520"))].into(),
    }
}

fn dues(life: &Life, until: &str) -> Vec<(String, Decimal)> {
    let coming = coming(&life.book, day(until));
    coming.into_iter().map(|due| (due.on.to_string(), due.amount)).collect()
}

fn due(on: &str, amount: &str) -> (String, Decimal) {
    (on.into(), dec(amount))
}

#[test]
fn repeating_money_is_due_until_an_event_fulfils_it() {
    let mut life = empty();
    life.put(rent("2026-01-31", Period::Month));
    let expected = [
        due("2026-01-31", "500"),
        due("2026-02-28", "500"),
        due("2026-03-31", "520"),
    ];
    assert_eq!(dues(&life, "2026-03-31"), expected);
    life.happened("2026-02-02", vec![on(money("bank", "500"), "salary")]);
    let done = Done {
        recurring: RecurringId::new("rent"),
        due_on: day("2026-01-31"),
        event: EventId::new("0001"),
    };
    life.book.accept(Change::put(done), 0, "test").expect("fulfilled");
    assert_eq!(dues(&life, "2026-03-31"), expected[1..]);
}

#[test]
fn weeks_and_leap_days_repeat_too() {
    let mut life = empty();
    life.put(rent("2026-12-24", Period::Week));
    assert_eq!(
        dues(&life, "2027-01-01"),
        [due("2026-12-24", "520"), due("2026-12-31", "520")]
    );
    life.put(rent("2028-02-29", Period::Year));
    assert_eq!(
        dues(&life, "2029-12-31"),
        [due("2028-02-29", "520"), due("2029-02-28", "520")]
    );
}
