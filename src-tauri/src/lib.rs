//! QuickCopy 桌面骨架（S0）：全局热键、置顶、窗口几何记忆、设置持久化。
//! 扩展点：`modules/` 模块注册表（见 docs/实施/02-全局产品约束与扩展架构.md 4.2）。

pub mod cmds;
pub mod history;
pub mod net;
pub mod paths;
pub mod settings;
pub mod single;
pub mod wxclip;

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::{App, AppHandle, CustomMenuItem, Manager, PhysicalPosition, PhysicalSize, Position, RunEvent, Size, SystemTray, SystemTrayEvent, SystemTrayMenu, WindowEvent};

pub const MAIN_LABEL: &str = "main";
pub const ABOUT_LABEL: &str = "about";
const GEOM_KEY: &str = "window.geometry";
const GEOM_DEBOUNCE_MS: u64 = 900;

struct AppState {
    geom_saved_at: Mutex<Instant>,
    /// 退出/销毁中：屏蔽后续几何保存（退出过程的事件会把位置/尺寸写坏，导致下次启动偏移）
    exiting: Mutex<bool>,
    /// 用户从历史列表点击复制的内容指纹：watcher 检测到相同内容时
    /// 不新增、不移动、不去重（保持列表与序号不变），只保留"上次复制"标记
    last_copied: Mutex<Option<history::ClipKey>>,
    /// 当前预览窗口要显示的图片 id（viewer 页面轮询兜底，防事件时序丢失）
    viewer_id: Mutex<Option<u64>>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            // 初始为“很久以前”，保证启动后的首次窗口事件立即触发保存
            geom_saved_at: Mutex::new(Instant::now() - Duration::from_secs(3600)),
            exiting: Mutex::new(false),
            last_copied: Mutex::new(None),
            viewer_id: Mutex::new(None),
        }
    }
}

/// 在线更新安装包下载状态（前端轮询进度）
#[derive(Default)]
pub struct DownloadState {
    pub inner: Mutex<DownloadStateInner>,
}

#[derive(Default)]
pub struct DownloadStateInner {
    pub phase: String,          // idle | downloading | done | error
    pub size: u64,              // 安装包总大小（字节，0=未知）
    pub path: Option<String>,   // 下载完成后的完整路径
    pub error: Option<String>,  // 失败原因
    pub tmp: Option<std::path::PathBuf>, // 下载中临时文件路径（用于统计进度）
}

/// 当前注册的呼出快捷键（支持设置页动态修改）
/// 内部记录「组合字符串 + 已注册的 HotKey」：比对用字符串，退订用 HotKey 对象
struct HotkeyState {
    cur: Mutex<Option<(String, global_hotkey::hotkey::HotKey)>>,
}

impl Default for HotkeyState {
    fn default() -> Self {
        HotkeyState {
            // 初始 None：表示尚未注册任何热键，首次 apply_hotkey 必须真正注册
            cur: Mutex::new(None),
        }
    }
}

#[derive(serde::Deserialize, Clone, Copy)]
struct GeomValue {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
}

