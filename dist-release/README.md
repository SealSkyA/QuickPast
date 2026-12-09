# 发布产物说明（v0.3.0）

本目录存放**已构建完成的发布产物**，三端版本号统一为 `0.3.0`，随代码一起提交到仓库。
文件名规则：`QuickCopy_<版本>_<平台标识>.<扩展名>`。

## 本次产物

| # | 文件 | 平台 | 大小 | SHA256 |
|---|---|---|---|---|
| 1 | `QuickCopy_0.3.0_x64-setup.exe` | Windows x64 安装包（NSIS） | 5,907,616 B | `29c6bbba81e13b866dab46d5789d0b3fb011f96fe1d2e9b66acda6a2377c7946` |
| 2 | `QuickCopy_0.3.0.apk` | Android 安装包（Flutter release） | 55,585,707 B | `040eabe065b8f2e1db4a9224d3eff8021f7a15fa59c41f68bc99774364c5d8ac` |
| 3 | `QuickCopy_0.3.0_arm64.deb` | Linux arm64（麒麟/UOS） | CI 构建，未入库 | 见 CI 产物 |

- 产物提交：`836ec17 chore(release): 纳入 Android 安装包 QuickCopy_0.3.0.apk`
- 功能提交：`65e342b feat(settings): 快捷粘贴页新增「过滤规则」（敏感内容不记录）`
- PC 安装包内含最新 UI（`npx tauri build --features custom-protocol` 内嵌），可直接安装使用。

## 安装说明

- **Windows**：运行 `QuickCopy_0.3.0_x64-setup.exe` → 选择安装目录 → 完成。
  默认写入开机自启（`--hidden` 静默启动，仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`。
  卸载保留 `data/` 目录（历史数据不删除）。
- **Android**：传输 `QuickCopy_0.3.0.apk` 到手机安装；首次需允许「安装未知来源应用」。
- **Linux arm64**：`sudo dpkg -i QuickCopy_0.3.0_arm64.deb`；数据存放于 `~/.local/share/quickcopy`（deb 安装目录只读）。

## 校验方法

```bat
certutil -hashfile QuickCopy_0.3.0_x64-setup.exe SHA256
certutil -hashfile QuickCopy_0.3.0.apk SHA256
```

Linux/macOS：

```bash
sha256sum QuickCopy_0.3.0_arm64.deb
```

## v0.3.0 变更摘要

- 新增「过滤规则」：设置 → 快捷粘贴 → 过滤规则，逗号分隔关键词（如 `密码,账号,银行卡`）；
  复制/剪切的文本按正文、文件/图片按文件名做不区分大小写的模糊匹配，命中即**不记录**。
- 图片预览放大改为窗口即画布（隐藏滚动条、去掉内框阴影与内边距，可拖拽平移）。
- 图片预览与关于弹窗置前，不再被主窗口遮挡。
- 开机自启三态与系统注册表实际状态校准；自启检测改注册表 FFI 直读（原 reg.exe 阻塞约 9 秒）。
- 修复 `Command::output()` 在 WebView2 IPC 下挂起的问题（改 `.spawn()`）。

## 约定（强制）

1. 三端版本号必须一致，禁止单端独立递增。
2. 先生成产物再提交/发布；产物与源码同版本号。
3. 新增产物时同步更新本文件（文件名、大小、SHA256、变更摘要）。
4. 提交产物使用 `chore(release): …` 前缀，正文写明产物大小与版本。
