# 发布产物说明（v0.3.1）

本目录存放**已构建完成的发布产物**，三端版本号统一为 `0.3.1`，随代码一起提交到仓库。
文件名规则：`QuickCopy_<版本>_<平台标识>.<扩展名>`。

**版本保留策略**：仓库与 Release 只保留最近 **3 个版本**的产物；发布新版本时删除更早的产物与 Release。

## 本次产物

| # | 文件 | 平台 | 大小 | SHA256 |
|---|---|---|---|---|
| 1 | `QuickCopy_0.3.1_x64-setup.exe` | Windows x64 安装包（NSIS） | 5,906,574 B | `682cb1a3e8435ad4b71c8f34cfff947d46e7cf683909a90fc53c14ef3b6062d8` |
| 2 | `QuickCopy_0.3.1.apk` | Android 安装包（Flutter release） | 55,585,707 B | `8a20e7c4019ef71aeba8722cafbba3c52e269a10aa54947af7f13a49aab92e1d` |
| 3 | `QuickCopy_0.3.1_arm64.deb` | Linux arm64（麒麟/UOS） | CI 构建，未入库 | 见 CI 产物 |

- PC 安装包内含最新 UI（`npx tauri build --features custom-protocol` 内嵌），可直接安装使用。
- 上一版本 `0.3.0` 的 exe/apk 仍保留在本目录（最近 3 个版本策略）。

## 安装说明

- **Windows**：运行 `QuickCopy_0.3.1_x64-setup.exe` → 选择安装目录 → 完成。
  默认写入开机自启（`--hidden` 静默启动，仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`。
  卸载保留 `data/` 目录（历史数据不删除）。
- **Android**：传输 `QuickCopy_0.3.1.apk` 到手机安装；首次需允许「安装未知来源应用」。
- **Linux arm64**：`sudo dpkg -i QuickCopy_0.3.1_arm64.deb`；数据存放于 `~/.local/share/quickcopy`（deb 安装目录只读）。

## 校验方法

```bat
certutil -hashfile QuickCopy_0.3.1_x64-setup.exe SHA256
certutil -hashfile QuickCopy_0.3.1.apk SHA256
```

Linux/macOS：

```bash
sha256sum QuickCopy_0.3.1_arm64.deb
```

## v0.3.1 变更摘要

- **启动自动检测更新**：每次启动延迟 1.5 秒检测一次；发现新版本自动呼出主窗口并弹出
  新拟物更新弹窗，可直接下载安装（静默自启 `--hidden` 同样提示）。
- 检测源按序：**新 Gitea 仓库优先**（`www.021897.xyz:6600`，自签证书 `-k`），
  连接失败自动回退旧 GitHub Releases；全部失败时静默忽略（手动检查才提示）。
- Gitea 资产下载同样按自签证书处理；GitHub 镜像加速仅用于 GitHub 地址。
- 关于页手动检查沿用同一命令，发布页地址随检测源返回。
- 三端版本号统一为 `0.3.1`，本次同时提供 Windows 安装包与 Android APK。

## 约定（强制）

1. 三端版本号必须一致，禁止单端独立递增。
2. 先生成产物再提交/发布；产物与源码同版本号。
3. 新增产物时同步更新本文件（文件名、大小、SHA256、变更摘要）。
4. 提交产物使用 `chore(release): …` 前缀，正文写明产物大小与版本。
5. 只保留最近 3 个版本：新增产物时删除更早版本的文件、tag 与 Release。
