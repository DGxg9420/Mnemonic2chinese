//! mapping-core: offline strict-bijection BIP39 English -> 2048 Chinese security core.
//!
//! Hard lines honored:
//! - `#![forbid(unsafe_code)]`
//! - no custom crypto; ed25519 via ed25519-dalek; CSPRNG via OsRng; no saved RNG state
//! - no secret persistence; `Secret` + zeroize; no secret logs/errors
//! - strict bijection; Unicode exactness (NFC outputs; lowercase-exact sources)
//! - full BIP39 checksum; MVP restores mnemonic only (no seed/address verification at runtime)
//! - public table but integrity protected (table_sha256 + ed25519 + version pin); not "trusted because public"
//! - no network; no telemetry; no auto-upload

#![forbid(unsafe_code)]

pub mod bip39;
pub mod charset;
pub mod error;
pub mod secret;
pub mod sign;
pub mod table;
pub mod unicode;

pub use error::{Error, Result};
pub use secret::{wipe, Secret};
pub use table::MappingTable;

/// Library version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
