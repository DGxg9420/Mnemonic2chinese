//! BIP39 English protocol adapter. MVP: standard BIP39 English, 12/15/18/21/24.
//! `source_normalization: lowercase-exact-bip39`. Full checksum. No custom BIP39.

use crate::error::{Error, Result};
use crate::unicode::nfkd;
use sha2::{Digest, Sha256, Sha512};

/// Pinned official BIP39 English wordlist (source order preserved).
pub const WORDLIST_BYTES: &[u8] = include_bytes!("../../protocols/bip39/english.txt");

/// Pinned sha256 of the official wordlist file.
pub const WORDLIST_SHA256: &str = include_str!("../../protocols/bip39/english.txt.sha256");

/// Wordlist asset name recorded in tables.
pub const SOURCE_WORDLIST_NAME: &str = "BIP39-English";
/// Protocol id used on CLI + tables.
pub const PROTOCOL_ID: &str = "bip39-en";
/// Protocol name.
pub const PROTOCOL_NAME: &str = "BIP39";
/// Protocol version.
pub const PROTOCOL_VERSION: &str = "standard-english";
/// Source normalization id.
pub const SOURCE_NORMALIZATION: &str = "lowercase-exact-bip39";
/// Supported mnemonic lengths.
pub const MNEMONIC_LENGTHS: [usize; 5] = [12, 15, 18, 21, 24];
/// Wordlist size.
pub const WORDLIST_LEN: usize = 2048;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    hex(&out)
}

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Pinned wordlist sha256 (trimmed).
pub fn pinned_wordlist_sha256() -> &'static str {
    WORDLIST_SHA256.trim()
}

/// `load_wordlist`: load official BIP39 English 2048, order preserved, hash-verified. Fail closed.
pub fn load_wordlist() -> Result<Vec<String>> {
    // `verify_wordlist_hash`
    let computed = sha256_hex(WORDLIST_BYTES);
    if computed != pinned_wordlist_sha256() {
        return Err(Error::WordlistHashMismatch);
    }
    let text =
        core::str::from_utf8(WORDLIST_BYTES).map_err(|_| Error::WordlistNotLowercaseExact)?;
    // official file: one lowercase word per line, trailing newline
    let words: Vec<String> = text
        .lines()
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect();
    verify_wordlist_structure(&words)?;
    Ok(words)
}

/// `verify_wordlist_hash` on raw bytes vs pinned sha256.
pub fn verify_wordlist_hash(bytes: &[u8]) -> Result<()> {
    if sha256_hex(bytes) == pinned_wordlist_sha256() {
        Ok(())
    } else {
        Err(Error::WordlistHashMismatch)
    }
}

fn verify_wordlist_structure(words: &[String]) -> Result<()> {
    if words.len() != WORDLIST_LEN {
        return Err(Error::WordlistCountMismatch { found: words.len() });
    }
    let mut seen = std::collections::HashSet::with_capacity(WORDLIST_LEN);
    for w in words {
        if w.is_empty() || !w.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(Error::WordlistNotLowercaseExact);
        }
        if !seen.insert(w.clone()) {
            return Err(Error::WordlistDuplicate);
        }
    }
    Ok(())
}

/// True if `word` is an official BIP39 English word (exact lowercase).
pub fn is_known_word(wordlist: &[String], word: &str) -> bool {
    // wordlist is sorted; binary search OK. exact match.
    wordlist.binary_search(&word.to_string()).is_ok()
}

/// Word index (11-bit) of exact word.
fn word_index(wordlist: &[String], word: &str) -> Result<u16> {
    match wordlist.binary_search(&word.to_string()) {
        Ok(i) => Ok(i as u16),
        Err(_) => Err(Error::UnknownWord),
    }
}

/// Split mnemonic into words. BIP39 uses single spaces; reject extra whitespace, empty,
/// non-lowercase, unknown. Source is NOT normalized.
pub fn parse_mnemonic(wordlist: &[String], mnemonic: &str) -> Result<Vec<String>> {
    // exactly single-space separated; reject leading/trailing/double space, tabs, newlines
    if mnemonic.is_empty() {
        return Err(Error::MnemonicLengthInvalid { found: 0 });
    }
    if mnemonic.chars().any(|c| c.is_whitespace() && c != ' ') {
        return Err(Error::NotLowercaseExact);
    }
    let words: Vec<&str> = mnemonic.split(' ').collect();
    for w in &words {
        if w.is_empty() {
            return Err(Error::NotLowercaseExact);
        }
        // exact lowercase-exact-bip39: ASCII lowercase only
        if !w.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(Error::NotLowercaseExact);
        }
        if !is_known_word(wordlist, w) {
            return Err(Error::UnknownWord);
        }
    }
    let n = words.len();
    if !MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::MnemonicLengthInvalid { found: n });
    }
    Ok(words.into_iter().map(|s| s.to_string()).collect())
}

