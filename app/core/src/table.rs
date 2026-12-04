//! Mapping table: schema v1, canonicalization, `table_sha256`, strict bijection,
//! `generate_table`, `reserve_outputs`, `swap_mappings`, `verify_table`, export/import.

use crate::bip39;
use crate::charset;
use crate::error::{Error, Result};
use crate::unicode::{contains_combining_mark, is_nfc, nfc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_TABLE_VERSION: &str = "1.0.0";
pub const RESERVED_NOTE: &str = "user-reserved; not secret";

/// One table entry. Source is a public BIP39 English word; output a member of the 2048 charset.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TableEntry {
    pub source: String,
    pub output: String,
}

/// Recorded custom reservation (schema `custom_reservations`). Not a secret; not a separate output copy.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CustomReservation {
    pub source: String,
    pub output: String,
    /// 1-based position in the user's N-word sequence.
    pub position: u32,
    pub note: String,
}

/// ed25519 signature block.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    pub algorithm: String,
    /// hex-encoded ed25519 public key
    pub public_key: String,
    /// hex-encoded ed25519 signature
    pub signature: String,
}

/// Full mapping table, schema_version = 1.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MappingTable {
    pub schema_version: u32,
    pub table_version: String,
    pub table_id: String,
    pub protocol: String,
    pub protocol_id: String,
    pub protocol_version: String,
    pub source_wordlist: String,
    pub source_wordlist_sha256: String,
    pub source_count: usize,
    pub source_normalization: String,
    pub mnemonic_lengths: Vec<usize>,
    pub output_charset: String,
    pub output_charset_version: String,
    pub output_charset_sha256: String,
    pub output_count: usize,
    pub output_normalization: String,
    pub entries: Vec<TableEntry>,
    pub custom_reservations: Vec<CustomReservation>,
    pub table_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
}

/// Canonical form for hashing: fixed field set & order, compact JSON, sorted entries,
/// EXCLUDES `table_sha256` and `signature`. Mirrors schema field order.
#[derive(Serialize)]
struct CanonicalTable<'a> {
    schema_version: u32,
    table_version: &'a str,
    table_id: &'a str,
    protocol: &'a str,
    protocol_id: &'a str,
    protocol_version: &'a str,
    source_wordlist: &'a str,
    source_wordlist_sha256: &'a str,
    source_count: usize,
    source_normalization: &'a str,
    mnemonic_lengths: &'a [usize],
    output_charset: &'a str,
    output_charset_version: &'a str,
    output_charset_sha256: &'a str,
    output_count: usize,
    output_normalization: &'a str,
    entries: Vec<TableEntry>,
    custom_reservations: Vec<CustomReservation>,
}

/// Canonical signed form: canonical table + `table_sha256`, EXCLUDES `signature`.
#[derive(Serialize)]
struct SignedCanonical<'a> {
    #[serde(flatten)]
    inner: CanonicalTable<'a>,
    table_sha256: &'a str,
}

fn canonical(t: &MappingTable) -> CanonicalTable<'_> {
    let mut entries = t.entries.clone();
    entries.sort_by(|a, b| a.source.cmp(&b.source));
    let mut reservations = t.custom_reservations.clone();
    reservations.sort_by(|a, b| {
        a.source
            .cmp(&b.source)
            .then(a.output.cmp(&b.output))
            .then(a.position.cmp(&b.position))
            .then(a.note.cmp(&b.note))
    });
    CanonicalTable {
        schema_version: t.schema_version,
        table_version: &t.table_version,
        table_id: &t.table_id,
        protocol: &t.protocol,
        protocol_id: &t.protocol_id,
        protocol_version: &t.protocol_version,
        source_wordlist: &t.source_wordlist,
        source_wordlist_sha256: &t.source_wordlist_sha256,
        source_count: t.source_count,
        source_normalization: &t.source_normalization,
        mnemonic_lengths: &t.mnemonic_lengths,
        output_charset: &t.output_charset,
        output_charset_version: &t.output_charset_version,
        output_charset_sha256: &t.output_charset_sha256,
        output_count: t.output_count,
        output_normalization: &t.output_normalization,
        entries,
        custom_reservations: reservations,
    }
}

/// Canonical JSON bytes used for `table_sha256` (excludes `table_sha256` + `signature`).
pub fn canonical_bytes(t: &MappingTable) -> Result<Vec<u8>> {
    serde_json::to_vec(&canonical(t)).map_err(|e| Error::Serialization(e.to_string()))
}

