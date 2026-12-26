/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:20.608951
+ Revised: 	2026/12/26 21:10:23.100778
*/

//! The frame around the screens: the menu at the side, or at the foot of a phone.

use dioxus::prelude::*;
use trebris_ui_analysis::Analysis;
use trebris_ui_money::Money;
use trebris_ui_overview::Overview;
use trebris_ui_owned::{OwnedScreen, ThingScreen};
use trebris_ui_settings::Settings;
use trebris_ui_shared::{Adding, App, Icon, Logo, MoneyPart, Nav, Screen, Sheet};

/// The part of the menu a screen belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Overview,
    Money,
    Owned,
    Analysis,
    You,
}

impl Part {
    fn of(screen: &Screen) -> Self {
        match screen {
            Screen::Overview => Self::Overview,
            Screen::Money(_) => Self::Money,
            Screen::Owned | Screen::Thing(_) => Self::Owned,
            Screen::Analysis => Self::Analysis,
            Screen::You => Self::You,
        }
    }

    fn screen(self) -> Screen {
        match self {
            Self::Overview => Screen::Overview,
            Self::Money => Screen::Money(MoneyPart::Summary),
            Self::Owned => Screen::Owned,
            Self::Analysis => Screen::Analysis,
            Self::You => Screen::You,
        }
    }
}

/// A name for what is on the screen, the same while only a filter changes.
pub(crate) fn place(screen: &Screen) -> String {
    match screen {
        Screen::Money(MoneyPart::History(_)) => "history".into(),
        screen => format!("{screen:?}"),
    }
}

#[component]
pub(crate) fn Frame() -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let part = Part::of(&nav.screen.read());
    let menu = [
        (Part::Overview, "over", t.overview),
        (Part::Money, "money", t.money),
        (Part::Owned, "own", t.owned),
        (Part::Analysis, "ana", t.analysis),
        (Part::You, "you", t.you),
    ];
    let item = |(at, icon, name): (Part, &'static str, &'static str)| {
        rsx! {
            button { key: "{icon}", r#type: "button", class: if at == part { "on" }, aria_current: (at == part).then_some("page"), onclick: move |_| nav.go(at.screen()),
                Icon { name: icon }
                {name}
            }
        }
    };
    let add = move |_| nav.open(Sheet::Add(Adding::Spent));
    let [first, second, third, fourth, _] = menu;
    rsx! {
        div { class: "app",
            aside {
                {Logo::Named.draw()}
                for entry in menu {
                    {item(entry)}
                }
                button { r#type: "button", class: "add", onclick: add, Icon { name: "plus" } {t.add} }
            }
            main { Shown {} }
            nav {
                {item(first)}
                {item(second)}
                button { r#type: "button", class: "add", aria_label: t.add, onclick: add, i { Icon { name: "plus" } } }
                {item(third)}
                {item(fourth)}
            }
        }
    }
}

#[component]
fn Shown() -> Element {
    let nav = Nav::get();
    match nav.screen.read().clone() {
        Screen::Overview => rsx! { Overview {} },
        Screen::Money(part) => rsx! { Money { part } },
        Screen::Owned => rsx! { OwnedScreen {} },
        Screen::Thing(asset) => rsx! { ThingScreen { key: "{asset}", asset } },
        Screen::Analysis => rsx! { Analysis {} },
        Screen::You => rsx! { Settings {} },
    }
}
