/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.898847
+ Revised: 	2026/12/26 23:27:53.761606
*/

//! What the app keeps on the device: the ledger's lines, each sealed and only ever added to, and the settings. Files
//! on computers and Android, the browser's own storage on the web. What a line means is `trebris-ledger`'s business.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod files;

#[cfg(target_arch = "wasm32")]
use browser::{Place, secret_name};
#[cfg(not(target_arch = "wasm32"))]
use files::{Place, secret_name};
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use trebris_backup::Code;
use trebris_vault::{KeeperError, SealError, VaultKey, keep_key, kept_key};

/// What a line is sealed as.
const LINE: &str = "trebris line";
/// The secrets the system keeps for the app.
const LEDGER_KEY: &str = "ledger key";
const BACKUP_CODE: &str = "backup code";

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
    /// Something in the middle of the file is damaged. Nothing is changed.
    #[cfg(not(target_arch = "wasm32"))]
    #[error("the file is damaged after {0} bytes")]
    Damaged(usize),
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

impl StoreError {
    /// Whether a later version of the app sealed part of it.
    #[must_use]
    pub fn is_newer(&self) -> bool {
        matches!(
            self,
            Self::Sealed {
                why: SealError::Newer,
                ..
            }
        )
    }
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
        let name = secret_name(LEDGER_KEY)?;
        let key = match kept_key(&name).await? {
            Some(key) => key,
            None if !blocks.is_empty() => return Err(StoreError::NoKey),
            None => new_key(&name).await?,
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

    /// Begins again from `lines`, those of a backup. A ledger that is already there is kept beside the new one, whole.
    /// The new one is complete and on the disk before it takes the old one's place.
    ///
    /// # Errors
    /// [`StoreError`]; everything is then as it was.
    pub async fn begin_again(lines: &[String]) -> Result<Self, StoreError> {
        let name = secret_name(LEDGER_KEY)?;
        let key = match kept_key(&name).await? {
            Some(key) => key,
            None => new_key(&name).await?,
        };
        let blocks = seal(&key, lines)?;
        #[cfg(not(target_arch = "wasm32"))]
        let place = Place::replace(&trebris_paths::data_dir()?, &blocks)?;
        #[cfg(target_arch = "wasm32")]
        let place = Place::replace(&blocks).await?;
        Ok(Self { place, key })
    }

    /// The same in the folder `dir`, with `key` instead of the system's, for tests and tools.
    ///
    /// # Errors
    /// Those of [`Store::begin_again`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_again_in(dir: &Path, key: VaultKey, lines: &[String]) -> Result<Self, StoreError> {
        let place = Place::replace(dir, &seal(&key, lines)?)?;
        Ok(Self { place, key })
    }

    /// Whether the end of the file was damaged when it was opened, and cut off. The whole file is kept beside it.
    #[must_use]
    pub fn was_cut(&self) -> bool {
        self.place.was_cut()
    }

    /// Seals `lines` and adds them at the end, all or none. When it returns, they are on the disk.
    ///
    /// # Errors
    /// [`StoreError`]; the ledger is then as it was.
    pub async fn add(&mut self, lines: &[String]) -> Result<(), StoreError> {
        let blocks = seal(&self.key, lines)?;
        self.place.add(&blocks).await
    }
}

fn seal(key: &VaultKey, lines: &[String]) -> Result<Blocks, StoreError> {
    let blocks = lines.iter().map(|line| key.seal(LINE, line)).collect::<Result<_, _>>();
    blocks.map_err(|why| StoreError::Sealed { line: 0, why })
}

async fn new_key(name: &str) -> Result<VaultKey, StoreError> {
    let key = VaultKey::random().map_err(|why| StoreError::Sealed { line: 0, why })?;
    keep_key(name, &key).await?;
    Ok(key)
}

/// The recovery code of this device's backups, if it has one.
///
/// # Errors
/// [`StoreError::Keeper`] when the system refuses.
pub async fn backup_code() -> Result<Option<Code>, StoreError> {
    let kept = kept_key(&secret_name(BACKUP_CODE)?).await?;
    Ok(kept.as_ref().and_then(Code::from_kept))
}

/// Keeps `code` for this device's next backups.
///
/// # Errors
/// [`StoreError::Keeper`] when the system refuses.
pub async fn keep_backup_code(code: &Code) -> Result<(), StoreError> {
    if let Some(kept) = code.to_kept() {
        keep_key(&secret_name(BACKUP_CODE)?, &kept).await?;
    }
    Ok(())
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
