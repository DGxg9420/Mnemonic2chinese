# 开发步骤（Development Steps）

> 来源：基于 [`DEVELOPMENT_PLAN.md`](./DEVELOPMENT_PLAN.md)（离线双射中文助记词映射器开发计划）制定。
> 目标产物：一个**完全离线、严格双射、可验证、可公开表但不公开秘密**的 BIP39 English → 2048 常用中文字符映射器；**Rust security core + Flutter cross-platform UI**；支持 Windows / macOS / Android / iOS。
> 本文件只列开发步骤与验收要求，不包含任何真实助记词、真实秘密输出、seed、私钥或 BIP39 passphrase。

---

## 0. 全局约束（动手前必须先确认）

### 已确认方向（不得偏离）

1. **平台**：Windows、macOS、Android、iOS，全部离线可用。
2. **MVP 协议**：先支持标准 **BIP39 English**；后续通过 `ProtocolAdapter` 扩展其他协议/版本。
3. **源词表**：BIP39 官方 English wordlist，**2048 个词**。
4. **输出字符集**：自带固定 **2048 个常用中文字符** 列表；内置、版本化、hash 校验、离线使用；**不运行时下载**。
5. **映射模式**：默认**严格随机双射**；支持**双射 + 可指定中文语录**（Custom Output / Reserved Output）；**不支持多对一**。
6. **产品优先级**：**安全等价优先**。只在严格双射、原助记词安全生成、输出高熵、输出保密、表完整性、协议信息完整等条件成立时，声明“映射表泄露本身不会比直接保管原助记词更差”；**不宣称增加安全性**。
7. **技术栈**：**Rust security core + Flutter cross-platform UI**；安全核心只实现一次，不在每个平台重复实现。
8. **公开保存映射表**：只导出**不含秘密**的表；**不自动上传**；表带版本、sha256、签名；保留离线副本；**公开不等于可信**。
9. **BIP39 optional passphrase**：支持可选；**不保存**；不在 mnemonic checksum 中；忘记则无法恢复同一 seed。
10. **恢复验证深度**：MVP 只验证**原助记词还原、协议词、BIP39 checksum、round-trip、表完整性**；**不做 seed/地址验证**。BIP39 seed 派生兼容性可用官方测试向量做**开发期测试**，不作为 MVP 运行时验证。

### 核心目标数据流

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

MVP 中 **N** 支持 BIP39 标准长度：**12 / 15 / 18 / 21 / 24**。

### 非目标（MVP 不做）

- 多对一映射；一对多映射；
- 自动上传到公开服务器；联网；遥测；
- 自定义加密；自定义 BIP39；
- 保存真实助记词；保存 N 字中文输出；保存 BIP39 passphrase；
- 保存 seed / 私钥 / 钱包备份；
- MVP 运行时地址验证（含余额验证、链上验证）；
- SLIP39 / Electrum / BIP39 非 English 协议支持（后续阶段）；
- 多个协议共用同一张表；
- 在每个平台重复实现安全核心；自己实现加密；UI 层单独实现 BIP39；自动保存秘密。

### 安全性声明边界

**仅当同时满足以下条件时**，可以说“映射表泄露本身不会让安全性比直接保管原英文助记词更差”：

1. 严格双射：无碰撞、无漏词、无重复输出、一对一可逆；
2. 原助记词安全生成：CSPRNG、足够熵、原协议规范；
3. 中文输出保密：只在脑子里；不截图、不复制到云、不写日志、不输入 AI、不外发；
4. 中文输出熵不低于原助记词：不为了好记而牺牲熵；
5. 顺序保留；
6. Unicode 精确一致；
7. 协议、wordlist、表版本、输出字符集版本完整；
8. 可选 BIP39 passphrase 单独保密且可恢复；
9. 表完整性受保护：sha256、签名、版本 pin、离线副本；
10. 离线、可信软件环境。

