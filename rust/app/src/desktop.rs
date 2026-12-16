#[cfg(windows)]
pub mod win_desktop {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
    use tao::window::{Icon as TaoIcon, WindowBuilder};
    use tray_icon::{Icon as TrayIconImg, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use wry::{WebViewBuilder, WebViewBuilderExtWindows};

    use crate::i18n::get_lang;
    use crate::settings_store::home_dir;
    use crate::state::{AppState, WindowActionCallbacks};
    use crate::win_helpers::{write_hkcu_dword, write_hkcu_str};

    const APP_TITLE: &str = "Core Optimizer";
    const APP_ICON_BYTES: &[u8] = include_bytes!("../../../CoreOptimizer.ico");
    const TRAY_MENU_HTML: &str = include_str!("../../../web/tray_menu.html");
    const ALERT_TOAST_HTML: &str = include_str!("../../../web/alert_toast.html");

    const TRAY_LOGICAL_W: f64 = 278.0;
    const TRAY_LOGICAL_H: f64 = 376.0;
    const TOAST_LOGICAL_W: f64 = 376.0;
    const TOAST_LOGICAL_H: f64 = 120.0;

    enum UserEvent {
        ShowWindow,
        OpenSmartDns,
        MinimizeWindow,
        HideToTray,
        RequestExit,
        ConfirmExit,
        StartScan,
        ToggleSmartOpt,
        ToggleGuard,
        ToggleAutostart,
        TestAlert,
        SetTheme(String),
        InspectLatestAnomaly,
        ToggleTrayMenu { x: f64, y: f64 },
        HideTrayMenu,
        ShowToast {
            title: String,
            message: String,
            severity: String,
            badge: Option<String>,
        },
        ToastReady,
        RaiseToast(u64),
        HideToast,
        HideToastIfSeq(u64),
    }

    fn now_epoch_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    fn load_rgba_icon() -> Option<(Vec<u8>, u32, u32)> {
        let img = image::load_from_memory(APP_ICON_BYTES).ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        Some((img.into_raw(), w, h))
    }

    pub fn acquire_single_instance() -> bool {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
        };

        let to_wide = |s: &str| -> Vec<u16> {
            std::ffi::OsStr::new(s)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };
        let mutex_name = to_wide("Global\\CoreOptimizer_NativeWebView_Mutex");
        // SAFETY: Null-terminated UTF-16 string passed to CreateMutexW.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
        if handle.is_null() {
            return true;
        }
        // SAFETY: Immediately read GetLastError after CreateMutexW.
        let last_err = unsafe { GetLastError() };
        if last_err == ERROR_ALREADY_EXISTS {
            let title_w = to_wide(APP_TITLE);
            // SAFETY: Standard Win32 window activation of existing instance.
            unsafe {
                let hwnd = FindWindowW(std::ptr::null(), title_w.as_ptr());
                if !hwnd.is_null() {
                    ShowWindow(hwnd, SW_SHOW);
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                }
                CloseHandle(handle);
            }
            return false;
        }
        // Intentionally leak `handle` so the single-instance mutex lives for the entire process lifetime.
        true
    }

