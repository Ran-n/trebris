/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.771013
+ Revised: 	2026/12/26 21:10:16.015722
*/

//! Sealing: XChaCha20-Poly1305 with a fresh random nonce for each block.
//!
//! A block is `1`, the 24-byte nonce, then the sealed text. The text is padded first to a multiple of 256 bytes, so
//! that a block's length says little about what is in it.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use zeroize::{Zeroize, ZeroizeOnDrop};

const VERSION: u8 = 1;
const NONCE: usize = 24;
const STEP: usize = 256;
const TAG: usize = 16;
/// Ends the text; zeros fill the rest.
const END: u8 = 0x80;

/// 256 random bits that open a ledger. They are wiped from memory when dropped.
#[derive(Clone, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct VaultKey([u8; 32]);

/// A block that can't be sealed or opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SealError {
    /// The system gave no random numbers.
    #[error("the system gave no random numbers")]
    NoRandom,
    /// A later version of the app sealed it.
    #[error("a later version sealed this")]
    Newer,
    /// Another key sealed it, or it was altered.
    #[error("the key doesn't open this, or it was altered")]
    Refused,
}

/// Every length a sealed block can have, from the shortest.
pub fn sealed_lengths() -> impl Iterator<Item = usize> {
    (1..).map(|steps| 1 + NONCE + steps * STEP + TAG)
}

impl VaultKey {
    /// A new key.
    ///
    /// # Errors
    /// [`SealError::NoRandom`] when the system gives no random numbers.
    pub fn random() -> Result<Self, SealError> {
        let mut key = [0; 32];
        getrandom::fill(&mut key).map_err(|_| SealError::NoRandom)?;
        Ok(Self(key))
    }

    /// The key those 32 bytes are.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    /// The key's bytes, for whoever keeps it.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Seals `text`. `what` says what it is, and has to be the same to open it: a block can't pass for another kind.
    ///
    /// # Errors
    /// [`SealError`] when there are no random numbers to be had.
    pub fn seal(&self, what: &str, text: &str) -> Result<Vec<u8>, SealError> {
        let mut nonce = [0; NONCE];
        getrandom::fill(&mut nonce).map_err(|_| SealError::NoRandom)?;
        let mut padded = Vec::with_capacity((text.len() / STEP + 1) * STEP);
        padded.extend_from_slice(text.as_bytes());
        padded.push(END);
        padded.resize(padded.len().next_multiple_of(STEP), 0);
        let payload = Payload {
            msg: &padded,
            aad: what.as_bytes(),
        };
        let sealed = self.cipher().encrypt(&XNonce::from(nonce), payload);
        padded.zeroize();
        let sealed = sealed.map_err(|_| SealError::Refused)?;
        Ok([&[VERSION], nonce.as_slice(), &sealed].concat())
    }

    /// Opens a block that [`VaultKey::seal`] made of `what`.
    ///
    /// # Errors
    /// [`SealError`] when another key sealed it, it was altered, or a later version made it.
    pub fn open(&self, what: &str, block: &[u8]) -> Result<String, SealError> {
        let (version, rest) = block.split_first().ok_or(SealError::Refused)?;
        if *version != VERSION {
            return Err(SealError::Newer);
        }
        let (nonce, sealed) = rest.split_first_chunk::<NONCE>().ok_or(SealError::Refused)?;
        let payload = Payload {
            msg: sealed,
            aad: what.as_bytes(),
        };
        let opened = self.cipher().decrypt(&XNonce::from(*nonce), payload);
        let mut text = opened.map_err(|_| SealError::Refused)?;
        let end = text.iter().rposition(|byte| *byte == END).ok_or(SealError::Refused)?;
        text.truncate(end);
        String::from_utf8(text).map_err(|_| SealError::Refused)
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&self.0.into())
    }
}

impl std::fmt::Debug for VaultKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("VaultKey(…)")
    }
}
