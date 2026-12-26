/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.627562
+ Revised: 	2026/12/26 21:10:15.097094
*/

//! What one of an asset was worth on a day.

use std::collections::{BTreeMap, BTreeSet};
use trebris_ledger::{AssetId, AssetKind, BY_HAND, Book, Date, Decimal, Event};

/// Prices ready to be asked for any day.
#[derive(Clone, Debug)]
pub struct Values<'a> {
    book: &'a Book,
    main: AssetId,
    quotes: BTreeMap<&'a AssetId, Vec<Quote<'a>>>,
}

#[derive(Clone, Debug)]
struct Quote<'a> {
    on: Date,
    /// What the price is worth when others are of the same day: a typed one beats a market's, and both beat what an
    /// exchange came to.
    weight: u8,
    price: Decimal,
    in_asset: &'a AssetId,
}

/// Prices may be counted in something that itself has a price; more steps than this are a circle.
const MOST_STEPS: u8 = 4;

impl<'a> Values<'a> {
    /// The prices of `book`, to be told in `main`.
    #[must_use]
    pub fn new(book: &'a Book, main: AssetId) -> Self {
        let mut quotes: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for price in book.prices().values() {
            let quote = Quote {
                on: price.on,
                weight: if price.source == BY_HAND { 2 } else { 1 },
                price: price.price,
                in_asset: &price.in_asset,
            };
            quotes.entry(&price.asset).or_default().push(quote);
        }
        for (asset, quote) in book.events().values().flat_map(paid_prices) {
            quotes.entry(asset).or_default().push(quote);
        }
        for quotes in quotes.values_mut() {
            quotes.sort_by_key(|quote| (quote.on, quote.weight));
        }
        Self { book, main, quotes }
    }

    /// The ledger.
    #[must_use]
    pub fn book(&self) -> &'a Book {
        self.book
    }

    /// The currency everything is told in.
    #[must_use]
    pub fn main(&self) -> &AssetId {
        &self.main
    }

    /// What one of `asset` was worth on `on`; `None` when nothing says so. Before its first price, the first one holds.
    #[must_use]
    pub fn one(&self, asset: &AssetId, on: Date) -> Option<Decimal> {
        self.in_steps(asset, on, MOST_STEPS)
    }

    /// What `amount` of `asset` was worth on `on`; nothing when no price is known.
    #[must_use]
    pub fn of(&self, amount: Decimal, asset: &AssetId, on: Date) -> Decimal {
        self.one(asset, on)
            .and_then(|one| one.checked_mul(amount))
            .unwrap_or_default()
    }

    /// The day of the price used on `on`, if there is one of its own.
    #[must_use]
    pub fn priced_on(&self, asset: &AssetId, on: Date) -> Option<Date> {
        self.quote(asset, on).map(|quote| quote.on)
    }

    fn quote(&self, asset: &AssetId, on: Date) -> Option<&Quote<'a>> {
        let quotes = self.quotes.get(asset)?;
        let after = quotes.partition_point(|quote| quote.on <= on);
        quotes.get(after.saturating_sub(1))
    }

    fn in_steps(&self, asset: &AssetId, on: Date, steps: u8) -> Option<Decimal> {
        if *asset == self.main {
            return Some(Decimal::ONE);
        }
        let steps = steps.checked_sub(1)?;
        let kind = self.book.assets().get(asset).map(|asset| &asset.kind);
        let quote = self.quote(asset, on);
        // a piece of metal follows the metal unless the person typed a price for it
        if let Some(AssetKind::MetalItem(item)) = kind
            && quote.is_none_or(|quote| quote.weight < 2)
            && let Some(gram) = self.in_steps(&item.metal, on, steps)
        {
            let percent = item.market_percent / Decimal::ONE_HUNDRED;
            return gram
                .checked_mul(item.weight_g)?
                .checked_mul(item.purity)?
                .checked_mul(percent);
        }
        if let Some(quote) = quote {
            let drifted = quote.price.checked_mul(self.drift(asset, quote.on, on))?;
            return drifted.checked_mul(self.in_steps(quote.in_asset, on, steps)?);
        }
        match kind {
            Some(AssetKind::CardItem(item)) => self.in_steps(item.card.as_ref()?, on, steps),
            _ => None,
        }
    }

    /// How much a price of `from` has drifted by `to`: whole years compound, and the days left count evenly.
    fn drift(&self, asset: &AssetId, from: Date, to: Date) -> Decimal {
        let first = (asset.clone(), Date::MIN);
        let last = (asset.clone(), to);
        let changes: Vec<_> = self
            .book
            .estimates()
            .range(first..=last)
            .map(|(_, change)| change)
            .collect();
        let mut factor = Decimal::ONE;
        for (at, change) in changes.iter().enumerate() {
            let begins = change.from.max(from);
            let ends = changes.get(at + 1).map_or(to, |next| next.from.min(to));
            if begins < ends {
                let grown = grown(change.yearly_percent / Decimal::ONE_HUNDRED, days(begins, ends));
                factor = grown.and_then(|grown| factor.checked_mul(grown)).unwrap_or(factor);
            }
        }
        factor.max(Decimal::ZERO).round_dp(12)
    }
}

const YEAR: i32 = 365;

/// `None` when it grows beyond any figure.
fn grown(rate: Decimal, days: i32) -> Option<Decimal> {
    let whole = (0..days / YEAR).try_fold(Decimal::ONE, |factor, _| {
        Some(factor.checked_mul(Decimal::ONE + rate)?.round_dp(12))
    });
    whole?.checked_mul(Decimal::ONE + rate * Decimal::from(days % YEAR) / Decimal::from(YEAR))
}

/// Days from one date to a later one.
pub(crate) fn days(from: Date, to: Date) -> i32 {
    to.since(from).map_or(0, |span| span.get_days())
}

/// What an exchange of one thing for one other says each was worth, and what was paid for things there at the opening.
fn paid_prices(event: &Event) -> Vec<(&AssetId, Quote<'_>)> {
    let opening = event.postings.iter().filter_map(|posting| {
        let paid = posting.paid.as_ref()?;
        let on = paid.on.unwrap_or(event.on);
        Some((&posting.asset, quote(on, paid.amount, posting.amount, &paid.asset)?))
    });
    let numbers: BTreeSet<_> = event.postings.iter().filter_map(|posting| posting.exchange).collect();
    let exchanged = numbers.into_iter().filter_map(|number| {
        let legs = || {
            event
                .postings
                .iter()
                .filter(move |p| p.exchange == Some(number) && p.category.is_none())
        };
        let one = |sign: fn(&Decimal) -> bool| {
            let assets: BTreeSet<_> = legs().filter(|leg| sign(&leg.amount)).map(|leg| &leg.asset).collect();
            (assets.len() == 1).then(|| assets.into_iter().next()).flatten()
        };
        let (come, gone) = (one(Decimal::is_sign_positive)?, one(Decimal::is_sign_negative)?);
        let sum = |asset: &AssetId| {
            legs()
                .filter(|leg| leg.asset == *asset)
                .map(|leg| leg.amount)
                .sum::<Decimal>()
                .abs()
        };
        Some((come, quote(event.on, sum(gone), sum(come), gone)?))
    });
    opening.chain(exchanged).collect()
}

fn quote(on: Date, paid: Decimal, amount: Decimal, in_asset: &AssetId) -> Option<Quote<'_>> {
    let price = paid.checked_div(amount.abs())?;
    (!price.is_zero()).then_some(Quote {
        on,
        weight: 0,
        price,
        in_asset,
    })
}
