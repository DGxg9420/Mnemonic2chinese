//! Custom Output / Reserved Output tests. NON-REAL test vector; NOT for real funds.

use mapping_core::bip39;
use mapping_core::table::*;
use mapping_core::Error;

const CUSTOM_MNEMONIC: &str =
    "oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight";
const CUSTOM_OUTPUT: &str = "我是老师爱吃大米不要你管";

fn custom_words() -> Vec<String> {
    CUSTOM_MNEMONIC.split(' ').map(|s| s.to_string()).collect()
}

fn custom_chars() -> Vec<String> {
    CUSTOM_OUTPUT.chars().map(|c| c.to_string()).collect()
}

#[test]
fn section8_test_vector_checksum_and_mapping() {
    let wl = bip39::load_wordlist().unwrap();
    let words = custom_words();
    // valid BIP39 English 12-word; checksum passes
    bip39::validate_bip39_checksum(&wl, &words).unwrap();
    // 12 outputs; in charset
    let outs = custom_chars();
    assert_eq!(outs.len(), 12);
    // no duplicate outputs
    let mut seen = std::collections::HashSet::new();
    for o in &outs {
        assert!(seen.insert(o.clone()));
    }
    // full mapping
    let t = generate_table_with_reservations(&words, &outs, "1.0.0", "test-custom-not-for-funds")
        .unwrap();
    let expected = [
        ("oval", "我"),
        ("mechanic", "是"),
        ("exhaust", "老"),
        ("comfort", "师"),
        ("stumble", "爱"),
        ("grit", "吃"),
        ("cream", "大"),
        ("cause", "米"),
        ("liquid", "不"),
        ("medal", "要"),
        ("avocado", "你"),
        ("tonight", "管"),
    ];
    for (src, out) in expected {
        assert_eq!(lookup_output(&t, src).unwrap(), out);
    }
    // full bijection + verify
    verify_table(&t, &SignaturePolicy::IfPresent).unwrap();
    // round-trip
    roundtrip(&t, &words).unwrap();
    // encode output == requested output
    let encoded = encode(&t, &words, None).unwrap();
    assert_eq!(encoded.concat(), CUSTOM_OUTPUT);
    // decode back
    let decoded = decode(&t, &encoded, None).unwrap();
    assert_eq!(decoded, words);
    // custom_reservations recorded
    assert_eq!(t.custom_reservations.len(), 12);
    let stumble = t
        .custom_reservations
        .iter()
        .find(|r| r.source == "stumble")
        .unwrap();
    assert_eq!(stumble.output, "爱");
    assert_eq!(stumble.position, 5);
    assert_eq!(stumble.note, "user-reserved; not secret");
}

