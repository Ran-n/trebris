/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.856146
+ Revised: 	2026/12/26 21:10:15.807340
*/

//! Files. `ledger.trebris` is a list of blocks, each after its length (4 bytes, little endian). `settings.json` is
//! beside it, and `ledger.lock` is held while the app is open.

use crate::{Blocks, StoreError};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use trebris_vault::sealed_lengths;

const LEDGER: &str = "ledger.trebris";
const SETTINGS: &str = "settings.json";
const LOCK: &str = "ledger.lock";
const LENGTH: usize = 4;

#[derive(Debug)]
pub(crate) struct Place {
    ledger: File,
    /// The bytes of the whole blocks: a write that failed halfway is cut back to here.
    whole: u64,
    was_cut: bool,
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
        let was_cut = whole < bytes.len();
        if was_cut && !is_unfinished(&bytes[whole..]) {
            return Err(StoreError::Damaged(whole));
        }
        if was_cut {
            // a write cut short by a crash or a full disk; what is cut off is kept aside, in case it is more than that
            let aside = free_name(&path, "damaged");
            tracing::error!(whole, all = bytes.len(), aside = %aside.display(), "the ledger's end is damaged");
            fs::write(&aside, &bytes)?;
            ledger.set_len(whole as u64)?;
        }
        let place = Self {
            ledger,
            whole: whole as u64,
            was_cut,
            _lock: lock,
        };
        Ok((place, blocks))
    }

    #[expect(
        clippy::unused_async,
        reason = "the browser's store answers later, and both have one shape"
    )]
    pub(crate) async fn add(&mut self, blocks: &Blocks) -> Result<(), StoreError> {
        let bytes = join(blocks)?;
        let written = self.write(&bytes);
        if written.is_err() {
            self.ledger.set_len(self.whole)?;
        }
        Ok(written?)
    }

    /// Makes `blocks` the ledger, and keeps the one that was there under another name.
    pub(crate) fn replace(dir: &Path, blocks: &Blocks) -> Result<Self, StoreError> {
        fs::create_dir_all(dir)?;
        let lock = lock(&dir.join(LOCK))?;
        let (path, fresh) = (dir.join(LEDGER), dir.join(format!("{LEDGER}.new")));
        let bytes = join(blocks)?;
        let mut file = File::create(&fresh)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        let aside = free_name(&path, "unopened");
        let is_there = path.exists();
        if is_there {
            fs::rename(&path, &aside)?;
        }
        let opened = fs::rename(&fresh, &path).and_then(|()| OpenOptions::new().read(true).write(true).open(&path));
        let ledger = opened.inspect_err(|_| {
            // back to how it was; the old one is safe under its other name even if this fails too
            if is_there && let Err(err) = fs::rename(&aside, &path) {
                tracing::error!(%err, aside = %aside.display(), "the old ledger stays aside");
            }
        })?;
        Ok(Self {
            ledger,
            whole: bytes.len() as u64,
            was_cut: false,
            _lock: lock,
        })
    }

    pub(crate) fn was_cut(&self) -> bool {
        self.was_cut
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

/// Each block after its length.
fn join(blocks: &Blocks) -> Result<Vec<u8>, StoreError> {
    let mut bytes = Vec::new();
    for block in blocks {
        let length = u32::try_from(block.len()).map_err(|_| std::io::Error::from(ErrorKind::FileTooLarge))?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(block);
    }
    Ok(bytes)
}

/// Whether what follows the last whole block is one write that a crash or a full disk cut short, and not damage with
/// good blocks after it. A power cut can also leave nothing but zeros.
fn is_unfinished(rest: &[u8]) -> bool {
    let Some((length, block)) = rest.split_first_chunk::<LENGTH>() else {
        return true;
    };
    if rest.iter().all(|byte| *byte == 0) {
        return true;
    }
    let length = u32::from_le_bytes(*length) as usize;
    let is_possible = sealed_lengths().take_while(|one| *one <= length).last() == Some(length);
    let ends = sealed_lengths().take_while(|end| *end < block.len());
    let has_more = ends.into_iter().any(|end| split(&block[end..]).1 == block.len() - end);
    is_possible && !has_more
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

fn free_name(path: &Path, why: &str) -> PathBuf {
    let numbered = (1..).map(|n| path.with_extension(format!("{why}-{n}")));
    numbered
        .into_iter()
        .find(|name| !name.exists())
        .unwrap_or_else(|| path.with_extension(why))
}

/// What a secret is called in the system's store. A folder that isn't the usual one has secrets of its own.
pub(crate) fn secret_name(what: &str) -> Result<String, StoreError> {
    let is_usual = std::env::var_os(trebris_paths::OVERRIDE_ENV).is_none_or(|dir| dir.is_empty());
    if is_usual {
        return Ok(what.into());
    }
    Ok(format!("{what} of {}", trebris_paths::data_dir()?.display()))
}
