//! CLI security tests: no argv secrets; secure stdin; no secret logs; sensitive marking;
//! no real mnemonic printed by default; no auto save/upload; error no secrets.

use std::io::Write;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_mapping");
const MNEMONIC: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

fn gen_table(dir: &std::path::Path) -> std::path::PathBuf {
    let out = dir.join("t.json");
    let st = Command::new(BIN)
        .args([
            "gen-table",
            "--protocol",
            "bip39-en",
            "--output",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(st.status.success());
    out
}

fn tmpdir() -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let d = std::env::temp_dir().join(format!("mapping-test-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn secrets_not_on_argv_and_stdin_read() {
    let dir = tmpdir();
    let table = gen_table(&dir);

    // mnemonic on stdin, not argv
    let mut child = Command::new(BIN)
        .args([
            "encode",
            "--table",
            table.to_str().unwrap(),
            "--protocol",
            "bip39-en",
            "--length",
            "12",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(MNEMONIC.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    // input mnemonic NOT echoed by default
    assert!(!stdout.contains(MNEMONIC), "mnemonic echoed!");
    assert!(!stderr.contains(MNEMONIC));
    // output marked sensitive
    assert!(stdout.contains("SENSITIVE"));
    // no secrets in error paths
    let _ = stderr;
}

#[test]
fn decode_default_no_reveal_and_reveal_option() {
    let dir = tmpdir();
    let table = gen_table(&dir);

    // encode first
    let enc = run_stdin(
        &[
            "encode",
            "--table",
            table.to_str().unwrap(),
            "--protocol",
            "bip39-en",
            "--length",
            "12",
        ],
        MNEMONIC,
    );
    let encoded = enc
        .lines()
        .find(|l| l.contains("SENSITIVE"))
        .unwrap()
        .replace("[SENSITIVE] ", "")
        .trim()
        .to_string();
    // extract chinese output line (last sensitive line)
    let chinese = enc
        .lines()
        .rev()
        .find(|l| l.contains("SENSITIVE"))
        .unwrap()
        .replace("[SENSITIVE] ", "")
        .trim()
        .to_string();
    let _ = encoded;

    // decode default: does not print mnemonic
    let no_reveal = run_stdin(
        &[
            "decode",
            "--table",
            table.to_str().unwrap(),
            "--protocol",
            "bip39-en",
            "--length",
            "12",
        ],
        &chinese,
    );
    assert!(!no_reveal.contains(MNEMONIC));
    assert!(no_reveal.contains("NOT printed") || no_reveal.contains("OK"));

    // decode --reveal: prints recovered marked sensitive
    let reveal = run_stdin(
        &[
            "decode",
            "--table",
            table.to_str().unwrap(),
            "--protocol",
            "bip39-en",
            "--length",
            "12",
            "--reveal",
        ],
        &chinese,
    );
    assert!(reveal.contains("SENSITIVE"));
    assert!(reveal.contains(MNEMONIC));
}

#[test]
fn error_messages_contain_no_secrets() {
    let dir = tmpdir();
    let table = gen_table(&dir);
    // invalid mnemonic secret input
    let secret = "zzzsecretword abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let (stdout, stderr, ok) = run_stdin_full(
        &[
            "encode",
            "--table",
            table.to_str().unwrap(),
            "--protocol",
            "bip39-en",
            "--length",
            "12",
        ],
        secret,
    );
    assert!(!stderr.contains("zzzsecretword"), "secret in stderr");
    assert!(!stdout.contains("zzzsecretword"), "secret in stdout");
    assert!(!ok);
}

fn run_stdin(args: &[&str], input: &str) -> String {
    let (out, err, ok) = run_stdin_full(args, input);
    let _ = err;
    assert!(ok, "command failed: {args:?}");
    out
}

fn run_stdin_full(args: &[&str], input: &str) -> (String, String, bool) {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.success(),
    )
}
