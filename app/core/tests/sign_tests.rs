//! ed25519 table signing + pin + tamper. TEST-ONLY keys; no real release keys in repo.

use mapping_core::sign::*;
use mapping_core::table::*;
use mapping_core::Error;

fn signed() -> (MappingTable, String, String) {
    let t = generate_table("1.0.0", "test-sign").unwrap();
    let (sk_hex, pk_hex) = generate_keypair().unwrap();
    let signed = sign_table(&t, &sk_hex).unwrap();
    (signed, sk_hex, pk_hex)
}

#[test]
fn sign_and_verify_embedded() {
    let (t, _sk, _pk) = signed();
    verify_table_signature(&t, None).unwrap();
    verify_table(&t, &SignaturePolicy::IfPresent).unwrap();
    let sig = t.signature.as_ref().unwrap();
    assert_eq!(sig.algorithm, "ed25519");
    assert_eq!(sig.public_key.len(), 64);
    assert_eq!(sig.signature.len(), 128);
}

#[test]
fn verify_with_pinned_key() {
    let (t, _sk, pk) = signed();
    verify_table_signature(&t, Some(&pk)).unwrap();
    verify_table(
        &t,
        &SignaturePolicy::Required {
            pinned_public_key_hex: pk.clone(),
        },
    )
    .unwrap();
    // wrong pin rejects
    assert_eq!(
        verify_table_signature(&t, Some(&"0".repeat(64))).unwrap_err(),
        Error::PublicKeyPinnedMismatch
    );
    // required + missing signature rejects
    let unsigned = generate_table("1.0.0", "test-sign").unwrap();
    assert_eq!(
        verify_table(
            &unsigned,
            &SignaturePolicy::Required {
                pinned_public_key_hex: pk
            }
        )
        .unwrap_err(),
        Error::SignatureMissing
    );
}

#[test]
fn tamper_after_signing_rejected() {
    let (mut t, _sk, _pk) = signed();
    // change an entry after signing
    let out = t.entries[0].output.clone();
    t.entries[0].output = t.entries[1].output.clone();
    let _ = out;
    // hash mismatch + signature invalid; reject
    assert!(verify_table_signature(&t, None).is_err());
    assert!(verify_table(&t, &SignaturePolicy::IfPresent).is_err());
    // flip table_version after signing
    let (mut t2, _sk2, _pk2) = signed();
    t2.table_version = "9.9.9".into();
    assert!(verify_table_signature(&t2, None).is_err());
    // flip signature bytes
    let (mut t3, _sk3, _pk3) = signed();
    let mut sig = t3.signature.take().unwrap();
    // deterministic tamper: flip first hex nibble to a different value
    let first = sig.signature.chars().next().unwrap();
    let replacement = if first == '0' { '1' } else { '0' };
    sig.signature = format!("{}{}", replacement, &sig.signature[1..]);
    assert_ne!(sig.signature, ""); // changed
    t3.signature = Some(sig);
    assert!(verify_table_signature(&t3, None).is_err());
    // wrong algorithm
    let (mut t4, _sk4, _pk4) = signed();
    let mut sig = t4.signature.take().unwrap();
    sig.algorithm = "rsa".into();
    t4.signature = Some(sig);
    assert_eq!(
        verify_table_signature(&t4, None).unwrap_err(),
        Error::SignatureAlgorithmMismatch
    );
}

#[test]
fn signing_does_not_persist_secret_key() {
    let (t, sk_hex, _pk) = signed();
    let json = export_table(&t, &SignaturePolicy::IfPresent).unwrap();
    // secret key never appears in output
    assert!(!json.contains(&sk_hex));
    assert!(!json.to_lowercase().contains("secret_key"));
    assert!(!json.to_lowercase().contains("private_key"));
}