pub fn run() {
    // 单实例：独占端口失败说明已有实例 → 唤醒它（呼出主窗口）后本进程退出
    let listener = match single::acquire() {
        Some(l) => l,
        None => {
            single::poke_existing();
            std::process::exit(0);
        }
    };
    let builder = tauri::Builder::default()
        .manage(AppState::default())
        .manage(HotkeyState::default())
        .manage(history::History::default())
        .manage(DownloadState::default())
        .manage(net::NetState::default())
        .system_tray(build_tray())
        .on_system_tray_event(|app, event| match event {
            // 左键单击：呼出/隐藏主界面（右键由系统弹出菜单）
            SystemTrayEvent::LeftClick { .. } => toggle_main(app, true),
            // 托盘右键菜单项点击（Tauri 1 走 SystemTrayEvent::MenuItemClick，
            // 不是 on_menu_event——后者只收窗口菜单事件，放在那托盘菜单会全部无反应）
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_ref() {
                "show" => toggle_main(app, true),
                "settings" => {
                    toggle_main(app, true);
                    let _ = app.emit_all("qp:open-settings", ());
                }
                "about" => {
                    let _ = cmds::qp_show_about(app.clone());
                }
                "quit" => app.exit(0),
                _ => {}
            },
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            cmds::get_setting,
            cmds::set_setting,
            cmds::open_path,
            cmds::app_version,
            cmds::qp_cache_dir,
            cmds::qp_clear_cache,
            cmds::qp_resize_begin,
            cmds::qp_debug_resize,
            cmds::qp_set_hotkey,
            cmds::qp_window_hide,
            cmds::qp_window_minimize,
            cmds::qp_paste_pending,
            cmds::qp_show_recv,
            cmds::qp_set_autostart,
            cmds::qp_window_toggle_max,
            cmds::about_info,
            cmds::qp_check_update,
            cmds::qp_download_update,
            cmds::qp_download_progress,
            cmds::qp_install_update,
            cmds::qp_open_url,
            cmds::qp_show_main,
            cmds::qp_show_about,
            cmds::qp_about_minimize,
            cmds::qp_about_toggle_max,
            cmds::qp_about_hide,
            cmds::qp_viewer_show,
            cmds::qp_viewer_current_id,
            history::history_load,
            history::history_remove,
            history::history_clear,
            history::history_set_fav,
            history::history_pin,
            history::history_edit,
            history::history_add_note,
            history::history_export,
            history::history_apply_limits,
            history::history_mark_last,
            history::clipboard_set_text,
            history::clipboard_set_files,
            history::clipboard_set_img,
            history::history_copy_rich,
            history::clip_img_b64,
            history::clip_img_path,
            history::clip_img_full,
            history::clip_current,
            history::qp_debug_clip_set_text,
            history::qp_debug_clip_set_html,
            history::qp_debug_clip_get_html,
            net::net_devices,
            net::net_refresh,
            net::net_save_dir,
            net::net_accept,
            net::net_reject,
            net::net_send,
            net::net_send_text,
            net::net_cancel_send,
            net::net_share,
            net::net_set_alias,
            net::net_my_info,
            cmds::qp_save_drag_files,
            cmds::qp_pick_files,
            cmds::qp_pick_dir,
            cmds::qp_pick_save
        ])
        .setup(move |app| {
            // 数据迁移：旧版本数据在 C 盘 AppData，新版本统一存安装路径 → 一次性复制
            migrate_data(&app.handle());
            // 开机自启设置初始化：旧布尔值迁移 + 首启时按系统实际状态对齐（NSIS 安装器勾选过静默自启）
            crate::cmds::ensure_autostart_setting(&app.handle());
            // 单实例：维持独占监听，后续启动实例在此处呼出主窗口
            single::spawn_wake_listener(app.handle().clone(), listener);
            // S1 剪贴板历史：载入持久化数据（含存量去重）并启动监听
            let loaded = history::load_items(&app.handle());
            {
                let st = app.state::<history::History>();
                *st.items.lock().unwrap() = loaded;
            }
            history::prune_dups(&app.handle());
            // 类别数量上限：启动时把已超限的旧数据裁剪到上限内
            history::prune_by_limits(&app.handle());
            history::spawn_watcher(app.handle().clone());
            // S2 传输核心：组播发现 + HTTP 服务器
            net::spawn_discovery(app.handle().clone());
            net::spawn_server(app.handle().clone());
            // 发送侧端到端自测钩子（QP_SEND_TEST="ip:port|path1;path2"）
            if let Ok(v) = std::env::var("QP_SEND_TEST") {
                net::test_send(app.handle().clone(), &v);
            }
            // 呼出快捷键（支持设置页修改；默认 Ctrl+Alt+Z）
            let hotkey = settings::get_key(&app.handle(), "hotkey")
                .ok()
                .flatten()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "Ctrl+Alt+Z".into());
            // 旧默认 Alt+Z 迁移为新默认 Ctrl+Alt+Z（用户未改过快捷键时保持默认一致）
            let hotkey = if hotkey == "Alt+Z" {
                "Ctrl+Alt+Z".to_string()
            } else {
                hotkey.clone()
            };
            let _ = settings::set_key(&app.handle(), "hotkey", serde_json::json!(hotkey));
            apply_hotkey(&app.handle(), &hotkey);
            // 窗口圆角：Tauri 1 无边框窗口在 Win11 默认直角，恢复旧版 Tauri 2 的系统圆角外观
            #[cfg(windows)]
            if let Some(w) = app.get_window(MAIN_LABEL) {
                apply_win_round_corners(&w);
            }
            // 开机自启：静默启动（不显示主窗口，托盘/热键常驻）。
            // 仅在带 --hidden 参数启动时静默（开机自启注册表写入该参数）；手动双击启动 → 正常显示窗口。
            if std::env::args().any(|a| a == "--hidden") {
                if let Some(w) = app.get_window(MAIN_LABEL) {
                    let _ = w.set_skip_taskbar(true);
                    let _ = w.hide();
                }
            } else {
                // 非静默启动才恢复窗口几何并显示（restore_geometry 尾部有 show()，
                // 若在 --hidden 后再调用会把刚隐藏的窗口又拉起，导致开机自启不静默）。
                restore_geometry(app)?;
            }
            Ok(())
        })
        .on_window_event(|ev| match ev.event() {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) if ev.window().label() == MAIN_LABEL => {
                schedule_geom_save(ev.window().app_handle());
            }
            // 窗口销毁：此后所有几何保存一律跳过（退出销毁过程中读到的位置/尺寸不可靠）
            WindowEvent::Destroyed if ev.window().label() == MAIN_LABEL => {
                let h = ev.window().app_handle();
                let state = h.state::<AppState>();
                *state.exiting.lock().unwrap() = true;
            }
            // ×/系统关闭请求：不退出应用，隐藏到系统托盘（进程常驻）
            WindowEvent::CloseRequested { api, .. } if ev.window().label() == MAIN_LABEL => {
                api.prevent_close();
                let _ = ev.window().set_skip_taskbar(true);
                let _ = ev.window().hide();
            }
            _ => {}
        });
    let app = builder.build(tauri::generate_context!()).expect("QuickCopy 启动失败");
    app.run(|handle, event| {
        // 真正退出前：保存一次干净几何（窗口此刻仍是用户布局），并屏蔽退出过程的后续保存
        if let RunEvent::ExitRequested { .. } = event {
            let state = handle.state::<AppState>();
            let mut ex = state.exiting.lock().unwrap();
            if !*ex {
                *ex = true;
                save_geom_now(handle);
            }
        }
    });
}

