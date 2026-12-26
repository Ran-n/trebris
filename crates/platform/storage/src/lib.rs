/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.898847
+ Revised: 	2026/12/26 19:38:39.209163
*/

//! What the app keeps on the device: the ledger's lines, each sealed and only ever added to, and the settings. Files
//! on computers and Android, the browser's own storage on the web. What a line means is `trebris-ledger`'s business.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod files;

#[cfg(target_arch = "wasm32")]
use browser::Place;
#[cfg(not(target_arch = "wasm32"))]
use files::Place;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use trebris_vault::{KeeperError, SealError, VaultKey, keep_key, kept_key};

/// What a line is sealed as.
const LINE: &str = "trebris line";

/// Keeping or reading something failed.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// Another copy of the app has the ledger open.
    #[error("another copy of the app has the ledger open")]
    InUse,
    /// The ledger is here but its key isn't. Nothing is changed: the key may come back.
    #[error("the ledger is here, but the key that opens it isn't")]
    NoKey,
    /// The system's key store refused.
    #[error(transparent)]
    Keeper(#[from] KeeperError),
    /// A line can't be sealed or opened.
    #[error("line {line}: {why}")]
    Sealed {
        /// Which line, from 1.
        line: usize,
        /// What happened.
        why: SealError,
    },
    /// The disk refused.
    #[cfg(not(target_arch = "wasm32"))]
    #[error("the disk refused: {0}")]
    Disk(#[from] std::io::Error),
    /// There is no folder for the data.
    #[cfg(not(target_arch = "wasm32"))]
    #[error(transparent)]
    NoFolder(#[from] trebris_paths::PathError),
    /// The browser refused: a private window, no room left.
    #[cfg(target_arch = "wasm32")]
    #[error("the browser refused: {0}")]
    Browser(String),
}

/// The open ledger file. While it is open no other copy of the app can open it.
#[derive(Debug)]
pub struct Store {
    place: Place,
    key: VaultKey,
}

/// The sealed lines a place held when it was opened.
type Blocks = Vec<Vec<u8>>;

impl Store {
    /// Opens the ledger of this device and reads its lines, oldest first. The first time it makes the key.
    ///
    /// # Errors
    /// [`StoreError`]; [`StoreError::NoKey`] when there are lines and no key, which must never be answered with a new
    /// key.
    pub async fn open() -> Result<(Self, Vec<String>), StoreError> {
        #[cfg(not(target_arch = "wasm32"))]
        let (place, blocks) = Place::open(&trebris_paths::data_dir()?)?;
        #[cfg(target_arch = "wasm32")]
        let (place, blocks) = Place::open().await?;
        let name = place.key_name();
        let key = match kept_key(&name).await? {
            Some(key) => key,
            None if !blocks.is_empty() => return Err(StoreError::NoKey),
            None => {
                let key = VaultKey::random().map_err(|why| StoreError::Sealed { line: 0, why })?;
                keep_key(&name, &key).await?;
                key
            }
        };
        Self::unseal(place, &blocks, key)
    }

    /// The ledger in the folder `dir`, opened with `key` instead of the system's, for tests and tools.
    ///
    /// # Errors
    /// Those of [`Store::open`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_in(dir: &Path, key: VaultKey) -> Result<(Self, Vec<String>), StoreError> {
        let (place, blocks) = Place::open(dir)?;
        Self::unseal(place, &blocks, key)
    }

    fn unseal(place: Place, blocks: &Blocks, key: VaultKey) -> Result<(Self, Vec<String>), StoreError> {
        let open = |(at, block): (usize, &Vec<u8>)| {
            let line = key.open(LINE, block);
            line.map_err(|why| StoreError::Sealed { line: at + 1, why })
        };
        let lines = blocks.iter().enumerate().map(open).collect::<Result<_, _>>()?;
        Ok((Self { place, key }, lines))
    }

    /// Seals `line` and adds it at the end. When it returns, the line is on the disk.
    ///
    /// # Errors
    /// [`StoreError`]; the ledger is then as it was.
    pub async fn add(&mut self, line: &str) -> Result<(), StoreError> {
        let block = self.key.seal(LINE, line);
        let block = block.map_err(|why| StoreError::Sealed { line: 0, why })?;
        self.place.add(&block).await
    }
}

/// The settings kept last, as they were given to [`keep_settings`].
#[must_use]
pub fn settings() -> Option<String> {
    Place::settings()
}

/// Keeps the settings. They hold nothing about anybody's money and aren't sealed.
///
/// # Errors
/// [`StoreError`] when they can't be written.
pub fn keep_settings(text: &str) -> Result<(), StoreError> {
    Place::keep_settings(text)
}
