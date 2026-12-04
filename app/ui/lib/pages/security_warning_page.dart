import 'package:flutter/material.dart';

class SecurityWarningPage extends StatelessWidget {
  const SecurityWarningPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('安全警告')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: const [
          Text('安全声明边界', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 16)),
          SizedBox(height: 8),
          Text(
            '仅当：严格双射 + 原助记词安全生成(CSPRNG/足够熵/原协议) + 输出保密(只在脑子里；不截图；不复制云；不写日志；不输入AI；不外发) + '
            '输出熵不低于原助记词 + 顺序保留 + Unicode精确 + 协议/wordlist/表/输出字符集版本完整 + 可选 BIP39 passphrase 单独保密且可恢复 + '
            '表完整性(sha256/ed25519/版本pin/离线副本) + 离线可信环境，才可说“映射表泄露本身不会比直接保管原英文助记词更差”。\n\n'
            '明确不宣称：不声称增加安全性；不声称无任何风险；不声称表泄露永远无影响；表公开不等于可信；不声称 MVP 做地址验证。\n\n'
            'Custom Output：自然中文语录/已知名言/可猜句输出熵可能低于原助记词；只能说可恢复，不能说安全等价；'
            '要安全等价需高熵、秘密、不可猜 N 字输出 + 严格双射。示例向量非真实，不用于真实资金。\n\n'
            'MVP 只验证：原助记词还原 + 协议词 + BIP39 checksum + round-trip + 表完整性。不做 seed/地址/余额/链上验证。\n\n'
            '敏感数据：不保存真实助记词/N字输出/passphrase/seed/私钥/钱包备份；不写日志；错误无秘密；不入 argv；不默认剪贴板；不截图；不进最近任务；离开清理；不持久化；内存清零 best-effort。',
            style: TextStyle(fontSize: 13),
          ),
        ],
      ),
    );
  }
}
