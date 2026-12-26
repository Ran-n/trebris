/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.814157
+ Revised: 	2026/12/26 19:35:42.814157
*/

//! Worth, prices, cost and what moved them.

use crate::life::{Life, car_paid, day, dec, empty, eur, money, on, put, with_flat};
use trebris_figures::{Class, Step, StepKind, costs, holdings, own_part, standings, steps};
use trebris_ledger::{AssetId, Date, Decimal, EventKind};

fn worth(life: &Life, on: &str) -> Decimal {
    standings(&life.values(), &[day(on)])[0].worth()
}

fn one(life: &Life, asset: &str, on: &str) -> Option<Decimal> {
    life.values().one(&AssetId::new(asset), day(on))
}

fn step(kind: StepKind, amount: &str) -> Step {
    let amount = dec(amount);
    Step { kind, amount }
}

#[test]
fn a_flat_is_worth_its_price_minus_what_is_owed_for_it() {
    let mut life = with_flat();
    let before = &standings(&life.values(), &[day("2021-10-01")])[0];
    assert_eq!((before.owned, before.owed), (dec("184000"), dec("144000")));
    assert_eq!(before.classes[&Class::Property], dec("36000"));
    life.price("flat", "2026-12-01", "214000");
    let values = life.values();
    let days = [day("2021-09-30"), day("2021-10-01"), day("2026-12-01")];
    let worths: Vec<_> = standings(&values, &days)
        .iter()
        .map(trebris_figures::Standing::worth)
        .collect();
    assert_eq!(worths, [dec("40000"), dec("40000"), dec("74000")]);
    let own = own_part(&values, &AssetId::new("flat"), day("2026-12-01")).expect("a part");
    assert_eq!(own.round_dp(4), dec("0.3271"));
}

#[test]
fn a_price_holds_until_the_next_one_and_the_first_before_it() {
    let mut life = empty();
    life.price("fund", "2026-01-10", "100");
    life.price("fund", "2026-03-10", "120");
    assert_eq!(one(&life, "fund", "2025-01-01"), Some(dec("100")));
    assert_eq!(one(&life, "fund", "2026-03-09"), Some(dec("100")));
    assert_eq!(one(&life, "fund", "2026-03-10"), Some(dec("120")));
    assert_eq!(one(&life, "flat", "2026-03-10"), None);
}

#[test]
fn a_typed_price_drifts_by_its_yearly_percent() {
    let mut life = empty();
    life.price("car", "2024-01-01", "10000");
    life.drift("car", "2024-01-01", "-9");
    assert_eq!(one(&life, "car", "2024-01-01"), Some(dec("10000")));
    // 2024 has 366 days: 365 of them are a whole year
    assert_eq!(one(&life, "car", "2024-12-31"), Some(dec("9100")));
    assert_eq!(
        one(&life, "car", "2025-12-31").map(|worth| worth.round_dp(2)),
        Some(dec("8281"))
    );
    let half = one(&life, "car", "2024-07-01").expect("a price");
    assert_eq!(half.round_dp(2), dec("9551.23"), "182 days of 365");
}

#[test]
fn a_gold_bar_follows_gold_until_somebody_prices_it() {
    let mut life = empty();
    assert_eq!(one(&life, "bar", "2026-01-01"), None);
    life.price("AU", "2026-01-01", "118.60");
    assert_eq!(one(&life, "bar", "2026-01-01"), Some(dec("5929.40700")));
    life.price("bar", "2026-02-01", "6100");
    assert_eq!(one(&life, "bar", "2026-02-01"), Some(dec("6100")));
}

#[test]
fn a_foreign_price_goes_through_its_currency() {
    let mut life = empty();
    life.price("USD", "2026-01-01", "0.90");
    let in_dollars = trebris_ledger::Price {
        asset: AssetId::new("fund"),
        in_asset: AssetId::new("USD"),
        source: "market".into(),
        on: day("2026-01-02"),
        price: dec("200"),
    };
    life.put(in_dollars);
    assert_eq!(one(&life, "fund", "2026-01-02"), Some(dec("180")));
}

