//! FFI bridge for Flutter. All security logic in `mapping-core`. NOT per-platform reimplementation.
//! No secret persistence; secrets passed in memory only, not saved/logged. No network.
//!
//! The FFI layer uses `unsafe` ONLY to implement the C ABI boundary (core remains `forbid(unsafe_code)`).
//! Strings are UTF-8; returned strings must be freed with `mapping_ffi_free_string`.
//!
//! NOTE: Phase 3 scaffold; not built/verified on this host (no Flutter SDK / no 4-platform toolchains).

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

fn to_c(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("").unwrap())
        .into_raw()
}

unsafe fn from_c(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    CStr::from_ptr(p).to_string_lossy().into_owned()
}

fn ok_json(v: serde_json::Value) -> *mut c_char {
    to_c(serde_json::json!({"ok": true, "value": v}).to_string())
}

fn err_json(msg: &str) -> *mut c_char {
    // errors contain no secrets
    to_c(serde_json::json!({"ok": false, "error": msg}).to_string())
}

/// Free a string returned by this library.
///
/// # Safety
/// `p` must be null or a pointer returned by this library and not yet freed.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_free_string(p: *mut c_char) {
    if !p.is_null() {
        drop(CString::from_raw(p));
    }
}

/// `mapping_ffi_generate_table(table_version, table_id) -> json result string`
///
/// # Safety
/// `table_version`, `table_id` must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_generate_table(
    table_version: *const c_char,
    table_id: *const c_char,
) -> *mut c_char {
    let tv = from_c(table_version);
    let tid = from_c(table_id);
    match mapping_core::table::generate_table(&tv, &tid) {
        Ok(t) => match serde_json::to_value(&t) {
            Ok(v) => ok_json(v),
            Err(_) => err_json("serialization"),
        },
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_verify_table(table_json) -> json result`
///
/// # Safety
/// `table_json` must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_verify_table(table_json: *const c_char) -> *mut c_char {
    let json = from_c(table_json);
    match mapping_core::table::import_table(&json, &mapping_core::table::SignaturePolicy::IfPresent)
    {
        Ok(_) => ok_json(serde_json::json!(null)),
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_encode(table_json, mnemonic, length) -> json` ; output Chinese is sensitive, not saved.
///
/// # Safety
/// pointers must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_encode(
    table_json: *const c_char,
    mnemonic: *const c_char,
    length: usize,
) -> *mut c_char {
    let json = from_c(table_json);
    let mnemonic = from_c(mnemonic);
    let res = (|| -> mapping_core::Result<serde_json::Value> {
        let table = mapping_core::table::import_table(
            &json,
            &mapping_core::table::SignaturePolicy::IfPresent,
        )?;
        let wl = mapping_core::bip39::load_wordlist()?;
        let words = mapping_core::bip39::parse_mnemonic(&wl, &mnemonic)?;
        if words.len() != length {
            return Err(mapping_core::Error::MnemonicLengthInvalid { found: words.len() });
        }
        let out = mapping_core::table::encode(&table, &words, None)?;
        Ok(serde_json::json!({"sensitive": true, "output": out.concat()}))
    })();
    match res {
        Ok(v) => ok_json(v),
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_decode(table_json, output_chars, length) -> json` ; recovered mnemonic is sensitive, not saved.
///
/// # Safety
/// pointers must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_decode(
    table_json: *const c_char,
    output_chars: *const c_char,
    length: usize,
) -> *mut c_char {
    let json = from_c(table_json);
    let output_chars = from_c(output_chars);
    let res = (|| -> mapping_core::Result<serde_json::Value> {
        let table = mapping_core::table::import_table(
            &json,
            &mapping_core::table::SignaturePolicy::IfPresent,
        )?;
        let chars = mapping_core::table::parse_output_chars(&table, &output_chars, length)?;
        let words = mapping_core::table::decode(&table, &chars, None)?;
        Ok(serde_json::json!({"sensitive": true, "mnemonic": words.join(" ")}))
    })();
    match res {
        Ok(v) => ok_json(v),
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_roundtrip(table_json, mnemonic, length) -> json`
///
/// # Safety
/// pointers must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_roundtrip(
    table_json: *const c_char,
    mnemonic: *const c_char,
    length: usize,
) -> *mut c_char {
    let json = from_c(table_json);
    let mnemonic = from_c(mnemonic);
    let res = (|| -> mapping_core::Result<serde_json::Value> {
        let table = mapping_core::table::import_table(
            &json,
            &mapping_core::table::SignaturePolicy::IfPresent,
        )?;
        let wl = mapping_core::bip39::load_wordlist()?;
        let words = mapping_core::bip39::parse_mnemonic(&wl, &mnemonic)?;
        if words.len() != length {
            return Err(mapping_core::Error::MnemonicLengthInvalid { found: words.len() });
        }
        mapping_core::table::roundtrip(&table, &words)?;
        Ok(serde_json::json!(null))
    })();
    match res {
        Ok(v) => ok_json(v),
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_custom_output(table_version, table_id, source_words_space_joined, output_chars_concat, n) -> json table`
/// Custom Output; NOT saving output sentence; no secrets in table. NOT for real funds if low entropy.
///
/// # Safety
/// pointers must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_custom_output(
    table_version: *const c_char,
    table_id: *const c_char,
    source_words_space_joined: *const c_char,
    output_chars_concat: *const c_char,
) -> *mut c_char {
    let tv = from_c(table_version);
    let tid = from_c(table_id);
    let src = from_c(source_words_space_joined);
    let out = from_c(output_chars_concat);
    let res = (|| -> mapping_core::Result<serde_json::Value> {
        let source_words: Vec<String> = src
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        let output_chars: Vec<String> = out.chars().map(|c| c.to_string()).collect();
        let t = mapping_core::table::generate_table_with_reservations(
            &source_words,
            &output_chars,
            &tv,
            &tid,
        )?;
        serde_json::to_value(&t).map_err(|_| mapping_core::Error::Serialization("json".into()))
    })();
    match res {
        Ok(v) => ok_json(v),
        Err(e) => err_json(&e.to_string()),
    }
}

/// `mapping_ffi_sign_table(table_json, secret_key_hex) -> json signed table`. secret key secure, not saved/logged.
///
/// # Safety
/// pointers must be valid NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn mapping_ffi_sign_table(
    table_json: *const c_char,
    secret_key_hex: *const c_char,
) -> *mut c_char {
    let json = from_c(table_json);
    let key = from_c(secret_key_hex);
    let res = (|| -> mapping_core::Result<serde_json::Value> {
        let table = mapping_core::table::import_table(
            &json,
            &mapping_core::table::SignaturePolicy::IfPresent,
        )?;
        let signed = mapping_core::sign::sign_table(&table, &key)?;
        serde_json::to_value(&signed).map_err(|_| mapping_core::Error::Serialization("json".into()))
    })();
    match res {
        Ok(v) => ok_json(v),
        Err(e) => err_json(&e.to_string()),
    }
}
