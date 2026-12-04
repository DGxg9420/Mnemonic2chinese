# SECURITY.md

Mnemonic2Chinese — offline strict-bijection **BIP39 English → 2048 Chinese** mapper.
Rust security core (`mapping-core`) + CLI (`mapping`); Flutter UI (Phase 3) calls core; no per-platform reimplementation.

## Security goals

1. **Strict bijection** — exactly 2048 sources, exactly 2048 distinct outputs, no collision, no missing, no extra, one-to-one reversible.
2. **Safety-equivalence-first** — claim nothing stronger than the conditions in §"Can we claim".
3. **Mnemonic restoration only** — recover original N protocol words + order + BIP39 checksum; re-encode match. No seed/address verification in MVP.
4. **Unicode exactness** — source `lowercase-exact-bip39`; output NFC, single scalar, no combining, no fullwidth/halfwidth, no variant confusables; reject unknown.
5. **Table integrity** — `table_sha256`, ed25519 `signature`, `schema_version`, `table_version`, `table_id`, protocol/wordlist/charset pins, offline copy. **Public ≠ trusted.** Verify failure ⇒ reject (fail closed).
6. **No secrets in table**; no secret persistence; no secret logs; no secret in errors/argv/temp; no network; no telemetry; no auto-upload; no auto-save.
7. **Memory hygiene best-effort** — `Secret` + zeroize-on-drop; no Debug/Display; not serializable; wipe.

## Can we claim?

> When **all** of the following hold, we may say:
> **"Mapping-table leakage itself does not make security worse than keeping the original English mnemonic directly."**

1. strict bijection (no collision, no missing, no duplicate output, one-to-one reversible);
2. original mnemonic securely generated (CSPRNG, sufficient entropy, original protocol);
3. Chinese output confidentiality — only in your head; not screenshotted; not copied to cloud; not logged; not input to AI; not sent out;
4. Chinese output entropy ≥ original mnemonic; not sacrificing entropy for memorability;
5. order preserved;
6. Unicode exact;
7. protocol, wordlist, table version, output-charset version complete;
8. optional BIP39 passphrase kept separate & recoverable;
9. table integrity protected (sha256, ed25519, version pin, offline copy);
10. offline, trusted software environment.

## What we explicitly do NOT claim

- NOT "no risk whatsoever"; NOT "mapping adds security"; NOT "always not worse".
- NOT "table leakage has no effect" — table leakage + output leakage / table tampering / low-entropy output / missing protocol info all break it.
- NOT MVP address verification; no seed/address checking at runtime; no balance/chain checks.
- NOT that natural Chinese sentences / known quotations / guessable short phrases are high-entropy secrets.
- Custom Output mode is weaker (below).

## Custom Output / Reserved Output boundary

Custom Output (reserved pairs) only guarantees: **uniquely recoverable + table leakage itself does not directly leak output.**
It does **NOT** automatically guarantee security not worse than the original English mnemonic.
If the user picks a natural Chinese sentence, known quotation, or guessable phrase, output entropy may be **lower** than the original
BIP39 mnemonic — then we can say *recoverable*, **not** security-equivalent. For security equivalence, Custom Output must itself be
high-entropy, secret, unguessable N-character output, still strictly bijective.

**Section-8 example** `oval … tonight` → `我是老师爱吃大米不要你管` is a natural Chinese sentence: memorable but **not necessarily
high-entropy; NOT security-equivalent; NOT for real funds.** (See `PROTOCOL.md` / `TABLE_SPEC.md`.)

Custom Output constraints (all enforced + tested, `TABLE_SPEC.md`): valid BIP39 English source; len==len; output in 2048 charset;
no same-source→two-outputs; no two-sources→same-output; no space/punct/combining/multi-char; full bijection; round-trip;
re-checksum; not saving the output sentence (only the mapping table + schema-recorded `custom_reservations`).

## Public table publishing rules

- Table contains **no secrets**. Export only no-secret table. `additionalProperties=false`; forbidden fields rejected.
- **Not auto-upload**; user may copy offline; not "trusted because public".
- `table_sha256`; ed25519 `signature`; official public-key **pin**; `schema_version`/`table_version`/`table_id`; reproducible generation; offline copy.
- Integrity check failure ⇒ **reject use**. Signature key management is a separate later open decision (`TABLE_SPEC.md`), interface ready.
- Optional offline public server platform is a later open decision; MVP requirement is no-auto-upload + verifiable offline copy.

## Sensitive data handling

**Never store / save / log:** real mnemonic; N-char Chinese output; BIP39 passphrase; seed; private key; wallet backup; RNG state.
**Table never contains:** real mnemonic / output sentence / passphrase / seed / private key / RNG state (`TABLE_SPEC.md` list).

- No secret in logs; no secret in error messages; no secret in temp files; no secret in argv; no shell-history secrets; secure stdin input; output marked **sensitive**; **no auto-save**.
- UI (Phase 3): no saving real test-fund mnemonic; no default clipboard copy (only explicit user action + risk warning); no screenshot; sensitive screens excluded from recents preview; clear inputs on leaving; no persistence; no secret logs; error messages contain no secrets.
- Memory: `Secret<T>`, zeroize on drop, best-effort wipe; no `Debug`/`Display`; not serializable; `#![forbid(unsafe_code)]`.
- Tests: only official + non-real test vectors; no real mnemonic committed.

## Offline

No network permission; no telemetry; no runtime download; built-in pinned wordlist + charset; vendored locked deps; no auto-update (Phase 4 default-off); offline copy kept; no auto-upload.

## Threat model

See `THREAT_MODEL.md` (assets, attackers, table leakage/tamper, output leakage, low-entropy custom output, device/software, clipboard/screenshot/log/temp, network, Unicode attacks, variant/fullwidth/traditional confusion).

## Acceptance

See `ACCEPTANCE.md` (security acceptance checklist, section-9 equivalent).

## Fail-closed

Any integrity check failure (wordlist/charset hash, count, dup, NFC, unknown, schema, protocol, version, `table_sha256`, signature, pin, secret-field, mnemonic checksum, output unknown/variant, order, re-encode, exactly-one-candidate) ⇒ **reject**, never degrade.
