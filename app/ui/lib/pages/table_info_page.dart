import 'package:flutter/material.dart';
import '../app_state.dart';

class TableInfoPage extends StatelessWidget {
  const TableInfoPage({super.key});

  @override
  Widget build(BuildContext context) {
    final json = AppState.instance.tableJson ?? '';
    String field(String name) {
      final re = RegExp('"$name"\\s*:\\s*"([^"]*)"');
      return re.firstMatch(json)?.group(1) ?? '—';
    }

    return Scaffold(
      appBar: AppBar(title: const Text('表信息')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text('表版本 / hash / signature 展示（无秘密）', style: TextStyle(fontWeight: FontWeight.bold)),
          const SizedBox(height: 8),
          _row('table_version', field('table_version')),
          _row('table_id', field('table_id')),
          _row('table_sha256', field('table_sha256')),
          _row('signature.algorithm', field('algorithm')),
          _row('signature.public_key', field('public_key')),
          _row('output_charset_version', field('output_charset_version')),
          _row('output_charset_sha256', field('output_charset_sha256')),
          _row('source_wordlist_sha256', field('source_wordlist_sha256')),
          _row('protocol', field('protocol')),
          _row('protocol_id', field('protocol_id')),
          _row('protocol_version', field('protocol_version')),
          _row('schema_version', field('schema_version')),
          const SizedBox(height: 8),
          const Text('公开表仍需完整性：sha256 + ed25519 + pin + 离线副本；公开不等于可信。', style: TextStyle(fontSize: 12)),
        ],
      ),
    );
  }

  Widget _row(String k, String v) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 4),
        child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
          SizedBox(width: 180, child: Text(k, style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12))),
          Expanded(child: SelectableText(v, style: const TextStyle(fontFamily: 'monospace', fontSize: 11))),
        ]),
      );
}
