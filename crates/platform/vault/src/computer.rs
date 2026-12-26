/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.691004
+ Revised: 	2026/12/26 23:27:53.825839
*/

//! Windows Credential Manager, the macOS Keychain or the Linux Secret Service.

use crate::KeeperError;
use keyring::{Entry, Error};
use std::{fs, io, path::PathBuf};

const SERVICE: &str = "Trebris";

/// Where a debug build keeps its keys, as plain files, when a test says so: a test must leave nothing among the person's
/// own secrets. A release build never reads it.
fn test_file(name: &str) -> Option<PathBuf> {
    let folder = std::env::var_os("TREBRIS_TEST_KEYS").filter(|dir| cfg!(debug_assertions) && !dir.is_empty())?;
    let file: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    Some(PathBuf::from(folder).join(file))
}

fn refused(err: &io::Error) -> KeeperError {
    KeeperError(err.to_string())
}

#[expect(
    clippy::unused_async,
    reason = "the browser's store answers later, and all have one shape"
)]
pub(crate) async fn read(name: &str) -> Result<Option<Vec<u8>>, KeeperError> {
    if let Some(file) = test_file(name) {
        return match fs::read(file) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            read => read.map(Some).map_err(|err| refused(&err)),
        };
    }
    match entry(name)?.get_secret() {
        Ok(bytes) => Ok(Some(bytes)),
        Err(Error::NoEntry) => Ok(None),
        Err(err) => Err(failed(&err)),
    }
}

#[expect(
    clippy::unused_async,
    reason = "the browser's store answers later, and all have one shape"
)]
pub(crate) async fn write(name: &str, bytes: &[u8]) -> Result<(), KeeperError> {
    if let Some(file) = test_file(name) {
        return fs::write(file, bytes).map_err(|err| refused(&err));
    }
    entry(name)?.set_secret(bytes).map_err(|err| failed(&err))
}

fn entry(name: &str) -> Result<Entry, KeeperError> {
    Entry::new(SERVICE, name).map_err(|err| failed(&err))
}

fn failed(err: &Error) -> KeeperError {
    KeeperError(err.to_string())
}