/* ────────────── 热键呼出（支持动态修改） ────────────── */
// Tauri 1 无官方 global-shortcut 插件发布 → 改用独立 global-hotkey crate（Win API / Linux X11，Wayland 不支持）。
// 全局事件回调只能注册一次：经 OnceLock 的 AppHandle 调用 toggle_main。

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// 事件回调用的 AppHandle（OnceLock：首次 apply_hotkey 时写入）
static HK_APP: OnceLock<AppHandle> = OnceLock::new();
/// 全局快捷键管理器（长驻保活）。
/// Windows 平台 GlobalHotKeyManager 含裸指针（非 Send/Sync）→ 包一层并显式标记，
/// 且所有调用都在 Mutex 独占下进行（apply_hotkey 本身只会串行出现）。
struct HotkeyMgr(GlobalHotKeyManager);
unsafe impl Send for HotkeyMgr {}
unsafe impl Sync for HotkeyMgr {}
static HK_MGR: OnceLock<Mutex<HotkeyMgr>> = OnceLock::new();

/// 热键调试日志（%TEMP%\qp-hotkey.log）
fn hlog(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("qp-hotkey.log")) {
        let _ = f.write_all(format!("{msg}\n").as_bytes());
    }
}

/// 解析 "Ctrl+Alt+Z" / "Alt+F9" 等组合（大小写、分隔符容忍）
fn parse_combo(s: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut key: Option<Code> = None;
    for p in s.split('+') {
        let up = p.trim().to_uppercase();
        match up.as_str() {
            "CTRL" | "CONTROL" | "CMD" => mods |= Modifiers::CONTROL,
            "ALT" | "OPT" => mods |= Modifiers::ALT,
            "SHIFT" => mods |= Modifiers::SHIFT,
            "META" | "SUPER" | "WIN" | "LOGO" => mods |= Modifiers::META,
            "F1" => key = Some(Code::F1),
            "F2" => key = Some(Code::F2),
            "F3" => key = Some(Code::F3),
            "F4" => key = Some(Code::F4),
            "F5" => key = Some(Code::F5),
            "F6" => key = Some(Code::F6),
            "F7" => key = Some(Code::F7),
            "F8" => key = Some(Code::F8),
            "F9" => key = Some(Code::F9),
            "F10" => key = Some(Code::F10),
            "F11" => key = Some(Code::F11),
            "F12" => key = Some(Code::F12),
            "F13" => key = Some(Code::F13),
            "F14" => key = Some(Code::F14),
            "F15" => key = Some(Code::F15),
            "F16" => key = Some(Code::F16),
            "F17" => key = Some(Code::F17),
            "F18" => key = Some(Code::F18),
            "F19" => key = Some(Code::F19),
            "F20" => key = Some(Code::F20),
            "F21" => key = Some(Code::F21),
            "F22" => key = Some(Code::F22),
            "F23" => key = Some(Code::F23),
            "F24" => key = Some(Code::F24),
            "SPACE" | "SPACEBAR" => key = Some(Code::Space),
            // keyboard-types Code：字母仅 KeyA..KeyZ（无 from_char），显式映射
            _ if up.len() == 1 => key = Some(match up.chars().next()? {
                'A' => Code::KeyA,
                'B' => Code::KeyB,
                'C' => Code::KeyC,
                'D' => Code::KeyD,
                'E' => Code::KeyE,
                'F' => Code::KeyF,
                'G' => Code::KeyG,
                'H' => Code::KeyH,
                'I' => Code::KeyI,
                'J' => Code::KeyJ,
                'K' => Code::KeyK,
                'L' => Code::KeyL,
                'M' => Code::KeyM,
                'N' => Code::KeyN,
                'O' => Code::KeyO,
                'P' => Code::KeyP,
                'Q' => Code::KeyQ,
                'R' => Code::KeyR,
                'S' => Code::KeyS,
                'T' => Code::KeyT,
                'U' => Code::KeyU,
                'V' => Code::KeyV,
                'W' => Code::KeyW,
                'X' => Code::KeyX,
                'Y' => Code::KeyY,
                'Z' => Code::KeyZ,
                '0' => Code::Digit0,
                '1' => Code::Digit1,
                '2' => Code::Digit2,
                '3' => Code::Digit3,
                '4' => Code::Digit4,
                '5' => Code::Digit5,
                '6' => Code::Digit6,
                '7' => Code::Digit7,
                '8' => Code::Digit8,
                '9' => Code::Digit9,
                _ => return None,
            }),
            _ => return None,
        }
    }
    Some(HotKey::new(Some(mods), key?))
}

