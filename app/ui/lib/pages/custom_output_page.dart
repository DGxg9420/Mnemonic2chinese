import 'package:flutter/material.dart';
import '../widgets/secure_text_field.dart';
import '../app_state.dart';
import '../ffi/mapping_ffi.dart';

class CustomOutputPage extends StatefulWidget {
  const CustomOutputPage({super.key});
  @override
  State<CustomOutputPage> createState() => _CustomOutputPageState();
}

class _CustomOutputPageState extends State<CustomOutputPage> {
  final _mnemonic = TextEditingController();
  final _output = TextEditingController();
  String _result = '';

  @override
  void dispose() {
    _mnemonic.clear();
    _mnemonic.dispose();
    _output.clear();
    _output.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Custom Output')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Card(
            color: Colors.amber,
            child: Padding(
              padding: EdgeInsets.all(12),
              child: Text(
                '⚠️ Custom Output 熵风险：自然中文句/已知语录/可猜句输出熵可能低于原助记词；只能说可恢复，不能说安全等价。'
                '要安全等价需高熵、秘密、不可猜 N 字输出 + 严格双射。不保存输出句；不用于真实资金。',
              ),
            ),
          ),
          const SizedBox(height: 12),
          const Text('原英文助记词（有效 BIP39，N 词；checksum 必过）+ 期望 N 个中文输出字（在 2048 内；无重复；无空格/标点/组合；完整双射；round-trip；重新 checksum；不另存输出句）'),
          const SizedBox(height: 8),
          SecureTextField(controller: _mnemonic, label: 'source_words（敏感；不保存）', maxLines: 2),
          const SizedBox(height: 8),
          SecureTextField(controller: _output, label: 'desired_output_chars（N 字；不保存）', maxLines: 2),
          const SizedBox(height: 8),
          FilledButton(
            onPressed: () {
              try {
                final src = _mnemonic.text.trim();
                final out = _output.text.trim();
                final json = MappingFfi.open().customOutput('1.0.0', 'custom-${DateTime.now().millisecondsSinceEpoch}', src, out);
                AppState.instance.tableJson = json; // no-secret table; output sentence NOT saved separately
                setState(() => _result = '已生成严格双射表 + custom_reservations（无秘密；不保存输出句；不用于真实资金除非高熵）');
                _mnemonic.clear();
                _output.clear();
              } catch (e) {
                setState(() => _result = '失败：${e.runtimeType}'); // no secrets
              }
            },
            child: const Text('生成含 reservations 的表'),
          ),
          const SizedBox(height: 8),
          Text(_result),
          const Text('约束 10：不保存该输出句；只保存映射表 + schema-recorded custom_reservations（note: user-reserved; not secret）。', style: TextStyle(fontSize: 12)),
        ],
      ),
    );
  }
}
