# PROTOCOL.md — BIP39 English (MVP) + extension roadmap

## MVP protocol

- **BIP39 English**, `protocol_id: bip39-en`, `protocol: BIP39`, `protocol_version: standard-english`. Only protocol in MVP. No custom BIP39. Not SLIP39/Electrum/other wordlists.
- `source_normalization: lowercase-exact-bip39`: only official lowercase words; **no normalization/no lenient correction**; reject unknown; reject case variants; reject Unicode variants/NFKD-folded forms; single-space separated; reject extra space.
- Table `source_wordlist: BIP39-English`, `source_count: 2048`, official order preserved.

### Wordlist source & hash

- Official **BIP39 English wordlist, 2048 words**: `https://raw.githubusercontent.com/bitcoin/bips/master/bip-0039/english.txt` (also in BIP-0039 reference impl `trezor/python-mnemonic` `wordlists/english.txt`; same content).
- Pinned copy: `app/protocols/bip39/english.txt`. **sha256 = `2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda`.**
- `load_wordlist` verifies pinned hash + count==2048 + no duplicate + lowercase-exact; **fail closed**. Not re-fetched at runtime; offline.

### Output charset source & hash

- `app/charsets/common-chinese-2048.txt`, version `1.0.0`, sha256 in `app/charsets/common-chinese-2048.sha256`. Built-in; offline; not from system font/network. `output_charset=common-chinese-2048`, `output_normalization=NFC`. See `app/charsets/README.md`. Not runtime-downloaded. (Concrete final list source is a documented later-decision item #1; this is a reproducible checked list.)

## Mnemonic lengths

**N ∈ {12, 15, 18, 21, 24}.** Ordered N words preserved.

## Entropy & checksum (not custom)

- ENT ∈ {128,160,192,224,256} bits; words = (ENT+CS)/11; **CS = ENT/32 bits**.
- checksum = first ENT/32 bits of **SHA-256(entropy)**. Full check; no custom checksum. `validate_bip39_checksum`.
- Unknown word / wrong order / wrong spelling / Unicode normalization / wrong length / checksum error ⇒ reject.
- N-word output independent of BIP39 checksum (mapping preserves words; checksum re-validated on recovery).

## encode

validate table; N∈{12,15,18,21,24}; words known+order+exact; **checksum**; forward lookup; ordered N NFC outputs; repeated source words allowed; repeated outputs at different positions allowed (repeated source → same output at multiple positions).

## decode / Recovery (MVP verification depth)

Input: N ordered Chinese chars + protocol/version/wordlist + mnemonic length + `table_version`+hash/signature + optional passphrase (not used for restoration).
1. validate table; 2. exact Unicode (NFC; no combining/space/punct/unknown/variant/traditional/fullwidth); 3. length==N; 4. inverse lookup; 5. **exactly one source per output**;
6. recover protocol words + order; 7. known BIP39 English; 8. **checksum**; 9. **exactly one valid candidate** (tested); 10. **re-encode match**; 11. output original mnemonic; 12. **not auto-saved**; 13. memory cleaned best-effort.
**MVP does NOT:** seed derivation verification at runtime; address verification; balance; chain checks.

## roundtrip

`English->Chinese->English==original` and `Chinese->English->Chinese==original`; repeated source; repeated output at different positions; 12/15/18/21/24; Custom Output; public-table-leakage; no-secrets. Checksum re-validated.

## BIP39 optional passphrase

- Optional; **NOT in mnemonic checksum**; NOT saved; NOT logged; NOT in table; NOT argv; secure input.
- **MVP does NOT use passphrase for mnemonic restoration.** Forgotten passphrase ⇒ cannot recover same **seed** (for later seed recovery); does not affect mapping/checksum.
- Seed recovery is user-side later; not MVP runtime verification.

## Development-time BIP39 seed test harness (NOT MVP runtime verification)

`derive_seed_dev_harness`: **PBKDF2-HMAC-SHA512**, 2048 rounds, salt `mnemonic`+passphrase, **64-byte seed**; mnemonic + passphrase **NFKD** per BIP39. Tested against official BIP39 vectors; empty + non-empty passphrase; checksum wrong; order wrong; spelling wrong; Unicode normalization; wrong passphrase (dev-only); independent reference cross-check. **Not runtime seed/address verification. Not claiming address checks.**

Official vectors: `app/protocols/bip39/vectors/bip39-official-vectors.json` (source `trezor/python-mnemonic` `vectors.json`, referenced by BIP39; entries entropy/mnemonic/seed/xprv; seed passphrase `TREZOR`; official lengths present 12/18/24; 12/15/18/21/24 all supported + independently tested). Extra pinned dev seeds `app/protocols/bip39/vectors/bip39-seed-extra-tests.json`. Custom Output vector `app/protocols/bip39/vectors/custom-output-section8.json`. Only official + non-real test vectors; **no real mnemonic committed**.

## `ProtocolAdapter` interface reservation

`ProtocolAdapter` fields (later protocols): `protocol_id`, `protocol_version`, `wordlist`, `source_count`, `mnemonic_lengths`, `normalization`,
`checksum_validation`, `recovery_validation`, `seed_derivation`, `table_source_set`. MVP implements `Bip39English`. Trait `mapping_core::bip39::ProtocolAdapter`.

### Protocol extension roadmap (Phase 1之后, 按顺序评估)

Security conclusion currently only for **BIP39 English**. Separate per protocol: own table, own tests, own security argument; **don't mix protocols in one 2048 output set**; tables + outputs mark `protocol_id`/`protocol_version`; **don't assume BIP39 checksum** for others.

1. MVP BIP39 English;
2. then BIP39 other wordlists;
3. then BIP39 native Chinese — **note seed string differs**;
4. last evaluate SLIP39 / Electrum;
5. each protocol separate table + tests + security argument;
6. no shared output set across protocols;
7. `protocol_id`/`protocol_version` on table + output;
8. no BIP39 checksum assumption for non-BIP39.

Non-goals MVP: multi-to-one; one-to-many; auto-upload; network; telemetry; custom crypto; custom BIP39; saving real mnemonic / N-char output / passphrase; saving seed/private key/wallet backup; MVP runtime address verification; SLIP39/Electrum/non-English BIP39; shared table across protocols; per-platform reimplementation; saving secrets.
