# Mnemonic2Chinese

Offline **strict-bijection BIP39 English → 2048 common Chinese characters** mnemonic mapper.
Rust security core + CLI (`mapping`); Flutter UI (Phase 3 scaffold); fully offline; no secrets saved; table public but integrity-protected.

Source plan: `DEVELOPMENT_PLAN.md`. Steps: `DEVELOPMENT_STEPS.md`. Progress: `app/docs/STATUS.md`.

## Layout
```
app/
  core/      mapping-core (Rust security core, #![forbid(unsafe_code)], JSON schema)
  cli/       mapping CLI
  ffi/       mapping-ffi (C ABI for Flutter)
  ui/        Flutter app (Phase 3 scaffold)
  protocols/bip39/  official wordlist + pinned vectors
  charsets/  common-chinese-2048 (+sha256, source, reproducible generator, vendored source)
  docs/      SECURITY / TABLE_SPEC / PROTOCOL / THREAT_MODEL / ACCEPTANCE / PHASE3/4/5
  tools/     build_charset.py, mvp_check.sh
  vendor/    vendored locked crates (offline build)
```

## Build / test (offline)
```bash
cd app
cargo build --offline
cargo test  --offline
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
bash tools/mvp_check.sh
python3 tools/build_charset.py   # reproduce pinned charset
```

## CLI (secrets on secure stdin, never argv; nothing saved/uploaded; sensitive marked)
```bash
mapping gen-table --protocol bip39-en --output table.json
mapping verify-table table.json
mapping hash-table table.json
mapping sign-table table.json --output signed.json        # ed25519 key (hex) on stdin
# encode: mnemonic on stdin
echo "abandon ... about" | mapping encode --table table.json --protocol bip39-en --length 12
# decode: N Chinese on stdin; recovered mnemonic marked sensitive; --no-reveal to not print
printf '...' | mapping decode --table table.json --protocol bip39-en --length 12
mapping roundtrip --table table.json --length 12
mapping verify-vector --kind custom-output
```

## Release (GitHub Actions)
`.github/workflows/release.yml` + `app/docs/BUILD_RELEASE.md`: push tag `vX.Y.Z` or dispatch to build Windows/macOS/Android/iOS executables (+Linux) and publish a GitHub Release. Signing optional via Secrets; no secrets committed; app has no network.

## Security
See `app/docs/SECURITY.md`. **Not** "no risk"; **not** "adds security"; public table needs integrity; output must be confidential;
Custom Output not necessarily high-entropy; **not for real funds with test vectors**; no MVP seed/address verification; offline trusted env.