    fn register_aumid() {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

        let aumid = "CoreOptimizer.CosmicApp";
        let _ = write_hkcu_str(
            r"Software\Classes\AppUserModelId\CoreOptimizer.CosmicApp",
            "DisplayName",
            APP_TITLE,
        );
        let _ = write_hkcu_str(
            r"Software\Classes\AppUserModelId\CoreOptimizer.CosmicApp",
            "IconBackgroundColor",
            "FF030906",
        );
        let _ = write_hkcu_dword(
            r"Software\Classes\AppUserModelId\CoreOptimizer.CosmicApp",
            "ShowInSettings",
            1,
        );
        let _ = write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\CoreOptimizer.CosmicApp",
            "Enabled",
            1,
        );
        let wide: Vec<u16> = std::ffi::OsStr::new(aumid)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: Null-terminated UTF-16 AUMID passed to Shell32.
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
        }
    }

    fn is_scheme_dark(scheme: &str) -> bool {
        match scheme {
            "dark" => true,
            "light" => false,
            _ => {
                crate::win_helpers::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "AppsUseLightTheme",
                    Some(1),
                )
                .unwrap_or(1)
                    == 0
            }
        }
    }

    fn current_is_dark(state: &AppState) -> bool {
        let scheme = state
            .inner
            .lock()
            .map(|g| g.color_scheme.clone())
            .unwrap_or_else(|_| "dark".to_string());
        is_scheme_dark(&scheme)
    }

    fn apply_titlebar_theme(hwnd: isize, is_dark: bool) {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        let dark: i32 = if is_dark { 1 } else { 0 };
        for attr in [20u32, 19u32] {
            // SAFETY: Valid HWND and 4-byte i32 pointer passed to DwmSetWindowAttribute.
            unsafe {
                let _ = DwmSetWindowAttribute(
                    hwnd as _,
                    attr,
                    (&dark as *const i32).cast(),
                    std::mem::size_of::<i32>() as u32,
                );
            }
        }
    }

    /// Applies Windows 11 native rounded corners (DWMWCP_ROUND) and a themed border color (COLORREF = 0x00BBGGRR).
    fn apply_popup_dwm(hwnd: isize, is_dark: bool, border_colorref: u32) {
        use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
        apply_titlebar_theme(hwnd, is_dark);
        let corner_round: i32 = 2; // DWMWCP_ROUND
        // SAFETY: Valid HWND and 4-byte attribute values for DWMWA_WINDOW_CORNER_PREFERENCE (33) and DWMWA_BORDER_COLOR (34).
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd as _,
                33u32,
                (&corner_round as *const i32).cast(),
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd as _,
                34u32,
                (&border_colorref as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
    }

    fn rgb_to_colorref(r: u8, g: u8, b: u8) -> u32 {
        (u32::from(b) << 16) | (u32::from(g) << 8) | u32::from(r)
    }

    fn popup_border_color(is_dark: bool, severity: &str) -> u32 {
        match (is_dark, severity) {
            (true, "critical") => rgb_to_colorref(185, 48, 48),
            (true, "warn") => rgb_to_colorref(180, 120, 28),
            (true, _) => rgb_to_colorref(38, 108, 92),
            (false, "critical") => rgb_to_colorref(205, 80, 80),
            (false, "warn") => rgb_to_colorref(204, 138, 36),
            (false, _) => rgb_to_colorref(196, 186, 166),
        }
    }

    fn make_tool_popup_style(hwnd: isize, no_activate: bool) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        };
        // SAFETY: Valid HWND owned by this thread.
        unsafe {
            let mut ex = GetWindowLongPtrW(hwnd as _, GWL_EXSTYLE);
            ex &= !(WS_EX_APPWINDOW as isize);
            ex |= (WS_EX_TOOLWINDOW | WS_EX_TOPMOST) as isize;
            if no_activate {
                ex |= WS_EX_NOACTIVATE as isize;
            }
            let _ = SetWindowLongPtrW(hwnd as _, GWL_EXSTYLE, ex);
        }
    }

    fn monitor_work_area(px: i32, py: i32, primary_only: bool) -> (i32, i32, i32, i32) {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
            MonitorFromPoint,
        };
        // SAFETY: Zero-initialized MONITORINFO with cbSize set.
        unsafe {
            let pt = POINT { x: px, y: py };
            let flags = if primary_only {
                MONITOR_DEFAULTTOPRIMARY
            } else {
                MONITOR_DEFAULTTONEAREST
            };
            let hmon = MonitorFromPoint(pt, flags);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
                let r = mi.rcWork;
                return (r.left, r.top, r.right, r.bottom);
            }
        }
        (0, 0, 1920, 1040)
    }

    fn active_monitor_work_area() -> (i32, i32, i32, i32) {
        use windows_sys::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
        // SAFETY: Read-only Win32 monitor query for the active foreground window.
        unsafe {
            let fg = GetForegroundWindow();
            if !fg.is_null() {
                let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
                if !hmon.is_null() {
                    let mut mi: MONITORINFO = std::mem::zeroed();
                    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                    if GetMonitorInfoW(hmon, &mut mi) != 0 {
                        let r = mi.rcWork;
                        if r.right - r.left >= 400 && r.bottom - r.top >= 300 {
                            return (r.left, r.top, r.right, r.bottom);
                        }
                    }
                }
            }
        }
        monitor_work_area(0, 0, true)
    }

    fn hide_main_window_to_tray(window: &tao::window::Window, webview: &wry::WebView) {
        let _ = webview.set_visible(false);
        let _ = window.set_skip_taskbar(true);
        window.set_visible(false);
        // SAFETY: Valid Win32 HWND owned by this event loop thread.
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
            ShowWindow(window.hwnd() as _, SW_HIDE);
        }
    }

    fn restore_main_window(window: &tao::window::Window, webview: &wry::WebView) {
        let _ = window.set_skip_taskbar(false);
        let _ = webview.set_visible(true);
        // SAFETY: Valid Win32 HWND owned by this event loop thread.
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                IsIconic, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
            };
            let hwnd = window.hwnd() as _;
            if IsIconic(hwnd) != 0 || window.is_minimized() {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            SetForegroundWindow(hwnd);
        }
        window.set_visible(true);
        window.set_minimized(false);
        window.set_focus();
    }

    fn build_tray_state_json(state: &AppState, dark: bool) -> String {
        let metrics = crate::scanner::get_live_system_metrics(true);
        let mut cpu: u32 = 0;
        let mut ram: u32 = 0;
        for m in &metrics {
            if m.key.eq_ignore_ascii_case("CPU") {
                cpu = (m.ratio * 100.0).round().clamp(0.0, 100.0) as u32;
            } else if m.key.eq_ignore_ascii_case("RAM") {
                ram = (m.ratio * 100.0).round().clamp(0.0, 100.0) as u32;
            }
        }
        let (guard, mode, scanning) = state
            .inner
            .lock()
            .map(|g| (g.guard_enabled, g.active_capsule_id.clone(), g.is_scanning))
            .unwrap_or((true, "balanced".to_string(), false));
        let smart = state.auto_capsule.get_status().enabled;
        let autostart = crate::app_lifecycle::get_autostart_status().enabled;
        let lang = get_lang();
        serde_json::json!({
            "dark": dark,
            "lang": lang,
            "cpu": cpu,
            "ram": ram,
            "mode": mode,
            "smart": smart,
            "guard": guard,
            "autostart": autostart,
            "scanning": scanning,
        })
        .to_string()
    }

    fn push_tray_state(tray_wv: &wry::WebView, state: &AppState, dark: bool) {
        let json = build_tray_state_json(state, dark);
        let script = format!(
            "if(window.__updateTray){{window.__updateTray({json});}}else{{window.addEventListener('DOMContentLoaded',function(){{window.__updateTray&&window.__updateTray({json});}},{{once:true}});}}"
        );
        let _ = tray_wv.evaluate_script(&script);
    }

    pub fn run_desktop_app(state: AppState, url: String, start_minimized: bool) {
        register_aumid();

        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();

        let rgba_icon = load_rgba_icon();
        let win_icon = rgba_icon
            .as_ref()
            .and_then(|(rgba, w, h)| TaoIcon::from_rgba(rgba.clone(), *w, *h).ok());

        let init_dark = current_is_dark(&state);
        let bg_rgba = if init_dark {
            (10, 19, 32, 255)
        } else {
            (239, 233, 220, 255)
        };

        let mut wb = WindowBuilder::new()
            .with_title(APP_TITLE)
            .with_visible(!start_minimized)
            .with_inner_size(LogicalSize::new(1320.0, 860.0))
            .with_min_inner_size(LogicalSize::new(960.0, 620.0));
        if let Some(ico) = win_icon {
            wb = wb.with_window_icon(Some(ico));
        }

        let window = wb.build(&event_loop).expect("creating native window");
        apply_titlebar_theme(window.hwnd(), init_dark);
        if start_minimized {
            let _ = window.set_skip_taskbar(true);
        }

        let storage_dir: PathBuf = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
            .join("CoreOptimizer")
            .join("WebView2Data");
        let _ = std::fs::create_dir_all(&storage_dir);

        let mut web_ctx = wry::WebContext::new(Some(storage_dir));
        let webview = WebViewBuilder::with_web_context(&mut web_ctx)
            .with_url(&url)
            .with_background_color(bg_rgba)
            .with_browser_accelerator_keys(false)
            .build(&window)
            .expect("creating WebView2 instance");

        // Custom Modern Frameless Tray Context Menu Window (reuses shared WebContext)
        let tray_win = WindowBuilder::new()
            .with_title("Core Optimizer Menu")
            .with_visible(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .with_undecorated_shadow(true)
            .with_inner_size(LogicalSize::new(TRAY_LOGICAL_W, TRAY_LOGICAL_H))
            .build(&event_loop)
            .expect("creating tray menu window");
        make_tool_popup_style(tray_win.hwnd(), false);
        apply_popup_dwm(tray_win.hwnd(), init_dark, popup_border_color(init_dark, "info"));

        let tray_ipc_proxy = proxy.clone();
        let tray_wv = WebViewBuilder::with_web_context(&mut web_ctx)
            .with_html(TRAY_MENU_HTML)
            .with_background_color(bg_rgba)
            .with_browser_accelerator_keys(false)
            .with_ipc_handler(move |req| match req.body().as_str() {
                "show" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                    let _ = tray_ipc_proxy.send_event(UserEvent::ShowWindow);
                }
                "scan" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                    let _ = tray_ipc_proxy.send_event(UserEvent::StartScan);
                }
                "dns" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                    let _ = tray_ipc_proxy.send_event(UserEvent::OpenSmartDns);
                }
                "toggle_smart" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::ToggleSmartOpt);
                }
                "toggle_guard" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::ToggleGuard);
                }
                "toggle_autostart" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::ToggleAutostart);
                }
                "test_alert" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                    let _ = tray_ipc_proxy.send_event(UserEvent::TestAlert);
                }
                "exit" => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                    let _ = tray_ipc_proxy.send_event(UserEvent::RequestExit);
                }
                _ => {
                    let _ = tray_ipc_proxy.send_event(UserEvent::HideTrayMenu);
                }
            })
            .build(&tray_win)
            .expect("creating tray menu WebView2");

        // Custom Non-Focus-Stealing Bottom-Right Alert Toast Window (reuses shared WebContext)
        let toast_win = WindowBuilder::new()
            .with_title("Core Optimizer Alert")
            .with_visible(false)
            .with_focused(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top(true)
            .with_skip_taskbar(true)
            .with_undecorated_shadow(true)
            .with_inner_size(LogicalSize::new(TOAST_LOGICAL_W, TOAST_LOGICAL_H))
            .build(&event_loop)
            .expect("creating toast alert window");
        make_tool_popup_style(toast_win.hwnd(), true);
        apply_popup_dwm(toast_win.hwnd(), init_dark, popup_border_color(init_dark, "info"));

        let toast_ipc_proxy = proxy.clone();
        let toast_wv = WebViewBuilder::with_web_context(&mut web_ctx)
            .with_html(ALERT_TOAST_HTML)
            .with_focused(false)
            .with_background_color(bg_rgba)
            .with_browser_accelerator_keys(false)
            .with_ipc_handler(move |req| match req.body().as_str() {
                "toast_ready" => {
                    let _ = toast_ipc_proxy.send_event(UserEvent::ToastReady);
                }
                "toast_inspect" => {
                    let _ = toast_ipc_proxy.send_event(UserEvent::HideToast);
                    let _ = toast_ipc_proxy.send_event(UserEvent::InspectLatestAnomaly);
                }
                _ => {
                    let _ = toast_ipc_proxy.send_event(UserEvent::HideToast);
                }
            })
            .build(&toast_win)
            .expect("creating toast alert WebView2");

        // System Tray Icon (no legacy Win32 muda menu; right-click opens our modern custom popup)
        let mut tray_icon = rgba_icon
            .and_then(|(rgba, w, h)| TrayIconImg::from_rgba(rgba, w, h).ok())
            .and_then(|ico| {
                TrayIconBuilder::new()
                    .with_menu_on_left_click(false)
                    .with_tooltip(APP_TITLE)
                    .with_icon(ico)
                    .build()
                    .ok()
            });

        // Register callbacks for /api/window/* endpoints and live anomaly notifications
        {
            let p_min = proxy.clone();
            let p_hide = proxy.clone();
            let p_exit = proxy.clone();
            let p_theme = proxy.clone();
            let p_notify = proxy.clone();
            if let Ok(mut slot) = state.window_actions.lock() {
                *slot = Some(WindowActionCallbacks {
                    minimize: Arc::new(move || {
                        let _ = p_min.send_event(UserEvent::MinimizeWindow);
                    }),
                    hide_to_tray: Arc::new(move || {
                        let _ = p_hide.send_event(UserEvent::HideToTray);
                    }),
                    confirm_exit: Arc::new(move || {
                        let _ = p_exit.send_event(UserEvent::ConfirmExit);
                    }),
                    set_theme: Arc::new(move |scheme: String| {
                        let _ = p_theme.send_event(UserEvent::SetTheme(scheme));
                    }),
                    notify_os: Arc::new(move |title: String, msg: String, sev: String| {
                        let is_test = title.contains("(Test)") || title.contains("TEST");
                        let _ = p_notify.send_event(UserEvent::ShowToast {
                            title,
                            message: msg,
                            severity: sev,
                            badge: if is_test {
                                Some("TEST".to_string())
                            } else {
                                None
                            },
                        });
                        true
                    }),
                });
            }
        }

        let tray_visible = Arc::new(AtomicBool::new(false));
        let tray_opened_ms = Arc::new(AtomicU64::new(0));
        let tray_hwnd_atomic = Arc::new(AtomicIsize::new(tray_win.hwnd()));
        let tray_initial_fg = Arc::new(AtomicIsize::new(0));
        let tray_got_fg = Arc::new(AtomicBool::new(false));
        let toast_visible = Arc::new(AtomicBool::new(false));
        let toast_gen = Arc::new(AtomicU64::new(0));
        let toast_ready = Arc::new(AtomicBool::new(false));
        let pending_toast_payload: Arc<std::sync::Mutex<Option<(String, u64)>>> =
            Arc::new(std::sync::Mutex::new(None));

        // Synchronous tray click handler (0ms latency inside Win32 tray WndProc so foreground activation succeeds)
        let click_proxy = proxy.clone();
        let click_hwnd = tray_hwnd_atomic.clone();
        TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button,
                button_state: MouseButtonState::Up,
                position,
                ..
            } = ev
            {
                match button {
                    MouseButton::Left => {
                        let _ = click_proxy.send_event(UserEvent::HideTrayMenu);
                        let _ = click_proxy.send_event(UserEvent::ShowWindow);
                    }
                    MouseButton::Right => {
                        let th = click_hwnd.load(Ordering::SeqCst) as _;
                        // SAFETY: Claim foreground synchronously inside the WM_RBUTTONUP handler.
                        unsafe {
                            let _ = windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(th);
                        }
                        let _ = click_proxy.send_event(UserEvent::ToggleTrayMenu {
                            x: position.x,
                            y: position.y,
                        });
                    }
                    _ => {}
                }
            }
        }));

        let main_hwnd_atomic = Arc::new(AtomicIsize::new(window.hwnd()));
        let main_hidden = Arc::new(AtomicBool::new(start_minimized));

        // Lightweight watcher thread: outside-click auto-dismiss for tray menu + minimize-to-tray guarantee
        let menu_proxy = proxy.clone();
        let tv_bg = tray_visible.clone();
        let to_bg = tray_opened_ms.clone();
        let th_bg = tray_hwnd_atomic.clone();
        let tif_bg = tray_initial_fg.clone();
        let tgf_bg = tray_got_fg.clone();
        let mh_bg = main_hwnd_atomic.clone();
        std::thread::spawn(move || {
            loop {
                // Guarantee any minimized visible main window (via _, Win+D, Win+Down, taskbar click) hides straight to tray
                let mh = mh_bg.load(Ordering::SeqCst) as windows_sys::Win32::Foundation::HWND;
                // SAFETY: Read-only Win32 visibility & iconic checks on main HWND.
                let minimized_visible = unsafe {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
                    !mh.is_null() && IsWindowVisible(mh) != 0 && IsIconic(mh) != 0
                };
                if minimized_visible {
                    let _ = menu_proxy.send_event(UserEvent::HideToTray);
                }

                if tv_bg.load(Ordering::SeqCst) {
                    let opened = to_bg.load(Ordering::SeqCst);
                    if now_epoch_ms().saturating_sub(opened) > 260 {
                        let th = th_bg.load(Ordering::SeqCst) as _;
                        let got_fg = tgf_bg.load(Ordering::SeqCst);
                        let init_fg = tif_bg.load(Ordering::SeqCst) as _;
                        // SAFETY: Read-only Win32 foreground/child hierarchy check.
                        let should_hide = unsafe {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{
                                GetForegroundWindow, IsChild,
                            };
                            let fg = GetForegroundWindow();
                            let inside = !fg.is_null() && (fg == th || IsChild(th, fg) != 0);
                            if inside {
                                false
                            } else if got_fg {
                                true
                            } else {
                                !fg.is_null() && fg != init_fg
                            }
                        };
                        if should_hide {
                            let _ = menu_proxy.send_event(UserEvent::HideTrayMenu);
                        }
                    }
                    std::thread::sleep(Duration::from_millis(50));
                } else {
                    std::thread::sleep(Duration::from_millis(80));
                }
            }
        });

        let quitting = Arc::new(AtomicBool::new(false));
        let state_ev = state.clone();
        let main_id = window.id();
        let tray_id = tray_win.id();
        let toast_id = toast_win.id();

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(ue) => match ue {
                    UserEvent::ShowWindow => {
                        main_hidden.store(false, Ordering::SeqCst);
                        restore_main_window(&window, &webview);
                        let _ = webview.evaluate_script("window.__syncFromTray && window.__syncFromTray();");
                    }
                    UserEvent::OpenSmartDns => {
                        main_hidden.store(false, Ordering::SeqCst);
                        restore_main_window(&window, &webview);
                        let _ = webview.evaluate_script("window.__openSmartDns && window.__openSmartDns();");
                    }
                    UserEvent::MinimizeWindow | UserEvent::HideToTray => {
                        main_hidden.store(true, Ordering::SeqCst);
                        hide_main_window_to_tray(&window, &webview);
                    }
                    UserEvent::StartScan => {
                        state_ev.start_scan();
                        main_hidden.store(false, Ordering::SeqCst);
                        restore_main_window(&window, &webview);
                        let _ = webview.evaluate_script("window.__syncFromTray && window.__syncFromTray();");
                    }
                    UserEvent::ToggleSmartOpt => {
                        let cur = state_ev.auto_capsule.get_status().enabled;
                        let _ = state_ev
                            .auto_capsule
                            .update_config(Some(!cur), None, None, None, None);
                        let dark = current_is_dark(&state_ev);
                        push_tray_state(&tray_wv, &state_ev, dark);
                        let _ = webview.evaluate_script("window.__syncFromTray && window.__syncFromTray();");
                    }
                    UserEvent::ToggleGuard => {
                        {
                            let mut g = state_ev.inner.lock().unwrap_or_else(|e| e.into_inner());
                            g.guard_enabled = !g.guard_enabled;
                        }
                        state_ev.persist_fixes_state();
                        let dark = current_is_dark(&state_ev);
                        push_tray_state(&tray_wv, &state_ev, dark);
                        let _ = webview.evaluate_script("window.__syncFromTray && window.__syncFromTray();");
                    }
                    UserEvent::ToggleAutostart => {
                        let cur = crate::app_lifecycle::get_autostart_status().enabled;
                        let _ = crate::app_lifecycle::set_autostart(!cur);
                        let dark = current_is_dark(&state_ev);
                        push_tray_state(&tray_wv, &state_ev, dark);
                    }
                    UserEvent::TestAlert => {
                        let st_bg = state_ev.clone();
                        std::thread::spawn(move || {
                            let (top_cpu, _) = crate::state::sample_live_top_processes(6);
                            let prim = top_cpu
                                .first()
                                .and_then(|p| p.get("name"))
                                .and_then(serde_json::Value::as_str)
                                .unwrap_or("")
                                .to_string();
                            let (title, msg) = match get_lang() {
                                "en" => (
                                    "Live Anomaly Guard Active (Test)",
                                    "Bottom-right live alerts are working! Click Inspect & Fix to diagnose active processes.",
                                ),
                                "fr" => (
                                    "Protection en direct active (Test)",
                                    "Les alertes en bas à droite fonctionnent ! Cliquez sur Examiner & réparer pour voir les processus.",
                                ),
                                "ru" => (
                                    "Защита от аномалий активна (Test)",
                                    "Уведомления в правом нижнем углу работают! Нажмите «Проверить и решить».",
                                ),
                                "zh" => (
                                    "实时异常防护已启用 (Test)",
                                    "右下角实时提醒运行正常！点击“查看并修复”检查当前活跃进程。",
                                ),
                                "ja" => (
                                    "ライブ異常ガード有効 (Test)",
                                    "右下のライブ通知は正常に動作しています。「確認して修復」で実行中のプロセスを診断できます。",
                                ),
                                "es" => (
                                    "Protección en vivo activa (Test)",
                                    "¡Las alertas en vivo funcionan! Haz clic en Revisar y resolver para diagnosticar los procesos activos.",
                                ),
                                "de" => (
                                    "Live-Anomalieschutz aktiv (Test)",
                                    "Live-Benachrichtigungen funktionieren! Klicken Sie auf Prüfen & lösen, um aktive Prozesse zu prüfen.",
                                ),
                                "pt" => (
                                    "Proteção ao vivo ativa (Test)",
                                    "Os alertas no canto inferior direito estão funcionando! Clique em Verificar e corrigir.",
                                ),
                                "ko" => (
                                    "실시간 이상 보호 활성 (Test)",
                                    "오른쪽 하단 실시간 알림이 정상 작동 중입니다! '확인 및 해결'을 클릭해 프로세스를 진단하세요.",
                                ),
                                "it" => (
                                    "Protezione live attiva (Test)",
                                    "Gli avvisi in basso a destra funzionano! Fai clic su Verifica e risolvi per controllare i processi.",
                                ),
                                _ => (
                                    "Canlı Anomali Koruması Aktif (Test)",
                                    "Sağ alt canlı uyarı sistemi aktif! İncele ve Çöz'e tıklayarak aktif işlemleri analiz edebilirsin.",
                                ),
                            };
                            st_bg.push_anomaly_rich(
                                "cpu_spike",
                                "warn",
                                title,
                                msg,
                                "TEST",
                                "inspect_anomaly",
                                top_cpu,
                                Some(serde_json::json!({
                                    "primary_culprit": prim,
                                    "in_game": false,
                                    "is_test": true,
                                })),
                            );
                        });
                    }
                    UserEvent::SetTheme(scheme) => {
                        let dark = is_scheme_dark(&scheme);
                        apply_titlebar_theme(window.hwnd(), dark);
                        apply_popup_dwm(tray_win.hwnd(), dark, popup_border_color(dark, "info"));
                        apply_popup_dwm(toast_win.hwnd(), dark, popup_border_color(dark, "info"));
                        if tray_visible.load(Ordering::SeqCst) {
                            push_tray_state(&tray_wv, &state_ev, dark);
                        }
                    }
                    UserEvent::ToggleTrayMenu { x, y } => {
                        if tray_visible.load(Ordering::SeqCst) {
                            tray_visible.store(false, Ordering::SeqCst);
                            let _ = tray_wv.set_visible(false);
                            // SAFETY: Valid HWND owned by this thread.
                            unsafe {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
                                ShowWindow(tray_win.hwnd() as _, SW_HIDE);
                            }
                        } else {
                            let dark = current_is_dark(&state_ev);
                            apply_popup_dwm(tray_win.hwnd(), dark, popup_border_color(dark, "info"));
                            push_tray_state(&tray_wv, &state_ev, dark);

                            // SAFETY: Read cursor fallback if tray click coordinates are 0.
                            let (px, py) = if x.abs() < 1.0 && y.abs() < 1.0 {
                                unsafe {
                                    use windows_sys::Win32::Foundation::POINT;
                                    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
                                    let mut pt = POINT { x: 0, y: 0 };
                                    let _ = GetCursorPos(&mut pt);
                                    (pt.x, pt.y)
                                }
                            } else {
                                (x.round() as i32, y.round() as i32)
                            };

                            let scale = tray_win.scale_factor().max(1.0);
                            let outer = tray_win.outer_size();
                            let w = if outer.width > 100 {
                                outer.width as i32
                            } else {
                                (TRAY_LOGICAL_W * scale).round() as i32
                            };
                            let h = if outer.height > 100 {
                                outer.height as i32
                            } else {
                                (TRAY_LOGICAL_H * scale).round() as i32
                            };
                            let (wl, wt, wr, wb) = monitor_work_area(px, py, false);
                            let margin = (8.0 * scale).round() as i32;
                            let mut mx = px - w + (20.0 * scale).round() as i32;
                            let mut my = py - h - (10.0 * scale).round() as i32;
                            if my < wt + margin {
                                my = py + (12.0 * scale).round() as i32;
                            }
                            mx = mx.clamp(wl + margin, (wr - w - margin).max(wl + margin));
                            my = my.clamp(wt + margin, (wb - h - margin).max(wt + margin));

                            tray_opened_ms.store(now_epoch_ms(), Ordering::SeqCst);
                            let _ = tray_wv.set_visible(true);
                            // SAFETY: Valid HWND positioned and focused on the event loop thread.
                            let (got_fg, cur_fg) = unsafe {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{
                                    GetForegroundWindow, HWND_TOPMOST, SWP_SHOWWINDOW,
                                    SetForegroundWindow, SetWindowPos,
                                };
                                let th = tray_win.hwnd() as _;
                                SetWindowPos(th, HWND_TOPMOST, mx, my, w, h, SWP_SHOWWINDOW);
                                let ok = SetForegroundWindow(th) != 0;
                                let fg = GetForegroundWindow() as isize;
                                (ok, fg)
                            };
                            tray_got_fg.store(got_fg, Ordering::SeqCst);
                            tray_initial_fg.store(cur_fg, Ordering::SeqCst);
                            tray_visible.store(true, Ordering::SeqCst);
                            let _ = tray_wv.focus();
                        }
                    }
                    UserEvent::HideTrayMenu => {
                        if tray_visible.swap(false, Ordering::SeqCst) {
                            let _ = tray_wv.set_visible(false);
                            // SAFETY: Valid HWND owned by this thread.
                            unsafe {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
                                ShowWindow(tray_win.hwnd() as _, SW_HIDE);
                            }
                        }
                    }
                    UserEvent::ToastReady => {
                        toast_ready.store(true, Ordering::SeqCst);
                        let pending = pending_toast_payload
                            .lock()
                            .ok()
                            .and_then(|mut g| g.take());
                        if let Some((payload, ts_ms)) = pending
                            && now_epoch_ms().saturating_sub(ts_ms) <= 8000
                        {
                            let script = format!("window.__showToast&&window.__showToast({payload});");
                            let _ = toast_wv.evaluate_script(&script);
                        }
                    }
                    UserEvent::RaiseToast(seq) => {
                        if toast_visible.load(Ordering::SeqCst)
                            && toast_gen.load(Ordering::SeqCst) == seq
                        {
                            // SAFETY: Re-assert topmost Z-order without activating or moving the toast.
                            unsafe {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{
                                    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                                    SWP_SHOWWINDOW, SetWindowPos,
                                };
                                SetWindowPos(
                                    toast_win.hwnd() as _,
                                    HWND_TOPMOST,
                                    0,
                                    0,
                                    0,
                                    0,
                                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                                );
                            }
                        }
                    }
                    UserEvent::ShowToast {
                        title,
                        message,
                        severity,
                        badge,
                    } => {
                        let seq = toast_gen.fetch_add(1, Ordering::SeqCst) + 1;
                        let dark = current_is_dark(&state_ev);
                        make_tool_popup_style(toast_win.hwnd(), true);
                        apply_popup_dwm(
                            toast_win.hwnd(),
                            dark,
                            popup_border_color(dark, severity.as_str()),
                        );
                        let duration_ms: u32 = if severity == "info" { 7500 } else { 8500 };
                        let payload = serde_json::json!({
                            "dark": dark,
                            "lang": get_lang(),
                            "title": title,
                            "message": message,
                            "severity": severity,
                            "badge": badge,
                            "duration_ms": duration_ms,
                        })
                        .to_string();
                        if let Ok(mut slot) = pending_toast_payload.lock() {
                            *slot = Some((payload.clone(), now_epoch_ms()));
                        }
                        if toast_ready.load(Ordering::SeqCst) {
                            let script = format!("window.__showToast&&window.__showToast({payload});");
                            let _ = toast_wv.evaluate_script(&script);
                        } else {
                            let script = format!(
                                "if(window.__showToast){{window.__showToast({payload});}}"
                            );
                            let _ = toast_wv.evaluate_script(&script);
                        }

                        let scale = toast_win.scale_factor().max(1.0);
                        let outer = toast_win.outer_size();
                        let w = if outer.width > 120 {
                            outer.width as i32
                        } else {
                            (TOAST_LOGICAL_W * scale).round() as i32
                        };
                        let h = if outer.height > 60 {
                            outer.height as i32
                        } else {
                            (TOAST_LOGICAL_H * scale).round() as i32
                        };
                        let (wl, wt, wr, wb) = active_monitor_work_area();
                        let margin = (18.0 * scale).round() as i32;
                        let tx = (wr - w - margin).max(wl + margin);
                        let ty = (wb - h - margin).max(wt + margin);

                        toast_visible.store(true, Ordering::SeqCst);
                        let _ = toast_wv.set_visible(true);
                        // SAFETY: SW_SHOWNOACTIVATE + SWP_NOACTIVATE guarantee we NEVER steal focus
                        // from games or active apps while reliably surfacing the toast on Windows 11.
                        unsafe {
                            use windows_sys::Win32::Graphics::Gdi::UpdateWindow;
                            use windows_sys::Win32::UI::WindowsAndMessaging::{
                                HWND_TOPMOST, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
                                SWP_SHOWWINDOW, SetWindowPos, ShowWindow,
                            };
                            let th = toast_win.hwnd() as _;
                            SetWindowPos(
                                th,
                                HWND_TOPMOST,
                                tx,
                                ty,
                                w,
                                h,
                                SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
                            );
                            let _ = ShowWindow(th, SW_SHOWNOACTIVATE);
                            let _ = UpdateWindow(th);
                        }

                        // Re-assert Z-order briefly while a game finishes initializing its window,
                        // and guarantee Rust-side auto-hide even if WebView2 throttles JS timers.
                        let p_raise = proxy.clone();
                        let tv_chk = toast_visible.clone();
                        let tg_chk = toast_gen.clone();
                        std::thread::spawn(move || {
                            let mut elapsed = 0u64;
                            for target in [350u64, 1500, 3200] {
                                let wait = target.saturating_sub(elapsed);
                                if wait > 0 {
                                    std::thread::sleep(Duration::from_millis(wait));
                                    elapsed = target;
                                }
                                if !tv_chk.load(Ordering::SeqCst) || tg_chk.load(Ordering::SeqCst) != seq {
                                    return;
                                }
                                let _ = p_raise.send_event(UserEvent::RaiseToast(seq));
                            }
                            let hide_at = u64::from(duration_ms) + 2500;
                            if hide_at > elapsed {
                                std::thread::sleep(Duration::from_millis(hide_at - elapsed));
                            }
                            if tv_chk.load(Ordering::SeqCst) && tg_chk.load(Ordering::SeqCst) == seq {
                                let _ = p_raise.send_event(UserEvent::HideToastIfSeq(seq));
                            }
                        });
                    }
                    UserEvent::HideToast => {
                        toast_visible.store(false, Ordering::SeqCst);
                        toast_gen.fetch_add(1, Ordering::SeqCst);
                        if let Ok(mut slot) = pending_toast_payload.lock() {
                            *slot = None;
                        }
                        let _ = toast_wv.set_visible(false);
                        // SAFETY: Valid HWND owned by this thread.
                        unsafe {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
                            ShowWindow(toast_win.hwnd() as _, SW_HIDE);
                        }
                    }
                    UserEvent::HideToastIfSeq(seq) => {
                        if toast_gen.load(Ordering::SeqCst) == seq {
                            toast_visible.store(false, Ordering::SeqCst);
                            let _ = toast_wv.set_visible(false);
                            // SAFETY: Valid HWND owned by this thread.
                            unsafe {
                                use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
                                ShowWindow(toast_win.hwnd() as _, SW_HIDE);
                            }
                        }
                    }
                    UserEvent::InspectLatestAnomaly => {
                        main_hidden.store(false, Ordering::SeqCst);
                        restore_main_window(&window, &webview);
                        let _ = webview.evaluate_script(
                            "window.__inspectLatestAnomaly && window.__inspectLatestAnomaly();",
                        );
                    }
                    UserEvent::RequestExit => {
                        let has_recycled =
                            crate::backup_manager::get_session_recycle_summary().file_count > 0
                                && crate::backup_manager::query_windows_recycle_bin().0 > 0;
                        if has_recycled {
                            main_hidden.store(false, Ordering::SeqCst);
                            restore_main_window(&window, &webview);
                            let _ = webview.evaluate_script(
                                "window.__openExitConfirm && window.__openExitConfirm();",
                            );
                        } else {
                            let _ = proxy.send_event(UserEvent::ConfirmExit);
                        }
                    }
                    UserEvent::ConfirmExit => {
                        quitting.store(true, Ordering::SeqCst);
                        tray_visible.store(false, Ordering::SeqCst);
                        // SAFETY: Hide popup windows cleanly before dropping tray icon and exiting.
                        unsafe {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};
                            ShowWindow(tray_win.hwnd() as _, SW_HIDE);
                            ShowWindow(toast_win.hwnd() as _, SW_HIDE);
                        }
                        let _ = tray_icon.take();
                        if let Ok(mut g) = state_ev.inner.lock() {
                            g.shutdown_requested = true;
                        }
                        *control_flow = ControlFlow::Exit;
                    }
                },
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::Resized(size),
                    ..
                } if window_id == main_id => {
                    if window.is_minimized() || (size.width == 0 && size.height == 0) {
                        // Post asynchronously so we never race Windows' in-flight SC_MINIMIZE / WM_SIZE transition.
                        let _ = proxy.send_event(UserEvent::HideToTray);
                    } else if size.width > 0
                        && size.height > 0
                        && main_hidden.swap(false, Ordering::SeqCst)
                    {
                        let _ = window.set_skip_taskbar(false);
                        let _ = webview.set_visible(true);
                    }
                }
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::Focused(true),
                    ..
                } if window_id == main_id => {
                    if main_hidden.swap(false, Ordering::SeqCst) {
                        let _ = window.set_skip_taskbar(false);
                        let _ = webview.set_visible(true);
                    }
                }
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    if window_id == tray_id {
                        let _ = proxy.send_event(UserEvent::HideTrayMenu);
                    } else if window_id == toast_id {
                        let _ = proxy.send_event(UserEvent::HideToast);
                    } else if window_id == main_id {
                        let is_shutting_down = quitting.load(Ordering::SeqCst)
                            || state_ev.inner.lock().map(|g| g.shutdown_requested).unwrap_or(false);
                        if is_shutting_down {
                            let _ = tray_icon.take();
                            *control_flow = ControlFlow::Exit;
                        } else {
                            let tok = state_ev.session_token.as_str();
                            let script = format!(
                                "window.__openExitConfirm ? window.__openExitConfirm() : fetch('/api/window/confirm-exit?token={tok}',{{method:'POST'}});"
                            );
                            let _ = webview.evaluate_script(&script);
                        }
                    }
                }
                _ => {}
            }
        });
    }
}
