/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:23:15.743761
+ Revised: 	2026/12/26 21:10:18.828876
*/

//! From the fields of a thing to the ledger.

use super::Thing;
use super::fields::Kind;
use dioxus::prelude::*;
use trebris_clock::new_id;
use trebris_ledger::{Asset, AssetId, AssetKind, Change, Decimal, EventId};
use trebris_records::{Bought, Payment, Piece, bought, metal, piece, price, thing as asset, things_account};
use trebris_ui_shared::App;

/// Saves the thing: what to say, and the change that takes it back.
pub(crate) fn save(app: &App, form: Thing) -> Result<(String, Change), String> {
    let book = app.book();
    let known = book
        .peek()
        .assets()
        .get(&AssetId::new(form.known.peek().clone()))
        .cloned();
    let (change, asset) = match known {
        Some(known) => (Change::default(), known),
        None => made(app, form)?,
    };
    let count = if form.kind.peek().is_counted() {
        app.amount(form.count)?
    } else {
        Decimal::ONE
    };
    let on = *form.on.peek();
    let change = arrives(app, form, change, (&asset, count))?;
    let worth = if asset_is_metal(&asset) {
        None
    } else {
        app.figure(form.worth)?
    };
    let now = worth.and_then(|worth| price(&asset.id, app.today().max(on), count, (worth, app.currency())));
    let back = app.try_change(now.into_iter().fold(change, Change::and))?;
    Ok((format!("{}: {}", app.texts().saved, asset.name), back))
}

/// Adds the event that brings `count` of `asset`, and the account it is kept in when there is none yet.
fn arrives(app: &App, form: Thing, change: Change, (asset, count): (&Asset, Decimal)) -> Result<Change, String> {
    let t = app.texts();
    let had_it = *form.had_it.peek();
    let cost = app.figure(form.cost)?;
    if !had_it && cost.is_none_or(|cost| cost <= Decimal::ZERO) {
        return Err(t.need_amount.into());
    }
    let name = match asset.kind {
        AssetKind::Share(_) => t.broker,
        AssetKind::Coin(_) => t.crypto_wallet,
        _ => t.things,
    };
    let (kept_in, is_new) = things_account(&app.book().peek(), &asset.kind, (&new_id(), name));
    let payment = match form.account.peek().clone() {
        _ if had_it => Payment::LongAgo,
        Some(account) => Payment::From(account),
        None => return Err(t.need_account.into()),
    };
    let event = bought(Bought {
        event: EventId::new(new_id()),
        on: *form.on.peek(),
        asset: asset.id.clone(),
        amount: count,
        kept_in: kept_in.id.clone(),
        payment,
        cost: cost.map(|cost| (cost, app.currency())),
    });
    let change = if is_new { change.and(kept_in) } else { change };
    Ok(change.and(event))
}

fn asset_is_metal(asset: &Asset) -> bool {
    matches!(asset.kind, AssetKind::MetalItem(_))
}

/// A new thing, with the metal it is made of when nobody wrote that down before.
fn made(app: &App, form: Thing) -> Result<(Change, Asset), String> {
    let kind = *form.kind.peek();
    let name = form.name.peek();
    if name.trim().is_empty() {
        return Err(app.texts().need_name.into());
    }
    if kind != Kind::Metal {
        let made = asset(&new_id(), &name, kind.plain());
        return Ok((Change::put(made.clone()), made));
    }
    let of = *form.metal.peek();
    let id = AssetId::new(of.id());
    let known = app.book().peek().assets().contains_key(&id);
    let change = if known {
        Change::default()
    } else {
        Change::put(metal(of.id(), of.name(app.texts())))
    };
    let gram = app.figure(form.gram)?;
    let gram = gram.and_then(|gram| price(&id, app.today(), Decimal::ONE, (gram, app.currency())));
    let kind = piece(Piece {
        metal: id,
        weight_g: app.amount(form.weight)?,
        purity: app.amount(form.purity)?,
        is_certified: *form.is_certified.peek(),
    });
    let made = asset(&new_id(), &name, kind);
    let change = gram.into_iter().fold(change.and(made.clone()), Change::and);
    Ok((change, made))
}