/// Canonical JSON bytes used for signing (canonical + `table_sha256`, excludes `signature`).
pub fn signed_canonical_bytes(t: &MappingTable) -> Result<Vec<u8>> {
    let s = SignedCanonical {
        inner: canonical(t),
        table_sha256: &t.table_sha256,
    };
    serde_json::to_vec(&s).map_err(|e| Error::Serialization(e.to_string()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut s = String::with_capacity(64);
    for b in out {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// `table_sha256`: sha256 over canonical bytes; field itself not included. Recomputed on verify.
pub fn table_sha256(t: &MappingTable) -> Result<String> {
    Ok(sha256_hex(&canonical_bytes(t)?))
}

// ---------------- Custom output ----------------

/// A requested reservation from secure input.
#[derive(Debug, Clone)]
pub struct ReservationRequest {
    pub source: String,
    pub output: String,
}

/// `reserve_outputs`: validate + build reservations for custom output mode.
///
/// Constraints (all enforced + tested):
/// 1. source_words are valid BIP39 English;
/// 2. source_words.len == desired_output_chars.len;
/// 3. outputs in 2048 charset;
/// 4. same source not mapped to two outputs;
/// 5. two sources not mapped to same output;
/// 6. no space/punct/combining/multi-char outputs;
/// 7. still full bijection (applied in swap_mappings + verify_table);
/// 8. round-trip (caller runs roundtrip; also checked in generate_table);
/// 9. re-validate BIP39 checksum;
/// 10. not saving the output sentence separately; only the mapping table.
pub fn reserve_outputs(
    wordlist: &[String],
    charset: &[String],
    source_words: &[String],
    desired_output_chars: &[String],
) -> Result<Vec<ReservationRequest>> {
    let n = source_words.len();
    if n == 0 || !bip39::MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::MnemonicLengthInvalid { found: n });
    }
    if n != desired_output_chars.len() {
        return Err(Error::CustomOutputLengthMismatch);
    }
    // (1) source_words valid BIP39 English + exact + (9) re-checksum
    for w in source_words {
        if !w.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(Error::NotLowercaseExact);
        }
        if !bip39::is_known_word(wordlist, w) {
            return Err(Error::CustomOutputSourceNotInWordlist);
        }
    }
    bip39::validate_bip39_checksum(wordlist, source_words)
        .map_err(|_| Error::CustomOutputChecksumInvalid)?;

    // (4) same source not -> two outputs: source words themselves must be unique in our input
    {
        let mut seen = std::collections::HashSet::new();
        for w in source_words {
            if !seen.insert(w.clone()) {
                return Err(Error::CustomOutputDuplicateSource);
            }
        }
    }

    let mut out_seen = std::collections::HashSet::new();
    let mut reservations = Vec::with_capacity(n);
    for (i, out_raw) in desired_output_chars.iter().enumerate() {
        // (6) no space/punct/combining/multi-char
        if out_raw.chars().count() != 1 {
            return Err(Error::CustomOutputUnknownCharacter);
        }
        let out = nfc(out_raw);
        if out.chars().count() != 1 {
            return Err(Error::CustomOutputNotNfc);
        }
        if contains_combining_mark(out_raw) {
            return Err(Error::CustomOutputCombiningCharacter);
        }
        if !is_nfc(out_raw) {
            return Err(Error::CustomOutputNotNfc);
        }
        // (3) in 2048 charset
        if !charset.iter().any(|c| c == &out) {
            return Err(Error::CustomOutputNotInCharset);
        }
        // (5) two sources not -> same output
        if !out_seen.insert(out.clone()) {
            return Err(Error::CustomOutputDuplicateOutput);
        }
        reservations.push(ReservationRequest {
            source: source_words[i].clone(),
            output: out,
        });
    }
    Ok(reservations)
}

/// `swap_mappings`: start from random bijection `entries`; apply reservations; re-verify full
/// bijection. Documented swap algorithm:
/// 1. start from random bijection
/// 2. for each reserved source/output pair:
///    - if target output is already used by another source, swap that other source to current
///      source's old output
///    - remove any old mapping for reserved source
///    - assign reserved source -> target output
/// 3. re-verify full bijection
/// 4. round-trip test (caller)
///
/// Robustness: an illegal starting state (e.g. apple->爱 AND stumble->爱 as in the documented
/// collision example) is first repaired into a valid bijection, then the swap is applied, so no
/// collision is ever retained. Old apple->爱 is removed when stumble->爱 is reserved.
pub fn swap_mappings(
    entries: Vec<TableEntry>,
    reservations: &[ReservationRequest],
) -> Result<Vec<TableEntry>> {
    let pool = charset::load_charset()?;

    // validate reservations: known source, known output, injective source+output
    {
        let mut src = std::collections::HashSet::new();
        let mut out = std::collections::HashSet::new();
        for r in reservations {
            if !entries.iter().any(|e| e.source == r.source) {
                return Err(Error::CustomOutputSourceNotInWordlist);
            }
            if !pool.iter().any(|c| c == &r.output) {
                return Err(Error::CustomOutputNotInCharset);
            }
            if !src.insert(r.source.clone()) {
                return Err(Error::CustomOutputDuplicateSource);
            }
            if !out.insert(r.output.clone()) {
                return Err(Error::CustomOutputDuplicateOutput);
            }
        }
    }

    // snapshot current output per source (first occurrence)
    let mut cur: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for e in &entries {
        cur.entry(e.source.clone())
            .or_insert_with(|| e.output.clone());
    }
    let sources: Vec<String> = entries.iter().map(|e| e.source.clone()).collect();

    // Step 1: repair to a valid bijection (preserve current assignments where possible)
    let mut work = repair_bijection(&sources, &cur, &pool);

    // Step 2: documented swap per reservation
    for r in reservations {
        let idx_reserved = work.iter().position(|e| e.source == r.source).unwrap();
        let old_output = work[idx_reserved].output.clone();

        // remove any other source currently mapping to target
        let conflict = work
            .iter()
            .position(|e| e.output == r.output && e.source != r.source);

        match conflict {
            Some(idx_conflict) => {
                // if reserved source already maps to target, conflict can't co-exist on valid bijection
                // swap: conflicting source -> reserved source's old output
                work[idx_conflict].output = old_output;
                work[idx_reserved].output = r.output.clone();
            }
            None => {
                work[idx_reserved].output = r.output.clone();
            }
        }
    }

    // Step 3: re-verify full bijection
    verify_bijection(&work)?;
    Ok(work)
}

/// Repair a possibly-invalid source->output map into a valid bijection over `sources` x `pool`,
/// preserving current assignments where they don't conflict. Deterministic.
fn repair_bijection(
    sources: &[String],
    cur: &std::collections::HashMap<String, String>,
    pool: &[String],
) -> Vec<TableEntry> {
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut assigned: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    // ordered sources; keep current if valid + unused
    let mut ordered = sources.to_vec();
    ordered.sort();
    for s in &ordered {
        if let Some(o) = cur.get(s) {
            if pool.iter().any(|p| p == o) && !used.contains(o) {
                used.insert(o.clone());
                assigned.insert(s.clone(), o.clone());
            }
        }
    }
    // fill remaining sources with remaining pool (sorted for determinism)
    let mut remaining: Vec<String> = pool
        .iter()
        .filter(|o| !used.contains(*o))
        .cloned()
        .collect();
    remaining.sort();
    let mut ri = 0usize;
    for s in &ordered {
        if assigned.contains_key(s) {
            continue;
        }
        // find next remaining not used
        while ri < remaining.len() && used.contains(&remaining[ri]) {
            ri += 1;
        }
        let o = remaining[ri].clone();
        used.insert(o.clone());
        assigned.insert(s.clone(), o);
        ri += 1;
    }
    // preserve caller's source order
    sources
        .iter()
        .map(|s| TableEntry {
            source: s.clone(),
            output: assigned[s].clone(),
        })
        .collect()
}

fn verify_bijection(entries: &[TableEntry]) -> Result<()> {
    let mut sources = std::collections::HashSet::new();
    let mut outputs = std::collections::HashSet::new();
    for e in entries {
        if !sources.insert(e.source.clone()) {
            return Err(Error::DuplicateSource);
        }
        let out = nfc(&e.output);
        if !outputs.insert(out) {
            return Err(Error::DuplicateOutput);
        }
    }
    Ok(())
}

// ---------------- Generation ----------------

/// `generate_table`. source order preserved; outputs shuffled with CSPRNG; bijection verified.
/// No secrets stored. `table_sha256` computed. Random strict bijection (no reservations).
pub fn generate_table(table_version: &str, table_id: &str) -> Result<MappingTable> {
    build_table(&[], table_version, table_id)
}

/// Build table with reservations applied via `swap_mappings`. (`reserve_outputs` should validate first.)
fn build_table(
    reservations: &[ReservationRequest],
    table_version: &str,
    table_id: &str,
) -> Result<MappingTable> {
    let wordlist = bip39::load_wordlist()?;
    let charset = charset::load_charset()?;

    // verify + apply reservations through `reserve_outputs` semantics already done by caller;
    // here we re-verify collision-freedom defensively.
    {
        let mut out_seen = std::collections::HashSet::new();
        let mut src_seen = std::collections::HashSet::new();
        for r in reservations {
            if !wordlist.iter().any(|w| w == &r.source) {
                return Err(Error::CustomOutputSourceNotInWordlist);
            }
            if !charset.iter().any(|c| c == &r.output) {
                return Err(Error::CustomOutputNotInCharset);
            }
            if !src_seen.insert(r.source.clone()) {
                return Err(Error::CustomOutputDuplicateSource);
            }
            if !out_seen.insert(r.output.clone()) {
                return Err(Error::CustomOutputDuplicateOutput);
            }
        }
    }

    // CSPRNG shuffle of output pool
    let mut pool = charset.clone();
    let mut rng = rand::rngs::OsRng;
    use rand::seq::SliceRandom;
    pool.shuffle(&mut rng);

    let mut entries: Vec<TableEntry> = wordlist
        .iter()
        .cloned()
        .zip(pool)
        .map(|(source, output)| TableEntry { source, output })
        .collect();

    // re-sort source order (zip preserves wordlist order anyway)
    entries.sort_by(|a, b| a.source.cmp(&b.source)); // canonical sort; source order check uses official list separately

    entries = swap_mappings(entries, reservations)?;

    // restore official source order for storage (source order check in verify_table)
    entries.sort_by_key(|e| wordlist.iter().position(|w| w == &e.source).unwrap());

    verify_bijection(&entries)?;
    if entries.len() != bip39::WORDLIST_LEN {
        return Err(Error::EntryCountMismatch {
            found: entries.len(),
        });
    }

    // build custom_reservations (positions from caller's N-word sequence; here we don't know N;
    // reservations supplied carry positions externally — assigned by reserve_outputs wrapper)
    let custom_reservations: Vec<CustomReservation> = Vec::new(); // filled by `generate_table_with_positions`

    let mut table = MappingTable {
        schema_version: SCHEMA_VERSION,
        table_version: table_version.to_string(),
        table_id: table_id.to_string(),
        protocol: bip39::PROTOCOL_NAME.to_string(),
        protocol_id: bip39::PROTOCOL_ID.to_string(),
        protocol_version: bip39::PROTOCOL_VERSION.to_string(),
        source_wordlist: bip39::SOURCE_WORDLIST_NAME.to_string(),
        source_wordlist_sha256: bip39::pinned_wordlist_sha256().to_string(),
        source_count: bip39::WORDLIST_LEN,
        source_normalization: bip39::SOURCE_NORMALIZATION.to_string(),
        mnemonic_lengths: bip39::MNEMONIC_LENGTHS.to_vec(),
        output_charset: charset::OUTPUT_CHARSET_NAME.to_string(),
        output_charset_version: charset::OUTPUT_CHARSET_VERSION.to_string(),
        output_charset_sha256: charset::pinned_charset_sha256().to_string(),
        output_count: charset::CHARSET_LEN,
        output_normalization: charset::OUTPUT_NORMALIZATION.to_string(),
        entries,
        custom_reservations,
        table_sha256: String::new(),
        signature: None,
    };
    table.table_sha256 = table_sha256(&table)?;
    Ok(table)
}

/// `generate_table` + record `custom_reservations` (source/output/position/note) + round-trip test.
pub fn generate_table_with_reservations(
    source_words: &[String],
    desired_output_chars: &[String],
    table_version: &str,
    table_id: &str,
) -> Result<MappingTable> {
    let wordlist = bip39::load_wordlist()?;
    let charset = charset::load_charset()?;
    let reservations = reserve_outputs(&wordlist, &charset, source_words, desired_output_chars)?;

    let mut table = build_table(&reservations, table_version, table_id)?;

    // record reservations with 1-based positions
    let mut recs = Vec::with_capacity(reservations.len());
    for (i, r) in reservations.iter().enumerate() {
        recs.push(CustomReservation {
            source: r.source.clone(),
            output: r.output.clone(),
            position: (i as u32) + 1,
            note: RESERVED_NOTE.to_string(),
        });
    }
    table.custom_reservations = recs;
    table.table_sha256 = table_sha256(&table)?;

    // verify + round-trip (constraint 7/8/9)
    verify_table(&table, &SignaturePolicy::IfPresent)?;
    // (9) re-check BIP39 checksum on reserved source after swap
    {
        let wl = bip39::load_wordlist()?;
        validate_mnemonic_words(&wl, source_words)?;
    }
    let encoded = encode_words(&table, source_words)?;
    let decoded = decode(&table, &encoded, None)?; // full recovery + checksum + re-encode match
    if decoded != *source_words {
        return Err(Error::ReEncodeMismatch);
    }
    // re-encode check
    let reencoded = encode_words(&table, &decoded)?;
    if reencoded != encoded {
        return Err(Error::ReEncodeMismatch);
    }
    // confirm reserved outputs match requested exactly, in order
    let got: Vec<String> = source_words
        .iter()
        .map(|w| lookup_output(&table, w).unwrap())
        .collect();
    if got != desired_output_chars {
        return Err(Error::ReEncodeMismatch);
    }
    Ok(table)
}

pub fn lookup_output(table: &MappingTable, source: &str) -> Result<String> {
    table
        .entries
        .iter()
        .find(|e| e.source == source)
        .map(|e| e.output.clone())
        .ok_or(Error::UnknownSource)
}

pub fn lookup_source(table: &MappingTable, output: &str) -> Result<String> {
    let norm = nfc(output);
    let matches: Vec<&TableEntry> = table
        .entries
        .iter()
        .filter(|e| nfc(&e.output) == norm)
        .collect();
    match matches.len() {
        1 => Ok(matches[0].source.clone()),
        n => Err(Error::NotExactlyOneCandidate { found: n }),
    }
}

// ---------------- encode / decode / roundtrip ----------------

/// `encode`. Validate table; N∈{12,15,18,21,24}; words known; order; checksum; forward lookup;
/// output ordered NFC Chinese. Repeated source words allowed; repeated outputs at different
/// positions allowed. `passphrase` is optional BIP39 passphrase — NOT used for mnemonic
/// restoration, NOT in checksum, NOT saved, NOT logged, NOT in table. It does not affect mapping.
pub fn encode(
    table: &MappingTable,
    mnemonic_words: &[String],
    _optional_bip39_passphrase: Option<&str>,
) -> Result<Vec<String>> {
    verify_table(table, &SignaturePolicy::IfPresent)?;
    let wordlist = bip39::load_wordlist()?;
    validate_mnemonic_words(&wordlist, mnemonic_words)?;
    encode_words(table, mnemonic_words)
}

/// Validate words + checksum (public known words, exact lowercase, valid N).
pub fn validate_mnemonic_words(wordlist: &[String], words: &[String]) -> Result<()> {
    let n = words.len();
    if !bip39::MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::MnemonicLengthInvalid { found: n });
    }
    for w in words {
        if !w.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(Error::NotLowercaseExact);
        }
        if !bip39::is_known_word(wordlist, w) {
            return Err(Error::UnknownWord);
        }
    }
    bip39::validate_bip39_checksum(wordlist, words)?;
    Ok(())
}