**明确不宣称**：不宣称“没有任何安全风险”；不宣称“映射增加安全性”；不宣称“表泄露永远无影响”（表泄露 + 输出泄露 / 表篡改 / 输出低熵 / 协议信息缺失都会出问题）；不宣称 MVP 做地址验证；不把自然中文语录、已知名言、低熵短句当作高熵秘密。

**Custom Output 模式边界**：只保证“可唯一还原 + 表泄露本身不直接泄露输出”；**不自动保证**安全性不差于原英文助记词。若用户指定自然中文句、已知语录、可猜句，输出熵可能低于原 BIP39 助记词，此时只能说可恢复，不能说安全等价。要保持安全等价，Custom Output 也必须使用高熵、秘密、不可猜的 N 字输出，并保持严格双射。第 8 节示例 `oval ... tonight` → `我是老师爱吃大米不要你管` 是自然中文句，**可记但不一定高熵，不能据此宣称安全等价，不用于真实资金**。

### 映射表绝不能保存

```text
真实助记词
记住的 N 个中文输出
seed
私钥
BIP39 passphrase
钱包备份
随机数生成器状态
```

### 敏感数据总则

- 不保存真实助记词 / N 字中文输出 / passphrase / seed / 私钥 / 钱包备份；
- 不把秘密写日志；错误信息不包含秘密；临时文件不包含秘密；
- 不把秘密放命令行参数；不记录 shell history；支持从安全输入读取；
- 默认不打印真实助记词；输出明确标注“敏感”；
- UI：不保存真实测试资金助记词；不默认复制到剪贴板（除非用户明确操作并提示风险）；不截图；敏感页不进入最近任务预览；离开页面清理输入；
- 敏感数据清零 best effort（`Secret` 类型 + zeroize）；
- 测试中不提交真实助记词；只用官方测试向量与非真实测试向量。

---

## 1. 环境与仓库初始化

1. **确认工具链**：安装 Rust（stable）、`cargo`、Flutter SDK；确认四平台构建目标可用；固定版本并记录。
2. **建仓库结构**（按计划第 14 节，可后续微调命名）：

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

3. **先做最小落地版本路径**（计划第 15 节）：Phase 0 + Phase 1 Rust core + Phase 2 CLI + 官方 BIP39 vectors + round-trip tests + Custom Output test + table tamper tests + secret leakage tests；**核心命令跑通后再做 Flutter 跨平台 UI 和发布打包**。
4. **离线约束从第一天落实**：无网络权限；无遥测；依赖 vendor/锁定版本；运行时不下载任何资源。

---

## 2. Phase 0：安全规格定稿

### 产出文档