/// 注册/切换呼出快捷键：先移除旧组合，再注册新组合
pub fn apply_hotkey(app: &AppHandle, combo: &str) {
    hlog(&format!("apply_hotkey: combo={combo}"));
    let _ = HK_APP.set(app.clone());
    let manager = HK_MGR.get_or_init(|| {
        let m = GlobalHotKeyManager::new().unwrap();
        // 事件回调只注册一次：任何已注册热键按下都呼出主窗口（state 为公开字段）
        GlobalHotKeyEvent::set_event_handler(Some(|ev: GlobalHotKeyEvent| {
            if ev.state == HotKeyState::Pressed {
                hlog("hotkey PRESSED → toggle_main");
                if let Some(a) = HK_APP.get() {
                    toggle_main(a, false);
                }
            }
        }));
        Mutex::new(HotkeyMgr(m))
    });
    let Some(new) = parse_combo(combo) else {
        hlog(&format!("parse_combo 失败: {combo}"));
        return;
    };
    // 管理器调用全部在 Mutex 独占下进行（HotkeyMgr 含裸指针，禁止并发触碰）
    let mgr = manager.lock().unwrap();
    let st = app.state::<HotkeyState>();
    let mut cur = st.cur.lock().unwrap();
    if let Some((old_s, old_h)) = cur.as_ref() {
        if old_s == combo {
            hlog("same, skip");
            return;
        }
        hlog(&format!("unregister old: {old_s}"));
        // HotKey 为 Copy：按值传递（global-hotkey 0.9 register/unregister 均接收 owned）
        let _ = mgr.0.unregister(*old_h);
    }
    // Copy 语义：register 按值后 new 仍可用
    match mgr.0.register(new) {
        Ok(_) => {
            hlog("register ok");
            *cur = Some((combo.to_string(), new));
        }
        Err(e) => {
            hlog(&format!("register FAILED: {e}"));
            let _ = mgr.0.unregister(new);
            // 回滚到旧热键（如有）并回写设置
            if let Some((old_s, old_h)) = cur.take() {
                if mgr.0.register(old_h).is_ok() {
                    *cur = Some((old_s.clone(), old_h));
                }
                let _ = settings::set_key(app, "hotkey", serde_json::json!(old_s));
            } else if let Some(fallback) = parse_combo("Ctrl+Alt+Z") {
                if mgr.0.register(fallback).is_ok() {
                    *cur = Some(("Ctrl+Alt+Z".to_string(), fallback));
                    let _ = settings::set_key(app, "hotkey", serde_json::json!("Ctrl+Alt+Z"));
                }
            }
        }
    }
}

/* ────────────── 系统托盘：图标 + 右击菜单 ────────────── */
// Tauri 1（Linux webkit2gtk-4.0）：托盘用 SystemTray + SystemTrayMenu，
// 由 Builder 在构建时注册（.system_tray/.on_menu_event/.on_system_tray_event）。

fn build_tray() -> SystemTray {
    let show = CustomMenuItem::new("show".to_string(), "显示主界面");
    let settings = CustomMenuItem::new("settings".to_string(), "设置");
    let about = CustomMenuItem::new("about".to_string(), "关于与升级");
    let quit = CustomMenuItem::new("quit".to_string(), "退出");
    let tray_menu = SystemTrayMenu::new()
        .add_item(show)
        .add_item(settings)
        .add_item(about)
        .add_item(quit);
    SystemTray::new()
        .with_id("qp-tray")
        .with_tooltip("QuickCopy · 快捷拷贝")
        .with_menu(tray_menu)
}

/* ────────────── 窗口辅助 ────────────── */

fn toggle_main(app: &AppHandle, show_taskbar: bool) {
    if let Some(w) = app.get_window(MAIN_LABEL) {
        hlog(&format!("toggle_main(show_taskbar={show_taskbar}): visible={:?}", w.is_visible()));
        if w.is_visible().unwrap_or(false) {
            let _ = w.set_skip_taskbar(true); // 隐藏 → 任务栏图标一并移除（只留托盘图标）
            let r = w.hide();
            hlog(&format!("hide → {:?}", r));
        } else {
            // 「复制并粘贴」：记录呼出前的输入上下文（前台窗口+光标），必须在本窗口 show 之前
            snapshot_last_input();
            wake_main(app, show_taskbar);
            hlog("show+focus");
        }
    } else {
        hlog("toggle_main: main window NOT FOUND");
    }
}

/// 唤醒主窗口（所有唤醒入口共用：托盘单击/菜单、全局热键、第二实例启动）。
/// 静默自启（--hidden）时不 restore_geometry，窗口几何停在 tauri.conf 默认值，
/// 因此必须先 apply_geometry 再从隐藏状态显示，才能回到用户上次的位置/大小。
pub fn wake_main(app: &AppHandle, show_taskbar: bool) {
    let Some(w) = app.get_window(MAIN_LABEL) else { return };
    apply_geometry(app);
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_skip_taskbar(!show_taskbar);
    let _ = w.set_focus();
}

