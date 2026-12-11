#[cfg(windows)]
pub mod win_desktop {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::platform::windows::WindowExtWindows;
    use tao::window::{Icon as TaoIcon, WindowBuilder};
    use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon as TrayIconImg, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    use wry::WebViewBuilder;
    use wry::WebViewBuilderExtWindows;

    use crate::i18n::tr_en;
    use crate::settings_store::home_dir;
    use crate::state::{AppState, WindowActionCallbacks};
    use crate::win_helpers::{write_hkcu_dword, write_hkcu_str};

    const APP_TITLE: &str = "Core Optimizer";
    const APP_ICON_BYTES: &[u8] = include_bytes!("../../../CoreOptimizer.ico");

    enum UserEvent {
        ShowWindow,
        MinimizeWindow,
        HideToTray,
        ConfirmExit,
        StartScan,
        ToggleGuard,
        ToggleAutostart,
        TestAlert,
        SetTheme(String),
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

    pub fn run_desktop_app(state: AppState, url: String, start_minimized: bool) {
        register_aumid();

        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();

        let rgba_icon = load_rgba_icon();
        let win_icon = rgba_icon
            .as_ref()
            .and_then(|(rgba, w, h)| TaoIcon::from_rgba(rgba.clone(), *w, *h).ok());

        let mut wb = WindowBuilder::new()
            .with_title(APP_TITLE)
            .with_visible(!start_minimized)
            .with_inner_size(LogicalSize::new(1320.0, 860.0))
            .with_min_inner_size(LogicalSize::new(960.0, 620.0));
        if let Some(ico) = win_icon {
            wb = wb.with_window_icon(Some(ico));
        }
        let init_scheme = state
            .inner
            .lock()
            .map(|g| g.color_scheme.clone())
            .unwrap_or_else(|_| "light".to_string());
        let init_dark = is_scheme_dark(&init_scheme);

        let window = wb.build(&event_loop).expect("creating native window");
        apply_titlebar_theme(window.hwnd(), init_dark);

        let storage_dir: PathBuf = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
            .join("CoreOptimizer")
            .join("WebView2Data");
        let _ = std::fs::create_dir_all(&storage_dir);

        let bg_rgba = if init_dark {
            (15, 23, 42, 255)
        } else {
            (244, 246, 250, 255)
        };
        let mut web_ctx = wry::WebContext::new(Some(storage_dir));
        let webview = WebViewBuilder::with_web_context(&mut web_ctx)
            .with_url(&url)
            .with_background_color(bg_rgba)
            .with_browser_accelerator_keys(false)
            .build(&window)
            .expect("creating WebView2 instance");

        // System Tray
        let tray_menu = Menu::new();
        let item_show = MenuItem::new(
            tr_en("Core Optimizer'ı Göster", "Show Core Optimizer"),
            true,
            None,
        );
        let item_scan = MenuItem::new(tr_en("Hızlı Bakım Tara", "Quick Health Scan"), true, None);
        let guard_init = state.inner.lock().map(|g| g.guard_enabled).unwrap_or(true);
        let item_guard = CheckMenuItem::new(
            tr_en("Canlı Anomali Koruması", "Live Anomaly Guard"),
            true,
            guard_init,
            None,
        );
        let autostart_init = crate::app_lifecycle::get_autostart_status().enabled;
        let item_autostart = CheckMenuItem::new(
            tr_en(
                "Windows ile Başlat (Arka Planda)",
                "Start with Windows (Background)",
            ),
            true,
            autostart_init,
            None,
        );
        let item_test = MenuItem::new(
            tr_en(
                "Test Uyarısı Gönder (Sağ Alt)",
                "Send Test Alert (Bottom-Right)",
            ),
            true,
            None,
        );
        let item_exit = MenuItem::new(tr_en("Çıkış", "Exit"), true, None);
        let _ = tray_menu.append(&item_show);
        let _ = tray_menu.append(&item_scan);
        let _ = tray_menu.append(&item_guard);
        let _ = tray_menu.append(&item_autostart);
        let _ = tray_menu.append(&item_test);
        let _ = tray_menu.append(&PredefinedMenuItem::separator());
        let _ = tray_menu.append(&item_exit);

        let id_show = item_show.id().clone();
        let id_scan = item_scan.id().clone();
        let id_guard = item_guard.id().clone();
        let id_autostart = item_autostart.id().clone();
        let id_test = item_test.id().clone();
        let id_exit = item_exit.id().clone();

        let _tray_icon = rgba_icon
            .and_then(|(rgba, w, h)| TrayIconImg::from_rgba(rgba, w, h).ok())
            .and_then(|ico| {
                TrayIconBuilder::new()
                    .with_menu(Box::new(tray_menu))
                    .with_tooltip("Core Optimizer — Canlı Koruma")
                    .with_icon(ico)
                    .build()
                    .ok()
            });

        // Register callbacks for /api/window/* endpoints
        {
            let p_min = proxy.clone();
            let p_hide = proxy.clone();
            let p_exit = proxy.clone();
            let p_theme = proxy.clone();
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
                });
            }
        }

        // Poll tray events on a lightweight listener thread
        let menu_proxy = proxy.clone();
        std::thread::spawn(move || {
            let menu_rx = MenuEvent::receiver();
            let tray_rx = TrayIconEvent::receiver();
            loop {
                while let Ok(ev) = menu_rx.try_recv() {
                    if ev.id == id_show {
                        let _ = menu_proxy.send_event(UserEvent::ShowWindow);
                    } else if ev.id == id_scan {
                        let _ = menu_proxy.send_event(UserEvent::StartScan);
                    } else if ev.id == id_guard {
                        let _ = menu_proxy.send_event(UserEvent::ToggleGuard);
                    } else if ev.id == id_autostart {
                        let _ = menu_proxy.send_event(UserEvent::ToggleAutostart);
                    } else if ev.id == id_test {
                        let _ = menu_proxy.send_event(UserEvent::TestAlert);
                    } else if ev.id == id_exit {
                        let _ = menu_proxy.send_event(UserEvent::ConfirmExit);
                    }
                }
                while let Ok(ev) = tray_rx.try_recv() {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = ev
                    {
                        let _ = menu_proxy.send_event(UserEvent::ShowWindow);
                    }
                }
                std::thread::sleep(Duration::from_millis(60));
            }
        });

        let quitting = Arc::new(AtomicBool::new(false));
        let state_ev = state.clone();
        let mut hidden_to_tray = start_minimized;

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(ue) => match ue {
                    UserEvent::ShowWindow => {
                        hidden_to_tray = false;
                        // SAFETY: Valid Win32 HWND owned by this event loop thread.
                        unsafe {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{
                                SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
                            };
                            let hwnd = window.hwnd() as _;
                            if window.is_minimized() {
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
                    UserEvent::MinimizeWindow | UserEvent::HideToTray => {
                        hidden_to_tray = true;
                        window.set_visible(false);
                    }
                    UserEvent::StartScan => {
                        state_ev.start_scan();
                    }
                    UserEvent::ToggleGuard => {
                        let enabled = {
                            let mut g = state_ev.inner.lock().unwrap_or_else(|e| e.into_inner());
                            g.guard_enabled = !g.guard_enabled;
                            g.guard_enabled
                        };
                        item_guard.set_checked(enabled);
                        state_ev.persist_fixes_state();
                    }
                    UserEvent::ToggleAutostart => {
                        let cur = crate::app_lifecycle::get_autostart_status().enabled;
                        let (_, _, st) = crate::app_lifecycle::set_autostart(!cur);
                        item_autostart.set_checked(st.enabled);
                    }
                    UserEvent::TestAlert => {
                        state_ev.push_anomaly(
                            "test_live",
                            "warn",
                            tr_en("Canlı Anomali Koruması Aktif (Test)", "Live Anomaly Guard Active (Test)"),
                            tr_en(
                                "Sağ alt canlı uyarı sistemi aktif!",
                                "Live anomaly alert system is active!",
                            ),
                            "CANLI TEST",
                            "open_tool:thermal",
                        );
                    }
                    UserEvent::SetTheme(scheme) => {
                        apply_titlebar_theme(window.hwnd(), is_scheme_dark(&scheme));
                    }
                    UserEvent::ConfirmExit => {
                        quitting.store(true, Ordering::SeqCst);
                        if let Ok(mut g) = state_ev.inner.lock() {
                            g.shutdown_requested = true;
                        }
                        *control_flow = ControlFlow::Exit;
                    }
                },
                Event::WindowEvent {
                    event: WindowEvent::Resized(size),
                    ..
                } => {
                    if size.width == 0 && size.height == 0 && window.is_minimized() {
                        if !hidden_to_tray {
                            hidden_to_tray = true;
                            window.set_visible(false);
                        }
                    } else if size.width > 0 && size.height > 0 {
                        hidden_to_tray = false;
                    }
                }
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    let is_shutting_down = quitting.load(Ordering::SeqCst)
                        || state_ev.inner.lock().map(|g| g.shutdown_requested).unwrap_or(false);
                    if is_shutting_down {
                        *control_flow = ControlFlow::Exit;
                    } else {
                        let tok = state_ev.session_token.as_str();
                        let script = format!(
                            "window.__openExitConfirm ? window.__openExitConfirm() : fetch('/api/window/confirm-exit?token={tok}',{{method:'POST'}});"
                        );
                        let _ = webview.evaluate_script(&script);
                    }
                }
                _ => {}
            }
        });
    }
}