- [ ] `docs/SECURITY.md`：安全目标；可声明/不可声明清单；安全等价条件；Custom Output 熵风险；公开表发布规则；敏感数据处理规则；内存清理；离线要求；与 `THREAT_MODEL.md` 的关系。
- [ ] `docs/TABLE_SPEC.md`：映射表 JSON schema v1 完整定义；字段说明；`table_sha256` 计算与 canonicalization 规则；ed25519 签名规则；版本 pin；完整性校验失败拒绝使用；表不含秘密清单；`custom_reservations` 语义（`note: user-reserved; not secret`）。
- [ ] `docs/PROTOCOL.md`：BIP39 English 协议细节；wordlist 来源与 sha256；12/15/18/21/24；entropy/checksum 规则；`source_normalization: lowercase-exact-bip39`；passphrase 处理；seed 派生兼容性仅开发期测试；`ProtocolAdapter` 接口预留；协议扩展路线（后续：BIP39 其他 wordlist → BIP39 原生 Chinese（注意 seed 字符串不同）→ 评估 SLIP39/Electrum；每个协议单独表、单独测试、单独安全论证；表与输出标明 `protocol_id`/`protocol_version`；不沿用 BIP39 checksum 假设）。
- [ ] `docs/THREAT_MODEL.md`：资产；攻击者；表泄露/表篡改；输出泄露；低熵 Custom Output；设备与软件环境；剪贴板/截图/日志/临时文件；网络；Unicode 攻击；Unicode 变体/全角半角/繁简。
- [ ] **验收测试清单**：将第 13 节安全验收清单落成 `docs/ACCEPTANCE.md` 或测试用 checklist。
- [ ] **BIP39 wordlist 来源与 hash**：获取官方 English wordlist（2048 词）；记录来源 URL/版本；计算 sha256；固定到 `protocols/bip39/english.txt`；登记到 `PROTOCOL.md` / `TABLE_SPEC.md`；加载时强制校验。
- [ ] **中文字符集来源与 hash**：确定 `charsets/common-chinese-2048.txt` 来源与审核流程；记录来源；生成 `common-chinese-2048.sha256`；记录 `output_charset`、`output_charset_version`、`output_charset_sha256`。（最终列表来源属“后续待决策”第 1 项，但 Phase 1 前必须定稿一份可复现、可校验的列表。）
- [ ] **Custom Output 规则**：写入 `TABLE_SPEC.md`（约束 10 条 + swap 算法 + 碰撞示例 + 熵风险提示 + 不保存输出句 + round-trip + checksum 重校验 + 非真实测试向量）。
- [ ] **公开表发布规则**：不自动上传；可离线复制；hash + 签名；公开 key pin；版本；可复现生成；校验失败拒绝；公开不等于可信。（具体公开服务器平台属后续待决策，不作为 MVP 要求。）
- [ ] **敏感数据处理规则**：见上“敏感数据总则”，写入 `SECURITY.md`。

### Phase 0 确认项（逐条勾选）

- [ ] MVP 只做 BIP39 English；
- [ ] 默认严格随机双射；
- [ ] Custom Output 可选；
- [ ] 安全等价优先；
- [ ] 不宣称增加安全性；
- [ ] 不宣称自然中文语录等价高熵输出；
- [ ] 表公开不等于表可信；
- [ ] MVP 只验证助记词。

---

## 3. Phase 1：Rust `mapping-core`

### 3.1 Crate 脚手架

1. 新建 `mapping-core` crate（`app/core`）；设置 workspace；锁定依赖版本；CI lint（`clippy` / `fmt`）。
2. 安全基线：禁止 `unsafe`（或严格审查）；不自己实现加密；CSPRNG 用系统随机源；`zeroize`；`sha2`；`serde`；`unicode-normalization`；ed25519 验签库。
3. 明确不做：不在每个平台重复实现安全核心；不自动保存秘密。

### 3.2 固定 2048 中文输出字符集

按计划第 5 节执行：

1. 准备候选 2048 字符列表；
2. 人工审核；
3. 运行自动校验；
4. 固定为 `charsets/common-chinese-2048.txt`；
5. 生成 `common-chinese-2048.sha256`；
6. 在表中记录 `output_charset`、`output_charset_version`、`output_charset_sha256`。

字符集要求（逐条测试）：

- [ ] 固定 list 文件；固定 list 版本；固定 list sha256；记录来源；
- [ ] 正好 2048 个；无重复；单个 Unicode 字符；
- [ ] Unicode 规范化后不冲突（NFC；`output_normalization: NFC`）；
- [ ] 无组合字符；无全角/半角混淆；
- [ ] 简体/繁体/异体字策略明确；
- [ ] 不依赖系统字体排序；应用内置；不运行时下载；不运行时从系统字体/网络/外部服务获取。

说明：中文输出字符是**别名**，不需要是中文词，不需要组成有意义中文句；自然中文句可作 Custom Output，但必须提示熵风险。

### 3.3 词表 / 字符集加载与 hash 校验

- [ ] `load_wordlist`：加载官方 BIP39 English 2048 词表；保持官方顺序。
- [ ] `verify_wordlist_hash`：与 pinned sha256 比对；校验 count==2048、无重复、lowercase-exact；**失败 closed 拒绝使用**。
- [ ] `load_charset`：加载固定中文 2048 字符集。
- [ ] `verify_charset_hash`：与 pinned sha256 比对；校验 count==2048、无重复、NFC 无冲突、无组合字符、无未知字符；**失败 closed 拒绝使用**。

