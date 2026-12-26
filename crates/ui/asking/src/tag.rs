/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:17.225012
+ Revised: 	2026/12/26 21:10:19.775232
*/

//! A tag: its name.

use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{Book, Change, Key, Tag, TagId};
use trebris_ui_shared::{Actions, App, Dialog, Failed, Field, MoneyPart, Nav, Screen, use_typed};

/// A new tag, or the one called `id`.
#[component]
pub(crate) fn TagDialog(id: Option<TagId>) -> Element {
    let (app, nav) = (App::get(), Nav::get());
    let t = app.texts();
    let kept = use_hook(|| id.as_ref().and_then(|id| app.book().peek().tags().get(id).cloned()));
    let name = use_typed(|| kept.as_ref().map(|kept| kept.name.clone()).unwrap_or_default());
    let mut why = use_signal(String::new);
    let is_new = kept.is_none();
    let id = kept.map_or_else(|| TagId::new(new_id()), |kept| kept.id);
    let old = id.clone();
    let save = move |()| {
        let tag = Tag {
            id: id.clone(),
            name: name.peek().trim().to_owned(),
        };
        match app.try_change(Change::put(tag)) {
            Ok(_) => {
                nav.answered();
                nav.go(Screen::Money(MoneyPart::Tags(Some(id.clone()))));
            }
            Err(said) => why.set(said),
        }
    };
    let delete = move |_| {
        let gone = without(&app.book().peek(), &old);
        match app.try_change(gone) {
            Ok(back) => {
                nav.say_undo(t.deleted, Some(back));
                nav.answered();
            }
            Err(said) => why.set(said),
        }
    };
    rsx! {
        Dialog { title: if is_new { t.new_tag } else { t.tag }, on_save: save,
            Field { label: t.name, typed: name, starts: true }
            Failed { why: why() }
            Actions { save: if is_new { t.create } else { t.save },
                if !is_new {
                    button { r#type: "button", class: "link danger", onclick: delete, {t.delete} }
                }
            }
        }
    }
}

/// Takes a tag off everything that carries it, and drops it. The movements stay.
fn without(book: &Book, id: &TagId) -> Change {
    let tagged = book.events().values().filter(|event| event.tags.contains(id)).cloned();
    let bare = tagged.map(|mut event| {
        event.tags.remove(id);
        event
    });
    bare.fold(Change::drop(Key::Tag(id.clone())), Change::and)
}

#[cfg(test)]
mod tests {
    use super::without;
    use trebris_ledger::{Book, Change, Decimal, Tag, TagId};
    use trebris_records::{account, currency, opened};

    #[test]
    fn a_deleted_tag_leaves_the_movements() {
        let mut book = Book::default();
        let (bank, euro) = (
            account("bank", trebris_ledger::AccountKind::Bank, "Bank"),
            currency("EUR"),
        );
        let on = "2026-12-01".parse().expect("a date");
        let mut event = opened("o", on, (bank.id.clone(), euro.id.clone(), Decimal::ONE));
        let id = TagId::new("paris");
        event.tags.insert(id.clone());
        let tag = Tag {
            id: id.clone(),
            name: "Paris 2026".into(),
        };
        let begin = Change::put(euro).and(bank).and(tag).and(event);
        book.accept(begin, 1, "test").expect("a sound start");
        book.accept(without(&book, &id), 2, "test")
            .expect("nothing needs it any more");
        assert!(book.tags().is_empty() && book.events().len() == 1);
    }
}
