# 离线双射中文助记词映射器开发计划

## 0. 已确认范围与方向

本计划按以下方向执行：

1. **平台**：Windows、macOS、Android、iOS，全部离线可用。
2. **MVP 协议**：先支持标准 **BIP39 English**；后续再通过 protocol adapter 扩展其他协议/版本。
3. **源词表**：BIP39 官方 English wordlist，**2048 个词**。
4. **输出字符集**：自带固定 **2048 个常用中文字符** 列表，内置、版本化、hash 校验、离线使用，不运行时下载。
5. **映射模式**：
   - 默认 **严格随机双射**；
   - 支持 **双射 + 可指定中文语录**；
   - **不支持多对一**。
6. **产品优先级**：**安全等价优先**。只在严格双射、输出高熵秘密、输出保密、表完整性、协议信息完整等条件成立时，声明“映射表泄露本身不会比直接保管原助记词更差”。**不宣称增加安全性。**
7. **技术栈**：**Rust security core + Flutter cross-platform UI**。
8. **公开保存映射表**：只导出**不含秘密**的表；**不自动上传**；表带版本、sha256、签名；保留离线副本；公开不等于可信。
9. **BIP39 optional passphrase**：支持可选；**不保存**；不在 mnemonic checksum 中；忘记则无法恢复同一 seed。
10. **恢复验证深度**：MVP 只验证 **原助记词还原、协议词、BIP39 checksum、round-trip**；**不做 seed/地址验证**。BIP39 seed 派生兼容性可用测试向量做开发期测试，不作为 MVP 运行时验证。
11. **计划文件**：本文件 `DEVELOPMENT_PLAN.md`。

---

## 1. 核心目标

构建一个完全离线的助记词记忆/恢复工具：

```text
协议原词（BIP39 English 2048）
    <-> 严格一对一
2048 个互不重复、Unicode 精确的中文字符
```

恢复流程：

```text
记住 N 个有序中文字符
  -> 公开映射表逆向查找
  -> 恢复原 N 个 BIP39 English 词，保持原顺序
  -> 校验 BIP39 checksum
  -> 重新映射，确认得到同一 N 个中文字符
  -> 输出原助记词，供用户自行恢复 seed / 地址
```

MVP 中 **N** 支持 BIP39 标准长度：

```text
12 / 15 / 18 / 21 / 24
```

---

## 2. 安全性结论

### 可以声明

当同时满足以下条件时，可以说：

> **映射表泄露本身不会让安全性比直接保管原英文助记词更差。**

条件：

1. **严格双射**：无碰撞、无漏词、无重复输出、一对一可逆。
2. **原助记词安全生成**：CSPRNG、足够熵、原协议规范。
3. **中文输出保密**：只在脑子里；不截图、不复制到云、不写日志、不输入 AI、不外发。
4. **中文输出熵不低于原助记词**：不为了好记而牺牲熵。
5. **顺序保留**。
6. **Unicode 精确一致**。
7. **协议、wordlist、表版本、输出字符集版本完整**。
8. **可选 BIP39 passphrase 单独保密且可恢复**。
9. **表完整性受保护**：sha256、签名、版本 pin、离线副本。
10. **离线、可信软件环境**。

### 不宣称

- 不宣称“没有任何安全风险”。
- 不宣称“映射增加安全性”。
- 不宣称“表泄露永远无影响”；表泄露 + 输出泄露 / 表篡改 / 输出低熵 / 协议信息缺失都会出问题。
- 不宣称 MVP 做地址验证。
- 不把自然中文语录、已知名言、低熵短句当作高熵秘密。

### 可指定中文语录模式的安全边界

“双射 + 可指定语录”只保证：

```text
可唯一还原 + 表泄露本身不直接泄露输出
```

它**不自动保证**安全性不差于原英文助记词。  
如果用户指定的是自然中文句、已知语录、可猜句，输出熵可能低于原 BIP39 助记词；此时只能说可恢复，不能说安全等价。

若要保持安全等价，Custom Output 模式也必须使用**高熵、秘密、不可猜**的 N 字输出，并保持严格双射。

---

## 3. 非目标

MVP 不做：

- 多对一映射；
- 一对多映射；
- 自动上传到公开服务器；
- 联网；
- 遥测；
- 自定义加密；
- 自定义 BIP39；
- 保存真实助记词；
- 保存 N 字中文输出；
- 保存 BIP39 passphrase；
- 保存 seed / 私钥 / 钱包备份；
- MVP 运行时地址验证；
- SLIP39 / Electrum / BIP39 非 English 协议支持；
- 多个协议共用同一张表。