/// 把辅助窗口（图片预览 / 关于）带到最前：先显示，再临时置顶并聚焦，最后取消置顶。
/// 仅 set_focus 时，Windows 的前台窗口锁定策略可能让新窗口仍排在同进程主窗口之后
/// （表现为图片预览被主窗口遮挡）；临时 TOPMOST 可可靠越过同级 z 序。
/// 取消 TOPMOST 后窗口留在同级最上层，不会一直压住其他应用的窗口。
pub fn bring_to_front(w: &tauri::Window) {
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_always_on_top(true);
    let _ = w.set_focus();
    let _ = w.set_always_on_top(false);
}

/* ────────────── 单击行为：复制并粘贴（Windows） ────────────── */

/// 呼出主窗口前记录的上文：之前的前台窗口 + 鼠标屏幕坐标。
/// 「单击行为=复制并粘贴」时用它在复制完成后把焦点还给原窗口并模拟 Ctrl+V，
/// 效果 = 把历史内容直接粘到用户呼出前光标所在位置。
#[cfg(windows)]
#[derive(Clone, Copy)]
pub struct InputCtx {
    pub hwnd: isize,
    pub x: i32,
    pub y: i32,
}

#[cfg(windows)]
pub static LAST_INPUT: Mutex<Option<InputCtx>> = Mutex::new(None);

/// 记录「呼出窗口前」的输入上下文。必须在 show()+set_focus() 之前调用，
/// 否则 GetForegroundWindow 取到的是本窗口，粘贴目标就错了。
#[cfg(windows)]
pub fn snapshot_last_input() {
    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> isize;
        fn GetCursorPos(lpPoint: *mut POINT) -> i32;
    }
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        let fg = GetForegroundWindow();
        if fg != 0 && GetCursorPos(&mut pt) != 0 {
            hlog(&format!(
                "snapshot_last_input: hwnd={fg:#x} '{}' pos=({},{})",
                window_title(fg),
                pt.x,
                pt.y
            ));
            *LAST_INPUT.lock().unwrap() = Some(InputCtx { hwnd: fg, x: pt.x, y: pt.y });
        } else {
            hlog(&format!("snapshot_last_input: SKIP fg={fg:#x} curp_ok={}", GetCursorPos(&mut pt) != 0));
        }
    }
}

#[cfg(not(windows))]
pub fn snapshot_last_input() {}

#[cfg(windows)]
fn is_hwnd_alive(hwnd: isize) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsWindow(hWnd: isize) -> i32;
    }
    unsafe { IsWindow(hwnd) != 0 }
}

/// 取窗口标题（诊断用：确认记录/讨论的目标窗口确实是用户输入窗口）
#[cfg(windows)]
fn window_title(hwnd: isize) -> String {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowTextLengthW(hWnd: isize) -> i32;
        fn GetWindowTextW(hWnd: isize, lpString: *mut u16, nMaxCount: i32) -> i32;
    }
    unsafe {
        let n = GetWindowTextLengthW(hwnd);
        if n <= 0 {
            return "(无标题)".to_string();
        }
        let mut buf = vec![0u16; (n + 1) as usize];
        let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), n + 1);
        String::from_utf16_lossy(&buf[..got as usize])
    }
}

/// 把前台交给指定窗口：AttachThreadInput（同窗口线程树）+ SetForegroundWindow。
/// 注意：不能模拟 Alt 键（会激活目标窗口菜单栏的键盘轨道，吃掉后续 Ctrl+V）；
/// 跨进程 SetFocus/SetActiveWindow 本就不生效，一律不做。
#[cfg(windows)]
fn force_foreground(hwnd: isize) {
    #[repr(C)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct GUITHREADINFO {
        cb_size: u32,
        flags: u32,
        hwnd_active: isize,
        hwnd_focus: isize,
        hwnd_capture: isize,
        hwnd_menu_owner: isize,
        hwnd_move_size: isize,
        hwnd_caret: isize,
        rc_caret: RECT,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetForegroundWindow() -> isize;
        fn GetWindowThreadProcessId(hwnd: isize, lpdwProcessId: *mut u32) -> u32;
        fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: i32) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn GetGUIThreadInfo(idThread: u32, lpgui: *mut GUITHREADINFO) -> i32;
        fn IsChild(hWndParent: isize, hWnd: isize) -> i32;
    }
    unsafe {
        let fg = GetForegroundWindow();
        hlog(&format!(
            "force_foreground: target={hwnd:#x} '{}' cur_fg={fg:#x} '{}'",
            window_title(hwnd),
            window_title(fg)
        ));
        let t1 = GetWindowThreadProcessId(fg, std::ptr::null_mut());
        let t2 = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
        if t1 != 0 && t2 != 0 && t1 != t2 {
            let _ = AttachThreadInput(t1, t2, 1);
            let _ = SetForegroundWindow(hwnd);
            let _ = AttachThreadInput(t1, t2, 0);
        } else {
            let _ = SetForegroundWindow(hwnd);
        }
        if GetForegroundWindow() != hwnd {
            let _ = SetForegroundWindow(hwnd);
        }
        // 轮询等待：最多 2s 等前台真正切到目标（WebView/compositor 可能延迟抢占）
        for _ in 0..100 {
            if GetForegroundWindow() == hwnd {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
            let _ = SetForegroundWindow(hwnd);
        }
        // 探查目标线程的键盘焦点（GetFocus/SetFocus 跨进程无效，只能读对方线程的焦点）
        let mut gui = GUITHREADINFO {
            cb_size: std::mem::size_of::<GUITHREADINFO>() as u32,
            flags: 0,
            hwnd_active: 0,
            hwnd_focus: 0,
            hwnd_capture: 0,
            hwnd_menu_owner: 0,
            hwnd_move_size: 0,
            hwnd_caret: 0,
            rc_caret: RECT { left: 0, top: 0, right: 0, bottom: 0 },
        };
        let got = GetGUIThreadInfo(t2, &mut gui);
        let in_tree = IsChild(hwnd, gui.hwnd_focus) != 0 || gui.hwnd_focus == hwnd;
        hlog(&format!(
            "force_foreground: fg_now={:#x} gui_ok={} focus={:#x} '{}' in_tree={}",
            GetForegroundWindow(),
            got != 0,
            gui.hwnd_focus,
            window_title(gui.hwnd_focus),
            in_tree
        ));
        if GetForegroundWindow() != hwnd {
            hlog(&format!("force_foreground: TIMEOUT fg={:#x}", GetForegroundWindow()));
        }
    }
}

