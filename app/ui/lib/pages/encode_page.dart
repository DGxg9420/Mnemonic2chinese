import 'package:flutter/material.dart';
import '../app_state.dart';
import '../ffi/mapping_ffi.dart';
import '../widgets/secure_text_field.dart';

class EncodePage extends StatefulWidget {
  const EncodePage({super.key});
  @override
  State<EncodePage> createState() => _EncodePageState();
}

class _EncodePageState extends State<EncodePage> {
  final _mnemonic = TextEditingController();
  int _length = 12;
  String _sensitiveOutput = '';
  String _error = '';

  @override
  void dispose() {
    _mnemonic.clear();
    _mnemonic.dispose();
    _sensitiveOutput = '';
    super.dispose();
  }

  void _encode() {
    final table = AppState.instance.tableJson;
    if (table == null) {
      setState(() => _error = '先生成/导入已验证表');
      return;
    }
    try {
      final r = MappingFfi.open().encode(table, _mnemonic.text.trim(), _length);
      setState(() {
        _sensitiveOutput = r; // sensitive; not saved; not logged
        _error = '';
      });
    } catch (e) {
      setState(() {
        _sensitiveOutput = '';
        _error = '失败：${e.runtimeType}'; // no secrets in errors
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Encode')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text('原 N 个 BIP39 English 词（有序；checksum；不保存；不入 argv/日志；不默认剪贴板；不回显输入）。optional BIP39 passphrase 不参与映射/restore；不保存。'),
          const SizedBox(height: 8),
          DropdownButton<int>(
            value: _length,
            items: const [12, 15, 18, 21, 24].map((n) => DropdownMenuItem(value: n, child: Text('N=$n'))).toList(),
            onChanged: (v) => setState(() => _length = v ?? 12),
          ),
          SecureTextField(controller: _mnemonic, label: 'mnemonic（敏感）', maxLines: 3),
          const SizedBox(height: 8),
          FilledButton(onPressed: _encode, child: const Text('Encode')),
          const SizedBox(height: 12),
          if (_sensitiveOutput.isNotEmpty)
            Card(
              color: Colors.amber,
              child: Padding(
                padding: const EdgeInsets.all(12),
                child: Text('[SENSITIVE] 输出（保密；不截图；不上传；不保存；不默认复制）：\n$_sensitiveOutput'),
              ),
            ),
          if (_error.isNotEmpty) Text(_error, style: const TextStyle(color: Colors.red)),
          const Text('输出 N 个有序 NFC 中文；可重复原词；重复输出可出现不同位置。', style: TextStyle(fontSize: 12)),
        ],
      ),
    );
  }
}
