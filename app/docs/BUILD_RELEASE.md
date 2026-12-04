# BUILD_RELEASE.md — GitHub Actions release workflows (Phase 4)

Workflows (repo-root `.github/workflows/`):
- `ci.yml` — Rust fmt/clippy/test offline on every push/PR.
- `release.yml` — build executables for **Windows / macOS / Android / iOS** (+Linux desktop) and **publish a GitHub Release**.

Trigger: push tag `vX.Y.Z`, or `Actions → Release → Run workflow`. `permissions: contents: write`.

## What it does
1. **Checks out** repo; Flutter `3.24.5`; Rust stable; JDK 17 (Android); macOS runners for macOS/iOS.
2. **`flutter create .`** to fill missing per-platform scaffolding **without clobbering** `lib/`, `pubspec.yaml`, `assets/`; restores our security **AndroidManifest** + `MainActivity`; **no `android.permission.INTERNET`**; re-asserts.
   Recommended: commit a `flutter create`-generated `app/ui` once so CI is reproducible. Currently `app/ui` is a Phase-3 scaffold; see caveats.
3. **Cross-compile `mapping-ffi`** per target + place native lib:
   - Android `cargo-ndk` → `jniLibs/{arm64-v8a,armeabi-v7a,x86_64,x86}` (`libmapping_ffi.so`)
   - Windows `x86_64-pc-windows-msvc` → `mapping_ffi.dll` next to exe
   - macOS `aarch64+x86_64-apple-darwin` → `lipo` universal `libmapping_ffi.dylib` in `Contents/Frameworks`
   - iOS `aarch64-apple-ios` (+sim) `libmapping_ffi.a` staticlib (link in Xcode; `NSAllowsArbitraryLoads=false`; no network; exclude sensitive from snapshots)
   - Linux `libmapping_ffi.so` in bundle
4. `flutter build`:
   - Android `apk --release` + `appbundle --release`
   - Windows `windows --release`
   - macOS `macos --release` + dmg; re-embed + ad-hoc re-sign
   - iOS `ios --release --no-codesign` → unsigned `.app`; **signed IPA needs iOS secrets + `flutter build ipa`**
   - Linux `linux --release`
5. **`upload-artifact`** per platform → **`release` job** downloads all → flattens executables + archives app dirs → **`softprops/action-gh-release`** publishes Release.

## Signing (OPTIONAL; nothing committed; no auto-upload of app secrets)
- **Android**: secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`; writes `android/key.properties` in CI only; need `android/app/build.gradle` to read it (Flutter template does). Without → unsigned/release-with-default? (unsigned artifact still produced).
- **macOS**: optional Developer ID `MACOS_*` + notarization secrets; currently ad-hoc re-sign; notarize for distribution.
- **iOS**: signing cert + provisioning profile secrets; `flutter build ipa`.
- **Windows**: optional `WINDOWS_CERTIFICATE_BASE64` + `WINDOWS_CERT_PASSWORD` + `signtool`.
- Release publishing uses only `GITHUB_TOKEN`; **no app secrets**; app has **no network**.

## Prerequisites / honest limitations
- **Not verified on authoring host** (no Flutter SDK, no 4-platform toolchains, no signing keys, no network-less verification). YAML is best-effort.
- `app/ui` is a **Phase-3 scaffold**: pages + FFI are written, but you must produce a complete Flutter project (`flutter create .` locally or rely on CI `flutter create`) and **link `mapping-ffi`** native libs correctly; `app/ui/lib/ffi/mapping_ffi.dart` must match exported symbols. iOS linking + Android gradle signing blocks may need a one-time manual adjustment after first `flutter create`.
- **MVP/Phase-4 stance preserved**: no network permission in app; no telemetry; no auto-update (default off); **no auto-upload** of app secrets; only no-secret artifacts; reproducible intent; SBOM optional; minimal permissions; offline packages; CI release ≠ app network.
- Required final flags from `PHASE4_RELEASE.md`: code signing (optional secrets), reproducible builds, SBOM, offline, no telemetry, no auto-update, minimal perms, no network.

## Release safety
No real mnemonic / N-char output / passphrase / seed / private key / wallet backup / RNG state committed; no keystore committed; test-only sample table is not for funds.
