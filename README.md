# QuickCopy（快捷粘贴）

局域网剪贴板同步 + 文件传输工具，三端统一发布：**Windows x64 / Android / Linux arm64**。

- 剪贴板历史：文字、图片、文件（复制与**剪切**都记录）
- 一键粘贴、收藏、便签、敏感内容过滤（密码/账号/银行卡等关键词不记录）
- 局域网设备发现（LocalSend v2 协议兼容）与文件互传
- 界面为新拟物 Neumorphism 风格

## 最新版本：0.3.0

产物位于 `dist-release/`，三端同一版本号：

| 端 | 产物 | 大小 | SHA256 |
|---|---|---|---|
| Windows x64 | `QuickCopy_0.3.0_x64-setup.exe` | 5,907,616 B | `29c6bbba81e13b866dab46d5789d0b3fb011f96fe1d2e9b66acda6a2377c7946` |
| Android | `QuickCopy_0.3.0.apk` | 55,585,707 B | `040eabe065b8f2e1db4a9224d3eff8021f7a15fa59c41f68bc99774364c5d8ac` |
| Linux arm64（麒麟/UOS） | `QuickCopy_0.3.0_arm64.deb` | 由 CI 构建 | 见对应 Release |

各产物说明见 [`dist-release/README.md`](dist-release/README.md)。

## 安装

- **Windows**：双击 `QuickCopy_0.3.0_x64-setup.exe`，按向导安装；默认开机静默自启（仅托盘常驻），呼出快捷键 `Ctrl+Alt+Z`
- **Android**：安装 `QuickCopy_0.3.0.apk`（需允许「安装未知来源应用」）
- **Linux（arm64）**：`sudo dpkg -i QuickCopy_0.3.0_arm64.deb`

## 本版本（0.3.0）主要变更

- 设置 → 快捷粘贴 → **过滤规则**：逗号分隔关键词（如 `密码,账号,银行卡`），复制/剪切内容模糊命中则不记录
- 图片预览放大改为「窗口即画布」：无滚动条、无内框，可拖拽平移
- 图片预览 / 关于弹窗置前，不再被主窗口遮挡
- 开机自启与系统实际状态校准（修复勾选静默却显示关闭）
- 修复 `Command::output()` 在 WebView2 下阻塞导致的卡顿；自启检测改注册表 FFI 直读

## 源码结构

| 目录 | 说明 |
|---|---|
| `src-tauri/` | Rust 后端（Tauri 1.7，剪贴板监听、局域网传输、窗口控制） |
| `ui/` | 前端页面（内嵌进 exe，含 `index.html`、`viewer.html`） |
| `mobile-app/` | Flutter 手机端 |
| `installer/` | NSIS 安装包脚本 `QuickCopy.nsi` 与构建脚本 |
| `dist-release/` | 发布产物（exe / apk / deb）与产物说明 |
| `docs/` | 发布流程、技术陷阱、Linux 适配等文档 |

## 仓库

主仓库（优先使用）：

```
ssh://git@www.021897.xyz:6622/lookupsky/EXE_APP_QuickCopy.git
```

镜像：`https://github.com/SealSkyA/QuickPast.git`

## 构建（Windows）

```bash
npx tauri build --features custom-protocol        # 生成 target/release/QuickCopy.exe（UI 内嵌）
cd installer && "%LOCALAPPDATA%\tauri\NSIS\makensis.exe" -DVERSION=0.3.0 QuickCopy.nsi
```

注意：必须用 `npx tauri build`（Tauri 1.x CLI），不要用 `cargo build --release`，否则 UI 不内嵌。
