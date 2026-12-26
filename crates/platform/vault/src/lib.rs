/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.729537
+ Revised: 	2026/12/26 21:10:15.964238
*/

//! The key that seals the ledger. Every line is sealed before it touches the disk, and the key itself is kept by the
//! system: the Credential Manager on Windows, the Android Keystore, a key the browser won't hand out on the web.

mod seal;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
mod computer;

#[cfg(target_os = "android")]
use android as system;
#[cfg(target_arch = "wasm32")]
use browser as system;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
use computer as system;

pub use seal::{SealError, VaultKey, sealed_lengths};

/// The system didn't keep the key, or didn't give it back.
#[derive(Debug, thiserror::Error)]
#[error("the system's key store refused: {0}")]
pub struct KeeperError(String);

/// The key kept on this device under `name`; `None` when there is none.
///
/// # Errors
/// [`KeeperError`] when the system refuses, or what it holds is no key.
pub async fn kept_key(name: &str) -> Result<Option<VaultKey>, KeeperError> {
    let Some(bytes) = system::read(name).await? else {
        return Ok(None);
    };
    let key = VaultKey::from_bytes(&bytes);
    key.map(Some)
        .ok_or_else(|| KeeperError("what it keeps is no key".into()))
}

/// Keeps `key` on this device under `name`, and reads it back to be sure.
///
/// # Errors
/// [`KeeperError`] when the system refuses, or gives back something else.
pub async fn keep_key(name: &str, key: &VaultKey) -> Result<(), KeeperError> {
    system::write(name, key.as_bytes()).await?;
    match kept_key(name).await? {
        Some(kept) if kept == *key => Ok(()),
        _ => Err(KeeperError("it gave back another key".into())),
    }
}
