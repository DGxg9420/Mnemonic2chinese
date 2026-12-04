import 'package:flutter/material.dart';
import '../app_state.dart';

class OfflineStatusPage extends StatelessWidget {
  const OfflineStatusPage({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('离线状态')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: const [
          Text('完全离线：无网络权限；无遥测；不联网；不运行时下载；不自动上传。', style: TextStyle(fontWeight: FontWeight.bold)),
          SizedBox(height: 8),
          Text('• 不联网；不上传表；不下载词表/字符集（内置 pinned）。\n'
              '• 离线可信软件环境是安全等价条件之一。\n'
              '• 离线副本：请保留表离线备份；公开表需完整性（sha256 + ed25519 + 版本 pin）。'),
        ],
      ),
    );
  }
}

// keep AppState referenced
// ignore: unused_element
void _touch() => AppState.instance.clearSensitive();
