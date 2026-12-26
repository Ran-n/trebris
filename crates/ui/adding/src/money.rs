/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.444713
+ Revised: 	2026/12/26 21:10:18.619237
*/

//! The fields for money.

use crate::form::Form;
use crate::save::typed_tag;
use dioxus::prelude::*;
use trebris_ledger::{Category, CategoryId, Change, FlowKind, Period, Place, TagId};
use trebris_ui_shared::{
    AccountPick, Adding, App, Ask, Chips, DateField, Field, Icon, Nav, SelectField, TextLine, Typed,
};

/// The amount, large.
#[component]
pub(crate) fn Amount(typed: Typed, on_enter: Option<EventHandler>) -> Element {
    let app = App::get();
    rsx! {
        div { class: "amt", onkeydown: move |event| if let (Key::Enter, Some(enter)) = (event.key(), on_enter) { enter.call(()) },
            TextLine {
                typed,
                id: "amount",
                "inputmode": "decimal",
                "data-first": "true",
                "aria-label": app.texts().amount,
                verbatim: true,
                maxlength: 16,
                placeholder: "0",
            }
            span { {app.says().symbol} }
        }
    }
}

/// A payment or an income.
#[component]
pub(crate) fn PaidFields(form: Form, kind: Adding, on_enter: EventHandler) -> Element {
    let app = App::get();
    let t = app.texts();
    let (mut account, mut on, mut repeats) = (form.account, form.on, form.repeats);
    let is_new = form.event.read().is_none();
    let is_income = kind == Adding::Received;
    let periods = [
        ("", t.never),
        ("week", t.each_week),
        ("month", t.each_month),
        ("year", t.each_year),
    ];
    let periods = periods.map(|(key, name)| (key.to_owned(), name.to_owned())).to_vec();
    let chosen = match repeats() {
        None => "",
        Some(Period::Week) => "week",
        Some(Period::Month) => "month",
        Some(Period::Year) => "year",
    };
    let repeat = move |key: String| {
        repeats.set(match key.as_str() {
            "week" => Some(Period::Week),
            "month" => Some(Period::Month),
            "year" => Some(Period::Year),
            _ => None,
        });
    };
    let label = if is_income { t.into } else { t.paid_from };
    rsx! {
        Amount { typed: form.amount, on_enter }
        Categories { form, kind: if is_income { FlowKind::Income } else { FlowKind::Spending } }
        div { class: "lb", {label} }
        AccountPick { label, value: account(), on_choose: move |id| account.set(Some(id)) }
        div { class: "lb", {t.tags} }
        Tags { form }
        div { class: "two2",
            DateField { label: t.when, value: on(), on_choose: move |day| on.set(day) }
            if is_new {
                SelectField { label: t.repeats, choices: periods, value: chosen, on_choose: repeat }
            }
            Field { label: t.note, typed: form.title, placeholder: t.optional }
        }
    }
}

/// The categories of a kind, and the parts of the one chosen.
#[component]
fn Categories(form: Form, kind: FlowKind) -> Element {
    let (app, nav, book) = (App::get(), Nav::get(), App::get().book());
    let t = app.texts();
    let mut chosen = form.category;
    let book = book.read();
    let of = |place: &Place| -> Vec<Category> {
        book.categories()
            .values()
            .filter(|category| category.place == *place)
            .cloned()
            .collect()
    };
    let top = chosen
        .read()
        .as_ref()
        .map(|id| match book.categories().get(id).map(|category| &category.place) {
            Some(Place::Under(top)) => top.clone(),
            _ => id.clone(),
        });
    let parts = top
        .as_ref()
        .map(|top| of(&Place::Under(top.clone())))
        .unwrap_or_default();
    let parts: Vec<_> = parts.into_iter().map(|part| (part.id.to_string(), part.name)).collect();
    let on: Vec<_> = chosen.read().iter().map(ToString::to_string).collect();
    let under = top.clone();
    let pick = move |id: String| {
        let id = CategoryId::new(id);
        // a second press goes back to the one on top
        let again = chosen.peek().as_ref() == Some(&id);
        chosen.set(if again { under.clone() } else { Some(id) });
    };
    rsx! {
        div { class: "lb", {t.category} }
        div { class: "cg",
            for category in of(&Place::Top(kind)) {
                button {
                    key: "{category.id}",
                    r#type: "button",
                    aria_pressed: top.as_ref() == Some(&category.id),
                    class: if top.as_ref() == Some(&category.id) { "on" },
                    onclick: move |_| chosen.set(Some(category.id.clone())),
                    Icon { name: category.icon.clone() }
                    span { {category.name.clone()} }
                }
            }
            button { r#type: "button", onclick: move |_| nav.ask(Ask::NewCategory(Place::Top(kind))), Icon { name: "plus" } span { {t.new} } }
        }
        if let Some(top) = top {
            div { class: "under",
                Chips { choices: parts, chosen: on, on_press: pick,
                    button { r#type: "button", class: "add-chip", aria_label: t.new_subcategory, onclick: move |_| nav.ask(Ask::NewCategory(Place::Under(top.clone()))), "+ " {t.new} }
                }
            }
        }
    }
}

/// The tags, any number of them, and room to write another.
#[component]
fn Tags(form: Form) -> Element {
    let app = App::get();
    let t = app.texts();
    let mut chosen = form.tags;
    let choices = app
        .book()
        .read()
        .tags()
        .values()
        .map(|tag| (tag.id.to_string(), tag.name.clone()))
        .collect();
    let on: Vec<_> = chosen.read().iter().map(ToString::to_string).collect();
    let press = move |id: String| {
        let id = TagId::new(id);
        let mut chosen = chosen.write();
        if !chosen.remove(&id) {
            chosen.insert(id);
        }
    };
    let mut add = move || {
        let Some(tag) = typed_tag(&app, form) else { return };
        let id = tag.id.clone();
        if app.book().peek().tags().contains_key(&id) || app.try_change(Change::put(tag)).is_ok() {
            chosen.write().insert(id);
            form.new_tag.replace(String::new());
        }
    };
    rsx! {
        Chips { choices, chosen: on, on_press: press,
            span {
                onkeydown: move |event| if event.key() == Key::Enter { add() },
                TextLine { typed: form.new_tag, placeholder: t.new_tag, "aria-label": t.new_tag, maxlength: 40 }
            }
        }
    }
}

/// Money from one account to another.
#[component]
pub(crate) fn MovedFields(form: Form, on_enter: EventHandler) -> Element {
    let app = App::get();
    let t = app.texts();
    let (mut from, mut to, mut on) = (form.account, form.to, form.on);
    let swap = move |_| {
        let before = from.peek().clone();
        from.set(to.peek().clone());
        to.set(before);
    };
    rsx! {
        Amount { typed: form.amount, on_enter }
        div { class: "lb", {t.from} }
        AccountPick { label: t.from, value: from(), on_choose: move |id| from.set(Some(id)) }
        div { class: "lb swap",
            {t.to}
            button { r#type: "button", class: "gold", onclick: swap, Icon { name: "swap" } {t.swap} }
        }
        AccountPick { label: t.to, value: to(), on_choose: move |id| to.set(Some(id)) }
        div { class: "two2", DateField { label: t.when, value: on(), on_choose: move |day| on.set(day) } }
        p { class: "hint", {t.move_why} }
    }
}
