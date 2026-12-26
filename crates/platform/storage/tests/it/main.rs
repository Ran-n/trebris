/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:36.047319
+ Revised: 	2026/12/26 19:27:36.047319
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
    for text in texts {
        block_on(store.add(text)).expect("a line kept");
    }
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
    write(dir.path(), &key, &["one", "two"]);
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

#[test]
fn a_second_copy_is_told_the_ledger_is_open() {
    let (dir, key) = start();
    let first = Store::open_in(dir.path(), key.clone()).expect("the ledger");
    let second = Store::open_in(dir.path(), key.clone()).expect_err("in use");
    assert!(matches!(second, StoreError::InUse));
    drop(first);
    assert!(Store::open_in(dir.path(), key).is_ok());
}
