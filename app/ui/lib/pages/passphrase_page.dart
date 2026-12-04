import 'package:flutter/material.dart';
import '../widgets/secure_text_field.dart';

class PassphrasePage extends StatefulWidget {
  const PassphrasePage({super.key});
  @override
  State<PassphrasePage> createState() => _PassphrasePageState();
}

class _PassphrasePageState extends State<PassphrasePage> {
  final _passphrase = TextEditingController();

  @override
  void initState() {
    super.initState();
    _passphrase.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _passphrase.clear(); // clear on leaving
    _passphrase.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('optional BIP39 passphrase')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          const Card(
            color: Colors.amber,
            child: Padding(
              padding: EdgeInsets.all(12),
              child: Text(
                '可选 BIP39 passphrase：\n'
                '• 不在 mnemonic checksum 中；\n'
                '• 不保存；不写日志；不入表；不入 argv；\n'
                '• 恢复 seed 时仍需要；忘记则无法恢复同一 seed；\n'
                '• MVP 不以 passphrase 作为助记词还原条件；不做 seed/地址验证；\n'
                '• 离开页面清理输入。',
              ),
            ),
          ),
          const SizedBox(height: 12),
          SecureTextField(controller: _passphrase, label: 'passphrase（敏感；不保存；不用于 MVP 还原）', obscure: true),
          const SizedBox(height: 8),
          Text('长度：${_passphrase.text.length}', style: const TextStyle(fontSize: 12)),
        ],
      ),
    );
  }
}
