/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.691004
+ Revised: 	2026/12/26 19:27:35.691004
*/

//! Windows Credential Manager, the macOS Keychain or the Linux Secret Service.

use crate::KeeperError;
use keyring::{Entry, Error};

const SERVICE: &str = "Trebris";

#[expect(
    clippy::unused_async,
    reason = "the browser's store answers later, and all have one shape"
)]
pub(crate) async fn read(name: &str) -> Result<Option<Vec<u8>>, KeeperError> {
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
    entry(name)?.set_secret(bytes).map_err(|err| failed(&err))
}

fn entry(name: &str) -> Result<Entry, KeeperError> {
    Entry::new(SERVICE, name).map_err(|err| failed(&err))
}

fn failed(err: &Error) -> KeeperError {
    KeeperError(err.to_string())
}
