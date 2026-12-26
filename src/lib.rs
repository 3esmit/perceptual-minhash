#![doc = include_str!("../README.md")]
//! MinHash of overlapping word trigrams, compatible with datasketch 2.0.0.
#![forbid(unsafe_code)]

mod algorithm;
use perceptual_core::text;

/// Return the 128 minima for the affine32 scheme with seed 1.
///
/// NFKC normalization and Unicode case folding precede word splitting.
/// Returns None if the input contains fewer than three words.
pub fn hash(input: &str) -> Option<Vec<u64>> {
    text::with_words(input, algorithm::hash)
}

#[test]
fn hashes_normalized_trigrams() {
    let signature = hash("OLÁ, olá! ola\u{301}").unwrap();
    assert_eq!(signature.len(), 128);
    assert_eq!(
        &signature[..4],
        &[1556692102, 3783084931, 2761238183, 313709456]
    );
}

#[test]
fn ignores_short_and_normalizes_unicode_text() {
    assert_eq!(hash("Só duas!"), None);
    let key = hash(&"Ａção Straße, CAFÉ １２３. ".repeat(14));
    assert!(key.is_some());
    assert_eq!(key, hash(&"ação strasse cafe\u{301} 123 ".repeat(14)));
}

#[test]
fn uses_unicode_16_for_word_boundaries_and_normalization() {
    assert!(hash("a b \u{a7f1}").is_none());
    assert!(hash("a b \u{1c89}").is_some());
    assert_eq!(hash("a b \u{1c89}"), hash("a b \u{1c8a}"));
}
