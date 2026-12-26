/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.509820
+ Revised: 	2026/12/26 21:10:18.668271
*/

//! From the form to the ledger.

use crate::form::Form;
use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{Change, Decimal, Event, EventId, Tag, TagId};
use trebris_records::{Moved, Written, deleted_event, moved, repeating, written};
use trebris_ui_shared::{Adding, App, Nav, Sheet};

/// Saves the form and says so; `false`, with the reason in the form, when it can't be saved.
pub(crate) fn save(app: &App, nav: Nav, form: Form, kind: Adding) -> bool {
    let saved = change(app, form, kind).and_then(|(change, said)| Ok((app.try_change(change)?, said)));
    match saved {
        Ok((back, said)) => {
            nav.say_undo(said, Some(back));
            form.fail("");
            true
        }
        Err(why) => {
            form.fail(why);
            false
        }
    }
}

/// The change the form asks for, and what to say once it is made.
fn change(app: &App, form: Form, kind: Adding) -> Result<(Change, String), String> {
    let amount = app.amount(form.amount)?;
    let event = form.event.peek().clone().unwrap_or_else(|| EventId::new(new_id()));
    if kind == Adding::Moved {
        move_money(app, form, (event, amount))
    } else {
        pay(app, form, (event, amount), kind)
    }
}

fn said(app: &App, how: &str, amount: Decimal, place: &str) -> String {
    let says = app.says();
    says.fill(how, &[&says.cents(amount), place])
}

fn move_money(app: &App, form: Form, (event, amount): (EventId, Decimal)) -> Result<(Change, String), String> {
    let t = app.texts();
    let from = form.account.peek().clone().ok_or(t.need_two)?;
    let to = form.to.peek().clone().filter(|to| *to != from).ok_or(t.need_two)?;
    let book = app.book();
    let book = book.peek();
    let name = book.accounts().get(&to).map(|to| to.name.clone()).unwrap_or_default();
    let form = Moved {
        event,
        on: *form.on.peek(),
        amount,
        currency: app.currency(),
        from,
        to,
    };
    Ok((Change::put(moved(&book, form)), said(app, t.moved_done, amount, &name)))
}

fn pay(app: &App, form: Form, (event, amount): (EventId, Decimal), kind: Adding) -> Result<(Change, String), String> {
    let t = app.texts();
    let category = form.category.peek().clone().ok_or(t.need_category)?;
    let account = form.account.peek().clone().ok_or(t.need_account)?;
    let (_, top, part) = app.category(&category);
    let name = if part.is_empty() { top } else { part };
    let mut tags = form.tags.peek().clone();
    let new_tag = typed_tag(app, form);
    tags.extend(new_tag.iter().map(|tag| tag.id.clone()));
    let book = app.book();
    let book = book.peek();
    let into = book.accounts().get(&account).filter(|_| kind == Adding::Received);
    let place = into.map_or_else(|| name.clone(), |account| account.name.clone());
    let paid = Written {
        event,
        on: *form.on.peek(),
        amount,
        currency: app.currency(),
        account,
        category,
        title: form.title.peek(),
        tags,
    };
    let change = new_tag.into_iter().fold(Change::default(), Change::and);
    let change = with_repeats(change, form, written(&book, paid), &name);
    Ok((change, said(app, t.added_to, amount, &place)))
}

fn with_repeats(change: Change, form: Form, event: Event, name: &str) -> Change {
    let title = if event.title.is_empty() {
        name.to_owned()
    } else {
        event.title.clone()
    };
    let more = form
        .repeats
        .peek()
        .and_then(|period| repeating(&new_id(), &event, &title, period));
    let rows = more.map(|more| more.put).unwrap_or_default();
    rows.into_iter().fold(change.and(event), Change::and)
}

/// The tag typed and not yet added: the one that exists by that name, or a new one.
pub(crate) fn typed_tag(app: &App, form: Form) -> Option<Tag> {
    let name = form.new_tag.peek().trim().to_owned();
    if name.is_empty() {
        return None;
    }
    let book = app.book();
    let book = book.peek();
    let known = book
        .tags()
        .values()
        .find(|tag| tag.name.to_lowercase() == name.to_lowercase());
    Some(known.cloned().unwrap_or_else(|| Tag {
        id: TagId::new(new_id()),
        name,
    }))
}

/// Deletes the event being changed, and closes the sheet.
pub(crate) fn delete(app: &App, nav: Nav, form: Form) {
    let Some(event) = form.event.peek().clone() else { return };
    if let Err(why) = delete_event(app, nav, &event) {
        form.fail(why);
    }
}

/// Deletes an event, says so, and closes the sheet.
pub(crate) fn delete_event(app: &App, nav: Nav, event: &EventId) -> Result<(), String> {
    let t = app.texts();
    let change = deleted_event(&app.book().peek(), event).ok_or(t.still_used)?;
    let back = app.try_change(change)?;
    nav.say_undo(t.deleted, Some(back));
    let mut open: Signal<Option<Sheet>> = nav.sheet;
    open.set(None);
    Ok(())
}