/// `validate_bip39_checksum`. Full BIP39 checksum; 12/15/18/21/24; ENT 128/160/192/224/256;
/// checksum = ENT/32 bits; no custom BIP39. `words` must already be exact known words.
pub fn validate_bip39_checksum(wordlist: &[String], words: &[String]) -> Result<()> {
    let n = words.len();
    if !MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::MnemonicLengthInvalid { found: n });
    }
    let total_bits = n * 11;
    let ent_bits = total_bits * 32 / 33;
    debug_assert!(ent_bits.is_multiple_of(8));
    let ent_bytes = ent_bits / 8;

    // build full bitstream; first ent_bits are entropy, last cs_bits are checksum
    let mut bitstream: Vec<bool> = Vec::with_capacity(total_bits);
    for w in words {
        let idx = word_index(wordlist, w)?;
        for k in (0..11).rev() {
            bitstream.push((idx >> k) & 1 == 1);
        }
    }
    let entropy_bits = &bitstream[..ent_bits];
    let checksum_bits = &bitstream[ent_bits..];
    let mut entropy = vec![0u8; ent_bytes];
    for (i, b) in entropy_bits.iter().enumerate() {
        if *b {
            entropy[i / 8] |= 1 << (7 - (i % 8));
        }
    }
    let mut h = Sha256::new();
    h.update(&entropy);
    let digest = h.finalize();
    for (i, cb) in checksum_bits.iter().enumerate() {
        let bit = (digest[i / 8] >> (7 - (i % 8))) & 1 == 1;
        if bit != *cb {
            return Err(Error::ChecksumInvalid);
        }
    }
    Ok(())
}

/// Decode mnemonic -> entropy bytes (after checksum validation). Not used for MVP recovery;
/// exposed for the development-time seed harness and tests.
pub fn mnemonic_to_entropy(wordlist: &[String], words: &[String]) -> Result<Vec<u8>> {
    validate_bip39_checksum(wordlist, words)?;
    let total_bits = words.len() * 11;
    let ent_bits = total_bits * 32 / 33;
    let mut bitstream: Vec<bool> = Vec::with_capacity(total_bits);
    for w in words {
        let idx = word_index(wordlist, w)?;
        for k in (0..11).rev() {
            bitstream.push((idx >> k) & 1 == 1);
        }
    }
    let mut entropy = vec![0u8; ent_bits / 8];
    for (i, b) in bitstream[..ent_bits].iter().enumerate() {
        if *b {
            entropy[i / 8] |= 1 << (7 - (i % 8));
        }
    }
    Ok(entropy)
}

/// Generate a mnemonic from entropy (dev/test only; MVP core doesn't need key generation).
pub fn entropy_to_mnemonic(wordlist: &[String], entropy: &[u8]) -> Result<Vec<String>> {
    let ent_bytes = entropy.len();
    let total_bits = ent_bytes * 8 + ent_bytes / 4; // ENT + ENT/32
    let cs_bits = ent_bytes / 4;
    if !total_bits.is_multiple_of(11) {
        return Err(Error::ChecksumInvalid);
    }
    let mut h = Sha256::new();
    h.update(entropy);
    let digest = h.finalize();
    let mut bitstream: Vec<bool> = Vec::with_capacity(total_bits);
    for byte in entropy {
        for k in (0..8).rev() {
            bitstream.push((byte >> k) & 1 == 1);
        }
    }
    for i in 0..cs_bits {
        bitstream.push((digest[i / 8] >> (7 - (i % 8))) & 1 == 1);
    }
    let n = total_bits / 11;
    let mut words = Vec::with_capacity(n);
    for chunk in bitstream.chunks(11) {
        let mut idx: u16 = 0;
        for b in chunk {
            idx = (idx << 1) | (*b as u16);
        }
        words.push(wordlist[idx as usize].clone());
    }
    Ok(words)
}

// ---------------- Development-time BIP39 seed harness (NOT MVP runtime verification) ----------