### 3.4 Unicode 精确匹配 / 规范化策略

- 源词：`source_normalization: lowercase-exact-bip39`；只接受官方 BIP39 小写词形，不做宽松纠正。
- 输出：`output_normalization: NFC`；匹配前规范化后精确比对；最终输出为 NFC。
- 拒绝：空格、标点、多字词、组合字符、未知字符、Unicode 变体、繁简变体、全角/半角变体。
- 负例测试见第 6 节“负例测试”。

### 3.5 CSPRNG 与随机双射生成 `generate_table`

严格按计划第 7 节“随机双射模式”实现：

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

- [ ] CSPRNG：使用系统安全随机源；不使用弱 PRNG；不保存随机数生成器状态；不写入表。
- [ ] 生成版本化 `schema_version` / `table_version` / `table_id`；计算 `table_sha256`；默认不含任何秘密。
- [ ] 可复现生成能力：表结构确定、hash 可复算（随机表本身不要求可复现同一随机结果，但**生成流程**可审计、校验可复现）。
- [ ] 输出示例表：仅测试用，不含真实秘密。

### 3.6 Custom Output / Reserved Output `reserve_outputs` + `swap_mappings`

输入：

```text
source_words = original ordered BIP39 English words
desired_output_chars = desired ordered Chinese output
```

约束（逐条实现并测试）：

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

交换算法（`swap_mappings`）：

```text
1. start from random bijection
2. for each reserved source/output pair:
   - if target output is already used by another source, swap that other source to current source's old output
   - remove any old mapping for reserved source
   - assign reserved source -> target output
3. re-verify full bijection
4. round-trip test
```

碰撞示例（必须有测试）：若随机表已有 `apple -> 爱`、`stumble -> 爱`（注：此状态本身非法，仅用于演示冲突处理），而用户要求 `stumble -> 爱`，必须移除 `apple -> 爱` 旧映射，把 `apple` 放到其他未占用输出字符；**不能保留碰撞**。计划第 8 节测试要求：旧 `apple -> 爱` 若存在则被移除。

`custom_reservations` 记录：`source` / `output` / `position` / `note`（如 `user-reserved; not secret`）。约束 10“不保存该输出句；只保存映射表”指：不单独保存用户输入的 N 字输出秘密副本、不保存原始输入句，只按 schema 保存映射表本身；应用层不另存用户的 N 字输出（计划非目标“不保存 N 字中文输出”）；表本身不含真实助记词 / seed / 私钥 / passphrase 等秘密，但**公开 ≠ 可信，表完整性必须受保护**。

> 安全提示写入 UI/CLI：Custom Output 自然语言/已知语录输出熵可能低于原助记词；只能说可恢复，不能说安全等价；要安全等价需高熵、秘密、不可猜 N 字输出。

**保留一个非真实测试向量，不要用于真实资金**（计划第 8 节）：

