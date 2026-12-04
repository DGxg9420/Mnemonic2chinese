# protocols/
## bip39/
- `english.txt` — official BIP39 English 2048 (pinned, order preserved), sha256 in `english.txt.sha256`.
  source `https://raw.githubusercontent.com/bitcoin/bips/master/bip-0039/english.txt`.
- `vectors/` — official BIP39 test vectors (`bip39-official-vectors.json`, from trezor/python-mnemonic, referenced by BIP39; seed passphrase TREZOR);
  `bip39-seed-extra-tests.json` (dev-time seed, independently derived, empty/non-empty/wrong passphrase);
  `custom-output-section8.json` (NON-REAL, not for funds).
MVP protocol only: BIP39 English. No real mnemonic committed. `ProtocolAdapter` reserved for later protocols.