fn encode_words(table: &MappingTable, words: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(words.len());
    for w in words {
        out.push(lookup_output(table, w)?);
    }
    Ok(out)
}

/// `decode` / Recovery. See DEVELOPMENT_STEPS 3.11. MVP does NOT verify seed/address.
/// `optional_bip39_passphrase` is accepted for API completeness; NOT used to restore mnemonic;
/// NOT saved; NOT logged; NOT in table.
pub fn decode(
    table: &MappingTable,
    output_chars: &[String],
    _optional_bip39_passphrase: Option<&str>,
) -> Result<Vec<String>> {
    verify_table(table, &SignaturePolicy::IfPresent)?;
    let wordlist = bip39::load_wordlist()?;
    let recovered = decode_chars(table, output_chars)?;
    validate_mnemonic_words(&wordlist, &recovered)?; // known words + order + checksum
                                                     // re-encode match
    let reencoded = encode_words(table, &recovered)?;
    let normalized_input = normalize_outputs(output_chars)?;
    if reencoded != normalized_input {
        return Err(Error::ReEncodeMismatch);
    }
    Ok(recovered)
}

/// Parse raw output string into N ordered single chars; NFC; reject space/punct/combining/unknown.
/// `output_chars` are the N ordered Chinese characters (no separators). `n` is expected length.
pub fn parse_output_chars(table: &MappingTable, raw: &str, n: usize) -> Result<Vec<String>> {
    if !bip39::MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::MnemonicLengthInvalid { found: n });
    }
    // reject combining chars before normalization
    if contains_combining_mark(raw) {
        return Err(Error::OutputCombiningCharacter);
    }
    let normalized = nfc(raw);
    if contains_combining_mark(&normalized) {
        return Err(Error::OutputCombiningCharacter);
    }
    // reject any whitespace / punctuation explicitly
    for c in normalized.chars() {
        if c.is_whitespace() {
            return Err(Error::OutputWhitespace);
        }
        if crate::unicode::is_punctuation(c) {
            return Err(Error::OutputPunctuation);
        }
    }
    let known: std::collections::HashSet<&str> =
        table.entries.iter().map(|e| e.output.as_str()).collect();
    let mut chars = Vec::with_capacity(n);
    for c in normalized.chars() {
        let s = c.to_string();
        if !known.contains(s.as_str()) {
            return Err(Error::UnknownOutputCharacter);
        }
        chars.push(s);
    }
    if chars.len() != n {
        return Err(Error::OutputLengthMismatch { found: chars.len() });
    }
    Ok(chars)
}