---

## 4. 技术架构

推荐结构：

```text
Rust security core
  + CLI test tool
  + Flutter cross-platform UI
```

### Rust `mapping-core`

负责：

- BIP39 English 协议适配；
- 官方 wordlist 加载；
- wordlist sha256 校验；
- 中文字符集加载；
- 中文字符集 sha256 校验；
- Unicode 精确匹配 / 规范化策略；
- CSPRNG；
- 随机双射生成；
- Custom Output 保留输出；
- 碰撞处理；
- 表验证；
- 表 sha256；
- 表签名验证；
- encode / decode；
- BIP39 checksum；
- round-trip；
- 开发期 BIP39 seed test vectors；
- 敏感数据清零；
- JSON schema。

### Flutter UI

负责：

- 离线 UI；
- 协议/版本选择；
- 表导入/导出；
- 表验证；
- Custom Output；
- encode / decode；
- round-trip；
- 安全警告；
- 敏感输入不持久化；
- 无网络权限；
- 离开页面清理输入。

### 明确不做

- 不在每个平台重复实现安全核心；
- 不自己实现加密；
- 不在 UI 层单独实现 BIP39；
- 不自动保存秘密。

---

## 5. 中文输出字符集

需要一份**可复现、可校验**的 2048 字列表。不能运行时从系统字体、网络或外部服务获取。

### 字符集要求

1. 固定 list 文件；
2. 固定 list 版本；
3. 固定 list sha256；
4. 记录来源；
5. 正好 2048 个；
6. 无重复；
7. 单个 Unicode 字符；
8. Unicode 规范化后不冲突；
9. 无组合字符；
10. 无全角/半角混淆；
11. 简体/繁体/异体字策略明确；
12. 不依赖系统字体排序；
13. 应用内置；
14. 不运行时下载。

### 建议流程

1. 准备候选 2048 字符列表；
2. 人工审核；
3. 运行自动校验；
4. 固定为 `charsets/common-chinese-2048.txt`；
5. 生成 `common-chinese-2048.sha256`；
6. 在表中记录 `output_charset`、`output_charset_version`、`output_charset_sha256`。

### 语义不重要

中文输出字符是**别名**，不需要是中文词，也不需要组成有意义的中文句。  
自然中文句可作为 Custom Output，但必须提示熵风险。

---

## 6. 映射表格式

### 文件格式

JSON。建议 schema 版本化。

### JSON schema 草案

```json
{
  "schema_version": 1,
  "table_version": "1.0.0",
  "table_id": "...",
  "protocol": "BIP39",
  "protocol_version": "standard-english",
  "source_wordlist": "BIP39-English",
  "source_wordlist_sha256": "...",
  "source_count": 2048,
  "source_normalization": "lowercase-exact-bip39",
  "mnemonic_lengths": [12, 15, 18, 21, 24],
  "output_charset": "common-chinese-2048",
  "output_charset_version": "...",
  "output_charset_sha256": "...",
  "output_count": 2048,
  "output_normalization": "NFC",
  "entries": [
    { "source": "apple", "output": "爱" }
  ],
  "custom_reservations": [
    {
      "source": "stumble",
      "output": "爱",
      "position": 5,
      "note": "user-reserved; not secret"
    }
  ],
  "table_sha256": "...",
  "signature": {
    "algorithm": "ed25519",
    "public_key": "...",
    "signature": "..."
  }
}
```

### 表里绝不能保存

```text
真实助记词
记住的 N 个中文输出
seed
私钥
BIP39 passphrase
钱包备份
随机数生成器状态
```

### 表完整性

- `table_sha256`；
- `table_version`；
- `table_id`；
- 可选 Ed25519 签名；
- 官方公钥 pin；
- 可复现生成；
- 离线副本；
- 校验失败拒绝使用；
- 不自动上传。

---

## 7. 表生成算法

### 随机双射模式

```text
source = official BIP39 English wordlist, order preserved
output_pool = pinned 2048 Chinese chars

1. verify source.len == 2048
2. verify output_pool.len == 2048
3. verify source unique
4. verify output_pool unique
5. shuffle output_pool using CSPRNG
6. entries = zip(source, shuffled_output_pool)
7. verify bijection
8. write table
```

### Custom Output / Reserved Output 模式

输入：

```text
source_words = original ordered BIP39 English words
desired_output_chars = desired ordered Chinese output
```

约束：