/* ────────────── SendInput 模拟输入（Windows） ────────────── */
// Win32 INPUT 结构：union 必须包含最大成员 MOUSEINPUT(32B)，否则 INPUT 大小
// 不符（正确 40B），SendInput 校验失败返回 0，事件一个都发不出去。
#[cfg(windows)]
#[allow(non_snake_case)]
#[repr(C)]
struct KEYBDINPUT {
    wVk: u16,
    wScan: u16,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}
#[cfg(windows)]
#[allow(non_snake_case)]
#[repr(C)]
struct MOUSEINPUT {
    dx: i32,
    dy: i32,
    mouseData: u32,
    dwFlags: u32,
    time: u32,
    dwExtraInfo: usize,
}
#[cfg(windows)]
#[allow(non_snake_case)]
#[repr(C)]
struct HARDWAREINPUT {
    uMsg: u32,
    wParamL: u16,
    wParamH: u16,
}
#[cfg(windows)]
#[repr(C)]
union InUn {
    mi: std::mem::ManuallyDrop<MOUSEINPUT>,
    ki: std::mem::ManuallyDrop<KEYBDINPUT>,
    hi: std::mem::ManuallyDrop<HARDWAREINPUT>,
}
#[cfg(windows)]
#[repr(C)]
struct INPUT {
    ty: u32,
    u: InUn,
}
#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn SendInput(cInputs: u32, pInputs: *mut INPUT, cbSize: i32) -> u32;
    fn GetLastError() -> u32;
}

/// 发送 Ctrl+<key>（粘贴到当前前台窗口的插入点）。用 SendInput 逐键模拟，比
/// keybd_event 更接近真实键盘，且对前台限制类输入更可靠。
#[cfg(windows)]
fn send_combo(key_vk: u16, tag: &str) {
    let key = |vk: u16, flags: u32| INPUT {
        ty: 1, // INPUT_KEYBOARD
        u: InUn {
            ki: std::mem::ManuallyDrop::new(KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            }),
        },
    };
    let mut evts = [
        key(0x11 /* VK_CONTROL */, 0),
        key(key_vk, 0),
        key(key_vk, 2 /* KEYEVENTF_KEYUP */),
        key(0x11, 2),
    ];
    unsafe {
        let sent = SendInput(
            evts.len() as u32,
            evts.as_mut_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetForegroundWindow() -> isize;
        }
        hlog(&format!(
            "send_combo[{tag}]: sent={} last_err={} input_size={} fg_after={:#x} '{}'",
            sent,
            GetLastError(),
            std::mem::size_of::<INPUT>(),
            GetForegroundWindow(),
            window_title(GetForegroundWindow())
        ));
    }
}

#[cfg(windows)]
fn send_ctrl_v() {
    send_combo(0x56 /* 'V' */, "V");
}

#[cfg(windows)]
fn send_ctrl_l() {
    send_combo(0x4C /* 'L' */, "L");
}

/// 判断窗口是否属于文件资源管理器（explorer.exe）。Shell 窗口激活后焦点不会
/// 自动落在地址栏/搜索框，需特殊处理（归位后补一次单击聚焦）。
#[cfg(windows)]
fn is_explorer_hwnd(hwnd: isize) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowThreadProcessId(hwnd: isize, lpdwProcessId: *mut u32) -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> isize;
        fn QueryFullProcessImageNameW(
            hProcess: isize,
            dwFlags: u32,
            lpExeName: *mut u16,
            lpdwSize: *mut u32,
        ) -> i32;
        fn CloseHandle(hObject: isize) -> i32;
    }
    unsafe {
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return false;
        }
        let h = OpenProcess(0x1000 /* PROCESS_QUERY_LIMITED_INFORMATION */, 0, pid);
        if h == 0 {
            hlog(&format!("is_explorer_hwnd: open fail pid={}", pid));
            return false;
        }
        let mut buf = [0u16; 1024];
        let mut sz = 1024u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut sz);
        CloseHandle(h);
        if ok == 0 {
            return false;
        }
        let s = String::from_utf16_lossy(&buf[..sz as usize]);
        let name = s.rsplit(['\\', '/']).next().unwrap_or("");
        let is_ex = name.eq_ignore_ascii_case("explorer.exe");
        hlog(&format!("is_explorer_hwnd: pid={} exe='{}' => {}", pid, name, is_ex));
        is_ex
    }
}

