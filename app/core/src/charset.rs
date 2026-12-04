//! Fixed 2048-character Chinese output charset. Built-in, versioned, sha256-pinned, offline.

use crate::error::{Error, Result};
use crate::unicode::{contains_combining_mark, is_fullwidth_halfwidth, is_nfc, nfc};
use sha2::{Digest, Sha256};

pub const CHARSET_BYTES: &[u8] = include_bytes!("../../charsets/common-chinese-2048.txt");
pub const CHARSET_SHA256_FILE: &str = include_str!("../../charsets/common-chinese-2048.sha256");

pub const OUTPUT_CHARSET_NAME: &str = "common-chinese-2048";
pub const OUTPUT_CHARSET_VERSION: &str = "1.0.0";
pub const OUTPUT_NORMALIZATION: &str = "NFC";
pub const CHARSET_LEN: usize = 2048;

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

pub fn pinned_charset_sha256() -> &'static str {
    CHARSET_SHA256_FILE.trim()
}

/// `load_charset` + `verify_charset_hash`. Fail closed.
pub fn load_charset() -> Result<Vec<String>> {
    let computed = sha256_hex(CHARSET_BYTES);
    if computed != pinned_charset_sha256() {
        return Err(Error::CharsetHashMismatch);
    }
    let text = core::str::from_utf8(CHARSET_BYTES).map_err(|_| Error::CharsetUnknownCharacter)?;
    let chars: Vec<String> = text
        .lines()
        .map(|l| l.trim_end_matches('\r').to_string())
        .collect();
    verify_charset_structure(&chars)?;
    Ok(chars)
}

/// `verify_charset_hash` on raw bytes vs pinned sha256.
pub fn verify_charset_hash(bytes: &[u8]) -> Result<()> {
    if sha256_hex(bytes) == pinned_charset_sha256() {
        Ok(())
    } else {
        Err(Error::CharsetHashMismatch)
    }
}

fn verify_charset_structure(chars: &[String]) -> Result<()> {
    if chars.len() != CHARSET_LEN {
        return Err(Error::CharsetCountMismatch { found: chars.len() });
    }
    let mut seen = std::collections::HashSet::with_capacity(CHARSET_LEN);
    let mut nfc_seen = std::collections::HashSet::with_capacity(CHARSET_LEN);
    for c in chars {
        // single Unicode scalar
        if c.chars().count() != 1 {
            return Err(Error::CharsetUnknownCharacter);
        }
        let ch = c.chars().next().unwrap();
        // no combining characters
        if contains_combining_mark(c) {
            return Err(Error::CharsetCombiningCharacter);
        }
        // no fullwidth/halfwidth confusion
        if is_fullwidth_halfwidth(ch) {
            return Err(Error::CharsetFullwidthHalfwidth);
        }
        // no whitespace / separators
        if ch.is_whitespace() {
            return Err(Error::CharsetUnknownCharacter);
        }
        // NFC stable + no NFC conflict
        if !is_nfc(c) {
            return Err(Error::CharsetNotNfc);
        }
        let canonical = nfc(c);
        if !nfc_seen.insert(canonical.clone()) {
            return Err(Error::CharsetNotNfc);
        }
        if !seen.insert(c.clone()) {
            return Err(Error::CharsetDuplicate);
        }
    }
    Ok(())
}

/// Is `s` (already NFC) an output member? exact match on single char.
pub fn is_known_output(charset: &[String], s: &str) -> bool {
    charset.iter().any(|c| c == s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charset_loads_2048_pinned() {
        let cs = load_charset().unwrap();
        assert_eq!(cs.len(), 2048);
        assert!(is_known_output(&cs, "爱"));
        assert!(is_known_output(&cs, "我"));
        assert!(is_known_output(&cs, "管"));
    }
}
