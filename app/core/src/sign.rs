//! ed25519 table signing. Interface ready; key management is a later open decision.
//! Signature covers canonical table content (NOT the `signature` field itself).
//! Public key pinning supported. Verify failure => reject (fail closed).

use crate::error::{Error, Result};
use crate::table::{signed_canonical_bytes, MappingTable, Signature};
use ed25519_dalek::{Signature as DalekSignature, SigningKey, VerifyingKey};

pub const SIGNATURE_ALGORITHM: &str = "ed25519";
pub const PUBLIC_KEY_LEN: usize = 32;
pub const SIGNATURE_LEN: usize = 64;
pub const SECRET_KEY_LEN: usize = 32;

fn unhex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return Err(Error::SignatureInvalid);
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let bytes = s.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = hexval(bytes[i])?;
        let lo = hexval(bytes[i + 1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hexval(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::SignatureInvalid),
    }
}

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Generate a fresh ed25519 keypair (CSPRNG). **Not persisted by this crate.**
/// Returns (secret_key_hex, public_key_hex). Secret must be handled securely by caller;
/// in real releases signing keys are offline + pinned public key, key management is separate.
pub fn generate_keypair() -> Result<(String, String)> {
    let mut rng = rand::rngs::OsRng;
    let sk = SigningKey::generate(&mut rng);
    let pk = sk.verifying_key();
    Ok((hex(sk.to_bytes().as_ref()), hex(pk.to_bytes().as_ref())))
}

/// `sign_table`. ed25519 over canonical signed bytes. `secret_key_hex` from secure input, never argv.
pub fn sign_table(table: &MappingTable, secret_key_hex: &str) -> Result<MappingTable> {
    let sk_bytes = unhex(secret_key_hex)?;
    if sk_bytes.len() != SECRET_KEY_LEN {
        return Err(Error::Signing("secret key length".into()));
    }
    let mut arr = [0u8; SECRET_KEY_LEN];
    arr.copy_from_slice(&sk_bytes);
    let sk = SigningKey::from_bytes(&arr);
    let pk_hex = hex(sk.verifying_key().to_bytes().as_ref());

    // sign canonical content without signature; table_sha256 must already be correct
    let mut t = table.clone();
    t.signature = None;
    // recompute table_sha256 to be safe (must match content)
    t.table_sha256 = crate::table::table_sha256(&t)?;
    let msg = signed_canonical_bytes(&t)?;
    use ed25519_dalek::Signer;
    let sig = sk.sign(&msg);

    let mut signed = t;
    signed.signature = Some(Signature {
        algorithm: SIGNATURE_ALGORITHM.to_string(),
        public_key: pk_hex,
        signature: hex(sig.to_bytes().as_ref()),
    });
    Ok(signed)
}

/// `verify_table_signature`. Requires signature present + valid + (optional) pinned key match.
pub fn verify_table_signature(
    table: &MappingTable,
    pinned_public_key_hex: Option<&str>,
) -> Result<()> {
    let sig = table.signature.as_ref().ok_or(Error::SignatureMissing)?;
    match pinned_public_key_hex {
        Some(pin) => verify_table_signature_with_key(table, sig, pin),
        None => verify_table_signature_embedded(table, sig),
    }
}

/// verify with embedded key (no external pin)
pub fn verify_table_signature_embedded(table: &MappingTable, sig: &Signature) -> Result<()> {
    verify_inner(table, sig, None)
}

/// verify + require public_key == pinned key
pub fn verify_table_signature_with_key(
    table: &MappingTable,
    sig: &Signature,
    pinned_public_key_hex: &str,
) -> Result<()> {
    verify_inner(table, sig, Some(pinned_public_key_hex))
}

fn verify_inner(table: &MappingTable, sig: &Signature, pinned: Option<&str>) -> Result<()> {
    if sig.algorithm != SIGNATURE_ALGORITHM {
        return Err(Error::SignatureAlgorithmMismatch);
    }
    if let Some(pin) = pinned {
        if !sig.public_key.eq_ignore_ascii_case(pin.trim()) {
            return Err(Error::PublicKeyPinnedMismatch);
        }
    }
    let pk_bytes = unhex(&sig.public_key)?;
    if pk_bytes.len() != PUBLIC_KEY_LEN {
        return Err(Error::SignatureInvalid);
    }
    let mut pk_arr = [0u8; PUBLIC_KEY_LEN];
    pk_arr.copy_from_slice(&pk_bytes);
    let vk = VerifyingKey::from_bytes(&pk_arr).map_err(|_| Error::SignatureInvalid)?;

    let sig_bytes = unhex(&sig.signature)?;
    if sig_bytes.len() != SIGNATURE_LEN {
        return Err(Error::SignatureInvalid);
    }
    let mut sig_arr = [0u8; SIGNATURE_LEN];
    sig_arr.copy_from_slice(&sig_bytes);
    let dsig = DalekSignature::from_bytes(&sig_arr);

    // canonical content without `signature`
    let mut t = table.clone();
    t.signature = None;
    // table_sha256 must match recomputation
    if crate::table::table_sha256(&t)? != t.table_sha256 {
        return Err(Error::TableHashMismatch);
    }
    let msg = signed_canonical_bytes(&t)?;
    use ed25519_dalek::Verifier;
    vk.verify(&msg, &dsig).map_err(|_| Error::SignatureInvalid)
}