/// 隐藏主窗口并同步确认（Tauri 1 的 hide 为消息投递，UI 线程繁忙时可能延迟
/// 生效；轮询等待窗口真正不可见，仍可见则重试一次）。
#[cfg(windows)]
fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_window(MAIN_LABEL) {
        let _ = w.set_skip_taskbar(true);
        let _ = w.hide();
        for _ in 0..50 {
            if w.is_visible().unwrap_or(false) == false {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = w.hide(); // 再试一次（异步消息可能被 UI 线程积压）
        for _ in 0..50 {
            if w.is_visible().unwrap_or(false) == false {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        hlog("hide_main: 窗口 2s 内仍未隐藏（warn）");
    }
}

/// 单击行为「复制并粘贴」完整流程（Windows）：
/// 隐藏主窗口 → 恢复呼出前的原前台窗口与光标 → 模拟 Ctrl+V 粘贴。
/// file 内容不支持自动粘贴（资源管理器 Ctrl+V 语义是复制文件而非本文本），降级为仅复制。
/// 任何一步失败只影响粘贴，不影响「内容已复制进剪贴板」的事实（前端兜底仅复制）。
#[cfg(windows)]
pub fn do_paste_back(app: &AppHandle, content_kind: &str) {
    if content_kind == "file" {
        hide_main(app);
        return;
    }
    let _ = try_paste_win(app);
}

#[cfg(windows)]
fn try_paste_win(app: &AppHandle) -> Result<(), String> {
    // 1) 隐藏主窗口（自己先让出前台）
    hide_main(app);
    std::thread::sleep(Duration::from_millis(80));
    // 2) 取呼出前记录的上文；无有效上文（如开机首启未呼出过）→ 退回仅复制
    let ctx = match *LAST_INPUT.lock().unwrap() {
        Some(c) => c,
        None => {
            hlog("paste: NO last-input context → copy only");
            return Ok(());
        }
    };
    hlog(&format!("paste: ctx hwnd={:#x} pos=({},{})", ctx.hwnd, ctx.x, ctx.y));
    if !is_hwnd_alive(ctx.hwnd) {
        hlog("paste: target window dead → copy only");
        return Ok(());
    }
    // 3) 恢复焦点 → 光标归位 → Ctrl+V
    force_foreground(ctx.hwnd);
    std::thread::sleep(Duration::from_millis(80));
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetCursorPos(x: i32, y: i32) -> i32;
    }
    unsafe {
        let _ = SetCursorPos(ctx.x, ctx.y);
    }
    std::thread::sleep(Duration::from_millis(50));
    // 文件资源管理器（explorer.exe）：恢复前台后焦点不会自动落进地址栏，
    // 用 Ctrl+L 把地址栏聚焦出来再粘贴。不能派鼠标单击——记录坐标在呼出窗口
    // 覆盖关系下可能点丢前台（实测会切去桌面，Ctrl+V 被桌面吃掉）。
    if is_explorer_hwnd(ctx.hwnd) {
        send_ctrl_l();
        std::thread::sleep(Duration::from_millis(120));
    }
    send_ctrl_v();
    hlog("paste: done");
    Ok(())
}

/// Linux（麒麟/UOS）：无「恢复焦点自动粘贴」语义，仅隐藏主窗口（退回仅复制）
#[cfg(not(windows))]
pub fn do_paste_back(app: &AppHandle, _content_kind: &str) {
    if let Some(w) = app.get_window(MAIN_LABEL) {
        let _ = w.set_skip_taskbar(true);
        let _ = w.hide();
    }
}

/* ────────────── 窗口圆角（Windows） ────────────── */

/// Tauri 1 的无边框窗口（decorations:false）在 Windows 11 下默认是直角
/// （DWM corner preference 为 DEFAULT，DWM 对无边框窗口不自动圆角），
/// 而旧版 Tauri 2 构建默认自带系统圆角。这里显式把窗口四角设为 ROUND，
/// 恢复与旧版一致的圆角外观。Win11 22H2+ 支持（更老系统该属性调用
/// 返回 E_INVALIDARG，忽略即可，不影响启动）。
#[cfg(windows)]
fn apply_win_round_corners(w: &tauri::Window) {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, pv: *const u32, cb: u32) -> i32;
    }
    // DWMWA_WINDOW_CORNER_PREFERENCE = 33，DWMWCP_ROUND = 2
    let corner: u32 = 2;
    unsafe {
        // tauri Window::hwnd() 返回 windows crate 的 HWND(pub *mut c_void)
        if let Ok(hwnd) = w.hwnd() {
            let _ = DwmSetWindowAttribute(
                hwnd.0 as isize,
                33,
                &corner as *const u32,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

/* ────────────── 几何记忆 ────────────── */

fn restore_geometry(app: &mut App) -> tauri::Result<()> {
    let Some(w) = app.get_window(MAIN_LABEL) else {
        return Ok(());
    };
    let geo = settings::get_key(&app.handle(), GEOM_KEY).ok().flatten();
    match geo.and_then(|v| serde_json::from_value::<GeomValue>(v).ok()) {
        // 最小化/隐藏期间可能存到异常几何（-32000 偏移、极小尺寸），视为无效 → 居中
        Some(g) if g.w >= 200 && g.h >= 200 && g.x > -20000 && g.y > -20000 => {
            // 先定尺寸再定位置：避免设置尺寸时 Windows 调整窗口原点造成漂移
            let _ = w.set_size(Size::Physical(PhysicalSize::new(g.w, g.h)));
            let _ = w.set_position(Position::Physical(PhysicalPosition::new(g.x, g.y)));
        }
        _ => {
            let _ = w.center();
        }
    }
    let _ = w.show();
    let _ = w.set_focus();
    Ok(())
}

/// 仅把主窗口恢复到保存的几何（位置+尺寸），不显示窗口。
/// 供托盘/热键唤醒（toggle_main）调用：静默启动（--hidden）不 restore、
/// 窗口停在 tauri.conf 默认布局，唤醒时需恢复到用户上次布局。
/// 与 restore_geometry 相同的有效性与安全性校验；无有效保存值时保持现状（默认居中）。
fn apply_geometry(app: &AppHandle) {
    let Some(w) = app.get_window(MAIN_LABEL) else { return };
    let geo = settings::get_key(app, GEOM_KEY).ok().flatten();
    if let Some(g) = geo.and_then(|v| serde_json::from_value::<GeomValue>(v).ok()) {
        if g.w >= 200 && g.h >= 200 && g.x > -20000 && g.y > -20000 {
            let _ = w.set_size(Size::Physical(PhysicalSize::new(g.w, g.h)));
            let _ = w.set_position(Position::Physical(PhysicalPosition::new(g.x, g.y)));
        }
    }
}

fn schedule_geom_save(app: AppHandle) {
    let state = app.state::<AppState>();
    if *state.exiting.lock().unwrap() {
        return;
    }
    {
        let mut last = state.geom_saved_at.lock().unwrap();
        if last.elapsed() < Duration::from_millis(GEOM_DEBOUNCE_MS) {
            return;
        }
        *last = Instant::now();
    }
    save_geom_now(&app);
}

/// 立即保存主窗口几何：位置取 outer（与 set_position 同语义），尺寸取 inner（与 set_size 同语义）
fn save_geom_now(app: &AppHandle) {
    if let Some(w) = app.get_window(MAIN_LABEL) {
        // 最小化/隐藏期间窗口几何不代表用户布局，不保存
        if w.is_minimized().unwrap_or(true) || !w.is_visible().unwrap_or(false) {
            return;
        }
        if let (Ok(pos), Ok(size)) = (w.outer_position(), w.inner_size()) {
            let v = serde_json::json!({ "x": pos.x, "y": pos.y, "w": size.width, "h": size.height });
            let _ = settings::set_key(app, GEOM_KEY, v);
        }
    }
}

/* ────────────── 数据迁移：AppData(C盘) → 安装路径 ────────────── */

/// 旧版本数据在 C 盘 AppData（com.qpaste.quickpaste）；新版本统一存安装路径。
/// 逐项补齐：新位置缺失的项才复制，已有数据保留（可重复调用，天然幂等）。
fn migrate_data(app: &AppHandle) {
    let new_root = paths::data_root();
    // Tauri 1：路径解析器返回 Option（v2 为 Result）
    let old = match app.path_resolver().app_data_dir() {
        Some(o) if o != new_root && o.exists() => o,
        _ => return,
    };
    // settings.json
    if !new_root.join(settings::SETTINGS_FILE).exists() {
        let _ = std::fs::copy(old.join(settings::SETTINGS_FILE), new_root.join(settings::SETTINGS_FILE));
    }
    // history：逐项补齐（不覆盖已有文件）
    if let Ok(entries) = std::fs::read_dir(old.join("history")) {
        let hdst = new_root.join("history");
        for e in entries.flatten() {
            let dp = hdst.join(e.file_name());
            if !dp.exists() {
                if e.path().is_dir() {
                    copy_dir_all(&e.path(), &dp);
                } else if e.metadata().map(|m| m.is_file()).unwrap_or(false) {
                    let _ = std::fs::copy(e.path(), &dp);
                }
            }
        }
    }
    // cache / downloads：缺失才整体复制
    for name in ["cache", "downloads"] {
        if !new_root.join(name).exists() {
            copy_dir_all(&old.join(name), &new_root.join(name));
        }
    }
}

fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) {
    if let Ok(entries) = std::fs::read_dir(src) {
        let _ = std::fs::create_dir_all(dst);
        for e in entries.flatten() {
            let sp = e.path();
            let dp = dst.join(e.file_name());
            if sp.is_dir() {
                copy_dir_all(&sp, &dp);
            } else {
                let _ = std::fs::copy(&sp, &dp);
            }
        }
    }
}