/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:16.423462
+ Revised: 	2026/12/26 21:10:19.302385
*/

//! A category: its name, its icon, and where it goes.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{Book, Category, CategoryId, Change, FlowKind, Key, Place};
use trebris_ui_shared::{Actions, App, Dialog, FOR_CATEGORIES, Failed, Field, Icon, Nav, use_typed};

/// A new category in `place`, or the one called `id`.
#[component]
pub(crate) fn CategoryDialog(place: Option<Place>, id: Option<CategoryId>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let kept = use_hook(|| {
        id.as_ref()
            .and_then(|id| app.book().peek().categories().get(id).cloned())
    });
    let place = kept
        .as_ref()
        .map(|kept| kept.place.clone())
        .or(place)
        .unwrap_or(Place::Top(FlowKind::Spending));
    let is_top = matches!(place, Place::Top(_));
    let name = use_typed(|| kept.as_ref().map(|kept| kept.name.clone()).unwrap_or_default());
    let mut icon = use_signal(|| kept.as_ref().map_or_else(|| "bag".into(), |kept| kept.icon.clone()));
    let mut why = use_signal(String::new);
    let title = match (&kept, is_top) {
        (Some(_), _) => t.category,
        (None, true) => t.new_category,
        (None, false) => t.new_subcategory,
    };
    let row = kept.clone();
    let save = move |()| {
        let row = row.clone();
        let is_new = row.is_none();
        let id = row.map_or_else(|| CategoryId::new(new_id()), |row| row.id);
        let icon = if is_top { icon() } else { String::new() };
        let category = Category {
            id: id.clone(),
            name: name.peek().trim().to_owned(),
            icon,
            place: place.clone(),
        };
        match app.try_change(Change::put(category)) {
            Ok(_) => {
                if is_new {
                    let mut made = nav.made;
                    made.set(Some(id));
                }
                nav.answered();
            }
            Err(said) => why.set(said),
        }
    };
    let mut delete = move |id: CategoryId| {
        let gone = without(&app.book().peek(), &id);
        match app.try_change(gone) {
            Ok(back) => {
                nav.say_undo(t.deleted, Some(back));
                nav.answered();
            }
            Err(said) => why.set(said),
        }
    };
    rsx! {
        Dialog { title, on_save: save,
            div { class: "fields",
                Field { label: t.name, typed: name, starts: true }
                if is_top {
                    Icons { value: icon(), on_choose: move |name| icon.set(name) }
                }
            }
            Failed { why: why() }
            Actions { save: if kept.is_some() { t.save } else { t.create },
                if let Some(kept) = kept {
                    button { r#type: "button", class: "link danger", onclick: move |_| delete(kept.id.clone()), {t.delete} }
                }
            }
        }
    }
}

/// Drops a category with its parts; the ledger refuses it when any of them is used.
fn without(book: &Book, id: &CategoryId) -> Change {
    let parts = book
        .categories()
        .values()
        .filter(|part| part.place == Place::Under(id.clone()));
    let parts = parts.map(|part| Key::Category(part.id.clone()));
    parts.fold(Change::drop(Key::Category(id.clone())), Change::without)
}

#[component]
fn Icons(value: String, on_choose: EventHandler<String>) -> Element {
    rsx! {
        div { class: "icons",
            for name in FOR_CATEGORIES {
                button {
                    key: "{name}",
                    r#type: "button",
                    aria_label: name,
                    aria_pressed: value == name,
                    class: if value == name { "on" },
                    onclick: move |_| on_choose.call(name.into()),
                    Icon { name }
                }
            }
        }
    }
}
