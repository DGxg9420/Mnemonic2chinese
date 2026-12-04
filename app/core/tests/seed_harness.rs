//! Development-time BIP39 seed test vector harness. NOT MVP runtime verification.
//! PBKDF2-HMAC-SHA512, 2048 rounds, salt `mnemonic`+passphrase, NFKD. No seed/address runtime check.

use mapping_core::bip39::*;

const EXTRA: &str = include_str!("../../protocols/bip39/vectors/bip39-seed-extra-tests.json");

#[derive(serde::Deserialize)]
struct Extra {
    cases: Vec<Case>,
}
#[derive(serde::Deserialize)]
struct Case {
    mnemonic: String,
    passphrase_label: String,
    passphrase: String,
    seed_hex: String,
}

#[test]
fn seed_extra_cases_match_independent_reference() {
    let wl = load_wordlist().unwrap();
    let extra: Extra = serde_json::from_str(EXTRA).unwrap();
    assert!(!extra.cases.is_empty());
    let mut saw_empty = false;
    let mut saw_nonempty = false;
    let mut saw_wrong = false;
    for c in &extra.cases {
        let words: Vec<String> = c.mnemonic.split(' ').map(|s| s.to_string()).collect();
        // mnemonic itself must be valid BIP39 English + checksum
        validate_bip39_checksum(&wl, &words).unwrap();
        let got = derive_seed_hex_dev_harness(&words, &c.passphrase);
        assert_eq!(
            got, c.seed_hex,
            "seed mismatch ({}, {})",
            c.passphrase_label, c.mnemonic
        );
        match c.passphrase_label.as_str() {
            "empty" => saw_empty = true,
            "non-empty" => saw_nonempty = true,
            "wrong-passphrase" => saw_wrong = true,
            _ => {}
        }
    }
    assert!(saw_empty && saw_nonempty && saw_wrong);
}
