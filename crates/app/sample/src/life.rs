/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:24:50.350214
+ Revised: 	2026/12/26 21:10:16.817113
*/

//! Accounts, income and spending.

use crate::writer::{Paid, Writer, cents, date, euro, today, wave};
use trebris_figures::Month;
use trebris_ledger::{Account, AccountId, AccountKind, Change, EventId, Goal, GoalId, GoalKind, Period, Tag, TagId};
use trebris_records::{Written, account, currency, opened, repeating, starters, written};

pub(crate) fn begin(writer: &mut Writer) {
    let accounts = [
        (
            "s-bank",
            AccountKind::Bank,
            writer.say("Current account", "Conta corrente"),
            "Banco Norte",
            2100.0,
        ),
        (
            "s-savings",
            AccountKind::Savings,
            writer.say("Savings", "Aforros"),
            "Banco Norte",
            4300.0,
        ),
        (
            "s-trips",
            AccountKind::Bank,
            writer.say("Online bank", "Banco en liña"),
            writer.say("trips and the web", "viaxes e a rede"),
            600.0,
        ),
        (
            "s-wallet",
            AccountKind::Cash,
            writer.say("Wallet", "Carteira"),
            "",
            120.0,
        ),
    ];
    let first = date(crate::writer::FIRST, 1);
    let mut change = Change::put(currency("EUR"));
    for (id, kind, name, note, there_is) in accounts {
        let made = Account {
            note: note.to_owned(),
            ..account(id, kind, name)
        };
        let opening = opened(&writer.id(), first, (made.id.clone(), euro(), cents(there_is)));
        change = change.and(made).and(opening);
    }
    let mut number = 0;
    let categories = starters(writer.lang, || {
        number += 1;
        format!("c{number:03}")
    });
    writer.put(categories.into_iter().fold(change, Change::and));
    let tags = [
        ("paris", writer.say("Paris 2026", "París 2026")),
        ("christmas", writer.say("Christmas 2026", "Nadal 2026")),
        ("easter", writer.say("Easter 2026", "Pascua 2026")),
        ("car", writer.say("Car", "Coche")),
    ];
    let tag = |(id, name): (&str, &str)| Tag {
        id: TagId::new(id),
        name: name.to_owned(),
    };
    writer.put(tags.map(tag).into_iter().fold(Change::default(), Change::and));
}

pub(crate) fn month(writer: &mut Writer, month: Month) {
    let t = writer.lang.texts();
    let paid = |day, amount, category, account, title, tag| Paid {
        day,
        amount,
        category,
        account,
        title,
        tag,
    };
    let w = |seed: f64| wave(month, seed);
    let rise = 1.0 + f64::from(month.year - 2021) * 0.03;
    let lines = [
        paid(23, 2100.0 * rise, t.cat_salary, "s-bank", "", None),
        paid(6, 142.0 * (1.0 + 0.25 * w(1.0)), t.cat_electricity, "s-bank", "", None),
        paid(14, 38.0, t.cat_water, "s-bank", "", None),
        paid(8, 52.0, t.cat_internet, "s-bank", "", None),
        paid(
            3,
            118.0 * rise * (1.0 + 0.2 * w(2.0)),
            t.cat_supermarket,
            "s-bank",
            "",
            None,
        ),
        paid(
            16,
            104.0 * rise * (1.0 + 0.2 * w(2.6)),
            t.cat_supermarket,
            "s-bank",
            "",
            None,
        ),
        paid(
            20,
            64.0 * (1.0 + 0.4 * w(3.0)),
            t.cat_restaurants,
            "s-bank",
            writer.say("Dinner with friends", "Cea con amizades"),
            None,
        ),
        paid(18, 14.0 * (1.0 + 0.3 * w(3.4)), t.cat_coffee, "s-wallet", "", None),
        paid(19, 85.0 * (1.0 + 0.5 * w(4.0)), t.cat_going_out, "s-bank", "", None),
        paid(
            5,
            28.0,
            t.cat_subscriptions,
            "s-bank",
            writer.say("Music and films", "Música e cine"),
            None,
        ),
        paid(1, 39.0, t.cat_sport, "s-bank", writer.say("Gym", "Ximnasio"), None),
        paid(10, 88.0 * (1.0 + 0.2 * w(5.0)), t.cat_fuel, "s-bank", "", Some("car")),
        paid(4, 22.0, t.cat_bus, "s-bank", "", None),
        paid(
            21,
            9.0 * (1.0 + 0.4 * w(5.5)),
            t.cat_parking,
            "s-wallet",
            "",
            Some("car"),
        ),
        paid(7, 21.0 * (1.0 + 0.6 * w(6.0)), t.cat_pharmacy, "s-bank", "", None),
        paid(12, 70.0 * (1.0 + 0.8 * w(7.0)), t.cat_clothes, "s-bank", "", None),
    ];
    for line in &lines {
        writer.pay(month, line);
    }
    if matches!(month.month, 6 | 12) {
        writer.pay(
            month,
            &paid(
                15,
                700.0,
                t.cat_salary,
                "s-bank",
                writer.say("Extra pay", "Paga extra"),
                None,
            ),
        );
    }
    writer.take(date(month, 22), 250.0, ("s-bank", "s-savings"));
    writer.take(date(month, 2), 40.0, ("s-bank", "s-wallet"));
    holidays(writer, month);
}

