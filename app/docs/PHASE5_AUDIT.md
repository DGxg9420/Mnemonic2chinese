# PHASE5_AUDIT.md — Security audit (Phase 5)

**Not executed on this host.** Requirements:

- independent audit; fuzz; property tests (started); cross-platform consistency (same table+input → identical output incl Unicode/checksum/round-trip on Windows/macOS/Android/iOS);
- supply-chain checks; memory cleanup review; leakage tests; table tamper tests; Custom Output collision tests; pre-release security regression.
- Final `ACCEPTANCE.md` all checked. Fail closed on any integrity failure.
