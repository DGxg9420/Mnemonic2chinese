//! BIP39 tests: official vectors + negatives + 12/15/18/21/24.

use mapping_core::bip39::*;
use mapping_core::Error;

const OFFICIAL: &str = include_str!("../../protocols/bip39/vectors/bip39-official-vectors.json");

#[derive(serde::Deserialize)]
struct Vectors {
    english: Vec<(String, String, String, String)>, // (entropy_hex, mnemonic, seed_hex, xprv)
}

fn official() -> Vec<(String, String, String, String)> {
    let v: Vectors = serde_json::from_str(OFFICIAL).unwrap();
    v.english
}

#[test]
fn official_vectors_checksum_entropy_roundtrip() {
    let wl = load_wordlist().unwrap();
    for (entropy_hex, mnemonic, _seed, _xprv) in official() {
        let words: Vec<String> = mnemonic.split(' ').map(|s| s.to_string()).collect();
        // checksum passes
        validate_bip39_checksum(&wl, &words).unwrap();
        // entropy -> mnemonic reproduces (protocol order, checksum)
        let entropy = unhex(&entropy_hex);
        let rebuilt = entropy_to_mnemonic(&wl, &entropy).unwrap();
        assert_eq!(rebuilt, words, "entropy->mnemonic mismatch");
        // mnemonic -> entropy reproduces original entropy
        let back = mnemonic_to_entropy(&wl, &words).unwrap();
        assert_eq!(hex(&back), entropy_hex);
    }
}

#[test]
fn official_vectors_seed_trezor_passphrase() {
    let wl = load_wordlist().unwrap();
    for (_e, mnemonic, seed_hex, _xprv) in official() {
        let words: Vec<String> = mnemonic.split(' ').map(|s| s.to_string()).collect();
        // official vectors use passphrase "TREZOR"
        let got = derive_seed_hex_dev_harness(&words, "TREZOR");
        assert_eq!(got, seed_hex, "seed mismatch for: {mnemonic}");
        let _ = &wl;
    }
}

#[test]
fn supports_12_15_18_21_24() {
    let wl = load_wordlist().unwrap();
    // generated entropy of each size; valid checksum; roundtrip
    for ent_len in [16usize, 20, 24, 28, 32] {
        let entropy = vec![0xABu8; ent_len];
        let words = entropy_to_mnemonic(&wl, &entropy).unwrap();
        assert!(MNEMONIC_LENGTHS.contains(&words.len()));
        validate_bip39_checksum(&wl, &words).unwrap();
        assert_eq!(mnemonic_to_entropy(&wl, &words).unwrap(), entropy);
    }
}

#[test]
fn negative_checksum_wrong() {
    let wl = load_wordlist().unwrap();
    let words = parse_mnemonic(
        &wl,
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon", // last word should be "about"
    )
    .unwrap();
    assert_eq!(
        validate_bip39_checksum(&wl, &words).unwrap_err(),
        Error::ChecksumInvalid
    );
}

#[test]
fn negative_word_order_wrong() {
    let wl = load_wordlist().unwrap();
    let m = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let mut words = parse_mnemonic(&wl, m).unwrap();
    words.swap(0, 11); // order wrong -> checksum invalid
    assert_eq!(
        validate_bip39_checksum(&wl, &words).unwrap_err(),
        Error::ChecksumInvalid
    );
}

#[test]
fn negative_spelling_wrong() {
    let wl = load_wordlist().unwrap();
    // "abandon" -> "abandonn" unknown word
    let r = parse_mnemonic(
        &wl,
        "abandonn abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    );
    assert_eq!(r.unwrap_err(), Error::UnknownWord);
}

#[test]
fn negative_case_and_unicode_normalization() {
    let wl = load_wordlist().unwrap();
    // uppercase rejected (lowercase-exact)
    assert!(matches!(
        parse_mnemonic(&wl, "Abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap_err(),
        Error::NotLowercaseExact
    ));
    // Unicode combining variant of a letter rejected (no normalization)
    let combining = "abando\u{0301}n"; // ó via combining
    let r = parse_mnemonic(&wl, &format!("{combining} abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"));
    assert!(r.is_err());
    // fullwidth latin rejected
    let fullwidth = "\u{FF41}\u{FF42}\u{FF41}\u{FF4E}\u{FF44}\u{FF4F}\u{FF4E}"; // ａｂａｎｄｏｎ
    let r = parse_mnemonic(&wl, &format!("{fullwidth} abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"));
    assert!(r.is_err());
    // unknown word
    let r = parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon zzz");
    assert!(matches!(
        r.unwrap_err(),
        Error::UnknownWord | Error::ChecksumInvalid
    ));
}

#[test]
fn negative_extra_space_and_length() {
    let wl = load_wordlist().unwrap();
    assert!(parse_mnemonic(&wl, "abandon  abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").is_err());
    assert!(parse_mnemonic(&wl, " abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").is_err());
    assert!(parse_mnemonic(&wl, "abandon abandon abandon").is_err());
}

// ---------------- dev-time seed harness negatives ----------------

#[test]
fn seed_harness_wrong_passphrase_differs() {
    let wl = load_wordlist().unwrap();
    let words = parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
    let empty = derive_seed_hex_dev_harness(&words, "");
    let wrong = derive_seed_hex_dev_harness(&words, "wrongpassphrase");
    let trezor = derive_seed_hex_dev_harness(&words, "TREZOR");
    assert_ne!(empty, wrong);
    assert_ne!(empty, trezor);
    // empty-passphrase known reference (independent BIP39 spec construction; cross-checked in tools/)
    // (value not asserted here to keep this a relative check; official TREZOR case asserted above)
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