```text
原英文助记词（12-word，BIP39 checksum 通过）:
oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight

期望输出 12 个中文字符:
我是老师爱吃大米不要你管

对应关系:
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

测试要求：原英文助记词为有效 BIP39 English 12-word；BIP39 checksum 通过；12 个输出字符；无重复输出映射冲突；完整双射；round-trip；不用于真实资金。

### 3.7 表验证 `verify_table`

`verify_table` 必须全部通过才可使用，任一失败**拒绝使用**：

- schema_version 正确；protocol 正确（如 `BIP39` / `protocol_version: standard-english`）；`protocol_id`/`protocol_version` 记录；
- `source_wordlist: BIP39-English`；`source_wordlist_sha256` 正确；`source_count == 2048`；source 无重复；source 覆盖完整；无未知 source；
- `output_charset` / `output_charset_version` / `output_charset_sha256` 正确；`output_count == 2048`；output 无重复；output 覆盖完整；无未知 output；output 经 NFC 无冲突；
- `mnemonic_lengths == [12, 15, 18, 21, 24]`；
- 无一对多；无多对一；inverse lookup 恰好一个；
- 表不含秘密字段；
- `table_version` / `table_id` 正确；`table_sha256` 重算匹配；
- 签名正确（若启用/要求）：ed25519；官方公钥 pin；
- 离线副本可用；不自动上传。

### 3.8 表 hash `table_sha256`

- canonical serialization 规则写入 `TABLE_SPEC.md`；对确定字段集计算 sha256；`table_sha256` 字段自身不参与计算；校验失败拒绝。

### 3.9 表签名 `verify_table_signature` / `sign-table`

- ed25519；签名覆盖 canonical 表内容（不含 `signature` 字段本身）；`public_key`；官方公钥 pin；校验失败拒绝；密钥管理列入“后续待决策”但接口先就绪。`sign_table` 可在 Phase 1 提供，CLI 暴露见 Phase 2 `mapping sign-table`。

### 3.10 `encode`

1. 校验表（3.7）；
2. 输入原 N 个 BIP39 English 词，保持原顺序；N ∈ {12,15,18,21,24}；
3. 校验每个词在官方 wordlist；协议词/词序/词表正确；
4. **校验 BIP39 checksum**；
5. 正向查表，输出 N 个有序中文字符；Unicode 精确；支持重复原词；重复输出字符可出现在不同位置；
6. 可选 BIP39 passphrase：MVP 不以 passphrase 作为助记词还原条件；不影响映射；不在 mnemonic checksum 中；不保存；不写日志；不放入表。

### 3.11 `decode` / Recovery

输入：

```text
N 个有序中文字符
protocol / version / wordlist
mnemonic length
table_version + hash/signature
optional BIP39 passphrase   # 仅用于后续 seed 恢复，不用于助记词还原
```

MVP 步骤（逐步实现并测试）：

1. 校验表；
2. 精确匹配 Unicode；
3. 中文输入长度 = N；
4. 拒绝空格、标点、多字、未知字符；
5. 逆向查表；
6. 每个输出必须**恰好一个**源词；
7. 恢复原协议词和词序；
8. 校验原词在 BIP39 English wordlist；
9. 校验 BIP39 checksum；
10. 要求**恰好一个**有效原助记词（严格双射下通常不需要枚举候选，但测试中仍要验证“恰好一个候选”）；
11. 重新映射，确认得到同一 N 个中文字符；
12. 输出原助记词；
13. 不自动保存；
14. 清理内存。

MVP 验证深度：中文 → 原助记词；原助记词 → 中文；BIP39 checksum；协议词/词序/词表；表完整性。**MVP 不做**：seed 派生验证；地址验证；余额验证；链上验证。

### 3.12 `roundtrip`

```text
English -> Chinese -> English == original
Chinese -> English -> Chinese == original
```

覆盖：重复原词；重复输出字符出现在不同位置；12/15/18/21/24；Custom Output；公开表泄露；表不含秘密。

### 3.13 `validate_bip39_checksum`

- 完整 BIP39 checksum 实现；12/15/18/21/24；entropy 128/160/192/224/256 bits；checksum = ENT/32 bits；不自定义 BIP39；
- 官方 BIP39 test vectors；负例：checksum 错误、词序错误、拼写错误、Unicode normalization、未知词。

### 3.14 BIP39 optional passphrase 与开发期 seed test vector harness

- optional；不在 mnemonic checksum 里；不保存；不写日志；不放入映射表；恢复 seed 时仍需要；忘记则无法恢复同一 seed；
- MVP 不以 passphrase 作为助记词还原条件；
- **开发期 harness**：用官方 BIP39 test vectors 测试 seed 派生兼容性（BIP39 seed 派生：PBKDF2-HMAC-SHA512，salt `mnemonic` + passphrase，2048 rounds，64-byte seed；按 BIP39 规范做 mnemonic/passphrase normalization）；空 passphrase 与非空 passphrase；checksum 正确/错误；词序错误；拼写错误；Unicode normalization；passphrase 错误（仅开发期 seed 测试）；
- **不作为 MVP 运行时验证**；不做地址验证；不声称运行时 seed/地址验证。

### 3.15 `Secret` 类型 + 清零

- `Secret` 包装真实助记词 / N 字中文输出 / passphrase / seed 等敏感数据；zeroize on drop；避免 `Debug`/`Display` 泄露；不序列化；不进日志；不进错误信息；不进临时文件；不落盘；secure memory cleanup best effort。

### 3.16 `export_table` / `import_table`

- JSON 导出/导入；schema 版本化；**不含秘密**；导入前完整 `verify_table`；原子写入；保留离线副本；不自动上传；校验失败拒绝。

### 3.17 JSON schema

- `app/core/schema` 下产出 schema 文件；`schema_version: 1`；匹配计划第 6 节草案字段；`entries: [{source, output}]`；`custom_reservations`；`table_sha256`；`signature{algorithm: ed25519, public_key, signature}`；**绝不**包含真实助记词/输出句/seed/私钥/passphrase/钱包备份/RNG 状态。

### 3.18 测试基线

- 单元 + 集成测试；表测试（第 6 节）；BIP39 测试；round-trip；Custom Output；负例；安全泄露；官方 BIP39 vectors 固定在 `protocols/bip39/vectors/`；Custom Output 测试向量；示例表仅测试用；property tests 可先起步（Phase 5 加强）。

### Phase 1 输出

- `mapping-core` crate；
- JSON schema；
- 示例表（**仅测试用，不含真实秘密**）；
- 官方 BIP39 vectors；
- Custom Output test vectors。

---

## 4. Phase 2：CLI（`mapping`）

### 命令草案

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

- `gen-table`：生成随机双射表；支持 Custom Output/reserved 输入（secrets 走安全输入，不走 argv）；
- `verify-table` / `hash-table` / `sign-table`：验证 / 计算 hash / 签名；
- `encode`：原助记词为秘密输入，**不放命令行参数**；从安全输入读取；输出标注敏感；
- `decode`：N 字中文输出为秘密输入，**不放命令行参数**；从安全输入读取；输出原助记词标注敏感；
- `roundtrip`：测试模式使用测试向量；
- `verify-vector`：开发期 BIP39 官方向量 / Custom Output 向量验证。

### CLI 安全要求

- [ ] 默认不打印真实助记词；
- [ ] 不把秘密放命令行参数；
- [ ] 支持从安全输入读取（stdin / 安全 prompt 等）；
- [ ] 不记录 shell history；
- [ ] 输出明确标注“敏感”；
- [ ] 测试模式使用测试向量；
- [ ] 错误信息不包含秘密；
- [ ] 不写秘密日志；不留秘密临时文件；
- [ ] 不自动保存；不自动上传。

---

## 5. Phase 3：Flutter 跨平台 UI

### 架构

- UI 调 Rust `mapping-core`（FFI/桥接）；安全逻辑只在 Rust core；UI 层不单独实现 BIP39；不在每个平台重复实现安全核心；不自己实现加密；
- 四平台：Windows / macOS / Android / iOS；离线；**无网络权限**。

### 页面（逐页实现）

1. **离线状态**页/指示；
2. **生成表**；
3. **导入/导出表**；
4. **验证表**；
5. **Custom Output**（含熵风险提示；不保存输出句）；
6. **Encode**；
7. **Decode**；
8. **Round-trip**；
9. **optional BIP39 passphrase**（不保存；不写日志；不入表；离开清理）；
10. **协议/版本选择**（BIP39 English；版本；wordlist hash 展示）；
11. **安全警告**（安全声明边界；不宣称增加安全性；Custom Output 低熵风险；公开表需完整性；离线可信环境；输出保密要求等）；
12. **表版本/hash/signature 展示**（`table_version` / `table_id` / `table_sha256` / signature / `output_charset_version` / `output_charset_sha256` / `source_wordlist_sha256` / `protocol` / `protocol_version`）。

### 安全交互

- [ ] 不保存真实助记词；
- [ ] 不保存中文输出；
- [ ] 不保存 passphrase；
- [ ] 不保存 seed / 私钥 / 钱包备份；
- [ ] 不复制到剪贴板，除非用户明确操作并提示风险；
- [ ] 不截图；
- [ ] 敏感页不进入最近任务预览；
- [ ] 离开页面清理输入；
- [ ] 无网络权限；
- [ ] 不保存真实测试资金助记词；
- [ ] 敏感输入不持久化；
- [ ] 错误信息不含秘密；不写秘密日志。

---

## 6. Phase 4：发布打包

- **Windows**：`.exe` / `.msix`；
- **macOS**：`.app` / `.dmg`，签名 + notarization；
- **Android**：APK/AAB，签名；
- **iOS**：IPA，签名/provisioning；
- 代码签名；**可复现构建**；**SBOM**；离线包；**无遥测**；**无自动更新，或自动更新默认关闭**；最小权限；**无网络权限**。

---

## 7. Phase 5：安全审计

- [ ] 独立审计；
- [ ] fuzz；
- [ ] property tests；
- [ ] 跨平台一致性；
- [ ] 供应链检查；
- [ ] 内存清理；
- [ ] 泄露测试；
- [ ] 表篡改测试；
- [ ] Custom Output 碰撞测试；
- [ ] 发布前安全回归。

---

## 8. 测试计划（随对应 Phase 落地，不后置）

### 8.1 表测试

- source 数量 = 2048；output 数量 = 2048；
- source wordlist hash 正确；output charset hash 正确；
- source 无重复；output 无重复；source 覆盖完整；output 覆盖完整；
- 无一对多；无多对一；Unicode 规范化后无冲突；无未知字符；
- 表 hash 正确；表签名正确；表版本正确；表不含秘密。

### 8.2 BIP39 测试（官方 test vectors）

- 12 / 15 / 18 / 21 / 24 word；空 passphrase；非空 passphrase；
- checksum 正确/错误；词序错误；拼写错误；Unicode normalization；
- 开发期 seed 派生一致；不在 MVP 运行时做地址验证。

### 8.3 Round-trip 测试

```text
English -> Chinese -> English == original
Chinese -> English -> Chinese == original
```

覆盖：重复原词；重复输出字符出现在不同位置；12/15/18/21/24；Custom Output；公开表泄露；表不含秘密。

### 8.4 Custom Output 测试

使用计划第 8 节非真实测试向量：

```text
oval mechanic exhaust comfort stumble grit cream cause liquid medal avocado tonight
-> 我是老师爱吃大米不要你管
```

- 原 BIP39 checksum 通过；12 个输出字符；无重复输出映射冲突；完整双射；
- 旧 `apple -> 爱` 若存在则被移除；round-trip；**不用于真实资金**。

### 8.5 负例测试

- 重复输出字符；两个源词映射同一输出；缺失表项；多余表项；
- 错误 protocol；错误 table_version；错误 wordlist hash；错误 output charset hash；
- Unicode 变体；繁简变体；全角/半角；空格/标点；顺序错误；checksum 错误；
- passphrase 错误（仅开发期 seed 测试）；表被篡改；表签名失败；hash 不匹配。

### 8.6 安全泄露测试

- 只有表时不能恢复；表 + 错误输出不能恢复；
- 表不包含真实助记词；表不包含中文输出；表不包含 passphrase；表不包含 seed/private key；
- 日志不包含秘密；错误信息不包含秘密；临时文件不包含秘密；应用不联网。

### 8.7 跨平台一致性

同一表、同一输入，在 Windows / macOS / Android / iOS 输出完全一致，包括 Unicode、checksum、round-trip。

---

## 9. 安全验收清单（发布前逐条勾选）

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

## 10. 协议扩展路线（Phase 1 之后，按顺序评估）

当前安全结论只对 MVP 的 **BIP39 English** 成立；原始“各种版本协议”需求拆成 `ProtocolAdapter` 后续阶段。

`ProtocolAdapter` 接口字段：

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

阶段顺序：

1. MVP：BIP39 English；
2. 再支持 BIP39 其他 wordlist；
3. 再支持 BIP39 Chinese 原生，但注意 **seed 字符串不同**；
4. 最后评估 SLIP39、Electrum 等；
5. 每个协议单独表、单独测试、单独安全论证；
6. 不把不同协议混入同一 2048 输出集；
7. 表和输出标明 `protocol_id` / `protocol_version`；
8. 其他协议不沿用 BIP39 checksum 假设。

---

## 11. 最小落地版本（MVP 最快验证路径）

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

核心命令跑通后，再做 Flutter 跨平台 UI 和发布打包（Phase 3/4/5）。

---

## 12. 建议执行顺序与里程碑

1. **M0 规格冻结**：完成 Phase 0 全部文档与验收清单；固定 BIP39 wordlist + sha256；定稿 2048 中文字符集 + sha256 + 来源 + 版本。
2. **M1 核心双射**：`mapping-core` 脚手架 + 词表/字符集加载 + hash 校验 + Unicode 策略 + `generate_table` + `verify_table` + `table_sha256`。
3. **M2 编解码**：`encode` + `decode` + `roundtrip` + BIP39 checksum + 精确 Unicode + “恰好一个候选” + 表完整性。
4. **M3 Custom Output**：`reserve_outputs` + `swap_mappings` + 碰撞处理 + section-8 测试向量 + Custom Output 测试 + 熵风险提示。
5. **M4 完整性与保密**：ed25519 签名 + 公钥 pin + `export/import` + `Secret`/zeroize + 泄露测试 + 表篡改测试。
6. **M5 开发期 seed harness**：官方 BIP39 vectors + passphrase 空/非空 + seed 派生兼容性（仅开发期）。
7. **M6 CLI**：`mapping` 全部命令 + 安全输入 + 不打印秘密 + 测试模式。
8. **M7 最小落地验证**：完成第 11 节清单，核心命令跑通。
9. **M8 Flutter UI**：四平台离线 + 12 页面 + 安全交互 + FFI 接 core。
10. **M9 发布**：四平台打包 + 签名 + 可复现构建 + SBOM + 离线包 + 无网络/无遥测/最小权限。
11. **M10 安全审计**：Phase 5 全项 + 发布前安全回归 + 安全验收清单全勾选。

每个里程碑以“对应测试通过 + 安全验收子项勾选”为完成标准；任何完整性校验失败一律 **fail closed**。

---

## 13. 后续待决策（不属于当前已确认方向，单独确认）

以下问题进入开发时再确认，不阻塞 Phase 0/1 规格冻结（第 1 项除外，Phase 1 前需定稿可用列表）：

1. 2048 中文字符集具体来源和最终列表；
2. 表签名密钥管理；
3. 公开服务器具体平台（本计划只要求不自动上传、可公开导出、完整性校验）；
4. 后续协议适配优先级（SLIP39、Electrum、BIP39 其他 wordlist 等）；
5. 是否在后续版本加入可选地址验证；
6. 是否在后续版本加入低熵 Custom Output 风险评分；
7. 是否需要可复现构建细节和发布渠道。

---

## 14. 一句话总结

这个项目应实现一个**离线、严格双射、可验证、可公开表但不公开秘密**的 BIP39 English → 2048 常用中文字符映射器；MVP 用 Rust core + Flutter，支持可选 Custom Output 和 optional BIP39 passphrase，只验证助记词还原，不做地址验证；表可公开但必须签名、hash、版本化、离线备份；安全性只在严格条件下“不差于原英文助记词”，**不增加安全性**。
