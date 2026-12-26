/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:36.047319
+ Revised: 	2026/12/26 23:27:53.793704
*/

//! The ledger's file: what survives a restart, a crash and a second copy of the app.
#![cfg(not(target_arch = "wasm32"))]

use futures_executor::block_on;
use std::fs;
use std::path::Path;
use tempfile::TempDir;
use trebris_storage::{Store, StoreError};
use trebris_vault::VaultKey;

const FILE: &str = "ledger.trebris";

fn start() -> (TempDir, VaultKey) {
    (
        tempfile::tempdir().expect("a folder"),
        VaultKey::random().expect("a key"),
    )
}

fn lines(dir: &Path, key: &VaultKey) -> Vec<String> {
    Store::open_in(dir, key.clone()).expect("the ledger").1
}

fn write(dir: &Path, key: &VaultKey, texts: &[&str]) {
    let (mut store, _) = Store::open_in(dir, key.clone()).expect("the ledger");
    let texts: Vec<_> = texts.iter().map(|text| (*text).to_owned()).collect();
    block_on(store.add(&texts)).expect("the lines kept");
}

#[test]
fn lines_come_back_in_order() {
    let (dir, key) = start();
    assert!(lines(dir.path(), &key).is_empty());
    write(dir.path(), &key, &["one", "two"]);
    write(dir.path(), &key, &["three"]);
    assert_eq!(lines(dir.path(), &key), ["one", "two", "three"]);
}

#[test]
fn nothing_is_readable_on_the_disk() {
    let (dir, key) = start();
    write(dir.path(), &key, &["salary at Banco Norte"]);
    let bytes = fs::read(dir.path().join(FILE)).expect("the file");
    assert!(!bytes.windows(5).any(|part| part == b"Banco"));
}

#[test]
fn a_write_cut_short_loses_only_itself_and_is_kept_aside() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one"]);
    write(dir.path(), &key, &["two"]);
    let path = dir.path().join(FILE);
    let whole = fs::read(&path).expect("the file");
    for cut in [1, 3, 100] {
        fs::write(&path, &whole[..whole.len() - cut]).expect("a cut");
        assert_eq!(lines(dir.path(), &key), ["one"]);
        write(dir.path(), &key, &["three"]);
        assert_eq!(lines(dir.path(), &key), ["one", "three"]);
    }
    assert!(dir.path().join("ledger.damaged-3").exists());
}

#[test]
fn another_key_opens_nothing_and_harms_nothing() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one"]);
    let other = VaultKey::random().expect("a key");
    let refused = Store::open_in(dir.path(), other).expect_err("no way in");
    assert!(matches!(refused, StoreError::Sealed { line: 1, .. }));
    assert_eq!(lines(dir.path(), &key), ["one"]);
}

// Rust has no file locks on Android, which never runs an app twice
#[cfg(not(target_os = "android"))]
#[test]
fn a_second_copy_is_told_the_ledger_is_open() {
    let (dir, key) = start();
    let first = Store::open_in(dir.path(), key.clone()).expect("the ledger");
    let second = Store::open_in(dir.path(), key.clone()).expect_err("in use");
    assert!(matches!(second, StoreError::InUse));
    drop(first);
    assert!(Store::open_in(dir.path(), key).is_ok());
}

#[test]
fn a_ledger_put_aside_is_whole_and_a_new_one_begins() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one"]);
    let before = fs::read(dir.path().join(FILE)).expect("the file");
    let other = VaultKey::random().expect("a key");
    let backup = ["two".to_owned(), "three".to_owned()];
    let mut store = Store::begin_again_in(dir.path(), other.clone(), &backup).expect("the new one");
    block_on(store.add(&["four".to_owned()])).expect("a line more");
    drop(store);
    assert_eq!(
        fs::read(dir.path().join("ledger.unopened-1")).expect("the old one"),
        before
    );
    assert_eq!(lines(dir.path(), &other), ["two", "three", "four"]);
}

#[test]
fn damage_before_the_end_is_said_and_changes_nothing() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one", "two", "three"]);
    let path = dir.path().join(FILE);
    let whole = fs::read(&path).expect("the file");
    let block = whole.len() / 3;
    for (at, byte) in [(block, 1), (block + 1, 0xFF), (block + 3, 1)] {
        let mut bytes = whole.clone();
        bytes[at] ^= byte;
        fs::write(&path, &bytes).expect("the damage");
        let refused = Store::open_in(dir.path(), key.clone()).expect_err("damaged");
        assert!(matches!(refused, StoreError::Damaged(_)), "{refused}");
        assert_eq!(fs::read(&path).expect("the file"), bytes);
    }
}

#[test]
fn a_cut_end_is_told() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one"]);
    let path = dir.path().join(FILE);
    let mut bytes = fs::read(&path).expect("the file");
    bytes.extend_from_slice(&[0; 4096]);
    fs::write(&path, bytes).expect("zeros after a power cut");
    let was_cut = || Store::open_in(dir.path(), key.clone()).expect("the ledger").0.was_cut();
    assert!(was_cut());
    assert!(!was_cut(), "only once");
}

#[test]
fn what_a_later_version_sealed_is_told_apart_from_damage() {
    let (dir, key) = start();
    write(dir.path(), &key, &["one"]);
    let path = dir.path().join(FILE);
    let mut bytes = fs::read(&path).expect("the file");
    bytes[4] += 1; // the version of the first block, after its length
    fs::write(&path, &bytes).expect("a later one");
    let refused = Store::open_in(dir.path(), key).expect_err("too new");
    assert!(refused.is_newer(), "{refused}");
    assert_eq!(fs::read(&path).expect("the file"), bytes);
}