/// Twelve shares in three goes, and then five sold.
fn shares() -> Life {
    let mut life = empty();
    life.event("2026-01-01", EventKind::Opening, &[], vec![money("bank", "5000")]);
    for (when, count, paid) in [
        ("2026-01-10", "4", "-400"),
        ("2026-02-10", "4", "-440"),
        ("2026-03-10", "4", "-480"),
    ] {
        let fee = on(money("bank", "-1").exchanged(1), "fees");
        life.happened(
            when,
            vec![
                money("bank", paid).exchanged(1),
                put("broker", "fund", count).exchanged(1),
                fee,
            ],
        );
    }
    life
}

#[test]
fn each_purchase_keeps_its_cost_and_the_oldest_goes_first() {
    let mut life = shares();
    let paid = |life: &Life, on: Date| costs(&life.values(), on)[&AssetId::new("fund")].clone();
    let all = paid(&life, day("2026-03-10"));
    assert_eq!((all.paid, all.since), (dec("1320"), Some(day("2026-01-10"))));
    life.happened(
        "2026-04-01",
        vec![
            put("broker", "fund", "-5").exchanged(1),
            money("bank", "650").exchanged(1),
        ],
    );
    let rest = paid(&life, day("2026-04-01"));
    assert_eq!(
        (rest.paid, rest.since),
        (dec("810"), Some(day("2026-02-10"))),
        "three at 110 and four at 120"
    );
}

#[test]
fn a_move_between_accounts_keeps_the_cost() {
    let mut life = shares();
    life.happened(
        "2026-04-01",
        vec![put("broker", "fund", "-5"), put("things", "fund", "5")],
    );
    let cost = costs(&life.values(), day("2026-04-01"))[&AssetId::new("fund")].clone();
    assert_eq!(cost.paid, dec("1320"));
}

#[test]
fn holdings_say_what_was_paid_long_ago() {
    let mut life = empty();
    life.event(
        "2026-01-01",
        EventKind::Opening,
        &[],
        vec![car_paid(), money("bank", "100")],
    );
    life.price("car", "2026-01-01", "9800");
    let held = holdings(&life.values(), day("2026-01-01"));
    assert_eq!(held.len(), 1, "money is no holding");
    assert_eq!((held[0].worth, held[0].cost.paid), (dec("9800"), dec("17500")));
    assert_eq!(held[0].cost.since, Some(day("2020-01-01")));
}

#[test]
fn the_steps_add_up_to_the_whole_change() {
    let mut life = with_flat();
    life.price("flat", "2026-01-01", "200000");
    life.happened("2026-02-01", vec![on(money("bank", "3000"), "salary")]);
    life.happened("2026-02-02", vec![on(money("bank", "-800"), "food")]);
    let payment = vec![
        money("bank", "-300"),
        money("mortgage", "300"),
        on(money("bank", "-250"), "interest"),
    ];
    life.happened("2026-02-03", payment);
    life.happened(
        "2026-02-04",
        vec![
            money("bank", "-500").exchanged(1),
            put("broker", "fund", "5").exchanged(1),
        ],
    );
    life.price("fund", "2026-03-01", "110");
    life.price("flat", "2026-03-01", "204000");
    life.event("2026-03-02", EventKind::Correction, &[], vec![money("wallet", "20")]);
    let (from, to) = (day("2026-01-31"), day("2026-03-31"));
    let found = steps(&life.values(), from, to);
    let expected = [
        step(StepKind::Saved, "1650"),
        step(StepKind::LoanPaid, "300"),
        step(StepKind::Property, "4000"),
        step(StepKind::Markets, "50"),
        step(StepKind::Written, "20"),
    ];
    assert_eq!(found, expected);
    let sum: Decimal = found.iter().map(|step| step.amount).sum();
    assert_eq!(sum, worth(&life, "2026-03-31") - worth(&life, "2026-01-31"));
}

#[test]
fn what_other_currencies_gain_is_a_step_of_its_own() {
    let mut life = empty();
    life.price("USD", "2026-01-01", "0.90");
    life.event("2026-01-01", EventKind::Opening, &[], vec![put("bank", "USD", "1000")]);
    life.price("USD", "2026-02-01", "0.95");
    let found = steps(&life.values(), day("2026-01-15"), day("2026-02-15"));
    assert_eq!(found, [step(StepKind::Other, "50")]);
    assert_eq!(*life.values().main(), eur());
}
