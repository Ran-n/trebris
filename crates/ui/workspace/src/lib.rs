/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:30:06.822381
+ Revised: 	2026/12/26 19:30:06.822381
*/

//! The shell.

use dioxus::prelude::*;
use trebris_ledger::{
    Account, AccountId, AccountKind, Asset, AssetId, AssetKind, Category, CategoryId, Change, Decimal, Event, EventId,
    EventKind, FlowKind, Place, Posting,
};
use trebris_ui_shared::{App, Look, Opening, TextLine, use_typed};

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let app = App::provide();
    let amount = use_typed(String::new);
    let balance: Decimal = app
        .book()
        .read()
        .events()
        .values()
        .flat_map(|e| &e.postings)
        .map(|p| p.amount)
        .sum();
    let begin = move || {
        if !app.book().peek().is_empty() {
            return Ok(());
        }
        app.change(
            Change::put(Asset {
                id: AssetId::new("EUR"),
                name: "Euro".into(),
                symbol: "€".into(),
                decimals: 2,
                archived_on: None,
                kind: AssetKind::Currency,
                tags: [].into(),
            })
            .and(Account {
                id: AccountId::new("bank"),
                kind: AccountKind::Bank,
                name: "Bank".into(),
                note: String::new(),
                opened_on: None,
                archived_on: None,
                loan: None,
                tags: [].into(),
            })
            .and(Category {
                id: CategoryId::new("food"),
                name: "Food".into(),
                icon: String::new(),
                place: Place::Top(FlowKind::Spending),
            }),
        )
    };
    let add = move |_| {
        let Ok(figure) = amount.peek().replace(',', ".").parse::<Decimal>() else {
            return;
        };
        let spent =
            Posting::moved(AccountId::new("bank"), AssetId::new("EUR"), -figure).sorted(CategoryId::new("food"));
        let event = Event {
            id: EventId::new(format!("e{}", app.book().peek().events().len())),
            kind: EventKind::Happened,
            on: app.today(),
            at: None,
            title: String::new(),
            note: String::new(),
            party: None,
            ttsn_seconds: None,
            tags: [].into(),
            postings: vec![spent],
        };
        let done = begin().and_then(|()| app.change(Change::put(event)));
        tracing::info!(?done, "added");
    };
    rsx! {
        Look {}
        if app.opening() == Opening::Open {
            p { id: "balance", "{balance}" }
            TextLine { typed: amount, id: "amt" }
            button { id: "add", onclick: add, "Add" }
        } else {
            p { id: "trouble", "{app.opening():?}" }
        }
    }
}
