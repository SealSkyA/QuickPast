# 发布产物说明（v0.3.4）

本目录存放**已构建完成的发布产物**，三端版本号统一为 `0.3.4`，随代码一起提交到仓库。
文件名规则：`QuickCopy_<版本>_<平台标识>.<扩展名>`。

**版本保留策略**：仓库与 Release 只保留最近 **3 个版本**的产物；发布新版本时删除更早的产物与 Release。

## 本次产物

| # | 文件 | 平台 | 大小 | SHA256 |
|---|---|---|---|---|
| 1 | `QuickCopy_0.3.4_x64-setup.exe` | Windows x64 安装包（NSIS） | 5,939,008 B | `be5793d378f5fec76098ced89f5132809bc271df346bad1b320b6e40d67df715` |
| 2 | `QuickCopy_0.3.4.apk` | Android 安装包（Flutter release） | 55,585,707 B | `2069b4d496148523f28af02cca487b4fe8b4942368985ee7a908732108371a26` |

- PC/手机产物本地构建；Linux arm64 deb 由 GitHub Actions（tag `v*`）自动构建并追加到 Release。
- PC 安装包内含最新 UI（`npx tauri build --features custom-protocol` 内嵌），可直接安装使用。
- 上一版本 `0.3.3`、`0.3.2` 的 exe/apk 仍保留在本目录（最近 3 个版本策略）。

## 安装说明

- **Windows**：运行 `QuickCopy_0.3.4_x64-setup.exe` → 选择安装目录 → 完成。
  默认写入开机自启（`--hidden` 静默启动，仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`。
  卸载保留 `data/` 目录（历史数据不删除）。
- **Android**：传输 `QuickCopy_0.3.4.apk` 到手机安装；首次需允许「安装未知来源应用」。

## 校验方法

```bat
certutil -hashfile QuickCopy_0.3.4_x64-setup.exe SHA256
certutil -hashfile QuickCopy_0.3.4.apk SHA256
```

## v0.3.4 变更摘要

- 企业微信/微信表情按文字（如 `[微笑]`）入库，不再误判为图片/文件；
  点击历史粘贴回聊天框时自动还原为表情（回放企业微信 `WeWork Message` /
  `WeChat_RichEdit_Format` / 文件路径等私有剪贴板格式）。
- 批量复制多张图片时按图片条目逐张入库，修复路径重复与误归「文件」。
- 文字条目内容溢出时，悬停显示全文浮层（新拟物风格）。
- 手机端本次仅同步版本号与更新日志，无功能变更。

## 约定（强制）

1. 三端版本号必须一致，禁止单端独立递增。
2. 先生成产物再提交/发布；产物与源码同版本号。
3. 新增产物时同步更新本文件（文件名、大小、SHA256、变更摘要）。
4. 提交产物使用 `chore(release): …` 前缀，正文写明产物大小与版本。
5. 只保留最近 3 个版本：新增产物时删除更早版本的文件、tag 与 Release。
