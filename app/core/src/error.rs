//! Error type. **Secrets must never appear in error messages.**

use core::fmt;

/// All failures are fail-closed. No secret material is ever embedded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    // ---- wordlist / charset integrity ----
    WordlistHashMismatch,
    WordlistCountMismatch { found: usize },
    WordlistDuplicate,
    WordlistNotLowercaseExact,
    CharsetHashMismatch,
    CharsetCountMismatch { found: usize },
    CharsetDuplicate,
    CharsetCombiningCharacter,
    CharsetFullwidthHalfwidth,
    CharsetNotNfc,
    CharsetUnknownCharacter,
    // ---- table integrity ----
    SchemaVersionMismatch { found: u32 },
    ProtocolMismatch,
    ProtocolVersionMismatch,
    ProtocolIdMismatch,
    SourceWordlistMismatch,
    SourceWordlistHashMismatch,
    OutputCharsetMismatch,
    OutputCharsetVersionMismatch,
    OutputCharsetHashMismatch,
    SourceCountMismatch { found: usize },
    OutputCountMismatch { found: usize },
    EntryCountMismatch { found: usize },
    UnknownSource,
    UnknownOutput,
    DuplicateSource,
    DuplicateOutput,
    NfcConflict,
    MissingEntry,
    ExtraEntry,
    SourceOrderMismatch,
    MnemonicLengthsMismatch,
    TableVersionInvalid,
    TableIdInvalid,
    TableHashMismatch,
    SignatureMissing,
    SignatureInvalid,
    PublicKeyMismatch,
    PublicKeyPinnedMismatch,
    SignatureAlgorithmMismatch,
    SecretFieldPresent,
    // ---- custom output ----
    CustomOutputSourceNotInWordlist,
    CustomOutputLengthMismatch,
    CustomOutputUnknownCharacter,
    CustomOutputCombiningCharacter,
    CustomOutputNotNfc,
    CustomOutputDuplicateOutput,
    CustomOutputDuplicateSource,
    CustomOutputNotInCharset,
    CustomOutputChecksumInvalid,
    // ---- mnemonic ----
    MnemonicLengthInvalid { found: usize },
    UnknownWord,
    NotLowercaseExact,
    ChecksumInvalid,
    // ---- encode/decode ----
    OutputLengthMismatch { found: usize },
    UnknownOutputCharacter,
    OutputCombiningCharacter,
    OutputNotNfc,
    OutputWhitespace,
    OutputPunctuation,
    NotExactlyOneCandidate { found: usize },
    ReEncodeMismatch,
    // ---- io ----
    Io(String),
    Json(String),
    Serialization(String),
    // ---- random ----
    Randomness(String),
    Signing(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // NOTE: messages must never contain secret material.
        match self {
            Error::WordlistHashMismatch => write!(f, "wordlist sha256 does not match pinned value"),
            Error::WordlistCountMismatch { found } => write!(f, "wordlist count {found} != 2048"),
            Error::WordlistDuplicate => write!(f, "wordlist contains duplicate"),
            Error::WordlistNotLowercaseExact => write!(f, "wordlist not lowercase-exact"),
            Error::CharsetHashMismatch => write!(f, "charset sha256 does not match pinned value"),
            Error::CharsetCountMismatch { found } => write!(f, "charset count {found} != 2048"),
            Error::CharsetDuplicate => write!(f, "charset contains duplicate"),
            Error::CharsetCombiningCharacter => write!(f, "charset contains combining character"),
            Error::CharsetFullwidthHalfwidth => write!(f, "charset contains fullwidth/halfwidth"),
            Error::CharsetNotNfc => write!(f, "charset has NFC conflict"),
            Error::CharsetUnknownCharacter => write!(f, "charset contains unknown character"),
            Error::SchemaVersionMismatch { found } => write!(f, "schema_version {found} != 1"),
            Error::ProtocolMismatch => write!(f, "protocol mismatch"),
            Error::ProtocolVersionMismatch => write!(f, "protocol_version mismatch"),
            Error::ProtocolIdMismatch => write!(f, "protocol_id mismatch"),
            Error::SourceWordlistMismatch => write!(f, "source_wordlist mismatch"),
            Error::SourceWordlistHashMismatch => write!(f, "source_wordlist_sha256 mismatch"),
            Error::OutputCharsetMismatch => write!(f, "output_charset mismatch"),
            Error::OutputCharsetVersionMismatch => write!(f, "output_charset_version mismatch"),
            Error::OutputCharsetHashMismatch => write!(f, "output_charset_sha256 mismatch"),
            Error::SourceCountMismatch { found } => write!(f, "source_count {found} != 2048"),
            Error::OutputCountMismatch { found } => write!(f, "output_count {found} != 2048"),
            Error::EntryCountMismatch { found } => write!(f, "entries count {found} != 2048"),
            Error::UnknownSource => write!(f, "unknown source word"),
            Error::UnknownOutput => write!(f, "unknown output character"),
            Error::DuplicateSource => write!(f, "duplicate source in entries"),
            Error::DuplicateOutput => write!(f, "duplicate output in entries"),
            Error::NfcConflict => write!(f, "NFC conflict"),
            Error::MissingEntry => write!(f, "missing table entry"),
            Error::ExtraEntry => write!(f, "extra table entry"),
            Error::SourceOrderMismatch => write!(f, "source order mismatch vs official wordlist"),
            Error::MnemonicLengthsMismatch => write!(f, "mnemonic_lengths != [12,15,18,21,24]"),
            Error::TableVersionInvalid => write!(f, "table_version invalid"),
            Error::TableIdInvalid => write!(f, "table_id invalid"),
            Error::TableHashMismatch => write!(f, "table_sha256 recompute mismatch"),
            Error::SignatureMissing => write!(f, "signature missing but required"),
            Error::SignatureInvalid => write!(f, "signature invalid"),
            Error::PublicKeyMismatch => write!(f, "public_key mismatch"),
            Error::PublicKeyPinnedMismatch => write!(f, "public_key does not match pinned key"),
            Error::SignatureAlgorithmMismatch => write!(f, "signature algorithm != ed25519"),
            Error::SecretFieldPresent => write!(f, "forbidden secret field present"),
            Error::CustomOutputSourceNotInWordlist => {
                write!(f, "reserved source not in BIP39 wordlist")
            }
            Error::CustomOutputLengthMismatch => {
                write!(f, "source_words.len != desired_output_chars.len")
            }
            Error::CustomOutputUnknownCharacter => write!(f, "custom output unknown character"),
            Error::CustomOutputCombiningCharacter => write!(f, "custom output combining character"),
            Error::CustomOutputNotNfc => write!(f, "custom output not NFC"),
            Error::CustomOutputDuplicateOutput => write!(f, "custom output duplicate output"),
            Error::CustomOutputDuplicateSource => write!(f, "custom output duplicate source"),
            Error::CustomOutputNotInCharset => write!(f, "custom output not in 2048 charset"),
            Error::CustomOutputChecksumInvalid => {
                write!(f, "reserved mnemonic BIP39 checksum invalid")
            }
            Error::MnemonicLengthInvalid { found } => {
                write!(f, "mnemonic length {found} not in 12/15/18/21/24")
            }
            Error::UnknownWord => write!(f, "unknown word in mnemonic"),
            Error::NotLowercaseExact => write!(f, "word not lowercase-exact BIP39"),
            Error::ChecksumInvalid => write!(f, "BIP39 checksum invalid"),
            Error::OutputLengthMismatch { found } => write!(f, "output length {found} != N"),
            Error::UnknownOutputCharacter => write!(f, "unknown output character"),
            Error::OutputCombiningCharacter => write!(f, "output combining character"),
            Error::OutputNotNfc => write!(f, "output not NFC"),
            Error::OutputWhitespace => write!(f, "output contains whitespace"),
            Error::OutputPunctuation => write!(f, "output contains punctuation"),
            Error::NotExactlyOneCandidate { found } => {
                write!(f, "not exactly one valid candidate ({found})")
            }
            Error::ReEncodeMismatch => write!(f, "re-encode mismatch"),
            Error::Io(msg) => write!(f, "io error: {msg}"),
            Error::Json(msg) => write!(f, "json error: {msg}"),
            Error::Serialization(msg) => write!(f, "serialization error: {msg}"),
            Error::Randomness(msg) => write!(f, "randomness error: {msg}"),
            Error::Signing(msg) => write!(f, "signing error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = core::result::Result<T, Error>;
