/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:35:42.687988
+ Revised: 	2026/12/26 19:38:38.989756
*/

//! An invented life: a salary, a flat with its mortgage, a fund, gold, a car, a trip.

use std::collections::{BTreeMap, BTreeSet};
use trebris_figures::Values;
use trebris_ledger::{
    Account, AccountId, AccountKind, Asset, AssetId, AssetKind, BY_HAND, Book, Category, CategoryId, Change, Date,
    Decimal, Estimate, Event, EventId, EventKind, FlowKind, Loan, MetalForm, MetalItem, Paid, Place, Posting, Price,
    Property, PropertyUse, Repayment, Row, Share, ShareForm, Tag, TagId, Vehicle,
};

pub fn day(text: &str) -> Date {
    text.parse().expect("a date")
}

pub fn dec(text: &str) -> Decimal {
    text.parse().expect("a number")
}

pub fn eur() -> AssetId {
    AssetId::new("EUR")
}

pub struct Life {
    pub book: Book,
    events: u32,
}

impl Life {
    pub fn put(&mut self, row: impl Into<Row>) {
        self.book.accept(Change::put(row), 0, "test").expect("a sound row");
    }

    #[expect(clippy::too_many_arguments, reason = "a line of the test reads as an event")]
    pub fn event(&mut self, on: &str, kind: EventKind, tags: &[&str], postings: Vec<Posting>) {
        self.events += 1;
        self.put(Event {
            id: EventId::new(format!("{:04}", self.events)),
            kind,
            on: day(on),
            at: None,
            title: String::new(),
            note: String::new(),
            party: None,
            ttsn_seconds: None,
            tags: tags.iter().map(|tag| TagId::new(*tag)).collect(),
            postings,
        });
    }

    pub fn happened(&mut self, on: &str, postings: Vec<Posting>) {
        self.event(on, EventKind::Happened, &[], postings);
    }

    pub fn price(&mut self, asset: &str, on: &str, price: &str) {
        self.put(Price {
            asset: AssetId::new(asset),
            in_asset: eur(),
            source: BY_HAND.into(),
            on: day(on),
            price: dec(price),
        });
    }

    pub fn drift(&mut self, asset: &str, from: &str, percent: &str) {
        self.put(Estimate {
            asset: AssetId::new(asset),
            from: day(from),
            yearly_percent: dec(percent),
        });
    }

    pub fn values(&self) -> Values<'_> {
        Values::new(&self.book, eur())
    }
}

pub fn put(account: &str, asset: &str, amount: &str) -> Posting {
    Posting::moved(AccountId::new(account), AssetId::new(asset), dec(amount))
}

pub fn money(account: &str, amount: &str) -> Posting {
    put(account, "EUR", amount)
}

pub fn on(posting: Posting, category: &str) -> Posting {
    posting.sorted(CategoryId::new(category))
}

fn asset(id: &str, decimals: u8, kind: AssetKind) -> Asset {
    Asset {
        id: AssetId::new(id),
        name: id.into(),
        symbol: String::new(),
        decimals,
        archived_on: None,
        kind,
        tags: BTreeSet::new(),
    }
}

fn account(id: &str, kind: AccountKind) -> Account {
    Account {
        id: AccountId::new(id),
        kind,
        name: id.into(),
        note: String::new(),
        opened_on: None,
        archived_on: None,
        loan: None,
        tags: BTreeSet::new(),
    }
}

pub fn mortgage() -> Loan {
    Loan {
        repayment: Repayment::Level,
        starts_on: day("2021-10-01"),
        ends_on: day("2051-10-01"),
        payment_day: 1,
        rates: BTreeMap::from([(day("2021-10-01"), dec("2.1"))]),
        pays_for: BTreeSet::from([AssetId::new("flat")]),
    }
}

fn things() -> Vec<Asset> {
    let flat = Property {
        address: String::new(),
        used_as: PropertyUse::Home,
        area_m2: None,
    };
    let bar = MetalItem {
        metal: AssetId::new("AU"),
        form: MetalForm::Bar,
        weight_g: dec("50"),
        purity: dec("0.9999"),
        certifier: String::new(),
        certificate_no: String::new(),
        market_percent: dec("100"),
    };
    let fund = Share {
        isin: String::new(),
        form: ShareForm::Fund,
    };
    vec![
        asset("EUR", 2, AssetKind::Currency),
        asset("USD", 2, AssetKind::Currency),
        asset("AU", 4, AssetKind::Metal),
        asset("bar", 0, AssetKind::MetalItem(bar)),
        asset("flat", 6, AssetKind::Property(flat)),
        asset("fund", 6, AssetKind::Share(fund)),
        asset("car", 0, AssetKind::Vehicle(Vehicle::default())),
    ]
}

/// Nothing has happened yet: only accounts, assets, categories and a tag.
pub fn empty() -> Life {
    let mut life = Life {
        book: Book::default(),
        events: 0,
    };
    for thing in things() {
        life.put(thing);
    }
    let loan = Some(mortgage());
    let mortgage = account("mortgage", AccountKind::Loan);
    life.put(Account { loan, ..mortgage });
    for (id, kind) in [
        ("bank", AccountKind::Bank),
        ("wallet", AccountKind::Cash),
        ("broker", AccountKind::Broker),
        ("things", AccountKind::Things),
    ] {
        life.put(account(id, kind));
    }
    let top = |id: &str, kind| Category {
        id: CategoryId::new(id),
        name: id.into(),
        icon: String::new(),
        place: Place::Top(kind),
    };
    life.put(top("salary", FlowKind::Income));
    for id in ["food", "transport", "holidays", "interest", "fees"] {
        life.put(top(id, FlowKind::Spending));
    }
    for id in ["train", "fuel"] {
        let place = Place::Under(CategoryId::new("transport"));
        life.put(Category {
            place,
            ..top(id, FlowKind::Spending)
        });
    }
    life.put(Tag {
        id: TagId::new("paris"),
        name: "Paris 2026".into(),
    });
    life
}

/// The flat of the design: 36,000 of one's own and 144,000 borrowed, bought in October 2021.
pub fn with_flat() -> Life {
    let mut life = empty();
    life.event("2021-09-30", EventKind::Opening, &[], vec![money("bank", "40000")]);
    let bought = vec![
        money("bank", "-36000").exchanged(1),
        money("mortgage", "-144000").exchanged(1),
        put("things", "flat", "1").exchanged(1),
    ];
    life.happened("2021-10-01", bought);
    life
}

/// What the car had cost, for the opening.
pub fn car_paid() -> Posting {
    let paid = Paid {
        amount: dec("17500"),
        asset: eur(),
        on: Some(day("2020-01-01")),
    };
    Posting {
        paid: Some(paid),
        ..put("things", "car", "1")
    }
}