/// BIP39 seed derivation. **Development-time test harness only.**
/// PBKDF2-HMAC-SHA512, 2048 rounds, salt `mnemonic` + passphrase, 64-byte seed.
/// mnemonic + passphrase NFKD-normalized per BIP39. NOT a runtime seed/address verification.
pub fn derive_seed_dev_harness(mnemonic_words: &[String], passphrase: &str) -> [u8; 64] {
    let mnemonic_normalized = nfkd(&mnemonic_words.join(" "));
    let salt = format!("mnemonic{}", nfkd(passphrase));
    let mut out = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<Sha512>(
        mnemonic_normalized.as_bytes(),
        salt.as_bytes(),
        2048,
        &mut out,
    );
    out
}

/// Hex-encoded seed for harness comparison.
pub fn derive_seed_hex_dev_harness(mnemonic_words: &[String], passphrase: &str) -> String {
    hex(&derive_seed_dev_harness(mnemonic_words, passphrase))
}

// ---------------- ProtocolAdapter interface reservation ----------------

/// `ProtocolAdapter` interface (fields per DEVELOPMENT_PLAN §10). MVP implements BIP39 English only.
pub trait ProtocolAdapter {
    fn protocol_id(&self) -> &str;
    fn protocol_version(&self) -> &str;
    fn wordlist(&self) -> Result<Vec<String>>;
    fn source_count(&self) -> usize;
    fn mnemonic_lengths(&self) -> &[usize];
    fn normalization(&self) -> &str;
    /// checksum validation (protocol-specific; NOT assumed reusable across protocols)
    fn checksum_validation(&self, words: &[String]) -> Result<()>;
    /// recovery validation (what MVP verifies)
    fn recovery_validation(&self, words: &[String]) -> Result<()>;
    /// seed derivation (development-time; not MVP runtime verification)
    fn seed_derivation_dev(&self, words: &[String], passphrase: &str) -> Option<String>;
    /// which source set a table binds to
    fn table_source_set(&self) -> Result<Vec<String>>;
}

/// BIP39 English adapter (MVP).
pub struct Bip39English;

impl ProtocolAdapter for Bip39English {
    fn protocol_id(&self) -> &str {
        PROTOCOL_ID
    }
    fn protocol_version(&self) -> &str {
        PROTOCOL_VERSION
    }
    fn wordlist(&self) -> Result<Vec<String>> {
        load_wordlist()
    }
    fn source_count(&self) -> usize {
        WORDLIST_LEN
    }
    fn mnemonic_lengths(&self) -> &[usize] {
        &MNEMONIC_LENGTHS
    }
    fn normalization(&self) -> &str {
        SOURCE_NORMALIZATION
    }
    fn checksum_validation(&self, words: &[String]) -> Result<()> {
        validate_bip39_checksum(&load_wordlist()?, words)
    }
    fn recovery_validation(&self, words: &[String]) -> Result<()> {
        // MVP recovery validation: words known + order + checksum (re-encode match done in encode/decode)
        let wl = load_wordlist()?;
        validate_bip39_checksum(&wl, words)
    }
    fn seed_derivation_dev(&self, words: &[String], passphrase: &str) -> Option<String> {
        Some(derive_seed_hex_dev_harness(words, passphrase))
    }
    fn table_source_set(&self) -> Result<Vec<String>> {
        load_wordlist()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordlist_loads_2048_pinned() {
        let wl = load_wordlist().unwrap();
        assert_eq!(wl.len(), 2048);
        assert_eq!(wl.first().unwrap(), "abandon");
        assert_eq!(wl.last().unwrap(), "zoo");
        assert!(is_known_word(&wl, "apple"));
        assert!(is_known_word(&wl, "stumble"));
        assert!(is_known_word(&wl, "oval"));
        assert!(!is_known_word(&wl, "Abandon"));
        assert!(!is_known_word(&wl, "abandonx"));
    }

    #[test]
    fn pinned_hash_constant() {
        assert_eq!(
            pinned_wordlist_sha256(),
            "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda"
        );
    }

    #[test]
    fn official_vector_12_abandon_about() {
        let wl = load_wordlist().unwrap();
        let words = parse_mnemonic(
            &wl,
            "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        )
        .unwrap();
        validate_bip39_checksum(&wl, &words).unwrap();
        assert_eq!(
            derive_seed_hex_dev_harness(&words, "TREZOR"),
            "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04"
        );
    }
}