1. 原英文助记词必须是有效 BIP39 English；
2. `source_words.len == desired_output_chars.len`；
3. 中文输出字符必须在 2048 字符集中；
4. 同一原词不能同时映射到不同中文；
5. 不同原词不能映射到同一中文；
6. 输出中文不能包含空格、标点、多字词、组合字符；
7. 必须仍是完整双射；
8. 必须 round-trip；
9. 必须重新校验 BIP39 checksum；
10. 不保存该输出句；只保存映射表。

### 交换算法

```text
1. start from random bijection
2. for each reserved source/output pair:
   - if target output is already used by another source, swap that other source to current source's old output
   - remove any old mapping for reserved source
   - assign reserved source -> target output
3. re-verify full bijection
4. round-trip test
```

### 碰撞示例

如果随机表已有：

```text
apple -> 爱
stumble -> 爱
```

而用户又要求 `stumble -> 爱`，必须移除 `apple -> 爱` 的旧映射，并把 `apple` 放到其他未占用输出字符；**不能保留碰撞**。

---

## 8. Custom Output 示例

保留一个**非真实测试向量**，不要用于真实资金。

原英文助记词：

```text
oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight
```

期望输出 12 个中文字符：

```text
我是老师爱吃大米不要你管
```

对应关系：

```text
oval     -> 我
mechanic -> 是
exhaust  -> 老
comfort  -> 师
stumble  -> 爱
grit     -> 吃
cream    -> 大
cause    -> 米
liquid   -> 不
medal    -> 要
avocado  -> 你
tonight  -> 管
```

测试要求：

- 原英文助记词是有效 BIP39 English 12-word；
- BIP39 checksum 通过；
- 12 个输出字符；
- 无重复输出映射冲突；
- 完整双射；
- round-trip；
- 不把此公开例子用于真实资金。

注意：上例输出是自然中文句，**可记但不一定高熵**；不能据此宣称安全性不差于原助记词。

---

## 9. Recovery 算法

输入：

```text
N 个有序中文字符
protocol / version / wordlist
mnemonic length
table_version + hash/signature
optional BIP39 passphrase
```

MVP 步骤：

1. 校验表；
2. 精确匹配 Unicode；
3. 中文输入长度 = N；
4. 拒绝空格、标点、多字、未知字符；
5. 逆向查表；
6. 每个输出必须**恰好一个**源词；
7. 恢复原协议词和词序；
8. 校验原词在 BIP39 English wordlist；
9. 校验 BIP39 checksum；
10. 要求**恰好一个**有效原助记词；
11. 重新映射，确认得到同一 N 个中文字符；
12. 输出原助记词；
13. 不自动保存；
14. 清理内存。

由于严格双射，通常不需要枚举候选；测试中仍要验证“恰好一个候选”。

### MVP 验证深度

MVP 只验证：

```text
中文 -> 原助记词
原助记词 -> 中文
BIP39 checksum
协议词 / 词序 / 词表
表完整性
```

MVP **不做**：

```text
seed 派生验证
地址验证
余额验证
链上验证
```

### BIP39 passphrase

- optional；
- 不在 mnemonic checksum 里；
- 不保存；
- 不写日志；
- 不放入映射表；
- 恢复 seed 时仍需要；
- 忘记则无法恢复同一 seed；
- MVP 不以 passphrase 作为助记词还原条件；
- 用官方 BIP39 test vectors 测试 seed 派生兼容性，但不作为运行时地址验证。

---

## 10. 协议扩展路线

当前安全结论只对 MVP 的 **BIP39 English** 成立。  
原始“各种版本协议”需求拆成 protocol adapters 后续阶段。

### ProtocolAdapter 接口

```text
protocol_id
protocol_version
wordlist
source_count
mnemonic_lengths
normalization
checksum_validation
recovery_validation
seed_derivation
table_source_set
```

### 阶段

1. MVP：BIP39 English；
2. 再支持 BIP39 其他 wordlist；
3. 再支持 BIP39 Chinese 原生，但注意 seed 字符串不同；
4. 最后评估 SLIP39、Electrum 等；
5. 每个协议单独表、单独测试、单独安全论证；
6. 不把不同协议混入同一 2048 输出集；
7. 表和输出标明 `protocol_id` / `protocol_version`；
8. 其他协议不沿用 BIP39 checksum 假设。

---

## 11. 开发阶段

### Phase 0：安全规格定稿

产出：

