// Mnemonic2Chinese — offline strict-bijection BIP39-English -> 2048 Chinese.
// All security logic in Rust mapping-core via FFI; NOT reimplemented in Dart.
// No network; no telemetry; no saving secrets; no default clipboard; no screenshot;
// sensitive pages excluded from recents; inputs cleared on leaving; error messages contain no secrets.
//
// NOTE: Phase 3 scaffold — not built/verified on this host (no Flutter SDK / no 4-platform toolchains).

import 'package:flutter/material.dart';
import 'pages/pages.dart';

void main() {
  runApp(const Mnemonic2ChineseApp());
}

class Mnemonic2ChineseApp extends StatelessWidget {
  const Mnemonic2ChineseApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Mnemonic2Chinese',
      // no network image loading; offline only
      debugShowCheckedModeBanner: false,
      theme: ThemeData(useMaterial3: true),
      home: const HomePage(),
    );
  }
}
