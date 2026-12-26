/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.986849
+ Revised: 	2026/12/26 19:27:35.986849
*/

//! What a sealed block promises.

use trebris_vault::{SealError, VaultKey};

const LINE: &str = "line";

fn key() -> VaultKey {
    VaultKey::random().expect("random numbers")
}

#[test]
fn what_is_sealed_opens_again_whatever_its_length() {
    let key = key();
    for length in [0, 1, 254, 255, 256, 257, 5_000] {
        let text = "ñ€\u{80}".chars().cycle().take(length).collect::<String>();
        let block = key.seal(LINE, &text).expect("a block");
        assert_eq!(key.open(LINE, &block).as_deref(), Ok(text.as_str()));
    }
}

#[test]
fn a_block_tells_neither_its_text_nor_its_exact_length() {
    let key = key();
    let short = key.seal(LINE, "salary 1").expect("a block");
    let longer = key.seal(LINE, "salary 1234567890").expect("a block");
    assert_eq!(short.len(), longer.len());
    assert!(!longer.windows(6).any(|part| part == b"salary"));
    assert_ne!(
        short,
        key.seal(LINE, "salary 1").expect("a block"),
        "the same text twice looks different"
    );
}

#[test]
fn nothing_else_opens_it() {
    let (key, other) = (key(), key());
    let block = key.seal(LINE, "secret").expect("a block");
    assert_eq!(other.open(LINE, &block), Err(SealError::Refused));
    assert_eq!(key.open("backup", &block), Err(SealError::Refused));
    for at in 1..block.len() {
        let mut altered = block.clone();
        altered[at] ^= 1;
        assert_eq!(key.open(LINE, &altered), Err(SealError::Refused), "byte {at}");
    }
    for cut in 1..block.len() {
        assert_eq!(key.open(LINE, &block[..cut]), Err(SealError::Refused));
    }
    let later = [&[2], &block[1..]].concat();
    assert_eq!(key.open(LINE, &later), Err(SealError::Newer));
}

#[test]
fn a_key_never_shows_itself() {
    assert_eq!(format!("{:?}", key()), "VaultKey(…)");
}
