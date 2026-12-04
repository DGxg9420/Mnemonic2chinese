# PHASE3_UI.md — Flutter cross-platform UI (Phase 3)

Scaffold at `app/ui` (12 pages implemented; FFI binding `lib/ffi/mapping_ffi.dart`; secure field; Android FLAG_SECURE + no-network; widget test). **Not built/verified on this host**; after installing Flutter SDK + platform toolchains run `flutter create .` (keep `lib/`,`android/`,`pubspec.yaml`) then `flutter pub get && flutter test && flutter build <platform>`. Pages are functional code; native `mapping_ffi` lib must be built per platform. (no Flutter SDK; this host is aarch64 Linux; official Flutter Linux is x64;
no Android SDK; no Windows/macOS/iOS toolchains; no display). Core (Phases 0-2) is verified. Build requires Flutter SDK + per-platform toolchains.

## Architecture

- UI calls Rust `mapping-core` via **FFI** (`app/ffi`, `mapping-ffi`, C ABI, `cdylib`/`staticlib`, Dart `ffi`). Security logic ONLY in Rust.
- No per-platform reimplementation; no custom crypto; no UI-layer BIP39; no auto-saving secrets.
- Four platforms: **Windows / macOS / Android / iOS**; **offline**; **no network permission**.

## Pages (12, implemented in `app/ui/lib/pages/`; security-first; sensitive inputs cleared on dispose/leave; no persistence; no secret logs; no secrets in errors)

1. offline status; 2. generate table; 3. import/export table; 4. verify table; 5. Custom Output (+entropy warning; not saving output); 6. Encode; 7. Decode; 8. Round-trip; 9. optional BIP39 passphrase (not saved; not logged; not in table; cleared); 10. protocol/version (BIP39 English; version; wordlist hash); 11. security warning (security boundary; no added security; Custom Output low-entropy; table integrity; offline trusted env; output confidentiality); 12. table version/hash/signature display (`table_version`/`table_id`/`table_sha256`/`signature`/`output_charset_version`/`output_charset_sha256`/`source_wordlist_sha256`/`protocol`/`protocol_version`).

## Security interactions (all pages)

- [ ] no saving real mnemonic; [ ] no saving N-char Chinese output; [ ] no saving passphrase; [ ] no saving seed/private key/wallet backup; [ ] no saving real test-fund mnemonic;
- [ ] no default clipboard copy (only explicit user action + risk warning); [ ] no screenshot; [ ] sensitive pages not in recents preview; [ ] clear inputs on leaving; [ ] no network; [ ] no persistence of sensitive input; [ ] no secret logs; [ ] error messages contain no secrets.

## Android
No `INTERNET`; `allowBackup=false`; `fullBackupContent=false`; `usesCleartextTraffic=false`; `excludeFromRecents`; `FLAG_SECURE`/secureOn recommended. iOS `NSAllowsArbitraryLoads=false`, no keychain secrets, exclude sensitive from snapshots. Windows/macOS minimal perms, no network.

## Phase 4 (see PHASE4_RELEASE.md) / Phase 5 (see PHASE5_AUDIT.md) after UI.
