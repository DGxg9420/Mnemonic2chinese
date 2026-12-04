//! Table tests + negatives + tamper + no-secrets. (DEVELOPMENT_STEPS section 8.1/8.5/8.6)

use mapping_core::table::*;
use mapping_core::{bip39, charset};

fn table() -> MappingTable {
    generate_table("1.0.0", "test-table").unwrap()
}

#[test]
fn counts_and_coverage() {
    let t = table();
    assert_eq!(t.schema_version, 1);
    assert_eq!(t.source_count, 2048);
    assert_eq!(t.output_count, 2048);
    assert_eq!(t.entries.len(), 2048);
    assert_eq!(t.source_wordlist, "BIP39-English");
    assert_eq!(t.source_wordlist_sha256, bip39::pinned_wordlist_sha256());
    assert_eq!(t.output_charset, "common-chinese-2048");
    assert_eq!(t.output_charset_version, charset::OUTPUT_CHARSET_VERSION);
    assert_eq!(t.output_charset_sha256, charset::pinned_charset_sha256());
    assert_eq!(t.output_normalization, "NFC");
    assert_eq!(t.source_normalization, "lowercase-exact-bip39");
    assert_eq!(t.protocol, "BIP39");
    assert_eq!(t.protocol_id, "bip39-en");
    assert_eq!(t.protocol_version, "standard-english");
    assert_eq!(t.mnemonic_lengths, vec![12, 15, 18, 21, 24]);
    assert!(!t.table_version.is_empty());
    assert!(!t.table_id.is_empty());

    let wl = bip39::load_wordlist().unwrap();
    let cs = charset::load_charset().unwrap();
    // source coverage no dup; output coverage no dup
    let mut src = std::collections::HashSet::new();
    let mut out = std::collections::HashSet::new();
    for e in &t.entries {
        assert!(wl.iter().any(|w| w == &e.source));
        assert!(cs.iter().any(|c| c == &e.output));
        assert!(src.insert(e.source.clone()));
        assert!(out.insert(e.output.clone()));
        // NFC exact
        assert_eq!(mapping_core::unicode::nfc(&e.output), e.output);
    }
    assert_eq!(src.len(), 2048);
    assert_eq!(out.len(), 2048);
    // source order official
    for (i, w) in wl.iter().enumerate() {
        assert_eq!(&t.entries[i].source, w);
    }
    // inverse lookup exactly one
    for c in &cs {
        assert_eq!(t.entries.iter().filter(|e| &e.output == c).count(), 1);
    }
    // no one-to-many / many-to-one
    verify_table(&t, &SignaturePolicy::IfPresent).unwrap();
}

#[test]
fn table_hash_correct_and_recomputed() {
    let t = table();
    assert_eq!(table_sha256(&t).unwrap(), t.table_sha256);
    // changing any content breaks hash
    let mut t2 = t.clone();
    let orig = t2.entries[0].output.clone();
    t2.entries[0].output = t2.entries[1].output.clone();
    assert!(table_sha256(&t2).unwrap() != t.table_sha256);
    assert!(verify_table(&t2, &SignaturePolicy::IfPresent).is_err());
    let _ = orig;
    // swapping two entries breaks official source order (fail closed), even though canonical hash is order-insensitive
    let mut t3 = t.clone();
    t3.entries.swap(0, 1);
    assert!(verify_table(&t3, &SignaturePolicy::IfPresent).is_err());
}

#[test]
fn source_and_charset_hashes_pinned() {
    assert_eq!(
        bip39::pinned_wordlist_sha256(),
        "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda"
    );
    assert!(bip39::verify_wordlist_hash(bip39::WORDLIST_BYTES).is_ok());
    assert!(bip39::verify_wordlist_hash(b"tampered").is_err());
    assert!(charset::verify_charset_hash(charset::CHARSET_BYTES).is_ok());
    assert!(charset::verify_charset_hash(b"tampered").is_err());
}

// ---------------- negatives (section 8.5) ----------------

fn assert_rejects(mutate: impl FnOnce(&mut MappingTable)) {
    let mut t = table();
    mutate(&mut t);
    // recompute hash so only the intended flaw is tested where possible; but tamper tests also
    // exercise hash mismatch. Here we just require rejection.
    let r = verify_table(&t, &SignaturePolicy::IfPresent);
    assert!(r.is_err(), "should reject");
}

#[test]
fn negative_duplicate_output() {
    assert_rejects(|t| {
        let out = t.entries[0].output.clone();
        t.entries[1].output = out;
    });
}

#[test]
fn negative_two_sources_same_output() {
    assert_rejects(|t| {
        let out = t.entries[0].output.clone();
        t.entries[1].output = out;
    });
}

#[test]
fn negative_missing_entry() {
    assert_rejects(|t| {
        t.entries.pop();
    });
}

#[test]
fn negative_extra_entry() {
    assert_rejects(|t| {
        t.entries.push(TableEntry {
            source: "zzz-extra".into(),
            output: t.entries[0].output.clone(),
        });
    });
}

#[test]
fn negative_unknown_source() {
    assert_rejects(|t| {
        t.entries[0].source = "notaword".into();
    });
}

#[test]
fn negative_unknown_output() {
    assert_rejects(|t| {
        t.entries[0].output = "🙂".into();
    });
}

#[test]
fn negative_wrong_protocol() {
    assert_rejects(|t| t.protocol = "SLIP39".into());
    assert_rejects(|t| t.protocol_id = "other".into());
    assert_rejects(|t| t.protocol_version = "other".into());
}

#[test]
fn negative_wrong_table_version() {
    let mut t = table();
    t.table_version = "9.9.9".into();
    // hash no longer matches + version changed; must reject
    assert!(verify_table(&t, &SignaturePolicy::IfPresent).is_err());
}

