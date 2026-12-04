# PHASE4_RELEASE.md — Release packaging (Phase 4)

**Not executed on this host** (no Flutter SDK / no platform toolchains / no signing keys; can't verify). Requirements to satisfy:

## Targets
- Windows `.exe`/`.msix`; macOS `.app`/`.dmg` + signing + notarization; Android APK/AAB + signing; iOS IPA + signing/provisioning.

## Rules
- Code signing; **reproducible builds**; **SBOM**; offline packages; **no telemetry**; **no auto-update or auto-update default-off**; minimal permissions; **no network permission**.
- No secrets in artifacts; no real test-fund mnemonic; pinned table + wordlist + charset hashes; vendored locked deps; offline copies.

## Open decisions (later, not MVP-blocking)
table-signing key management; concrete public server platform; reproducible-build details & release channels; public key distribution.

Artifacts output to `app/release/`.

## GitHub Actions (`.github/workflows/release.yml`, `app/docs/BUILD_RELEASE.md`)
Push tag `vX.Y.Z` or dispatch. `ubuntu-latest`/`macos-latest`/`windows-latest`. Builds Windows `.exe`, macOS `.app`/`.dmg`, Android APK/AAB, iOS (+Linux), cross-compiles `mapping-ffi`, optional signing via Secrets, `upload-artifact`, publishes GitHub Release. NOT verified on authoring host; `app/ui` scaffold needs `flutter create` + native lib linking; no secrets committed; no app network.
