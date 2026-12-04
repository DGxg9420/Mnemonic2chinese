import 'package:flutter/material.dart';
import '../app_state.dart';
import '../ffi/mapping_ffi.dart';
import '../widgets/secure_text_field.dart';

class RoundtripPage extends StatefulWidget {
  const RoundtripPage({super.key});
  @override
  State<RoundtripPage> createState() => _RoundtripPageState();
}

class _RoundtripPageState extends State<RoundtripPage> {
  final _mnemonic = TextEditingController();
  int _length = 12;
  String _result = '';
  bool _testMode = true; // test mode uses non-real test vectors

  @override
  void dispose() {
    _mnemonic.clear();
    _mnemonic.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Round-trip')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Text('English→Chinese→English==original AND Chinese→English→Chinese==original；checksum；精确 Unicode；12/15/18/21/24；重复原词；重复输出不同位置；Custom Output。'),
          SwitchListTile(title: const Text('测试模式（非真实测试向量）'), value: _testMode, onChanged: (v) => setState(() => _testMode = v)),
          if (!_testMode) SecureTextField(controller: _mnemonic, label: 'mnemonic（敏感）', maxLines: 3),
          DropdownButton<int>(
            value: _length,
            items: const [12, 15, 18, 21, 24].map((n) => DropdownMenuItem(value: n, child: Text('N=$n'))).toList(),
            onChanged: (v) => setState(() => _length = v ?? 12),
          ),
          FilledButton(
            onPressed: () {
              final table = AppState.instance.tableJson;
              if (table == null) {
                setState(() => _result = '先生成/导入已验证表');
                return;
              }
              try {
                final mnemonic = _testMode
                    ? 'oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight' // NON-REAL test vector
                    : _mnemonic.text.trim();
                final len = _testMode ? 12 : _length;
                final r = MappingFfi.open().roundtrip(table, mnemonic, len);
                setState(() => _result = r.contains('"ok":true') ? 'OK roundtrip；checksum；恰好一个候选；re-encode' : '失败');
                if (!_testMode) _mnemonic.clear();
              } catch (e) {
                setState(() => _result = '失败：${e.runtimeType}'); // no secrets
              }
            },
            child: const Text('Round-trip'),
          ),
          const SizedBox(height: 8),
          Text(_result),
        ],
      ),
    );
  }
}
