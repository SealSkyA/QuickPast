# 发布产物说明（v0.3.2）

本目录存放**已构建完成的发布产物**，三端版本号统一为 `0.3.2`，随代码一起提交到仓库。
文件名规则：`QuickCopy_<版本>_<平台标识>.<扩展名>`。

**版本保留策略**：仓库与 Release 只保留最近 **3 个版本**的产物；发布新版本时删除更早的产物与 Release。

## 本次产物

| # | 文件 | 平台 | 大小 | SHA256 |
|---|---|---|---|---|
| 1 | `QuickCopy_0.3.2_x64-setup.exe` | Windows x64 安装包（NSIS） | 5,935,059 B | `fe55a4b2efaac91dc77ee10ebded6e7b8216bb4832cd5fb5c2b2b95a137bbabb` |
| 2 | `QuickCopy_0.3.2.apk` | Android 安装包（Flutter release） | 55,585,707 B | `b335d17519d4ab06831c6690fb7b459837880ac03457cba9247afee9a9067505` |
| 3 | `QuickCopy_0.3.2_arm64.deb` | Linux arm64（麒麟/UOS） | 3,686,190 B | `08cf9e63b4e2d1a6527f1677316986f6b55f9e157bd6839518e91c025465597c`（CI 构建） |

- PC 安装包内含最新 UI（`npx tauri build --features custom-protocol` 内嵌），可直接安装使用。
- 上一版本 `0.3.1`、`0.3.0` 的 exe/apk 仍保留在本目录（最近 3 个版本策略）。

## 安装说明

- **Windows**：运行 `QuickCopy_0.3.2_x64-setup.exe` → 选择安装目录 → 完成。
  默认写入开机自启（`--hidden` 静默启动，仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`。
  卸载保留 `data/` 目录（历史数据不删除）。
- **Android**：传输 `QuickCopy_0.3.2.apk` 到手机安装；首次需允许「安装未知来源应用」。
- **Linux arm64**：`sudo dpkg -i QuickCopy_0.3.2_arm64.deb`；数据存放于 `~/.local/share/quickcopy`（deb 安装目录只读）。

## 校验方法

```bat
certutil -hashfile QuickCopy_0.3.2_x64-setup.exe SHA256
certutil -hashfile QuickCopy_0.3.2.apk SHA256
```

Linux/macOS：

```bash
sha256sum QuickCopy_0.3.2_arm64.deb
```

## v0.3.2 变更摘要

- **高斯模糊开关**（设置 → 快捷粘贴，默认开启）：呼出主界面时模糊，鼠标移入恢复清晰，
  移出后重新模糊；设置页与「关于与升级」页保持清晰；呼出后 100ms 内忽略杂散鼠标事件。
- 「呼出快捷键」移至快捷粘贴设置页最顶部。
- 「关于与升级」升级记录只显示当前版本，并去掉上下滚动条。
- 三端版本号统一为 `0.3.2`；手机端本次仅同步版本号，无功能变更。

## 约定（强制）

1. 三端版本号必须一致，禁止单端独立递增。
2. 先生成产物再提交/发布；产物与源码同版本号。
3. 新增产物时同步更新本文件（文件名、大小、SHA256、变更摘要）。
4. 提交产物使用 `chore(release): …` 前缀，正文写明产物大小与版本。
5. 只保留最近 3 个版本：新增产物时删除更早版本的文件、tag 与 Release。
