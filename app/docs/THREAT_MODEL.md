# THREAT_MODEL.md

## Assets

- Original BIP39 English mnemonic (real secret; but words are public vocabulary).
- Remembered N-character Chinese output (secret; recoverable + table → mnemonic).
- BIP39 optional passphrase (secret; separate; needed for later seed recovery; NOT saved; NOT in mnemonic checksum).
- Mapping table integrity (public but must not be tampered; contains no secrets but leakage still matters combined with output).
- Seed / private keys / wallet backups — **not handled by MVP**; must never be saved or verified at runtime.
- RNG state — never saved.
- Signing secret key (ed25519) — never saved in repo/output; secure input; key management later.
- User device & software integrity; offline trusted environment.

## Attackers

- Passive table reader (table is public; relies on output secrecy + integrity).
- Active table tamperer / supply-chain (modify table, wordlist, charset, signature, version, hash).
- Output thief (obtains N-char output; + table → mnemonic; + passphrase → seed later).
- Network attacker — **no network**; nothing to intercept; no telemetry.
- Local malware / clipboard / screenshot / log / temp-file reader.
- Unicode-confusable attacker (variant/traditional/fullwidth/combining injection).
- Low-entropy custom-output attacker (guessable sentence/quotation).
- Untrusted app/platform; compromised AI/agent; secrets pasted into AI.
- Replay/wrong-table attacker (wrong version/hash/signature/protocol).

## Threats & mitigations

### Table leakage
Table is public no-secret. Leakage alone does NOT reveal output. But **table leakage + output leakage / tampering / low-entropy output / missing protocol info ⇒ break.** Mitigation: output confidentiality; integrity; no-secret table.

### Table tampering
Modify entry/output/source; duplicate; missing; extra; wrong protocol/version/wordlist/charset hash; schema change; `table_sha256` change; signature change. Mitigation: full `verify_table`; recompute `table_sha256`; ed25519 + pinned public key; version pin; pinned wordlist/charset hashes; fail closed; offline copy; reject unknown fields.

### Output leakage
N-char output screenshot/cloud/log/AI/temp/clipboard. Mitigation: confidentiality rules; no screenshot; sensitive marking; no secret logs; no secret temp; no default clipboard; clear on leave; not saved. Strict bijection means output alone + table → mnemonic.

### Low-entropy Custom Output
Natural sentence / known quotation / guessable phrase. Mitigation: warning; only "recoverable" not "security-equivalent"; require high-entropy secret unguessable N-char output for equivalence; still bijective.

### Original mnemonic handling
Real mnemonic secret; secure generation (CSPRNG, protocol); not saved; not logged; not argv; secure input; `Secret`+zeroize; MVP no runtime seed/address check. Real funds need trusted offline environment + not using test vectors.

### BIP39 passphrase
Separate; not in checksum; not saved/logged/argv; not used in MVP restoration; forgotten ⇒ no same seed later.

### Device & software
Offline trusted env; no network; no telemetry; no auto-update(default off); no per-platform reimplementation; `#![forbid(unsafe_code)]`; no custom crypto; no saving secrets; memory cleanup best-effort. (Cross-platform consistency tested Phase 5; can't verify Windows/macOS/iOS builds on this host.)

### Clipboard / screenshot / logs / temp
No secret clipboard by default; no screenshot; sensitive screens excluded from recents; no secret logs; no secret errors; no secret temp; clear inputs.

### Network
None. No upload; no runtime download; vendored locked deps.

### Unicode attacks
Unknown rejected; Unicode variants rejected; traditional vs simplified rejected (exact member); fullwidth/halfwidth rejected; combining marks rejected; NFC; no confusables; source lowercase-exact; no space/punct/multi-char; protocol wordlist itself ASCII lowercase. Output exactness; no silent normalization matching for output membership beyond NFC of clean input + member check.

## Residual risks / non-goals

- Not "no risk"; not "always not worse". Conditions in `SECURITY.md`.
- No runtime seed/address verification (MVP); BIP39 seed only dev-time testing.
- Table signing key management later; public server later.
- Human must keep output confidential + trusted offline environment + pinned table + passphrase separate.

See `SECURITY.md`, `TABLE_SPEC.md`, `PROTOCOL.md`, `ACCEPTANCE.md`.