fn holidays(writer: &mut Writer, month: Month) {
    let t = writer.lang.texts();
    let paid = |day, amount, category, title, tag| Paid {
        day,
        amount,
        category,
        account: "s-trips",
        title,
        tag,
    };
    if month.month == 7 {
        writer.take(date(month, 1), 900.0, ("s-savings", "s-trips"));
    }
    let lines = match (month.year, month.month) {
        (2026, 7) => vec![paid(
            8,
            184.0,
            t.cat_flights,
            writer.say("Flights to Paris", "Voos a París"),
            Some("paris"),
        )],
        (2026, 8) => vec![
            paid(
                10,
                388.0,
                t.cat_hotels,
                writer.say("Hotel in Paris", "Hotel en París"),
                Some("paris"),
            ),
            paid(
                10,
                24.0,
                t.cat_train,
                writer.say("Airport train", "Tren do aeroporto"),
                Some("paris"),
            ),
            paid(11, 44.0, t.cat_activities, "Louvre", Some("paris")),
            paid(
                11,
                23.5,
                t.cat_coffee,
                writer.say("Bakery breakfast", "Almorzo de forno"),
                Some("paris"),
            ),
            paid(
                12,
                41.8,
                t.cat_restaurants,
                writer.say("Crêpes", "Filloas"),
                Some("paris"),
            ),
            paid(
                13,
                76.4,
                t.cat_restaurants,
                writer.say("Dinner by the Seine", "Cea á beira do Sena"),
                Some("paris"),
            ),
            paid(
                13,
                58.0,
                t.cat_activities,
                writer.say("Eiffel Tower", "Torre Eiffel"),
                Some("paris"),
            ),
            paid(14, 42.0, t.cat_activities, "Versailles", Some("paris")),
        ],
        (2026, 4) => vec![
            paid(
                3,
                270.0,
                t.cat_hotels,
                writer.say("House by the sea", "Casa a carón do mar"),
                Some("easter"),
            ),
            paid(
                4,
                90.0,
                t.cat_activities,
                writer.say("Surf lesson", "Clase de surf"),
                Some("easter"),
            ),
        ],
        (2026, 12) => vec![paid(
            18,
            224.0,
            t.cat_gifts,
            writer.say("Presents", "Regalos"),
            Some("christmas"),
        )],
        (_, 8) => vec![paid(9, 640.0, t.cat_hotels, "", None)],
        _ => Vec::new(),
    };
    for line in &lines {
        writer.pay(month, line);
    }
}

/// What repeats, and the goals.
pub(crate) fn plans(writer: &mut Writer) {
    let t = writer.lang.texts();
    let last = Month::of(today()).plus(-1);
    let coming = [
        (
            t.cat_rent_in,
            writer.say("Rent, Studio", "Alugueiro, estudio"),
            1,
            520.0,
        ),
        (t.cat_subscriptions, writer.say("Films", "Cine"), 28, 13.0),
    ];
    for (category, title, day, amount) in coming {
        let month = if day == 1 { last.plus(1) } else { last };
        let form = Written {
            event: EventId::new(writer.id()),
            on: date(month, day),
            amount: cents(amount),
            currency: euro(),
            account: AccountId::new("s-bank"),
            category: writer.category(category),
            title: title.to_owned(),
            tags: [].into(),
        };
        let event = written(&writer.book, form);
        let more = repeating(&writer.id(), &event, title, Period::Month).expect("it has a category");
        writer.put(more.put.into_iter().fold(Change::put(event), Change::and));
    }
    let goals = [
        (GoalKind::Worth, format!("{} 300,000 €", t.goal_worth), 300_000.0),
        (GoalKind::Runway, format!("{}: 12", t.goal_runway), 12.0),
        (
            GoalKind::Own(trebris_ledger::AssetId::new("s-flat")),
            format!("{}: 50 %", writer.say("My flat", "A miña casa")),
            50.0,
        ),
    ];
    for (kind, name, target) in goals {
        let id = GoalId::new(writer.id());
        writer.put(Change::put(Goal {
            id,
            name,
            kind,
            target: cents(target),
            due_on: None,
        }));
    }
}