fn normalize_outputs(output_chars: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(output_chars.len());
    for c in output_chars {
        if contains_combining_mark(c) {
            return Err(Error::OutputCombiningCharacter);
        }
        let n = nfc(c);
        if n.chars().count() != 1 {
            return Err(Error::UnknownOutputCharacter);
        }
        out.push(n);
    }
    Ok(out)
}

fn decode_chars(table: &MappingTable, output_chars: &[String]) -> Result<Vec<String>> {
    let n = output_chars.len();
    if !bip39::MNEMONIC_LENGTHS.contains(&n) {
        return Err(Error::OutputLengthMismatch { found: n });
    }
    let normalized = normalize_outputs(output_chars)?;
    let known: std::collections::HashSet<&str> =
        table.entries.iter().map(|e| e.output.as_str()).collect();
    // reject whitespace/punct/unknown
    for c in &normalized {
        if c.chars().any(|ch| ch.is_whitespace()) {
            return Err(Error::OutputWhitespace);
        }
        if c.chars().any(crate::unicode::is_punctuation) {
            return Err(Error::OutputPunctuation);
        }
        if !known.contains(c.as_str()) {
            return Err(Error::UnknownOutputCharacter);
        }
    }
    // inverse lookup: exactly one source per output
    let mut words = Vec::with_capacity(n);
    for c in &normalized {
        words.push(lookup_source(table, c)?);
    }
    Ok(words)
}