- `SECURITY.md`；
- `TABLE_SPEC.md`；
- `PROTOCOL.md`；
- `THREAT_MODEL.md`；
- 验收测试清单；
- BIP39 wordlist 来源和 hash；
- 中文字符集来源和 hash；
- Custom Output 规则；
- 公开表发布规则；
- 敏感数据处理规则。

确认：

- MVP 只做 BIP39 English；
- 默认严格随机双射；
- Custom Output 可选；
- 安全等价优先；
- 不宣称增加安全性；
- 不宣称自然中文语录等价高熵输出；
- 表公开不等于表可信；
- MVP 只验证助记词。

---

### Phase 1：Rust core

实现：

- `load_wordlist`；
- `load_charset`；
- `verify_wordlist_hash`；
- `verify_charset_hash`；
- `generate_table`；
- `verify_table`；
- `reserve_outputs`；
- `swap_mappings`；
- `encode`；
- `decode`；
- `roundtrip`；
- `validate_bip39_checksum`；
- `table_sha256`；
- `verify_table_signature`；
- `export_table`；
- `import_table`；
- `Secret` 类型 + 清零；
- 开发期 BIP39 seed test vector harness。

输出：

- `mapping-core` crate；
- JSON schema；
- 示例表（**仅测试用，不含真实秘密**）；
- 官方 BIP39 vectors；
- Custom Output test vectors。

---

### Phase 2：CLI

命令草案：

```bash
mapping gen-table --protocol bip39-en --output table.json
mapping verify-table table.json
mapping hash-table table.json
mapping sign-table table.json ...
mapping encode --table table.json --protocol bip39-en --length 12
mapping decode --table table.json --protocol bip39-en --length 12
mapping roundtrip --table table.json --length 12
mapping verify-vector ...
```

安全要求：

- 默认不打印真实助记词；
- 不把秘密放命令行参数；
- 支持从安全输入读取；
- 不记录 shell history；
- 输出明确标注“敏感”；
- 测试模式使用测试向量；
- 错误信息不包含秘密。

---

### Phase 3：Flutter 跨平台 UI

页面：

1. 离线状态；
2. 生成表；
3. 导入/导出表；
4. 验证表；
5. Custom Output；
6. Encode；
7. Decode；
8. Round-trip；
9. optional BIP39 passphrase；
10. 协议/版本选择；
11. 安全警告；
12. 表版本/hash/signature 展示。

安全交互：

- 不保存真实助记词；
- 不保存中文输出；
- 不保存 passphrase；
- 不复制到剪贴板，除非用户明确操作并提示风险；
- 不截图；
- 敏感页不进入最近任务预览；
- 离开页面清理输入；
- 无网络权限；
- 不保存真实测试资金助记词。

---

### Phase 4：发布打包

- Windows：`.exe` / `.msix`；
- macOS：`.app` / `.dmg`，签名 + notarization；
- Android：APK/AAB，签名；
- iOS：IPA，签名/provisioning；
- 代码签名；
- 可复现构建；
- SBOM；
- 离线包；
- 无遥测；
- 无自动更新，或自动更新默认关闭；
- 最小权限；
- 无网络权限。

---

### Phase 5：安全审计

- 独立审计；
- fuzz；
- property tests；
- 跨平台一致性；
- 供应链检查；
- 内存清理；
- 泄露测试；
- 表篡改测试；
- Custom Output 碰撞测试；
- 发布前安全回归。

---

## 12. 测试计划

### 表测试

- source 数量 = 2048；
- output 数量 = 2048；
- source wordlist hash 正确；
- output charset hash 正确；
- source 无重复；
- output 无重复；
- source 覆盖完整；
- output 覆盖完整；
- 无一对多；
- 无多对一；
- Unicode 规范化后无冲突；
- 无未知字符；
- 表 hash 正确；
- 表签名正确；
- 表版本正确；
- 表不含秘密。

### BIP39 测试

使用官方 BIP39 test vectors：

- 12 / 15 / 18 / 21 / 24 word；
- 空 passphrase；
- 非空 passphrase；
- checksum 正确/错误；
- 词序错误；
- 拼写错误；
- Unicode normalization；
- 开发期 seed 派生一致；
- 不在 MVP 运行时做地址验证。

### Round-trip 测试

```text
English -> Chinese -> English == original
Chinese -> English -> Chinese == original
```

覆盖：

- 重复原词；
- 重复输出字符出现在不同位置；
- 12 / 15 / 18 / 21 / 24；
- Custom Output；
- 公开表泄露；
- 表不含秘密。

### Custom Output 测试

使用第 8 节的非真实测试向量：

```text
oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight
```

->

```text
我是老师爱吃大米不要你管
```

