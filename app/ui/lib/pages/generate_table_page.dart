import 'package:flutter/material.dart';
import '../app_state.dart';
import '../ffi/mapping_ffi.dart';

class GenerateTablePage extends StatefulWidget {
  const GenerateTablePage({super.key});
  @override
  State<GenerateTablePage> createState() => _GenerateTablePageState();
}

class _GenerateTablePageState extends State<GenerateTablePage> {
  String _status = '尚未生成。';
  bool _busy = false;

  Future<void> _generate() async {
    setState(() => _busy = true);
    try {
      final ffi = MappingFfi.open();
      final json = ffi.generateTable('1.0.0', 'table-${DateTime.now().millisecondsSinceEpoch}');
      // json: {"ok":true,"value":{...table...}} ; no secrets. NOT auto-saved; user may export.
      AppState.instance.tableJson = _extractValue(json);
      setState(() => _status = '已生成严格随机双射表（无秘密；不自动保存；不上传）。');
    } catch (e) {
      setState(() => _status = '生成失败：${e.runtimeType}'); // no secrets in errors
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  String _extractValue(String json) => json; // parsed downstream; table has no secrets

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('生成表')),
      body: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text('严格随机双射；CSPRNG；无秘密；不自动保存/上传；可导出后 verify。'),
            const SizedBox(height: 12),
            FilledButton(onPressed: _busy ? null : _generate, child: const Text('生成随机表')),
            const SizedBox(height: 12),
            Text(_status),
          ],
        ),
      ),
    );
  }
}
