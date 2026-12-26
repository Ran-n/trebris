/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.856146
+ Revised: 	2026/12/26 19:38:39.165354
*/

//! Files. `ledger.trebris` is a list of blocks, each after its length (4 bytes, little endian). `settings.json` is
//! beside it, and `ledger.lock` is held while the app is open.

use crate::{Blocks, StoreError};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const LEDGER: &str = "ledger.trebris";
const SETTINGS: &str = "settings.json";
const LOCK: &str = "ledger.lock";
const LENGTH: usize = 4;

#[derive(Debug)]
pub(crate) struct Place {
    ledger: File,
    /// The bytes of the whole blocks: a write that failed halfway is cut back to here.
    whole: u64,
    key_name: String,
    /// Held until the app closes.
    _lock: File,
}

impl Place {
    pub(crate) fn open(dir: &Path) -> Result<(Self, Blocks), StoreError> {
        fs::create_dir_all(dir)?;
        let lock = lock(&dir.join(LOCK))?;
        let path = dir.join(LEDGER);
        let mut ledger = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)?;
        let mut bytes = Vec::new();
        ledger.read_to_end(&mut bytes)?;
        let (blocks, whole) = split(&bytes);
        if whole < bytes.len() {
            // a write cut short by a crash or a full disk; what is cut off is kept aside, in case it is more than that
            let aside = free_name(&path);
            tracing::error!(whole, all = bytes.len(), aside = %aside.display(), "the ledger's end is damaged");
            fs::write(&aside, &bytes)?;
            ledger.set_len(whole as u64)?;
        }
        let place = Self {
            ledger,
            whole: whole as u64,
            key_name: key_name(dir),
            _lock: lock,
        };
        Ok((place, blocks))
    }

    /// The key's name in the system's store. A folder that isn't the usual one has a key of its own.
    pub(crate) fn key_name(&self) -> String {
        self.key_name.clone()
    }

    #[expect(
        clippy::unused_async,
        reason = "the browser's store answers later, and both have one shape"
    )]
    pub(crate) async fn add(&mut self, block: &[u8]) -> Result<(), StoreError> {
        let length = u32::try_from(block.len()).map_err(|_| std::io::Error::from(ErrorKind::FileTooLarge))?;
        let written = self.write(&[&length.to_le_bytes(), block].concat());
        if written.is_err() {
            self.ledger.set_len(self.whole)?;
        }
        Ok(written?)
    }

    fn write(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.ledger.seek(SeekFrom::Start(self.whole))?;
        self.ledger.write_all(bytes)?;
        self.ledger.sync_data()?;
        self.whole += bytes.len() as u64;
        Ok(())
    }

    pub(crate) fn settings() -> Option<String> {
        let dir = trebris_paths::data_dir().ok()?;
        fs::read_to_string(dir.join(SETTINGS)).ok()
    }

    pub(crate) fn keep_settings(text: &str) -> Result<(), StoreError> {
        let dir = trebris_paths::data_dir()?;
        fs::create_dir_all(&dir)?;
        let fresh = dir.join(format!("{SETTINGS}.new"));
        fs::write(&fresh, text)?;
        Ok(fs::rename(fresh, dir.join(SETTINGS))?)
    }
}

fn lock(path: &Path) -> Result<File, StoreError> {
    let file = OpenOptions::new().create(true).truncate(false).write(true).open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(StoreError::InUse),
        // Android has no file locks for Rust, and never runs an app twice
        Err(TryLockError::Error(err)) if err.kind() == ErrorKind::Unsupported => Ok(file),
        Err(TryLockError::Error(err)) => Err(err.into()),
    }
}

/// The whole blocks in `bytes`, and how many bytes they take.
fn split(bytes: &[u8]) -> (Blocks, usize) {
    let mut blocks = Vec::new();
    let mut at = 0;
    while let Some((length, rest)) = bytes[at..].split_first_chunk::<LENGTH>() {
        let length = u32::from_le_bytes(*length) as usize;
        match rest.get(..length) {
            Some(block) if length > 0 => blocks.push(block.to_vec()),
            _ => break,
        }
        at += LENGTH + length;
    }
    (blocks, at)
}

fn free_name(path: &Path) -> PathBuf {
    let numbered = (1..).map(|n| path.with_extension(format!("damaged-{n}")));
    numbered
        .into_iter()
        .find(|name| !name.exists())
        .unwrap_or_else(|| path.with_extension("damaged"))
}

fn key_name(dir: &Path) -> String {
    let is_usual = std::env::var_os(trebris_paths::OVERRIDE_ENV).is_none_or(|dir| dir.is_empty());
    if is_usual {
        "ledger key".into()
    } else {
        format!("ledger key of {}", dir.display())
    }
}
