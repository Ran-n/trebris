<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:25:41.411338
+ Revised: 	2026/12/26 19:25:41.411338
-->

# Design decisions

[Documentation](README.md) · [Data model](data-model.md) · [Privacy and sync](privacy-and-sync.md) · **Design decisions**

## Stack and source tree

Rust and Dioxus 0.7 for Windows, Android and the browser, in one Cargo workspace.

- `crates/app/trebris` starts the app on each platform.
- `crates/model/` holds the rules and the figures. No Dioxus, no clock, no storage, no random numbers.
- `crates/ui/` holds the screens. They read the state from `App` and change it only through it.
- `crates/platform/` holds what differs per target: the clock, the data folder, the key, the store, the Android bridge.
- `vendor/` holds two patched Dioxus crates; each one's `PATCHED.md` says why.

`app` may use everything; `ui` uses `model` and `platform`; `model` uses only `model`; `platform` uses the system.

## The rules are in the code, not in a database

The browser, the phone and the computer have to apply exactly the same rules, and a synced copy arrives as changes, not as a database. So `trebris-ledger` checks every change in plain Rust, against the ledger as it would be afterwards, and refuses it whole if it breaks a rule. The tables of the [data model](data-model.md) are its types. An impossible row is often one that can't be written at all: a category is either on top with a kind, or under a parent.

## The ledger is a list of changes

Each change is one line with the rows it puts or drops, when, and from which device; the ledger is rebuilt from the lines at every start. That is the shape syncing needs, so an account later only means sending lines that already exist. The same lines make the same ledger in any order, and lines received twice change nothing. Of two changes to one row the later holds. A dropped row stays dropped even if an older change to it arrives afterwards.

Every line carries the fingerprint of the device's line before it, so one that is missing, altered or swapped is noticed.

A line's format is for good. `crates/model/ledger/tests/it/lines.rs` holds lines written by the first version; a change that breaks one breaks people's ledgers.

A change made here is checked. One that comes from another device isn't checked again: refusing it on one device only would leave two devices with different ledgers.

## Amounts

Exact decimals (`rust_decimal`, up to 28 digits), written as text. Each asset says how many decimals it takes, and an amount finer than that is refused.

## What was there at the beginning

People start with money and things they already have. An event of the kind `opening` puts them in without counting as income, and can say what a thing cost at the time. One of the kind `correction` sets a balance right, and doesn't count as spending either.

## The ledger is encrypted on the device

Each line is sealed with the vault key (XChaCha20-Poly1305) before it is written, padded to a multiple of 256 bytes so its length says little.

Without an account there is no password, so the key is kept by the system:

| Where | The key is kept by | What that protects from |
| --- | --- | --- |
| Windows | The Credential Manager, for the signed-in user | A copied disk or file, another user of the computer |
| Android | A key in the Android Keystore, which never leaves it, locks the vault key | A copied file, other apps |
| Browser | A key the browser won't hand out locks the vault key | Reading the stored data from the page's tools; not someone with the whole browser profile |

None of them protects from a program that runs as the person. If the ledger is there but its key is gone, the app says so and never makes a new key over it.
