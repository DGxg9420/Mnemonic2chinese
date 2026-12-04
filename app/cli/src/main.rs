//! `mapping` CLI. Offline. No secrets on argv. Secure stdin. No secret logs. No auto save/upload.
//! Default: no real mnemonic printed. Sensitive outputs marked. Errors contain no secrets.

#![forbid(unsafe_code)]

use mapping_core::secret::Secret;
use mapping_core::table::*;
use mapping_core::{bip39, sign, Error, Result};
use std::io::Read;

const SENSITIVE: &str = "[SENSITIVE]";
const CUSTOM_ENTROPY_WARNING: &str =
    "Custom Output warning: a natural-language or known-quote output \
may have LOWER entropy than the original mnemonic; it only guarantees recoverability, NOT security \
equivalence. Do NOT use for real funds.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(args) {
        Ok(()) => {}
        Err(e) => {
            // errors never contain secrets
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

fn run(args: Vec<String>) -> Result<()> {
    if args.is_empty() {
        usage();
        return Ok(());
    }
    let cmd = args[0].as_str();
    let rest = &args[1..];
    match cmd {
        "gen-table" => cmd_gen_table(rest),
        "verify-table" => cmd_verify_table(rest),
        "hash-table" => cmd_hash_table(rest),
        "sign-table" => cmd_sign_table(rest),
        "encode" => cmd_encode(rest),
        "decode" => cmd_decode(rest),
        "roundtrip" => cmd_roundtrip(rest),
        "verify-vector" => cmd_verify_vector(rest),
        "help" | "--help" | "-h" => {
            usage();
            Ok(())
        }
        other => {
            eprintln!("unknown command: {other}");
            usage();
            Err(Error::Io("unknown command".into()))
        }
    }
}

fn usage() {
    eprintln!(
        r#"mapping - offline strict-bijection BIP39-English -> 2048 Chinese

SECRETS ARE NEVER READ FROM argv. Provide secrets on secure stdin. NOT recorded in shell history.
Nothing is saved automatically; nothing is uploaded. Errors contain no secrets.

Commands:
  mapping gen-table --protocol bip39-en --output table.json
        [--table-version V] [--table-id ID]
        [--custom-output]        # read reserved source_words + desired_output_chars from secure stdin
  mapping verify-table <table.json> [--require-signature] [--pinned-public-key HEX]
  mapping hash-table <table.json>
  mapping sign-table <table.json> --output out.json     # ed25519 secret key (hex) read from secure stdin
  mapping encode --table t.json --protocol bip39-en --length N
        [--with-optional-passphrase]                   # mnemonic (+optional passphrase) from secure stdin
  mapping decode --table t.json --protocol bip39-en --length N
        [--reveal] [--with-optional-passphrase]     # N Chinese chars (+optional passphrase) from stdin
  mapping roundtrip --table t.json --length N [--test-mode]
  mapping verify-vector --kind bip39|custom-output|seed ...

Custom Output: secure stdin supplies N source words (space-separated) then N output chars.
Sensitive outputs are marked {SENSITIVE}. Optional BIP39 passphrase is NOT saved/logged/in table;
MVP does not use it for mnemonic restoration.
"#
    );
}

// ---------------- helpers ----------------

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn opt(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn req_opt(args: &[String], name: &str) -> Result<String> {
    opt(args, name).ok_or(Error::Io(format!("missing {name}")))
}

fn positional(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i].starts_with("--") {
            // skip flag + its value if it has one
            if i + 1 < args.len() && !args[i + 1].starts_with("--") && flag_takes_value(&args[i]) {
                i += 2;
            } else {
                i += 1;
            }
        } else {
            out.push(args[i].clone());
            i += 1;
        }
    }
    out
}

fn flag_takes_value(name: &str) -> bool {
    matches!(
        name,
        "--protocol"
            | "--output"
            | "--table-version"
            | "--table-id"
            | "--table"
            | "--length"
            | "--pinned-public-key"
            | "--kind"
            | "--output-file"
    )
}

/// Read ALL secure input from stdin (never argv). Returns raw string. NOT echoed. NOT logged.
fn read_secure_stdin() -> Result<Secret<String>> {
    let mut buf = String::new();
    std::io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| Error::Io(e.to_string()))?;
    Ok(Secret::new(buf))
}

