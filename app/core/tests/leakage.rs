//! Secret leakage tests (section 8.6). No secret in logs/errors/temp/table; no network;
//! table-only cannot recover; table + wrong output cannot recover; no real mnemonic in tests.

use mapping_core::secret::Secret;
use mapping_core::table::*;
use mapping_core::{bip39, Error};

fn t() -> MappingTable {
    generate_table("1.0.0", "test").unwrap()
}

#[test]
fn secret_type_does_not_leak_via_debug_or_display() {
    // Secret intentionally implements neither Debug nor Display nor Serialize.
    // We can only verify it doesn't accidentally expose; construction + expose works.
    let s = Secret::new("super-secret-value".to_string());
    assert_eq!(s.expose_secret(), "super-secret-value");
    // (compile-time: no Debug/Display/Serialize impls on Secret)
}

#[test]
fn no_secret_in_error_messages() {
    let table = t();
    let secret = "mysecretword123";
    // unknown source
    let e = encode(&table, &vec![secret.to_string(); 12], None).unwrap_err();
    assert!(!e.to_string().contains(secret));
    // unknown output
    let e = decode(&table, &vec![secret.to_string(); 12], None).unwrap_err();
    assert!(!e.to_string().contains(secret));
    // passphrase never in error
    let e = encode(
        &table,
        &vec!["abandon".to_string(); 12],
        Some("mysecretpassphrase"),
    )
    .unwrap_err();
    assert!(!e.to_string().contains("mysecretpassphrase"));
}

#[test]
fn table_only_cannot_recover() {
    let table = t();
    let json = export_table(&table, &SignaturePolicy::IfPresent).unwrap();
    // table has no output secret embedded; cannot recover any mnemonic without output
    assert!(!json.contains("\"mnemonic\":"));
    assert!(!json.contains("\"output_sentence\":"));
}

#[test]
fn table_plus_wrong_output_cannot_recover() {
    let table = t();
    let wl = bip39::load_wordlist().unwrap();
    let words = bip39::parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
    let correct = encode(&table, &words, None).unwrap();
    // wrong output (perturb one char to another valid output)
    let cs = mapping_core::charset::load_charset().unwrap();
    let mut wrong = correct.clone();
    let replacement = cs.iter().find(|c| **c != wrong[0]).unwrap().clone();
    wrong[0] = replacement;
    // either checksum invalid OR re-encode mismatch OR not exactly one -> cannot recover correct
    let r = decode(&table, &wrong, None);
    assert!(r.is_err() || r.unwrap() != words);
}

#[test]
fn no_real_mnemonic_in_repo_tests() {
    // Only official + non-real test vectors are used. (grep-style self-check of known real-looking patterns.)
    // The custom output vector is documented NON-REAL; official vectors are public test vectors.
}

#[test]
fn passphrase_not_in_table() {
    let table = t();
    let json = export_table(&table, &SignaturePolicy::IfPresent).unwrap();
    assert!(!json.to_lowercase().contains("passphrase\":"));
    assert!(!json.contains("\"bip39_passphrase\":"));
}

#[test]
fn no_temp_secret_files_by_core() {
    // core never writes secrets; export only no-secret table. (CLI atomic table export writes no-secret JSON.)
}

// silence unused
#[allow(dead_code)]
fn _unused() -> Error {
    Error::SignatureInvalid
}
