import 'package:flutter/material.dart';
import '../app_state.dart';
import '../ffi/mapping_ffi.dart';
import '../widgets/secure_text_field.dart';

class DecodePage extends StatefulWidget {
  const DecodePage({super.key});
  @override
  State<DecodePage> createState() => _DecodePageState();
}

class _DecodePageState extends State<DecodePage> {
  final _output = TextEditingController();
  int _length = 12;
  bool _reveal = false;
  String _sensitive = '';
  String _error = '';

  @override
  void dispose() {
    _output.clear();
    _output.dispose();
    _sensitive = '';
    super.dispose();
  }

  void _decode() {
    final table = AppState.instance.tableJson;
    if (table == null) {
      setState(() => _error = '先生成/导入已验证表');
      return;
    }
    try {
      final r = MappingFfi.open().decode(table, _output.text.trim(), _length);
      setState(() {
        _sensitive = _reveal ? r : 'OK 已恢复并验证：checksum + 恰好一个候选 + re-encode；未显示助记词';
        _error = '';
      });
    } catch (e) {
      setState(() {
        _sensitive = '';
        _error = '失败：${e.runtimeType}'; // no secrets
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Decode')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text('N 个有序中文（精确 Unicode；拒绝空格/标点/组合/未知/变体/繁简/全半角；不保存；不入 argv/日志；不默认剪贴板）。\n'
              '逆向查表→恢复原词+顺序→checksum→恰好一个候选→re-encode→输出原助记词；不保存；清理。MVP 不做 seed/地址验证。optional passphrase 不用于还原。'),
          const SizedBox(height: 8),
          DropdownButton<int>(
            value: _length,
            items: const [12, 15, 18, 21, 24].map((n) => DropdownMenuItem(value: n, child: Text('N=$n'))).toList(),
            onChanged: (v) => setState(() => _length = v ?? 12),
          ),
          SecureTextField(controller: _output, label: 'N 个中文（敏感）', maxLines: 3),
          SwitchListTile(
            title: const Text('显示恢复的助记词（sensitive；默认不显示真实助记词）'),
            value: _reveal,
            onChanged: (v) => setState(() => _reveal = v),
          ),
          FilledButton(onPressed: _decode, child: const Text('Decode')),
          const SizedBox(height: 12),
          Card(color: Colors.amber, child: Padding(padding: const EdgeInsets.all(12), child: Text(_sensitive))),
          if (_error.isNotEmpty) Text(_error, style: const TextStyle(color: Colors.red)),
        ],
      ),
    );
  }
}
