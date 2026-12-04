# ACCEPTANCE.md — Security acceptance checklist (pre-release; check all)

Reference: DEVELOPMENT_STEPS.md §9 / §8; `SECURITY.md`; `TABLE_SPEC.md`.

## Strict bijection
```
[ ] source_count == 2048
[ ] output_count == 2048
[ ] no duplicate source
[ ] no duplicate output
[ ] no unknown source
[ ] no unknown output
[ ] full coverage
[ ] inverse lookup exactly one
[ ] no many-to-one
[ ] no one-to-many
```

## Recoverable
```
[ ] order preserved
[ ] Unicode exact
[ ] checksum valid
[ ] exactly one valid candidate
[ ] re-encode matches
[ ] protocol/version recorded
[ ] table version recorded
[ ] output charset version recorded
[ ] passphrase handling tested
[ ] no seed/address verification in MVP
```

## Public table safety
```
[ ] table contains no secret
[ ] table leakage does not reveal output
[ ] table hash verified
[ ] table signature verified
[ ] table version pinned
[ ] offline copy kept
[ ] no auto-upload
```

## Offline & privacy
```
[ ] no network
[ ] no telemetry
[ ] no secret logs
[ ] no secret clipboard by default
[ ] no secret persistence
[ ] secure memory cleanup best effort
[ ] no real mnemonic in tests committed
```

## Explicitly NOT claimed
```
[ ] not "no risk"
[ ] not "always not worse"
[ ] not "adds security"
[ ] custom memorable output not guaranteed high entropy
[ ] public table still needs integrity
[ ] no MVP address verification
```

## Phase-specific verification (see tests)
- Phase 0: docs; pinned BIP39 wordlist + sha256; pinned 2048 charset + sha256 + version + source; custom output rules; publishing rules; sensitive-data rules; acceptance list. 
- Phase 1 (`cargo test -p mapping-core`): table tests; BIP39 official vectors; 12/15/18/21/24; round-trip; Custom Output §8; collision; negatives; tamper; no-secrets; ed25519 sign/verify/pin; `Secret`+zeroize; dev seed harness; schema; export/import atomic.
- Phase 2 CLI: `mapping gen-table/verify-table/hash-table/sign-table/encode/decode/roundtrip/verify-vector`; secure stdin; no argv secrets; no secret logs; sensitive marking; no print real mnemonic by default; test mode; no temp secrets; no auto save/upload.
- Custom Output entropy warning shown.
- **MVP minimal landing (§11):** Phase 0 + Phase 1 + Phase 2 + official BIP39 vectors + round-trip + Custom Output + table tamper + secret leakage. Core commands work; then Flutter + packaging.