/// Strip surrounding whitespace/newlines from a secret line; keep internal spaces (mnemonic).
fn secret_trimmed(s: &str) -> String {
    s.trim().to_string()
}

fn check_protocol(args: &[String]) -> Result<()> {
    match opt(args, "--protocol").as_deref() {
        None | Some("bip39-en") | Some("BIP39") => Ok(()),
        Some(_) => Err(Error::ProtocolIdMismatch),
    }
}

// ---------------- commands ----------------

fn cmd_gen_table(args: &[String]) -> Result<()> {
    check_protocol(args)?;
    let output = req_opt(args, "--output")?;
    let table_version =
        opt(args, "--table-version").unwrap_or_else(|| DEFAULT_TABLE_VERSION.to_string());
    let table_id = opt(args, "--table-id").unwrap_or_else(gen_table_id);
    let custom = flag(args, "--custom-output");

    let table = if custom {
        // secure stdin: line1 = N source words (space-separated); line2 = N output chars (no separators)
        let secret = read_secure_stdin()?;
        let raw = secret.expose_secret();
        let mut lines = raw.lines();
        let src_line = lines.next().unwrap_or("").trim().to_string();
        let out_line = lines.next().unwrap_or("").trim().to_string();
        let source_words: Vec<String> = src_line
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        let desired_output_chars: Vec<String> = out_line.chars().map(|c| c.to_string()).collect();

        eprintln!("{CUSTOM_ENTROPY_WARNING}");
        let t = generate_table_with_reservations(
            &source_words,
            &desired_output_chars,
            &table_version,
            &table_id,
        )?;
        // note: user's N-word output sentence is NOT saved separately; only mapping table + recorded reservations
        t
    } else {
        generate_table(&table_version, &table_id)?
    };

    export_table_to_path(
        &table,
        &SignaturePolicy::IfPresent,
        std::path::Path::new(&output),
    )?;
    eprintln!(
        "table written to {output} (no secrets; verify with `mapping verify-table`); NOT uploaded"
    );
    eprintln!("table_sha256={}", table.table_sha256);
    Ok(())
}

fn gen_table_id() -> String {
    // random non-secret id from CSPRNG
    let mut buf = [0u8; 16];
    getrandom_fill(&mut buf);
    format!("tbl-{}", hex(&buf))
}

fn getrandom_fill(buf: &mut [u8]) {
    use rand::RngCore;
    let mut rng = rand::rngs::OsRng;
    rng.fill_bytes(buf);
}

fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push_str(&format!("{x:02x}"));
    }
    s
}

fn signature_policy(args: &[String]) -> Result<SignaturePolicy> {
    if flag(args, "--require-signature") {
        let pin = req_opt(args, "--pinned-public-key")?;
        Ok(SignaturePolicy::Required {
            pinned_public_key_hex: pin,
        })
    } else if let Some(pin) = opt(args, "--pinned-public-key") {
        Ok(SignaturePolicy::Required {
            pinned_public_key_hex: pin,
        })
    } else {
        Ok(SignaturePolicy::IfPresent)
    }
}

fn cmd_verify_table(args: &[String]) -> Result<()> {
    let pos = positional(args);
    let path = pos.first().ok_or(Error::Io("missing table path".into()))?;
    let policy = signature_policy(args)?;
    let table = import_table_from_path(std::path::Path::new(path), &policy)?;
    println!(
        "OK table verified; table_version={} table_id={} table_sha256={}",
        table.table_version, table.table_id, table.table_sha256
    );
    println!(
        "protocol={} protocol_id={} protocol_version={}",
        table.protocol, table.protocol_id, table.protocol_version
    );
    println!(
        "source_wordlist={} sha256={}",
        table.source_wordlist, table.source_wordlist_sha256
    );
    println!(
        "output_charset={} version={} sha256={}",
        table.output_charset, table.output_charset_version, table.output_charset_sha256
    );
    println!(
        "signature={}",
        table
            .signature
            .as_ref()
            .map(|s| s.algorithm.clone())
            .unwrap_or_else(|| "none".into())
    );
    println!("public table leakage does not reveal output; table still requires integrity (sha256+ed25519+version pin)");
    Ok(())
}

fn cmd_hash_table(args: &[String]) -> Result<()> {
    let pos = positional(args);
    let path = pos.first().ok_or(Error::Io("missing table path".into()))?;
    // load + verify; print recomputed hash (not secret)
    let table = import_table_from_path(std::path::Path::new(path), &SignaturePolicy::IfPresent)?;
    let recomputed = table_sha256(&table)?;
    println!("{recomputed}");
    Ok(())
}

