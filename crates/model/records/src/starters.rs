/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:54:00.215496
+ Revised: 	2026/12/26 21:10:17.913438
*/

//! The categories a person starts with. They are ordinary ones: they can be renamed and deleted.

use trebris_i18n::{Lang, Texts};
use trebris_ledger::{Category, CategoryId, FlowKind, Place};

type Group = (&'static str, &'static str, Vec<&'static str>);

fn spending(t: &Texts) -> [Group; 7] {
    let home = vec![t.cat_electricity, t.cat_water, t.cat_internet, t.cat_rent];
    let food = vec![t.cat_supermarket, t.cat_restaurants, t.cat_coffee];
    let leisure = vec![t.cat_going_out, t.cat_subscriptions, t.cat_sport];
    let holidays = vec![t.cat_flights, t.cat_hotels, t.cat_activities];
    let transport = vec![t.cat_fuel, t.cat_bus, t.cat_train, t.cat_parking];
    [
        (t.cat_home, "bolt", home),
        (t.cat_food, "cart", food),
        (t.cat_leisure, "mask", leisure),
        (t.cat_holidays, "plane", holidays),
        (t.cat_transport, "car", transport),
        (t.cat_health, "heart", vec![t.cat_pharmacy, t.cat_dentist]),
        (t.cat_other, "bag", vec![t.cat_clothes, t.cat_gifts, t.cat_fees]),
    ]
}

fn income(t: &Texts) -> [Group; 4] {
    [
        (t.cat_salary, "money", vec![]),
        (t.cat_rent_in, "home", vec![]),
        (t.cat_gift_in, "gift", vec![]),
        (t.cat_other_in, "up", vec![]),
    ]
}

/// The first categories, named in `lang`. `id` makes their ids.
pub fn starters(lang: Lang, mut id: impl FnMut() -> String) -> Vec<Category> {
    let texts = lang.texts();
    let mut category = |name: &str, icon: &str, place: Place| Category {
        id: CategoryId::new(id()),
        name: name.to_owned(),
        icon: icon.to_owned(),
        place,
    };
    let kinds = [
        (FlowKind::Spending, spending(texts).to_vec()),
        (FlowKind::Income, income(texts).to_vec()),
    ];
    let mut all = Vec::new();
    for (kind, groups) in kinds {
        for (name, icon, parts) in groups {
            let top = category(name, icon, Place::Top(kind));
            let under = Place::Under(top.id.clone());
            all.push(top);
            all.extend(parts.into_iter().map(|part| category(part, "", under.clone())));
        }
    }
    all
}