测试：

- 原 BIP39 checksum 通过；
- 12 个输出字符；
- 无重复输出映射冲突；
- 旧 `apple -> 爱` 若存在则被移除；
- round-trip；
- 不用于真实资金。

### 负例测试

- 重复输出字符；
- 两个源词映射同一输出；
- 缺失表项；
- 多余表项；
- 错误 protocol；
- 错误 table_version；
- 错误 wordlist hash；
- 错误 output charset hash；
- Unicode 变体；
- 繁简变体；
- 全角/半角；
- 空格/标点；
- 顺序错误；
- checksum 错误；
- passphrase 错误（仅开发期 seed 测试）；
- 表被篡改；
- 表签名失败；
- hash 不匹配。

### 安全泄露测试

- 只有表时不能恢复；
- 表 + 错误输出不能恢复；
- 表不包含真实助记词；
- 表不包含中文输出；
- 表不包含 passphrase；
- 表不包含 seed/private key；
- 日志不包含秘密；
- 错误信息不包含秘密；
- 临时文件不包含秘密；
- 应用不联网。

### 跨平台一致性

同一表、同一输入，在 Windows / macOS / Android / iOS 输出完全一致，包括 Unicode、checksum、round-trip。

---

## 13. 安全验收清单

### 严格双射

```text
[ ] source_count == 2048
[ ] output_count == 2048
[ ] no duplicate source
[ ] no duplicate output
[ ] no unknown source
[ ] no unknown output
[ ] full coverage
[ ] inverse lookup exactly one
[ ] no many-to-one
[ ] no one-to-many
```

### 可恢复

```text
[ ] order preserved
[ ] Unicode exact
[ ] checksum valid
[ ] exactly one valid candidate
[ ] re-encode matches
[ ] protocol/version recorded
[ ] table version recorded
[ ] output charset version recorded
[ ] passphrase handling tested
[ ] no seed/address verification in MVP
```

### 表公开安全

```text
[ ] table contains no secret
[ ] table leakage does not reveal output
[ ] table hash verified
[ ] table signature verified
[ ] table version pinned
[ ] offline copy kept
[ ] no auto-upload
```

### 离线与隐私

```text
[ ] no network
[ ] no telemetry
[ ] no secret logs
[ ] no secret clipboard by default
[ ] no secret persistence
[ ] secure memory cleanup best effort
[ ] no real mnemonic in tests committed
```

### 明确不宣称

```text
[ ] not "no risk"
[ ] not "always not worse"
[ ] not "adds security"
[ ] custom memorable output not guaranteed high entropy
[ ] public table still needs integrity
[ ] no MVP address verification
```

---

## 14. 目录建议

```text
app/
  core/                 # Rust mapping-core
    src/
    tests/
    schema/
  cli/                  # Rust CLI
  ui/                   # Flutter UI
  protocols/
    bip39/
      english.txt
      vectors/
  charsets/
    common-chinese-2048.txt
    common-chinese-2048.sha256
  docs/
    SECURITY.md
    TABLE_SPEC.md
    PROTOCOL.md
    THREAT_MODEL.md
  release/
```

---

## 15. 最小落地版本

最快验证：**Rust CLI + tests**，不先做 UI。

```text
Phase 0
  + Phase 1 Rust core
  + Phase 2 CLI
  + official BIP39 vectors
  + round-trip tests
  + Custom Output test
  + table tamper tests
  + secret leakage tests
```

核心命令跑通后，再做 Flutter 跨平台 UI 和发布打包。

---

## 16. 后续待决策

以下问题不属于当前已确认方向，后续单独确认：

1. 2048 中文字符集具体来源和最终列表；
2. 表签名密钥管理；
3. 公开服务器具体平台（本计划只要求不自动上传、可公开导出、完整性校验）；
4. 后续协议适配优先级（SLIP39、Electrum、BIP39 其他 wordlist 等）；
5. 是否在后续版本加入可选地址验证；
6. 是否在后续版本加入低熵 Custom Output 风险评分；
7. 是否需要可复现构建细节和发布渠道。

---

## 17. 一句话总结

这个项目应实现一个**离线、严格双射、可验证、可公开表但不公开秘密**的 BIP39 English → 2048 常用中文字符映射器；MVP 用 Rust core + Flutter，支持可选 Custom Output 和 optional BIP39 passphrase，只验证助记词还原，不做地址验证；表可公开但必须签名、hash、版本化、离线备份；安全性只在严格条件下“不差于原英文助记词”，**不增加安全性**。
