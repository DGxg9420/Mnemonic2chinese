import 'package:flutter/material.dart';
import '../ffi/mapping_ffi.dart';
import '../widgets/secure_text_field.dart';

class VerifyTablePage extends StatefulWidget {
  const VerifyTablePage({super.key});
  @override
  State<VerifyTablePage> createState() => _VerifyTablePageState();
}

class _VerifyTablePageState extends State<VerifyTablePage> {
  final _controller = TextEditingController();
  String _result = '';

  @override
  void dispose() {
    _controller.clear();
    _controller.dispose();
    super.dispose();
  }

  void _verify() {
    try {
      final r = MappingFfi.open().verifyTable(_controller.text);
      setState(() => _result = r.contains('"ok":true') ? 'OK 表完整性验证通过（fail-closed）' : '拒绝使用：完整性校验失败');
    } catch (e) {
      setState(() => _result = '拒绝使用：${e.runtimeType}'); // no secrets
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('验证表')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          children: [
            const Text('验证：schema/protocol/wordlist/charset/2048/双射/NFC/无未知/无重复/无秘密/table_sha256/ed25519/pin/版本。任一失败拒绝。'),
            const SizedBox(height: 8),
            SecureTextField(controller: _controller, label: 'table JSON（无秘密）', maxLines: 6),
            const SizedBox(height: 8),
            FilledButton(onPressed: _verify, child: const Text('验证')),
            const SizedBox(height: 8),
            Text(_result),
          ],
        ),
      ),
    );
  }
}