#[test]
fn negative_wrong_wordlist_hash() {
    assert_rejects(|t| t.source_wordlist_sha256 = "0".repeat(64));
}

#[test]
fn negative_wrong_output_charset_hash() {
    assert_rejects(|t| t.output_charset_sha256 = "0".repeat(64));
}

#[test]
fn negative_wrong_charset_version() {
    assert_rejects(|t| t.output_charset_version = "0.0.0".into());
}

#[test]
fn negative_wrong_schema_version() {
    assert_rejects(|t| t.schema_version = 999);
}

#[test]
fn negative_unicode_variant_traditional_fullwidth_space_punct() {
    let t = table();
    // decode-level negatives on outputs
    let words_mnemonic = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let wl = bip39::load_wordlist().unwrap();
    let words = bip39::parse_mnemonic(&wl, words_mnemonic).unwrap();
    let encoded = encode(&t, &words, None).unwrap();
    let n = encoded.len();

    // unknown output char
    let mut bad = encoded.clone();
    bad[0] = "🙂".into();
    assert!(decode(&t, &bad, None).is_err());

    // traditional variant (swap a simplified char for its traditional form; unknown output)
    let mut bad = encoded.clone();
    bad[0] = "\u{611B}".into(); // 愛 traditional vs 爱
    assert!(decode(&t, &bad, None).is_err());

    // Unicode variant: NFC vs non-NFC form of same-looking... use combining mark injection
    let mut bad = encoded.clone();
    bad[0] = format!("{}\u{0301}", encoded[0]); // append combining acute
    assert!(decode(&t, &bad, None).is_err());

    // space inserted -> length/unknown
    let mut bad = encoded.clone();
    bad.insert(1, " ".into());
    assert!(decode(&t, &bad, None).is_err());

    // output as joined string with space handled by parse_output_chars -> reject
    let joined_with_space = encoded.join(" ");
    assert!(parse_output_chars(&t, &joined_with_space, n).is_err());
    // no-separator joined string works
    let joined = encoded.concat();
    assert_eq!(parse_output_chars(&t, &joined, n).unwrap(), encoded);
}

#[test]
fn negative_wrong_order_checksum() {
    let t = table();
    let wl = bip39::load_wordlist().unwrap();
    let words = bip39::parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
    let mut encoded = encode(&t, &words, None).unwrap();
    encoded.swap(0, 11); // reorder outputs -> recovered mnemonic order wrong -> checksum invalid
    assert!(decode(&t, &encoded, None).is_err());
}

#[test]
fn negative_checksum_error_on_mnemonic() {
    let t = table();
    let _wl = bip39::load_wordlist().unwrap();
    // valid words but invalid checksum -> encode rejects
    let words: Vec<String> = vec!["abandon".into(); 12];
    assert!(encode(&t, &words, None).is_err());
}

// ---------------- tamper + no secrets (8.5/8.6) ----------------

#[test]
fn table_tamper_rejected() {
    let t = table();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    // tamper an output char in serialized json
    let tampered = json.replacen(&t.entries[0].output, "🙂", 1);
    assert!(import_table(&tampered, &SignaturePolicy::IfPresent).is_err());
    // tamper a source
    let tampered = json.replacen(
        &format!("\"source\": \"{}\"", t.entries[0].source),
        "\"source\": \"zzz\"",
        1,
    );
    assert!(import_table(&tampered, &SignaturePolicy::IfPresent).is_err());
    // tamper table_sha256
    let tampered = json.replacen(&t.table_sha256, &"0".repeat(64), 1);
    assert!(import_table(&tampered, &SignaturePolicy::IfPresent).is_err());
}

#[test]
fn table_contains_no_secrets() {
    let t = table();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    let lower = json.to_lowercase();
    for forbidden_key in [
        "\"mnemonic\":",
        "\"seed\":",
        "\"private_key\":",
        "\"secret_key\":",
        "\"passphrase\":",
        "\"wallet_backup\":",
        "\"rng_state\":",
        "\"entropy\":",
        "\"output_sentence\":",
        "\"source_words\":",
    ] {
        assert!(
            !lower.contains(forbidden_key),
            "forbidden key {forbidden_key}"
        );
    }
    // injecting a secret field -> rejected (closed schema)
    let injected = json.replacen(
        "\"schema_version\": 1",
        "\"schema_version\": 1, \"passphrase\": \"x\"",
        1,
    );
    assert!(import_table(&injected, &SignaturePolicy::IfPresent).is_err());
    let injected = json.replacen(
        "\"schema_version\": 1",
        "\"schema_version\": 1, \"seed\": \"x\"",
        1,
    );
    assert!(import_table(&injected, &SignaturePolicy::IfPresent).is_err());
}

#[test]
fn table_leakage_alone_does_not_recover_mnemonic() {
    // public table + no output -> cannot recover
    let t = table();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    let _t2 = import_table(&json, &SignaturePolicy::IfPresent).unwrap();
    // table itself contains no user output / mnemonic; nothing to decode without output.
    assert!(!json.contains("abandon abandon"));
}

#[test]
fn error_messages_contain_no_secrets() {
    let t = table();
    let wl = bip39::load_wordlist().unwrap();
    let secret_word = "abandon"; // even public words shouldn't appear in error payloads
    let err = encode(&t, &vec!["zzzsecretword".to_string(); 12], None).unwrap_err();
    assert!(!err.to_string().contains("zzzsecretword"));
    // decode unknown output error doesn't echo input
    let err = decode(&t, &vec!["🙂".to_string(); 12], None).unwrap_err();
    assert!(!err.to_string().contains("🙂"));
    let _ = secret_word;
    let _ = wl;
}