/// `roundtrip`. English->Chinese->English == original; Chinese->English->Chinese == original.
pub fn roundtrip(table: &MappingTable, mnemonic_words: &[String]) -> Result<()> {
    verify_table(table, &SignaturePolicy::IfPresent)?;
    let wordlist = bip39::load_wordlist()?;
    validate_mnemonic_words(&wordlist, mnemonic_words)?;
    let encoded = encode_words(table, mnemonic_words)?;
    let decoded = decode(table, &encoded, None)?; // full recovery + re-checksum + re-encode match
    if decoded != *mnemonic_words {
        return Err(Error::ReEncodeMismatch);
    }
    // Chinese -> English -> Chinese == original
    let reencoded = encode_words(table, &decoded)?;
    if reencoded != encoded {
        return Err(Error::ReEncodeMismatch);
    }
    // re-validate recovered checksum
    let wordlist2 = bip39::load_wordlist()?;
    validate_mnemonic_words(&wordlist2, &decoded)?;
    Ok(())
}

// ---------------- verify_table ----------------

/// Signature policy for `verify_table`.
#[derive(Debug, Clone)]
pub enum SignaturePolicy {
    /// verify signature if present; don't require
    IfPresent,
    /// require a valid ed25519 signature; `pinned_public_key_hex` must match (official key pin)
    Required { pinned_public_key_hex: String },
}

