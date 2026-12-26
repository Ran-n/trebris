/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:24:50.475643
+ Revised: 	2026/12/26 21:10:16.936320
*/

//! A flat with its mortgage, a studio that is let, a car, and what was bought to keep.

use crate::writer::{FIRST, Paid, Writer, cents, date, euro, today, wave};
use trebris_figures::Month;
use trebris_ledger::{
    AccountId, AccountKind, AssetId, AssetKind, CardItem, Change, CoinInfo, Decimal, Estimate, EventId, Property,
    PropertyUse, Share, ShareForm, Vehicle,
};
use trebris_records::{
    Borrowed, Bought, LoanPayment, Payment, Piece, account, borrowed, bought, metal, next_payment, paid_loan, piece,
    price, thing,
};

const THINGS: &str = "s-things";
const BROKER: &str = "s-broker";
const COINS: &str = "s-coins";

/// Something bought: its id and name, what it is, how many, what it cost, and when.
struct Buy {
    id: &'static str,
    name: &'static str,
    kind: AssetKind,
    count: f64,
    cost: f64,
    month: Month,
}

fn home(used_as: PropertyUse) -> AssetKind {
    AssetKind::Property(Property {
        address: String::new(),
        used_as,
        area_m2: None,
    })
}

fn buys(writer: &Writer) -> Vec<Buy> {
    let share = |form| {
        AssetKind::Share(Share {
            isin: String::new(),
            form,
        })
    };
    let gold = piece(Piece {
        metal: AssetId::new("XAU"),
        weight_g: Decimal::from(50),
        purity: Decimal::new(9999, 4),
        is_certified: true,
    });
    let buy = |id, name, kind, count, cost, month| Buy {
        id,
        name,
        kind,
        count,
        cost,
        month,
    };
    let later = |months| FIRST.plus(months);
    vec![
        buy(
            "s-flat",
            writer.say("My flat", "A miña casa"),
            home(PropertyUse::Home),
            1.0,
            180_000.0,
            FIRST,
        ),
        buy(
            "s-studio",
            writer.say("Studio, rented", "Estudio, alugado"),
            home(PropertyUse::Rented),
            1.0,
            84_000.0,
            FIRST,
        ),
        buy(
            "s-car",
            writer.say("Car", "Coche"),
            AssetKind::Vehicle(Vehicle::default()),
            1.0,
            17_500.0,
            FIRST,
        ),
        buy(
            "s-fund",
            writer.say("World index fund", "Fondo índice mundial"),
            share(ShareForm::Fund),
            62.0,
            6_300.0,
            later(4),
        ),
        buy(
            "s-wind",
            writer.say("Northwind Energy", "Enerxía Vento Norte"),
            share(ShareForm::Share),
            40.0,
            910.0,
            later(9),
        ),
        buy(
            "s-btc",
            "Bitcoin",
            AssetKind::Coin(CoinInfo::default()),
            0.0814,
            1_900.0,
            later(12),
        ),
        buy(
            "s-gold",
            writer.say("Gold bar", "Lingote de ouro"),
            gold,
            1.0,
            3_400.0,
            later(18),
        ),
        buy(
            "s-card",
            writer.say("Dragon, first edition", "Dragón, primeira edición"),
            AssetKind::CardItem(CardItem::default()),
            1.0,
            900.0,
            later(20),
        ),
    ]
}

pub(crate) fn begin(writer: &mut Writer) {
    let accounts = [
        (THINGS, AccountKind::Things, writer.lang.texts().things),
        (BROKER, AccountKind::Broker, writer.lang.texts().broker),
        (COINS, AccountKind::Wallet, writer.lang.texts().crypto_wallet),
    ];
    let accounts = accounts.map(|(id, kind, name)| account(id, kind, name));
    let gold = metal("XAU", writer.lang.texts().gold);
    writer.put(accounts.into_iter().fold(Change::put(gold), Change::and));
}

