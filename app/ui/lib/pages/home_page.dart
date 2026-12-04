import 'package:flutter/material.dart';
import 'pages.dart';

class HomePage extends StatelessWidget {
  const HomePage({super.key});

  @override
  Widget build(BuildContext context) {
    final entries = <(String, WidgetBuilder)>[
      ('离线状态 / Offline', (_) => const OfflineStatusPage()),
      ('安全警告 / Security', (_) => const SecurityWarningPage()),
      ('协议 / 版本', (_) => const ProtocolVersionPage()),
      ('生成表 / Generate table', (_) => const GenerateTablePage()),
      ('导入 / 导出表', (_) => const ImportExportTablePage()),
      ('验证表 / Verify table', (_) => const VerifyTablePage()),
      ('表信息 / Table info', (_) => const TableInfoPage()),
      ('Custom Output', (_) => const CustomOutputPage()),
      ('Encode', (_) => const EncodePage()),
      ('Decode', (_) => const DecodePage()),
      ('Round-trip', (_) => const RoundtripPage()),
      ('optional BIP39 passphrase', (_) => const PassphrasePage()),
    ];
    return Scaffold(
      appBar: AppBar(title: const Text('Mnemonic2Chinese (offline)')),
      body: ListView(
        children: [
          const Padding(
            padding: EdgeInsets.all(12),
            child: Text(
              '完全离线 · 严格双射 BIP39 English → 2048 常用中文字符。\n'
              '不保存真实助记词 / N字输出 / passphrase / seed / 私钥；不上传；不截图；不复制到剪贴板除非明确操作并提示风险；'
              '离开页面清理输入；敏感页不进最近任务；不声称增加安全性；不用于真实资金除非完整安全条件。',
              style: TextStyle(fontSize: 12),
            ),
          ),
          for (final e in entries)
            ListTile(
              title: Text(e.$1),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => Navigator.of(context).push(MaterialPageRoute(builder: e.$2)),
            ),
        ],
      ),
    );
  }
}