/// Forbidden field names that must never appear (no secrets in table).
const FORBIDDEN_FIELDS: &[&str] = &[
    "mnemonic",
    "real_mnemonic",
    "source_words",
    "output_sentence",
    "remembered_output",
    "seed",
    "private_key",
    "secret_key",
    "passphrase",
    "bip39_passphrase",
    "wallet_backup",
    "rng_state",
    "randomness_state",
    "entropy",
    "master_seed",
];

/// `verify_table`. All checks must pass or reject. Fail closed.
pub fn verify_table(table: &MappingTable, policy: &SignaturePolicy) -> Result<()> {
    // schema
    if table.schema_version != SCHEMA_VERSION {
        return Err(Error::SchemaVersionMismatch {
            found: table.schema_version,
        });
    }
    // protocol
    if table.protocol != bip39::PROTOCOL_NAME {
        return Err(Error::ProtocolMismatch);
    }
    if table.protocol_id != bip39::PROTOCOL_ID {
        return Err(Error::ProtocolIdMismatch);
    }
    if table.protocol_version != bip39::PROTOCOL_VERSION {
        return Err(Error::ProtocolVersionMismatch);
    }
    // source wordlist
    if table.source_wordlist != bip39::SOURCE_WORDLIST_NAME {
        return Err(Error::SourceWordlistMismatch);
    }
    if table.source_wordlist_sha256 != bip39::pinned_wordlist_sha256() {
        return Err(Error::SourceWordlistHashMismatch);
    }
    if table.source_count != bip39::WORDLIST_LEN {
        return Err(Error::SourceCountMismatch {
            found: table.source_count,
        });
    }
    if table.source_normalization != bip39::SOURCE_NORMALIZATION {
        return Err(Error::SourceWordlistMismatch);
    }
    // output charset
    if table.output_charset != charset::OUTPUT_CHARSET_NAME {
        return Err(Error::OutputCharsetMismatch);
    }
    if table.output_charset_version != charset::OUTPUT_CHARSET_VERSION {
        return Err(Error::OutputCharsetVersionMismatch);
    }
    if table.output_charset_sha256 != charset::pinned_charset_sha256() {
        return Err(Error::OutputCharsetHashMismatch);
    }
    if table.output_count != charset::CHARSET_LEN {
        return Err(Error::OutputCountMismatch {
            found: table.output_count,
        });
    }
    if table.output_normalization != charset::OUTPUT_NORMALIZATION {
        return Err(Error::OutputCharsetMismatch);
    }
    // mnemonic lengths
    if table.mnemonic_lengths != bip39::MNEMONIC_LENGTHS {
        return Err(Error::MnemonicLengthsMismatch);
    }
    // version / id
    if table.table_version.trim().is_empty() {
        return Err(Error::TableVersionInvalid);
    }
    if table.table_id.trim().is_empty() {
        return Err(Error::TableIdInvalid);
    }

    // wordlist + charset re-verified (pinned hashes inside loaders)
    let wordlist = bip39::load_wordlist()?;
    let charset = charset::load_charset()?;

    // entries
    if table.entries.len() != bip39::WORDLIST_LEN {
        return Err(Error::EntryCountMismatch {
            found: table.entries.len(),
        });
    }
    let mut src_seen = std::collections::HashSet::new();
    let mut out_seen = std::collections::HashSet::new();
    let mut nfc_seen = std::collections::HashSet::new();
    for e in &table.entries {
        // no unknown source
        if !wordlist.iter().any(|w| w == &e.source) {
            return Err(Error::UnknownSource);
        }
        if !src_seen.insert(e.source.clone()) {
            return Err(Error::DuplicateSource);
        }
        // no unknown output / NFC / combining
        let out_nfc = nfc(&e.output);
        if e.output.chars().count() != 1 || contains_combining_mark(&e.output) {
            return Err(Error::UnknownOutput);
        }
        if !is_nfc(&e.output) || out_nfc != e.output {
            return Err(Error::NfcConflict);
        }
        if !charset.iter().any(|c| c == &e.output) {
            return Err(Error::UnknownOutput);
        }
        if !out_seen.insert(e.output.clone()) {
            return Err(Error::DuplicateOutput);
        }
        if !nfc_seen.insert(out_nfc) {
            return Err(Error::NfcConflict);
        }
    }
    // full coverage, no missing, no extra; source order == official wordlist order
    for (i, w) in wordlist.iter().enumerate() {
        match table.entries.get(i) {
            Some(e) if &e.source == w => {}
            Some(_) => return Err(Error::SourceOrderMismatch),
            None => return Err(Error::MissingEntry),
        }
    }
    if table.entries.len() > wordlist.len() {
        return Err(Error::ExtraEntry);
    }
    // output full coverage
    if out_seen.len() != charset::CHARSET_LEN {
        return Err(Error::MissingEntry);
    }
    // inverse lookup exactly one
    for c in &charset {
        let n = table.entries.iter().filter(|e| &e.output == c).count();
        if n == 0 {
            return Err(Error::MissingEntry);
        }
        if n > 1 {
            return Err(Error::DuplicateOutput);
        }
    }

    // custom_reservations consistency
    for r in &table.custom_reservations {
        if !wordlist.iter().any(|w| w == &r.source) {
            return Err(Error::UnknownSource);
        }
        if !charset.iter().any(|c| c == &r.output) {
            return Err(Error::UnknownOutput);
        }
        if r.position == 0 || r.position as usize > bip39::WORDLIST_LEN {
            return Err(Error::CustomOutputLengthMismatch);
        }
        // reservation must match actual entry
        let actual = lookup_output(table, &r.source)?;
        if actual != r.output {
            return Err(Error::DuplicateOutput);
        }
    }

    // no secrets (schema is closed; explicitly scan serialized for forbidden field names)
    let serialized =
        serde_json::to_string(table).map_err(|e| Error::Serialization(e.to_string()))?;
    for f in FORBIDDEN_FIELDS {
        let needle = format!("\"{f}\":");
        if serialized.contains(&needle) {
            return Err(Error::SecretFieldPresent);
        }
    }

    // table_sha256 recompute
    let recomputed = table_sha256(table)?;
    if recomputed != table.table_sha256 {
        return Err(Error::TableHashMismatch);
    }

    // signature
    match (policy, &table.signature) {
        (
            SignaturePolicy::Required {
                pinned_public_key_hex,
            },
            sig_opt,
        ) => {
            let sig = sig_opt.as_ref().ok_or(Error::SignatureMissing)?;
            crate::sign::verify_table_signature_with_key(table, sig, pinned_public_key_hex)?;
        }
        (SignaturePolicy::IfPresent, Some(sig)) => {
            // signature correctness if enabled; key pinning handled by verify_table_signature
            crate::sign::verify_table_signature_embedded(table, sig)?;
        }
        (SignaturePolicy::IfPresent, None) => {}
    }
    Ok(())
}

