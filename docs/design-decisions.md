<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:25:41.411338
+ Revised: 	2026/12/27 02:08:23.536245
-->

# Design decisions

[Documentation](README.md) · [Data model](data-model.md) · [Privacy and sync](privacy-and-sync.md) · **Design decisions**

## Stack and source tree

Rust and Dioxus 0.7 for Windows, Android and the browser, in one Cargo workspace.

- `crates/app/trebris` starts the app on each platform.
- `crates/app/sample` writes an invented ledger of five years, for trials, tests and pictures.
- `crates/model/` holds the rules (`ledger`), the figures worked out from them (`figures`), what a filled-in form changes (`records`) and the texts and number marks (`i18n`). No Dioxus, no clock, no storage, no random numbers.
- `crates/ui/` holds the screens, one crate each, the graphs (`charts`, plain functions that write SVG) and what they share (`shared`). They read the state from `App` and change it only through it.
- `crates/platform/` holds what differs per target: the clock, the data folder, the key, the store, the backup file, the Android bridge, the desktop's files and records (`desktop`), requests (`network`) and the updater's rules (`updater`).
- `crates/tools/` holds the signing tool and a stand-in forge for the updater's tests.
- `vendor/` holds two patched Dioxus crates; each one's `PATCHED.md` says why.

`app` may use everything; `ui` uses `model` and `platform`; `model` uses only `model`; `platform` uses the system.

## The rules are in the code, not in a database

The browser, the phone and the computer have to apply exactly the same rules, and a synced copy arrives as changes, not as a database. So `trebris-ledger` checks every change in plain Rust, against the ledger as it would be afterwards, and refuses it whole if it breaks a rule. The tables of the [data model](data-model.md) are its types. An impossible row is often one that can't be written at all: a category is either on top with a kind, or under a parent.

## The ledger is a list of changes

Each change is one line with the rows it puts or drops, when, and from which device; the ledger is rebuilt from the lines at every start. That is the shape syncing needs, so an account later only means sending lines that already exist. The same lines make the same ledger in any order, and lines received twice change nothing. Of two changes to one row the later holds. A dropped row stays dropped even if an older change to it arrives afterwards.

Every line carries the fingerprint of the device's line before it, so one that is missing, altered or swapped can be noticed when lines come from elsewhere. The app doesn't look at it yet: that comes with syncing.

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

## The backup file

The key stays with the system, so a lost phone or a new Windows installation would lose the ledger. A backup file is the way back that needs no account.

- It is text: a first line that says `trebris backup 1`, and the whole list of changes sealed in one block (XChaCha20-Poly1305), in Base64.
- Its key is derived with BLAKE3 from the **recovery code**: 128 random bits and a check of 22 more, written as six groups of five letters and figures without the ones that look alike. The check catches a typing mistake before the file is tried, so "a mistake in the code" and "not this file's code" are told apart.
- A password would be easier to remember and to guess; a random code can't be guessed, so it needs no slow hashing.
- The device keeps the code beside the vault key, and later backups use the same one. Two codes for two files would be one too many to keep.
- `crates/platform/backup/tests` holds a file written by the first version. As with the ledger's lines, a change that can't open it breaks people's backups.

Opening a backup replaces the ledger, so it is only offered where there is none, or where the one there can't be opened. The new file is written whole before it takes the old one's place, and the old one is kept under another name, never deleted.

## A damaged file

Only a last write that a crash cut short is cut off, with a copy of the whole file kept and a notice to the person. Damage anywhere else stops the app from opening the ledger and changes nothing: going on with half of it would show wrong figures without a word.

## One main currency for now

Everything is counted in the currency chosen the first time. Other currencies need exchange rates, which come with prices.

## Undo is a change too

Every change knows the one that takes it back, so deleting asks no question and offers **Undo** instead. What undo writes is an ordinary later change, so other devices take it like any other.

## The app updates itself

The updater is part of the app, the same in every Breren app, with no window in its rules (`crates/platform/updater`).

- It asks GitHub and GitLab at the same time and takes the newest version either has, so one of them being down hides nothing.
- **Nothing is downloaded before its signature holds.** The signed statement names the version, the file and its BLAKE3 hash, so an older or another file of ours can't be passed off as the new one. The bytes are checked again once they are here. The format is [minisign](https://jedisct1.github.io/minisign/)'s, so anyone can check a file by hand.
- It asks two seconds after every start, however recent the last check was, so a new version is announced to whoever opens the app; then once an hour, 15 minutes after a failure, and when a phone brings the app back to the front.
- Screens without a way to the settings (the first one, and those of a ledger that can't be opened) ask even when that is turned off, and offer a skipped version too: there is no other way to update from there.
- Two public keys are built in. The second is for the day the first is lost.
- An installed copy runs the new version's installer, so shortcuts and the uninstaller follow; a portable one swaps its own file; on Android the system installs the package.
- The start waits while something is being written down or couldn't be kept yet.
- A ledger that a later version wrote in makes the app look for the update at once, whatever was chosen, and the screens that say the ledger can't be opened have **Check now**.
- A copy built from source never updates itself.

Two limits are known. A portable copy put in a folder that only an administrator can write to can't replace itself, and says to download the new version. The installer sees a running copy only in the same Windows session, not in that of another person signed in at the same time.

The releases aren't signed for Windows or Apple: such a certificate costs money every year. The first download therefore rests on the forge and on checking the signature by hand; the updates don't.

## Tests keep out of the person's secrets

A debug build keeps its key as a file in the folder `TREBRIS_TEST_KEYS` names, so tests leave nothing in the Credential Manager. A release build never reads it, which is why the finished program is only tried on a computer of GitHub's that is thrown away.
