# 发布产物说明（v0.3.3）

本目录存放**已构建完成的发布产物**，三端版本号统一为 `0.3.3`，随代码一起提交到仓库。
文件名规则：`QuickCopy_<版本>_<平台标识>.<扩展名>`。

**版本保留策略**：仓库与 Release 只保留最近 **3 个版本**的产物；发布新版本时删除更早的产物与 Release。

## 本次产物

| # | 文件 | 平台 | 大小 | SHA256 |
|---|---|---|---|---|
| 1 | `QuickCopy_0.3.3_x64-setup.exe` | Windows x64 安装包（NSIS） | 5,934,094 B | `44288b076ae5660a79fd2f049ebc450549d31543f7ec4254adbcf7d30e1f4c38` |
| 2 | `QuickCopy_0.3.3.apk` | Android 安装包（Flutter release） | 55,585,707 B | `0eccc65592a842a1fe745919939ae4168124b1e3898d11e16b6466717e499bd0` |

- 本版按用户要求**只发布 exe 与 apk**，未构建 Linux deb。
- PC 安装包内含最新 UI（`npx tauri build --features custom-protocol` 内嵌），可直接安装使用。
- 上一版本 `0.3.2`、`0.3.1` 的 exe/apk 仍保留在本目录（最近 3 个版本策略）。

## 安装说明

- **Windows**：运行 `QuickCopy_0.3.3_x64-setup.exe` → 选择安装目录 → 完成。
  默认写入开机自启（`--hidden` 静默启动，仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`。
  卸载保留 `data/` 目录（历史数据不删除）。
- **Android**：传输 `QuickCopy_0.3.3.apk` 到手机安装；首次需允许「安装未知来源应用」。

## 校验方法

```bat
certutil -hashfile QuickCopy_0.3.3_x64-setup.exe SHA256
certutil -hashfile QuickCopy_0.3.3.apk SHA256
```

## v0.3.3 变更摘要

- 启动时自动检测到新版本，改为**直接弹出「关于与升级」窗口**（窗口内自带「在线更新」按钮，
  可检查、下载并安装）；不再使用主界面内嵌的「发现新版本」小弹窗，也不会自动呼出主界面。
- 手机端本次仅同步版本号与更新日志，无功能变更。
- 本版仅发布 Windows exe 与 Android apk，未构建 Linux deb。

## 约定（强制）

1. 三端版本号必须一致，禁止单端独立递增。
2. 先生成产物再提交/发布；产物与源码同版本号。
3. 新增产物时同步更新本文件（文件名、大小、SHA256、变更摘要）。
4. 提交产物使用 `chore(release): …` 前缀，正文写明产物大小与版本。
5. 只保留最近 3 个版本：新增产物时删除更早版本的文件、tag 与 Release。
