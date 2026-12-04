//! Unicode policy.
//!
//! - Source words: `source_normalization: lowercase-exact-bip39`, no normalization, exact match.
//! - Output charset + outputs: `output_normalization: NFC`, NFC then exact match; output is NFC.
//! - Reject combining characters, fullwidth/halfwidth variants, unknown characters,
//!   Unicode variants, traditional-variant confusables (only exact NFC member match passes).

use unicode_normalization::UnicodeNormalization;

/// NFC normalize.
pub fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// NFKD normalize (only for the development-time BIP39 *seed* harness, never for word matching).
pub fn nfkd(s: &str) -> String {
    s.nfkd().collect()
}

/// True if `s` NFC-normalized equals `s`.
pub fn is_nfc(s: &str) -> bool {
    nfc(s) == s
}

/// Unicode combining mark (general category Mn/Mc/Me).
pub fn is_combining_mark(c: char) -> bool {
    // unicode-normalization exposes a table of combining marks.
    unicode_normalization::char::is_combining_mark(c)
}

/// True if string contains any combining mark.
pub fn contains_combining_mark(s: &str) -> bool {
    s.chars().any(is_combining_mark)
}

/// Fullwidth / halfwidth variants (Halfwidth and Fullwidth Forms + fullwidth space).
pub fn is_fullwidth_halfwidth(c: char) -> bool {
    let u = c as u32;
    (0xFF00..=0xFFEF).contains(&u) || u == 0x3000
}

/// CJK Unified Ideograph check (not strictly required for output, but outputs are Chinese aliases).
pub fn is_cjk_ideograph(c: char) -> bool {
    let u = c as u32;
    (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x20000..=0x2A6DF).contains(&u)
        || (0x2A700..=0x2EBEF).contains(&u)
        || (0x30000..=0x3134A).contains(&u)
}

/// Exactly one Unicode scalar value.
pub fn is_single_char(s: &str) -> bool {
    s.chars().count() == 1
}

/// Reject whitespace anywhere.
pub fn contains_whitespace(s: &str) -> bool {
    s.chars().any(|c| c.is_whitespace())
}

/// Unicode punctuation-ish: general category P*. We approximate with `char::is_ascii_punctuation`
/// plus CJK punctuation ranges; unknown outputs are rejected anyway by membership check.
pub fn is_punctuation(c: char) -> bool {
    if c.is_ascii_punctuation() {
        return true;
    }
    let u = c as u32;
    (0x2000..=0x206F).contains(&u) // general punctuation
        || (0x3000..=0x303F).contains(&u) // CJK symbols and punctuation
        || (0xFE10..=0xFE1F).contains(&u)
        || (0xFE30..=0xFE4F).contains(&u)
        || (0xFF01..=0xFF0F).contains(&u)
        || (0xFF1A..=0xFF20).contains(&u)
        || (0xFF3B..=0xFF40).contains(&u)
        || (0xFF5B..=0xFF65).contains(&u)
}
