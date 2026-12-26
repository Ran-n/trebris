/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:02:48.500990
+ Revised: 	2026/12/26 21:10:18.276251
*/

//! The recovery code: 128 random bits and a check against typing mistakes, as six groups of five signs.

use std::fmt;
use trebris_vault::VaultKey;

/// No I, L, O or U: they are read as 1, 1, 0 and V.
const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SECRET: usize = 16;
const GROUP: usize = 5;
const LENGTH: usize = 30;
const SIGN_BITS: u32 = 5;
/// The bits left for the check: 30 signs carry 150, and the secret takes 128.
const CHECK_BITS: u32 = 22;
/// Keys of one use never open what another sealed.
const KEY_USE: &str = "Trebris 2026-12-26 backup file key";
const CHECK_USE: &str = "Trebris 2026-12-26 recovery code check";

/// A recovery code. It is as good as the ledger itself, so it is never logged.
#[derive(Clone, PartialEq, Eq)]
pub struct Code([u8; SECRET]);

/// A text that is no recovery code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("there is a mistake in the code")]
pub struct CodeError;

impl Code {
    /// A new code; `None` when the system gives no random numbers.
    #[must_use]
    pub fn random() -> Option<Self> {
        let mut secret = [0; SECRET];
        getrandom::fill(&mut secret).ok()?;
        Some(Self(secret))
    }

    /// The code somebody typed, with or without its spaces, in capitals or not.
    ///
    /// # Errors
    /// [`CodeError`] when a sign is missing, wrong or in the wrong place.
    pub fn read(text: &str) -> Result<Self, CodeError> {
        let signs = text.chars().filter(|sign| !sign.is_whitespace() && *sign != '-');
        let values: Vec<u128> = signs.map(value).collect::<Option<_>>().ok_or(CodeError)?;
        if values.len() != LENGTH {
            return Err(CodeError);
        }
        // 150 bits don't fit in one number: the first 25 signs are 125 bits, and the last 5 the other 25
        let join = |values: &[u128]| values.iter().fold(0, |sum, value| (sum << SIGN_BITS) | value);
        let (high, low) = (join(&values[..25]), join(&values[25..]));
        let secret = (high << 3) | (low >> CHECK_BITS);
        let code = Self(secret.to_be_bytes());
        let is_right = u128::from(code.check()) == low & ((1 << CHECK_BITS) - 1);
        is_right.then_some(code).ok_or(CodeError)
    }

    /// The six groups, as they are written down.
    #[must_use]
    pub fn groups(&self) -> Vec<String> {
        let secret = u128::from_be_bytes(self.0);
        let low = ((secret & 0b111) << CHECK_BITS) | u128::from(self.check());
        let sign = |from: u128, at: usize| {
            let value = (from >> (SIGN_BITS as usize * at)) & 0b1_1111;
            char::from(SIGNS[usize::try_from(value).unwrap_or_default()])
        };
        let high = (0..25).rev().map(|at| sign(secret >> 3, at));
        let signs: Vec<char> = high.chain((0..5).rev().map(|at| sign(low, at))).collect();
        signs.chunks(GROUP).map(|group| group.iter().collect()).collect()
    }

    /// The code as the system's key store keeps it.
    #[must_use]
    pub fn to_kept(&self) -> Option<VaultKey> {
        VaultKey::from_bytes(&[self.0, [0; SECRET]].concat())
    }

    /// The code the system's key store kept.
    #[must_use]
    pub fn from_kept(kept: &VaultKey) -> Option<Self> {
        let (secret, rest) = kept.as_bytes().split_first_chunk::<SECRET>()?;
        rest.iter().all(|byte| *byte == 0).then_some(Self(*secret))
    }

    /// The key that seals the file. The code is random, so it needs no slow hash.
    pub(crate) fn key(&self) -> VaultKey {
        let key = blake3::derive_key(KEY_USE, &self.0);
        VaultKey::from_bytes(&key).unwrap_or_else(|| unreachable!("a BLAKE3 key is 32 bytes"))
    }

    fn check(&self) -> u32 {
        let [a, b, c, d, ..] = blake3::derive_key(CHECK_USE, &self.0);
        u32::from_be_bytes([a, b, c, d]) >> (u32::BITS - CHECK_BITS)
    }
}

fn value(sign: char) -> Option<u128> {
    let sign = match sign.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        'U' => 'V',
        sign => sign,
    };
    let at = SIGNS.iter().position(|known| char::from(*known) == sign)?;
    u128::try_from(at).ok()
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.groups().join(" "))
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code(…)")
    }
}
