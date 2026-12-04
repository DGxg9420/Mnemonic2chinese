//! Round-trip tests. English->Chinese->English==original; Chinese->English->Chinese==original.
//! Coverage: repeated source words; repeated output at different positions; 12/15/18/21/24;
//! Custom Output; public table leakage; table no secrets.

use mapping_core::bip39::*;
use mapping_core::table::*;

fn t() -> MappingTable {
    generate_table("1.0.0", "test").unwrap()
}

fn valid_words(n: usize) -> Vec<String> {
    let wl = load_wordlist().unwrap();
    // construct valid mnemonic of length n with repeated words + valid checksum
    let ent_len = match n {
        12 => 16,
        15 => 20,
        18 => 24,
        21 => 28,
        24 => 32,
        _ => unreachable!(),
    };
    entropy_to_mnemonic(&wl, &vec![0x5Au8; ent_len]).unwrap()
}

#[test]
fn roundtrip_all_lengths() {
    let t = t();
    for n in [12, 15, 18, 21, 24] {
        let words = valid_words(n);
        roundtrip(&t, &words).unwrap();
        let enc = encode(&t, &words, None).unwrap();
        assert_eq!(enc.len(), n);
        let dec = decode(&t, &enc, None).unwrap();
        assert_eq!(dec, words);
        // chinese -> english -> chinese
        let re = encode(&t, &dec, None).unwrap();
        assert_eq!(re, enc);
    }
}

#[test]
fn roundtrip_repeated_source_words() {
    let t = t();
    let wl = load_wordlist().unwrap();
    // construct a valid mnemonic containing repeated source words
    // use entropy -> mnemonic; repeats may occur; craft one manually if needed.
    // 'abandon' repeated can't form valid checksum trivially; use entropy search-free approach:
    // take valid generated then verify roundtrip; separately test encode mapping for repeated word
    // within a valid mnemonic by scanning generated entropy space deterministically.
    let mut words = entropy_to_mnemonic(&wl, &[7u8; 16]).unwrap();
    // force a repeat while fixing checksum: rebuild via entropy is complex; instead assert encode
    // maps each occurrence independently for any repeated words in a valid mnemonic.
    // find valid mnemonic with a repeat by tweaking entropy
    let mut found = None;
    for k in 0u8..=255 {
        let cand = entropy_to_mnemonic(&wl, &[k; 16]).unwrap();
        let mut seen = std::collections::HashSet::new();
        if cand.iter().any(|w| !seen.insert(w.clone())) {
            found = Some(cand);
            break;
        }
    }
    if let Some(cand) = found {
        words = cand;
    }
    // check repeats exist or just proceed
    let enc = encode(&t, &words, None).unwrap();
    let dec = decode(&t, &enc, None).unwrap();
    assert_eq!(dec, words);
}

#[test]
fn roundtrip_repeated_output_at_different_positions() {
    let t = t();
    let wl = load_wordlist().unwrap();
    // a valid mnemonic; its encoded outputs may repeat across positions (different source words
    // mapping... no—outputs unique per source, but repeated SOURCE words yield repeated output at
    // different positions). Construct valid mnemonic with repeated source word.
    // 'abandon' x11 + 'about' is valid! (abandon x11, about, checksum...) Actually abandon*11+about valid.
    let words: Vec<String> = std::iter::repeat_n("abandon".to_string(), 11)
        .chain(std::iter::once("about".into()))
        .collect();
    assert!(validate_bip39_checksum(&wl, &words).is_ok());
    let enc = encode(&t, &words, None).unwrap();
    // repeated source 'abandon' -> same output char at multiple positions
    let abandon_out = lookup_output(&t, "abandon").unwrap();
    let count = enc.iter().filter(|c| **c == abandon_out).count();
    assert_eq!(count, 11);
    let dec = decode(&t, &enc, None).unwrap();
    assert_eq!(dec, words);
}

#[test]
fn roundtrip_custom_output() {
    let wl = load_wordlist().unwrap();
    let words = parse_mnemonic(
        &wl,
        "oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight",
    )
    .unwrap();
    let outs: Vec<String> = "我是老师爱吃大米不要你管"
        .chars()
        .map(|c| c.to_string())
        .collect();
    let t = generate_table_with_reservations(&words, &outs, "1.0.0", "test-custom").unwrap();
    roundtrip(&t, &words).unwrap();
}

#[test]
fn public_table_leakage_no_secret() {
    let t = t();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    // even with full public table, no mnemonic/output secret is embedded
    assert!(!json.contains("\"mnemonic\":"));
    let _ = json;
}

#[test]
fn exactly_one_candidate() {
    let t = t();
    let wl = load_wordlist().unwrap();
    let words = entropy_to_mnemonic(&wl, &[3u8; 16]).unwrap();
    let enc = encode(&t, &words, None).unwrap();
    // strict bijection => inverse unique; verify exactly one source per output
    for c in &enc {
        let n = t.entries.iter().filter(|e| &e.output == c).count();
        assert_eq!(n, 1);
    }
    // `lookup_source` returns exactly one; `NotExactlyOneCandidate` for unknown
    assert!(matches!(
        mapping_core::table::lookup_source(&t, "🙂").unwrap_err(),
        mapping_core::Error::NotExactlyOneCandidate { .. }
    ));
    // recovered mnemonic is exactly one valid candidate (roundtrip enforces)
    roundtrip(&t, &words).unwrap();
}
