import 'package:flutter/material.dart';

class ProtocolVersionPage extends StatelessWidget {
  const ProtocolVersionPage({super.key});

  @override
  Widget build(BuildContext context) {
    const wordlistHash = '2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda';
    return Scaffold(
      appBar: AppBar(title: const Text('协议 / 版本')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: const [
          Text('协议 / 版本选择', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 16)),
          SizedBox(height: 8),
          Text('protocol: BIP39'),
          Text('protocol_id: bip39-en'),
          Text('protocol_version: standard-english'),
          Text('MVP 仅 BIP39 English；source_normalization: lowercase-exact-bip39'),
          Text('mnemonic_lengths: 12 / 15 / 18 / 21 / 24'),
          Text('output_normalization: NFC'),
          Text('output_charset: common-chinese-2048'),
          Divider(),
          Text('source_wordlist: BIP39-English (2048, 官方顺序)'),
          Text('source_wordlist_sha256:'),
          SelectableText(wordlistHash, style: TextStyle(fontFamily: 'monospace', fontSize: 11)),
          SizedBox(height: 8),
          Text('output_charset_version + output_charset_sha256 + table_version + table_id + table_sha256 + signature 见“表信息”页。'),
          Text('ProtocolAdapter 预留：后续 BIP39 其他 wordlist → BIP39 原生 Chinese(注意 seed 字符串不同) → 评估 SLIP39/Electrum；每协议单独表/测试/安全论证；不沿用 BIP39 checksum。'),
        ],
      ),
    );
  }
}
