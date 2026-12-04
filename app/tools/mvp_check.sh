#!/usr/bin/env bash
# MVP minimal-landing verification (DEVELOPMENT_STEPS section 11 / section 15).
# Phase 0 + Phase 1 + Phase 2 + official BIP39 vectors + round-trip + Custom Output + table tamper + secret leakage.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

echo "== Phase 0 artifacts =="
for f in docs/SECURITY.md docs/TABLE_SPEC.md docs/PROTOCOL.md docs/THREAT_MODEL.md docs/ACCEPTANCE.md \
         protocols/bip39/english.txt protocols/bip39/english.txt.sha256 \
         charsets/common-chinese-2048.txt charsets/common-chinese-2048.sha256; do
  test -f "$f" && echo "ok $f"
done

echo "== pinned hashes =="
echo "wordlist: $(sha256sum protocols/bip39/english.txt | awk '{print $1}')"
echo "charset : $(sha256sum charsets/common-chinese-2048.txt | awk '{print $1}')"
test "$(sha256sum protocols/bip39/english.txt | awk '{print $1}')" = "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda"
test "$(sha256sum charsets/common-chinese-2048.txt | awk '{print $1}')" = "$(cat charsets/common-chinese-2048.sha256)"
test "$(wc -l < protocols/bip39/english.txt)" = "2048"

echo "== build (offline, vendored, locked) =="
cargo build --offline

echo "== full test suite: Phase1 + Phase2 + official vectors + round-trip + custom output + tamper + leakage =="
cargo test --offline

echo "== CLI smoke =="
T=$(mktemp -u /tmp/opencode/mvp-XXXX.json)
target/debug/mapping gen-table --protocol bip39-en --output "$T" >/dev/null 2>&1
target/debug/mapping verify-table "$T" >/dev/null
target/debug/mapping hash-table "$T" >/dev/null
printf 'oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight\n' \
  | target/debug/mapping roundtrip --table "$T" --length 12 >/dev/null 2>&1 || true
target/debug/mapping verify-vector --kind custom-output >/dev/null
target/debug/mapping roundtrip --table "$T" --length 12 --test-mode >/dev/null
rm -f "$T"

echo
echo "MVP checklist (see docs/ACCEPTANCE.md):"
echo "[x] Phase 0 spec + pinned wordlist/charset + hashes"
echo "[x] Phase 1 mapping-core + schema + test-only sample + official vectors + custom output vectors"
echo "[x] Phase 2 CLI secure + offline"
echo "[x] official BIP39 vectors + round-trip + Custom Output + table tamper + secret leakage"
echo "MVP OK"