/// What was there from the start was paid long ago; the rest is bought from the savings.
fn buy(writer: &mut Writer, buy: Buy) {
    let on = date(buy.month, 5);
    let asset = thing(buy.id, buy.name, buy.kind);
    let kept_in = match asset.kind {
        AssetKind::Share(_) => BROKER,
        AssetKind::Coin(_) => COINS,
        _ => THINGS,
    };
    let is_first = buy.month == FIRST;
    let payment = if is_first {
        Payment::LongAgo
    } else {
        Payment::From(AccountId::new("s-savings"))
    };
    let event = bought(Bought {
        event: EventId::new(writer.id()),
        on,
        asset: asset.id.clone(),
        amount: Decimal::try_from(buy.count).expect("a number"),
        kept_in: AccountId::new(kept_in),
        payment,
        cost: Some((cents(buy.cost), euro())),
    });
    writer.put(Change::put(asset).and(event));
}

pub(crate) fn month(writer: &mut Writer, month: Month) {
    for thing in buys(writer).into_iter().filter(|buy| buy.month == month) {
        buy(writer, thing);
    }
    if month == FIRST {
        mortgage(writer);
    } else {
        pay_mortgage(writer, month);
    }
    let title = writer.say("Rent, Studio", "Alugueiro, estudio");
    let category = writer.lang.texts().cat_rent_in;
    let rent = Paid {
        day: 1,
        amount: 520.0,
        category,
        account: "s-bank",
        title,
        tag: None,
    };
    // December's is the one that repeats
    if month != Month::of(today()) {
        writer.pay(month, &rent);
    }
    prices(writer, month);
}

fn mortgage(writer: &mut Writer) {
    let form = Borrowed {
        ids: (AccountId::new("s-loan"), EventId::new(writer.id())),
        name: writer.say("Mortgage", "Hipoteca").to_owned(),
        pays_for: AssetId::new("s-flat"),
        owed: (Decimal::from(144_000), euro()),
        yearly_rate: Decimal::new(21, 1),
        ends_on: "2051-10-01".parse().expect("a date"),
        payment_day: 1,
    };
    writer.put(borrowed(form, date(FIRST, 5)));
    let drift = Estimate {
        asset: AssetId::new("s-car"),
        from: date(FIRST, 5),
        yearly_percent: Decimal::from(-9),
    };
    writer.put(Change::put(drift));
}

fn pay_mortgage(writer: &mut Writer, month: Month) {
    let loan = AccountId::new("s-loan");
    let before = date(month.plus(-1), 28);
    let next = next_payment(&writer.book, &loan, &euro(), before).expect("a payment");
    let form = LoanPayment {
        event: EventId::new(writer.id()),
        on: next.on,
        total: next.interest + next.paid_off,
        interest: next.interest,
        currency: euro(),
        from: AccountId::new("s-bank"),
        loan,
    };
    let name = writer.lang.texts().interest;
    writer.put(paid_loan(&writer.book, form, name));
}

/// Each month's prices, for one: from a first one to a last one, with a wave of its own.
fn prices(writer: &mut Writer, month: Month) {
    let on = date(month, 24).min(today());
    let whole = f64::from(FIRST.until(Month::of(today())));
    let at = f64::from(FIRST.until(month)) / whole;
    let quotes = [
        ("s-flat", 180_000.0, 214_000.0, 0.006),
        ("s-studio", 84_000.0, 96_000.0, 0.006),
        ("s-fund", 98.0, 148.2, 0.05),
        ("s-wind", 23.0, 21.35, 0.09),
        ("s-btc", 19_000.0, 78_400.0, 0.2),
        ("XAU", 52.0, 118.6, 0.04),
        ("s-card", 850.0, 1_450.0, 0.02),
    ];
    let mut change = Change::default();
    for (seed, (id, from, to, swing)) in (1_u8..).zip(quotes) {
        // the wave dies out towards today, so the last price is the one written above
        let one = (from + (to - from) * at) * (1.0 + swing * wave(month, f64::from(seed)) * (1.0 - at).min(at * 4.0));
        let asset = AssetId::new(id);
        if writer.book.assets().contains_key(&asset) {
            change = change.and(price(&asset, on, Decimal::ONE, (cents(one), euro())).expect("a price"));
        }
    }
    writer.put(change);
}
