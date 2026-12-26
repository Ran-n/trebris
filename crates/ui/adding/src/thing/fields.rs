/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.668779
+ Revised: 	2026/12/26 21:10:18.772991
*/

//! What the thing is.

use super::Thing;
use dioxus::prelude::*;
use trebris_i18n::Texts;
use trebris_ledger::{Asset, AssetKind, CardItem, CoinInfo, Property, PropertyUse, Share, ShareForm, Vehicle};
use trebris_ui_shared::{App, Field, Icon, SelectField};

/// A kind of thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Share,
    Crypto,
    Metal,
    Card,
    Property,
    Vehicle,
    Other,
}

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Share,
        Self::Crypto,
        Self::Metal,
        Self::Card,
        Self::Property,
        Self::Vehicle,
        Self::Other,
    ];

    pub fn name(self, t: &Texts) -> &'static str {
        match self {
            Self::Share => t.one_share,
            Self::Crypto => t.one_crypto,
            Self::Metal => t.one_metal,
            Self::Card => t.one_card,
            Self::Property => t.one_property,
            Self::Vehicle => t.one_vehicle,
            Self::Other => t.one_other,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Share => "chart",
            Self::Crypto => "coin",
            Self::Metal => "bar",
            Self::Card => "card",
            Self::Property => "home",
            Self::Vehicle => "car",
            Self::Other => "bag",
        }
    }

    /// Whether people have a number of them, and not just one.
    pub fn is_counted(self) -> bool {
        !matches!(self, Self::Property | Self::Vehicle)
    }

    /// The asset it makes; a piece of metal needs more than this to be one.
    pub fn plain(self) -> AssetKind {
        match self {
            Self::Share => AssetKind::Share(Share {
                isin: String::new(),
                form: ShareForm::Share,
            }),
            Self::Crypto => AssetKind::Coin(CoinInfo::default()),
            Self::Card => AssetKind::CardItem(CardItem::default()),
            Self::Property => AssetKind::Property(Property {
                address: String::new(),
                used_as: PropertyUse::Home,
                area_m2: None,
            }),
            Self::Vehicle => AssetKind::Vehicle(Vehicle::default()),
            Self::Metal | Self::Other => AssetKind::Other,
        }
    }

    /// Whether `asset` is one of these.
    pub fn is_of(self, asset: &Asset) -> bool {
        match self {
            Self::Share => matches!(asset.kind, AssetKind::Share(_)),
            Self::Crypto => matches!(asset.kind, AssetKind::Coin(_)),
            Self::Metal => matches!(asset.kind, AssetKind::MetalItem(_)),
            Self::Card => matches!(asset.kind, AssetKind::CardItem(_)),
            Self::Other => matches!(asset.kind, AssetKind::Other),
            Self::Property | Self::Vehicle => false,
        }
    }
}

/// A metal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Metal {
    Gold,
    Silver,
    Platinum,
    Palladium,
    Copper,
}

impl Metal {
    pub const ALL: [Self; 5] = [Self::Gold, Self::Silver, Self::Platinum, Self::Palladium, Self::Copper];

    /// Its id in the ledger: the same on every device, so a price reaches every piece.
    pub fn id(self) -> &'static str {
        match self {
            Self::Gold => "XAU",
            Self::Silver => "XAG",
            Self::Platinum => "XPT",
            Self::Palladium => "XPD",
            Self::Copper => "copper",
        }
    }

    pub fn name(self, t: &Texts) -> &'static str {
        match self {
            Self::Gold => t.gold,
            Self::Silver => t.silver,
            Self::Platinum => t.platinum,
            Self::Palladium => t.palladium,
            Self::Copper => t.copper,
        }
    }
}

/// The kind, the name, and how many.
#[component]
pub(crate) fn What(thing: Thing) -> Element {
    let app = App::get();
    let t = app.texts();
    let (mut kind, mut known) = (thing.kind, thing.known);
    let book = app.book();
    let same = |asset: &&Asset| kind().is_of(asset) && asset.archived_on.is_none();
    let same = book
        .read()
        .assets()
        .values()
        .filter(same)
        .map(|a| (a.id.to_string(), a.name.clone()))
        .collect::<Vec<_>>();
    let has_some = !same.is_empty();
    let choices = [(String::new(), t.no_new.to_owned())].into_iter().chain(same).collect();
    let is_new = known.read().is_empty();
    rsx! {
        div { class: "lb", {t.what_bought} }
        div { class: "cg kinds",
            for choice in Kind::ALL {
                button {
                    key: "{choice:?}",
                    r#type: "button",
                    class: if kind() == choice { "on" },
                    aria_pressed: kind() == choice,
                    onclick: move |_| {
                        kind.set(choice);
                        known.set(String::new());
                    },
                    Icon { name: choice.icon() }
                    span { {choice.name(t)} }
                }
            }
        }
        div { class: "two2",
            if has_some {
                SelectField { label: t.more_of, choices, value: known(), on_choose: move |id| known.set(id) }
            }
            if is_new {
                Field { label: t.name, typed: thing.name }
            }
            if kind().is_counted() {
                Field { label: t.how_many, typed: thing.count, is_figure: true }
            }
            if is_new && kind() == Kind::Metal {
                Piece { thing }
            } else {
                Field { label: t.worth_now, typed: thing.worth, placeholder: t.optional, is_figure: true }
            }
        }
    }
}

/// What only a piece of metal says of itself.
#[component]
fn Piece(thing: Thing) -> Element {
    let app = App::get();
    let t = app.texts();
    let (mut metal, mut is_certified) = (thing.metal, thing.is_certified);
    let metals = Metal::ALL
        .map(|metal| (metal.id().to_owned(), metal.name(t).to_owned()))
        .to_vec();
    let choose = move |id: String| {
        metal.set(
            Metal::ALL
                .into_iter()
                .find(|metal| metal.id() == id)
                .unwrap_or(Metal::Gold),
        );
    };
    let states = vec![
        ("yes".to_owned(), t.certified.to_owned()),
        ("no".to_owned(), t.raw.to_owned()),
    ];
    let state = if is_certified() { "yes" } else { "no" };
    rsx! {
        SelectField { label: t.metal, choices: metals, value: metal().id(), on_choose: choose }
        SelectField { label: t.kind, choices: states, value: state, on_choose: move |state| is_certified.set(state == "yes") }
        Field { label: t.weight, typed: thing.weight, is_figure: true }
        Field { label: t.purity, typed: thing.purity, is_figure: true }
        Field { label: t.gram_price, typed: thing.gram, placeholder: t.optional, is_figure: true }
    }
}