// ---------------- export / import ----------------

/// `export_table`. JSON, schema-versioned, no secrets. (Atomic write is in `export_table_to_path`.)
pub fn export_table(table: &MappingTable, policy: &SignaturePolicy) -> Result<String> {
    verify_table(table, policy)?;
    serde_json::to_string_pretty(table).map_err(|e| Error::Serialization(e.to_string()))
}

/// `import_table`. Full `verify_table` before returning. No secrets. Fail closed.
pub fn import_table(json: &str, policy: &SignaturePolicy) -> Result<MappingTable> {
    // reject forbidden field names even before parse (field NAME, not value)
    for f in FORBIDDEN_FIELDS {
        let needle = format!("\"{f}\":");
        if json.contains(&needle) {
            return Err(Error::SecretFieldPresent);
        }
    }
    let table: MappingTable = serde_json::from_str(json).map_err(|e| Error::Json(e.to_string()))?;
    verify_table(&table, policy)?;
    Ok(table)
}

/// `export_table_to_path`. Atomic write (temp file + rename in same dir). No secrets. No auto-upload.
pub fn export_table_to_path(
    table: &MappingTable,
    policy: &SignaturePolicy,
    path: &std::path::Path,
) -> Result<()> {
    let json = export_table(table, policy)?;
    // preserve offline copy semantics; caller keeps offline backup. no upload.
    let tmp = path.with_extension("tmp.json");
    std::fs::write(&tmp, json.as_bytes()).map_err(|e| Error::Io(e.to_string()))?;
    // best-effort fsync + atomic rename
    if let Ok(f) = std::fs::File::open(&tmp) {
        let _ = f.sync_all();
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        Error::Io(e.to_string())
    })?;
    Ok(())
}

/// `import_table_from_path`. Reads file, full `verify_table`, fail closed.
pub fn import_table_from_path(
    path: &std::path::Path,
    policy: &SignaturePolicy,
) -> Result<MappingTable> {
    let json = std::fs::read_to_string(path).map_err(|e| Error::Io(e.to_string()))?;
    import_table(&json, policy)
}