fn cmd_sign_table(args: &[String]) -> Result<()> {
    let pos = positional(args);
    let input = pos
        .first()
        .ok_or(Error::Io("missing input table".into()))?
        .clone();
    let output = req_opt(args, "--output")?;
    let table = import_table_from_path(std::path::Path::new(&input), &SignaturePolicy::IfPresent)?;
    // ed25519 secret key hex read from secure stdin, NOT argv, NOT saved, NOT logged
    let secret_key_hex = read_secure_stdin()?;
    let key = secret_trimmed(secret_key_hex.expose_secret());
    let signed = sign::sign_table(&table, &key)?;
    export_table_to_path(
        &signed,
        &SignaturePolicy::IfPresent,
        std::path::Path::new(&output),
    )?;
    eprintln!(
        "signed table written to {output}; public_key={}",
        signed.signature.as_ref().unwrap().public_key
    );
    eprintln!("secret key was read from secure stdin, not saved, not logged");
    Ok(())
}

fn cmd_encode(args: &[String]) -> Result<()> {
    check_protocol(args)?;
    let table_path = req_opt(args, "--table")?;
    let n: usize = req_opt(args, "--length")?
        .parse()
        .map_err(|_| Error::MnemonicLengthInvalid { found: 0 })?;
    let table =
        import_table_from_path(std::path::Path::new(&table_path), &signature_policy(args)?)?;

    // secure stdin: line1 = mnemonic (space-separated N words); optional line2 = BIP39 passphrase
    let secret = read_secure_stdin()?;
    let raw = secret.expose_secret();
    let mut lines = raw.lines();
    let mnemonic_line = Secret::new(secret_trimmed(lines.next().unwrap_or("")));
    let mut words: Secret<Vec<String>> = Secret::new(bip39::parse_mnemonic(
        &bip39::load_wordlist()?,
        mnemonic_line.expose_secret(),
    )?);
    if words.expose_secret().len() != n {
        return Err(Error::MnemonicLengthInvalid {
            found: words.expose_secret().len(),
        });
    }
    let passphrase: Option<Secret<String>> = if flag(args, "--with-optional-passphrase") {
        let p = secret_trimmed(lines.next().unwrap_or(""));
        Some(Secret::new(p))
    } else {
        None
    };

    let output: Secret<Vec<String>> = Secret::new(encode(
        &table,
        words.expose_secret(),
        passphrase.as_ref().map(|p| p.expose_secret().as_str()),
    )?);
    // sensitive output; NOT saved; NOT logged. NOT echoing input mnemonic (default not printed).
    println!("{SENSITIVE} Chinese output (secret; keep offline; not saved; not copied to cloud):");
    println!("{SENSITIVE} {}", output.expose_secret().concat());
    eprintln!("[note] optional BIP39 passphrase is NOT saved, NOT logged, NOT in table, NOT used for mnemonic restoration in MVP");
    // cleanup best-effort
    mapping_core::wipe(words.expose_secret_mut());
    Ok(())
}

fn cmd_decode(args: &[String]) -> Result<()> {
    check_protocol(args)?;
    let table_path = req_opt(args, "--table")?;
    let n: usize = req_opt(args, "--length")?
        .parse()
        .map_err(|_| Error::MnemonicLengthInvalid { found: 0 })?;
    let table =
        import_table_from_path(std::path::Path::new(&table_path), &signature_policy(args)?)?;

    // secure stdin: line1 = N ordered Chinese chars (no separators); optional line2 = passphrase
    let secret = read_secure_stdin()?;
    let raw = secret.expose_secret();
    let mut lines = raw.lines();
    let output_line = Secret::new(
        lines
            .next()
            .unwrap_or("")
            .trim_end_matches(['\r', '\n'])
            .to_string(),
    );
    let passphrase: Option<Secret<String>> = if flag(args, "--with-optional-passphrase") {
        Some(Secret::new(secret_trimmed(lines.next().unwrap_or(""))))
    } else {
        None
    };

    // parse + validate output chars (reject space/punct/combining/unknown; NFC; exactly N)
    let output_chars: Secret<Vec<String>> =
        Secret::new(parse_output_chars(&table, output_line.expose_secret(), n)?);

    // recovered mnemonic is a Secret; not saved; not logged; cleaned up.
    let recovered: Secret<Vec<String>> = Secret::new(decode(
        &table,
        output_chars.expose_secret(),
        passphrase.as_ref().map(|p| p.expose_secret().as_str()),
    )?);

    if flag(args, "--reveal") {
        // explicit opt-in to print recovered mnemonic, marked sensitive. NOT saved; NOT logged.
        println!(
            "{SENSITIVE} recovered original mnemonic (NOT saved; NOT logged; cleanup best-effort):"
        );
        println!("{SENSITIVE} {}", recovered.expose_secret().join(" "));
    } else {
        // satisfy "default not print real mnemonic": only verification result
        println!("OK recovered mnemonic verified: checksum valid; exactly one candidate; re-encode match; NOT printed");
        eprintln!("[note] re-run with --reveal to print the recovered mnemonic marked sensitive");
    }
    eprintln!("[note] optional BIP39 passphrase is NOT used for mnemonic restoration in MVP; NOT saved/logged");
    Ok(())
}

