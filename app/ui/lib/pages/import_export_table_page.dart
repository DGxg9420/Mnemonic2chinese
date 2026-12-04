import 'package:flutter/material.dart';

class ImportExportTablePage extends StatelessWidget {
  const ImportExportTablePage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('导入 / 导出表')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: const [
          Text('导入 / 导出 no-secret JSON 表。schema v1。导入前完整 verify。原子写入。离线副本。', style: TextStyle(fontWeight: FontWeight.bold)),
          SizedBox(height: 8),
          Text('• 只导出不含秘密表；不含真实助记词/N字输出/passphrase/seed/私钥/RNG状态。\n'
              '• 不自动上传；可离线复制。\n'
              '• table_sha256 + ed25519 签名 + 官方公钥 pin + table_version + table_id。\n'
              '• 校验失败拒绝使用。\n'
              '• 公开不等于可信；公开表仍需完整性。\n\n'
              '（文件选择/导出在具备文件系统的平台实现；本机无法构建验证。）'),
        ],
      ),
    );
  }
}
