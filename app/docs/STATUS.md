# STATUS

Tracks DEVELOPMENT_STEPS.md progress. Fail-closed throughout.

## Phase 0 — spec freeze ✅
- docs: `SECURITY.md`, `TABLE_SPEC.md`, `PROTOCOL.md`, `THREAT_MODEL.md`, `ACCEPTANCE.md`.
- pinned BIP39 English 2048 + sha256 `2f5eed53…`; source documented.
- pinned `common-chinese-2048.txt` v1.0.0 + sha256 + source + reproducible generator + automated checks; simplified policy; `NFC`.
- Custom Output rules (10 + swap + collision + entropy + no-saved-output + roundtrip + checksum + non-real §8 vector) in `TABLE_SPEC.md`.
- public table rules; sensitive-data rules; acceptance checklist.
- Confirmed: MVP BIP39 English only; default strict random bijection; Custom Output optional; security-equivalence-first; not adds security; natural quote not high-entropy; public table needs integrity; MVP verifies mnemonic only.

## Phase 1 — `mapping-core` ✅ (MVP; `cargo test -p mapping-core` green; `#![forbid(unsafe_code)]`; locked+vendored)
- scaffold; no custom crypto; OsRng CSPRNG; no saved RNG; `zeroize`; `sha2`; `serde`; `unicode-normalization`; `ed25519-dalek`.
- fixed 2048 charset; load+hash; wordlist load+hash; fail-closed.
- Unicode: `lowercase-exact-bip39`; `NFC`; reject combining/fullwidth/punct/space/multi-char/unknown/variant/traditional.
- `generate_table`; `reserve_outputs`; `swap_mappings`; `verify_table`; `table_sha256` canonical; `sign_table`; `verify_table_signature`(+pin); `encode`; `decode`; `roundtrip`; `validate_bip39_checksum`; optional passphrase (not for restoration); dev seed harness (PBKDF2-HMAC-SHA512 2048 NFKD); `Secret`+zeroize; `export_table`/`import_table` (+atomic); `ProtocolAdapter`; schema v1.
- tests: table; BIP39 official vectors 12/15/18/21/24 + negatives; seed harness + independent ref; roundtrip; Custom Output §8 + collision; negatives; tamper; no-secrets; leakage; signing.
- outputs: crate; JSON schema; test-only sample table; official vectors; custom output vectors.

## Phase 2 — CLI `mapping` ✅
gen-table / verify-table / hash-table / sign-table / encode / decode / roundtrip / verify-vector.
secure stdin; no argv secrets; no shell-history secrets; no secret logs; sensitive marking; default not print real mnemonic (+`--reveal` prints marked sensitive); test mode; no temp secrets; no auto save; no auto upload; no network.

## Phase 3 — Flutter UI 🛠 scaffold (`app/ui`, `app/ffi`); NOT built on this host (no Flutter SDK / 4-platform toolchains / no display; host aarch64; official Flutter Linux x64). See `PHASE3_UI.md`. MVP defers UI after core (done).
## Phase 4 — packaging 📝 `PHASE4_RELEASE.md`; not built (no toolchains/signing keys).
## Phase 5 — audit 📝 `PHASE5_AUDIT.md`; not executed.

## MVP minimal landing (§11) ✅
`bash app/tools/mvp_check.sh`. Phase0+1+2 + official vectors + round-trip + Custom Output + table tamper + secret leakage. Core commands work; Flutter deferred.