#[test]
fn collision_example_apple_ai_stumble_ai() {
    // Hypothetical illegal starting state apple->爱 AND stumble->爱; request stumble->爱.
    // swap_mappings must remove old apple->爱, move apple to other free output, no collision retained.
    let wl = bip39::load_wordlist().unwrap();
    let cs = mapping_core::charset::load_charset().unwrap();

    // build a valid random table first
    let base = generate_table("1.0.0", "test").unwrap();

    // craft illegal entries: apple->爱, stumble->爱 (temporarily invalid), other outputs shifted
    let entries = base.entries.clone();
    // find what apple currently maps to, what stumble maps to, and who has 爱
    let ai_idx = entries.iter().position(|e| e.output == "爱").unwrap();
    let apple_idx = entries.iter().position(|e| e.source == "apple").unwrap();
    let stumble_idx = entries.iter().position(|e| e.source == "stumble").unwrap();

    // Force illegal duplicate to test handling in swap_mappings:
    // We simulate by directly constructing entries vector (not via verify).
    // Reset outputs to a known valid bijection, then force apple->爱 conflict.
    let outs: Vec<String> = cs.clone();
    // shuffle-ish deterministic order not needed; assign outputs round-robin
    let mut bij: Vec<TableEntry> = Vec::new();
    for (i, w) in wl.iter().enumerate() {
        bij.push(TableEntry {
            source: w.clone(),
            output: outs[i].clone(),
        });
    }
    let _ = (ai_idx, apple_idx, stumble_idx, entries);

    // valid bijection, then manually swap stumble to 爱-collision state for the test:
    // find whoever has 爱
    let who_ai = bij.iter().position(|e| e.output == "爱").unwrap();
    let apple = bij.iter().position(|e| e.source == "apple").unwrap();
    let stumble = bij.iter().position(|e| e.source == "stumble").unwrap();
    // swap apple with whoever has 爱 so apple->爱, leaving who_ai with apple's old output
    if who_ai != apple {
        let tmp = bij[apple].output.clone();
        bij[apple].output = bij[who_ai].output.clone();
        bij[who_ai].output = tmp;
    }
    // now apple->爱 validly; create illegal duplicate stumble->爱 (invalid state, as doc notes)
    // (doc says this illegal state may exist in a hypothetical; swap_mappings must handle it)
    // We can't run verify on it, but swap_mappings only needs to fix it.
    let stumble_old = bij[stumble].output.clone();
    bij[stumble].output = "爱".to_string();
    // now two sources -> 爱 (apple + stumble); output stumble_old has no source.
    let _ = stumble_old;

    let reservations = vec![ReservationRequest {
        source: "stumble".into(),
        output: "爱".into(),
    }];
    let fixed = swap_mappings(bij, &reservations).unwrap();

    // verify full bijection
    let mut sources = std::collections::HashSet::new();
    let mut outputs = std::collections::HashSet::new();
    for e in &fixed {
        assert!(sources.insert(e.source.clone()));
        assert!(outputs.insert(e.output.clone()));
    }
    assert_eq!(sources.len(), 2048);
    assert_eq!(outputs.len(), 2048);
    // stumble->爱
    let stumble_e = fixed.iter().find(|e| e.source == "stumble").unwrap();
    assert_eq!(stumble_e.output, "爱");
    // old apple->爱 removed: apple not ->爱
    let apple_e = fixed.iter().find(|e| e.source == "apple").unwrap();
    assert_ne!(apple_e.output, "爱");
}

#[test]
fn reserve_outputs_constraints() {
    let wl = bip39::load_wordlist().unwrap();
    let cs = mapping_core::charset::load_charset().unwrap();
    let words = custom_words();
    let outs = custom_chars();

    // ok
    reserve_outputs(&wl, &cs, &words, &outs).unwrap();

    // length mismatch
    let mut short = outs.clone();
    short.pop();
    assert_eq!(
        reserve_outputs(&wl, &cs, &words, &short).unwrap_err(),
        Error::CustomOutputLengthMismatch
    );

    // source not in wordlist
    let mut bad_src = words.clone();
    bad_src[0] = "notaword".into();
    assert!(matches!(
        reserve_outputs(&wl, &cs, &bad_src, &outs).unwrap_err(),
        Error::CustomOutputSourceNotInWordlist
    ));

    // output not in charset
    let mut bad_out = outs.clone();
    bad_out[0] = "🙂".into();
    assert_eq!(
        reserve_outputs(&wl, &cs, &words, &bad_out).unwrap_err(),
        Error::CustomOutputNotInCharset
    );

    // duplicate output
    let mut dup_out = outs.clone();
    dup_out[1] = dup_out[0].clone();
    assert_eq!(
        reserve_outputs(&wl, &cs, &words, &dup_out).unwrap_err(),
        Error::CustomOutputDuplicateOutput
    );

    // output not a single char / punctuation
    let mut bad = outs.clone();
    bad[0] = "我是".into();
    assert!(reserve_outputs(&wl, &cs, &words, &bad).is_err());

    // invalid mnemonic checksum on source_words (wrong order breaks checksum)
    let mut badchk = words.clone();
    badchk.swap(0, 1);
    let r = reserve_outputs(&wl, &cs, &badchk, &outs);
    assert!(
        matches!(r.as_ref().unwrap_err(), Error::CustomOutputChecksumInvalid),
        "got {:?}",
        r
    );
}

#[test]
fn custom_output_not_saved_separately_table_only() {
    let t = generate_table_with_reservations(&custom_words(), &custom_chars(), "1.0.0", "test")
        .unwrap();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    // no forbidden secrets
    for forbidden in [
        "\"mnemonic\":",
        "\"seed\":",
        "private_key",
        "passphrase",
        "wallet_backup",
        "rng_state",
    ] {
        // `mnemonic_lengths` is allowed; check `"mnemonic"` exact key
        assert!(!json.contains(forbidden), "leaked {forbidden}");
    }
    // re-import + verify
    let t2 = import_table(&json, &SignaturePolicy::IfPresent).unwrap();
    assert_eq!(t, t2);
}