fn cmd_roundtrip(args: &[String]) -> Result<()> {
    let table_path = req_opt(args, "--table")?;
    let n: usize = req_opt(args, "--length")?
        .parse()
        .map_err(|_| Error::MnemonicLengthInvalid { found: 0 })?;
    let table = import_table_from_path(
        std::path::Path::new(&table_path),
        &SignaturePolicy::IfPresent,
    )?;

    let words: Vec<String> = if flag(args, "--test-mode") {
        // test mode uses non-real test vectors, NOT secure user input
        let m =
            "oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight";
        let w = bip39::parse_mnemonic(&bip39::load_wordlist()?, m)?;
        if w.len() != n {
            return Err(Error::MnemonicLengthInvalid { found: w.len() });
        }
        w
    } else {
        let secret = read_secure_stdin()?;
        let line = secret_trimmed(secret.expose_secret());
        let w = bip39::parse_mnemonic(&bip39::load_wordlist()?, &line)?;
        if w.len() != n {
            return Err(Error::MnemonicLengthInvalid { found: w.len() });
        }
        w
    };

    let mut secret_words = Secret::new(words);
    roundtrip(&table, secret_words.expose_secret())?;
    mapping_core::wipe(secret_words.expose_secret_mut());
    println!("OK roundtrip: English->Chinese->English==original AND Chinese->English->Chinese==original (checksum re-validated; no secret printed)");
    Ok(())
}

fn cmd_verify_vector(args: &[String]) -> Result<()> {
    let kind = opt(args, "--kind").unwrap_or_else(|| "custom-output".into());
    match kind.as_str() {
        "custom-output" => verify_custom_output_vector(),
        "bip39" => verify_bip39_vectors(),
        "seed" => verify_seed_vectors(),
        _ => Err(Error::Io("unknown kind".into())),
    }
}

fn verify_custom_output_vector() -> Result<()> {
    let wl = bip39::load_wordlist()?;
    let mnemonic =
        "oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight";
    let words = bip39::parse_mnemonic(&wl, mnemonic)?;
    let outs: Vec<String> = "我是老师爱吃大米不要你管"
        .chars()
        .map(|c| c.to_string())
        .collect();
    let table = generate_table_with_reservations(
        &words,
        &outs,
        DEFAULT_TABLE_VERSION,
        "test-vector-custom-not-for-funds",
    )?;
    roundtrip(&table, &words)?;
    println!("OK custom-output section-8 vector (NON-REAL, NOT for real funds); round-trip; bijection; checksum");
    Ok(())
}

fn verify_bip39_vectors() -> Result<()> {
    let wl = bip39::load_wordlist()?;
    // self-check known official vector
    let words = bip39::parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about")?;
    bip39::validate_bip39_checksum(&wl, &words)?;
    println!("OK BIP39 checksum baseline; see `cargo test` for full official vector suite (app/protocols/bip39/vectors/)");
    Ok(())
}

fn verify_seed_vectors() -> Result<()> {
    let wl = bip39::load_wordlist()?;
    let words = bip39::parse_mnemonic(&wl, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about")?;
    let seed = bip39::derive_seed_hex_dev_harness(&words, "TREZOR");
    assert_eq!(seed, "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04");
    println!("OK development-time seed harness (official vector; NOT MVP runtime verification; no address check)");
    Ok(())
}
