// In-memory app state. Public no-secret table may be held/exported; SECRETS ARE NEVER persisted.
// Table itself contains no secrets. No mnemonic / N-char output / passphrase / seed / key saved.

class AppState {
  AppState._();
  static final AppState instance = AppState._();

  /// Current public no-secret mapping table JSON (not saved automatically; user may export).
  String? tableJson;
  String? tableSha256;

  bool offline = true; // no network ever

  // Optional BIP39 passphrase: held ONLY transiently in memory, NOT persisted/logged/in table, cleared on leave.
  // (MVP does not use it for mnemonic restoration.) Not stored here long-term.

  void clearSensitive() {
    // called on leaving sensitive pages
  }
}
