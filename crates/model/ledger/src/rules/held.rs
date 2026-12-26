/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.653712
+ Revised: 	2026/12/26 21:10:15.486485
*/

//! Accounts, assets and prices.

use super::{Broken, named};
use crate::{Account, AccountKind, Asset, AssetKind, Book, Decimal, Loan, MetalItem, Price};

/// The most decimals an amount can carry without losing any.
const MOST_DECIMALS: u8 = 18;

/// A loan longer than this, in years, is a mistyped date.
const MOST_YEARS: i16 = 99;

pub(super) fn account(row: &Account, broken: &mut Vec<Broken>) {
    named(&row.name, broken);
    let is_loan = row.kind == AccountKind::Loan;
    broken.extend((is_loan != row.loan.is_some()).then_some(Broken::LoanTerms));
    let reversed = matches!((row.opened_on, row.archived_on), (Some(from), Some(to)) if to < from);
    broken.extend(reversed.then_some(Broken::EndsBeforeItBegins));
    if let Some(terms) = &row.loan {
        loan(terms, broken);
    }
}

fn loan(terms: &Loan, broken: &mut Vec<Broken>) {
    broken.extend((terms.ends_on <= terms.starts_on).then_some(Broken::EndsBeforeItBegins));
    let years = terms.ends_on.year() - terms.starts_on.year();
    broken.extend((years > MOST_YEARS).then_some(Broken::Senseless("ends_on")));
    broken.extend((!(1..=31).contains(&terms.payment_day)).then_some(Broken::Senseless("payment_day")));
    let sensible = |rate: &Decimal| *rate >= Decimal::ZERO && *rate < Decimal::ONE_HUNDRED;
    let has_rates = !terms.rates.is_empty() && terms.rates.values().all(sensible);
    broken.extend((!has_rates).then_some(Broken::Senseless("rate")));
}

pub(super) fn asset(book: &Book, row: &Asset, broken: &mut Vec<Broken>) {
    named(&row.name, broken);
    broken.extend((row.decimals > MOST_DECIMALS).then_some(Broken::Senseless("decimals")));
    match &row.kind {
        AssetKind::MetalItem(item) => metal(book, item, broken),
        AssetKind::CardItem(item) => {
            let is_card = |card| matches!(book.assets().get(card).map(|card| &card.kind), Some(AssetKind::Card(_)));
            broken.extend(
                item.card
                    .as_ref()
                    .is_some_and(|card| !is_card(card))
                    .then_some(Broken::Senseless("card")),
            );
        }
        AssetKind::Property(home) => {
            let is_flat = home.area_m2.is_some_and(|area| area <= Decimal::ZERO);
            broken.extend(is_flat.then_some(Broken::Senseless("area")));
        }
        _ => {}
    }
    let number = number(&row.kind);
    let same = |other: &&Asset| other.id != row.id && number.is_some() && self::number(&other.kind) == number;
    broken.extend(
        book.assets()
            .values()
            .find(same)
            .map(|other| Broken::SameThing(other.id.clone())),
    );
}

fn metal(book: &Book, item: &MetalItem, broken: &mut Vec<Broken>) {
    let is_metal = book
        .assets()
        .get(&item.metal)
        .is_none_or(|metal| metal.kind == AssetKind::Metal);
    broken.extend((!is_metal).then_some(Broken::Senseless("metal")));
    broken.extend((item.weight_g <= Decimal::ZERO).then_some(Broken::Senseless("weight")));
    let is_pure = item.purity > Decimal::ZERO && item.purity <= Decimal::ONE;
    broken.extend((!is_pure).then_some(Broken::Senseless("purity")));
    broken.extend((item.market_percent <= Decimal::ZERO).then_some(Broken::Senseless("market_percent")));
}

/// What the world names it by, when there is such a thing: no two assets may share it.
fn number(kind: &AssetKind) -> Option<Vec<&str>> {
    let parts = match kind {
        AssetKind::Share(share) => vec!["isin", &share.isin],
        AssetKind::Coin(coin) => vec!["contract", &coin.network, &coin.contract],
        AssetKind::Card(card) => return Some(vec!["card", &card.game, &card.set_code, &card.number, &card.variant]),
        AssetKind::MetalItem(item) => vec!["certificate", &item.certifier, &item.certificate_no],
        AssetKind::CardItem(item) => vec!["grade", &item.grader, &item.certificate_no],
        _ => return None,
    };
    parts.iter().all(|part| !part.is_empty()).then_some(parts)
}

pub(super) fn price(row: &Price, broken: &mut Vec<Broken>) {
    broken.extend(super::events::is_too_much(row.price).then_some(Broken::Senseless("price")));
    broken.extend((row.price <= Decimal::ZERO).then_some(Broken::PriceNotPositive));
    broken.extend((row.asset == row.in_asset).then(|| Broken::PriceInItself(row.asset.clone())));
}
