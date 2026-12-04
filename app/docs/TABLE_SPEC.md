# TABLE_SPEC.md — Mapping table JSON schema v1

Schema file: `app/core/schema/mapping-table-v1.schema.json`. `schema_version: 1`. `additionalProperties: false`.
**Contains no secrets.** JSON UTF-8.

## Fields

| field | value |
|---|---|
| `schema_version` | `1` |
| `table_version` | non-empty string (e.g. `1.0.0`) |
| `table_id` | non-empty string |
| `protocol` | `"BIP39"` |
| `protocol_id` | `"bip39-en"` |
| `protocol_version` | `"standard-english"` |
| `source_wordlist` | `"BIP39-English"` |
| `source_wordlist_sha256` | `2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda` |
| `source_count` | `2048` |
| `source_normalization` | `"lowercase-exact-bip39"` |
| `mnemonic_lengths` | `[12, 15, 18, 21, 24]` |
| `output_charset` | `"common-chinese-2048"` |
| `output_charset_version` | charset version (`1.0.0`) |
| `output_charset_sha256` | pinned sha256 of `charsets/common-chinese-2048.txt` |
| `output_count` | `2048` |
| `output_normalization` | `"NFC"` |
| `entries` | exactly 2048 `{source, output}` |
| `custom_reservations` | array (may be empty) |
| `table_sha256` | sha256 hex (64) |
| `signature` | optional `{algorithm:"ed25519", public_key, signature}` (hex) |

`entries`: `source` = official BIP39 English word (public protocol word); `output` = single NFC scalar in `common-chinese-2048`.
Source order in file = official wordlist order. **No unknown source/output; no duplicate source/output; no one-to-many; no many-to-one; full coverage; inverse lookup exactly one; no NFC conflict.**

## table_sha256 canonicalization

sha256 over **canonical JSON** bytes (UTF-8, compact/no whitespace, fixed field order as above, **no unknown fields**):

- include the fixed field set above **excluding** `table_sha256` and `signature`;
- `entries` sorted by `source`; `custom_reservations` sorted by `(source, output, position, note)`;
- `mnemonic_lengths` `[12,15,18,21,24]`; strings as-is (already NFC / lowercase-exact);
- `table_sha256` itself is **not** included; `signature` is **not** included.
- **Recompute on verify; mismatch ⇒ reject.**

## ed25519 signature

- `algorithm: "ed25519"`. No custom crypto; ed25519-dalek.
- Signature covers **canonical table content (above canonical bytes) PLUS `table_sha256`**, **excluding `signature` itself**.
- `public_key` hex (32 bytes); `signature` hex (64 bytes).
- **Official public-key pin**: verify `public_key == pinned`; mismatch ⇒ reject.
- `verify_table_signature` / `verify_table_signature_embedded` / `verify_table_signature_with_key`; `sign_table`; CLI `mapping sign-table`.
- Signing key from **secure input**, never argv, **never saved**, never logged, never in output; **key management is a later open decision**, interface ready.
- `verify_table(.., SignaturePolicy::Required{pinned_public_key_hex})` requires present+valid+pinned; `IfPresent` verifies embedded signature if any. **Failure ⇒ reject.**

## verify_table (all must pass or reject)

schema_version==1; protocol==BIP39; protocol_id==bip39-en; protocol_version==standard-english; source_wordlist==BIP39-English;
source_wordlist_sha256 pinned; source_count==2048; no duplicate/unknown source; full coverage; official order;
source_normalization==lowercase-exact-bip39; output_charset==common-chinese-2048; output_charset_version pinned;
output_charset_sha256 pinned; output_count==2048; output_normalization==NFC; no duplicate/unknown output; full coverage;
inverse exactly one; no one-to-many; no many-to-one; no combining; no NFC conflict; mnemonic_lengths==[12,15,18,21,24];
table_version/table_id valid; no secret fields; `table_sha256` recompute match; signature (per policy). **Fail closed.**

**Re-verify pinned wordlist/charset hashes internally** (fail closed) independent of table claims.

## No secrets in table (never)

real mnemonic; remembered N-char output; output sentence; original input sentence; BIP39 passphrase; seed; private key; secret key;
wallet backup; RNG state; any unknown extra field. `note` for reservations is fixed `"user-reserved; not secret"`.

## custom_reservations semantics

Array of `{source, output, position, note}`; `source` = public BIP39 word; `output` = reserved single NFC char in 2048;
`position` = **1-based** position in user's N-word sequence; `note = "user-reserved; not secret"`.
Reservation must match actual entry. Recorded pairs are inherently table content; **no separate saved copy of the user's N-char output sentence**
and **no saved original input sentence**; only the mapping table + schema-recorded reservations. **Not secret in itself**, but table still needs integrity.
Contribution to Custom-Output security boundary: see `SECURITY.md`.

## Custom Output / Reserved Output rules (all enforced + tested)

`reserve_outputs(source_words, desired_output_chars)` + `swap_mappings`:

1. original English mnemonic must be valid BIP39 English;
2. `source_words.len == desired_output_chars.len`;
3. outputs must be in 2048 charset;
4. same source not mapped to two outputs;
5. two sources not mapped to same output;
6. outputs contain no space / punctuation / multi-char / combining char;
7. still full bijection;
8. round-trip;
9. re-check BIP39 checksum;
10. do not save output sentence; save only mapping table.

### swap_mappings

```text
1. start from random bijection
2. for each reserved source/output pair:
   - if target output already used by another source, swap that other source to current source's old output
   - remove any old mapping for reserved source
   - assign reserved source -> target output
3. re-verify full bijection
4. round-trip test
```

Robustness: an illegal starting state is first repaired into a valid bijection, then swap applied; no collision retained.
**Collision example (tested):** if `apple->爱` and `stumble->爱`, and user reserves `stumble->爱`, old `apple->爱` is removed and `apple` placed on another free output; no collision retained.

### Entropy warning (CLI + UI)

Custom Output natural-language / known-quote output may have **lower entropy** than original; only recoverable, **not** security-equivalent;
secure equivalence needs high-entropy secret unguessable N-char output + strict bijection. Not for real funds.

### Non-real test vector (NOT for real funds)

```text
oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight -> 我是老师爱吃大米不要你管
oval->我 mechanic->是 exhaust->老 comfort->师 stumble->爱 grit->吃 cream->大 cause->米 liquid->不 medal->要 avocado->你 tonight->管
```
valid BIP39 English 12-word; checksum passes; 12 outputs; no dup; full bijection; round-trip; **not real funds**.
Vector file `app/protocols/bip39/vectors/custom-output-section8.json`.

## Public table publishing rules

no auto-upload; offline copy; `table_sha256` + ed25519; public-key pin; version; reproducible generation; verify-before-use;
failure rejects; **public ≠ trusted**; no secrets. Public server platform = later open decision. Sample table for tests only (not for funds).

## export_table / import_table

JSON; schema-versioned; no secrets; **import runs full verify_table**; **atomic write** (temp+rename); offline copy; no auto-upload; failure rejects.
