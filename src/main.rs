#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod color_sync;
mod compact;
mod config;
mod crash_log;
mod desktop_host;
mod feedback;
mod game_mode;
mod ipc;
mod media_server;
mod monitors;
mod native_renderer;
mod playlist;
mod startup;
mod telemetry;
mod tray;
mod updater;
mod webview_host;
mod youtube;

use crate::color_sync::{build_live_palette, color_distance, LivePalette};
use crate::config::{
    app_data_dir, classify_wallpaper_source, friendly_name_from_source, make_item_id,
    now_unix_secs, AppConfig, MonitorLayoutMode, MonitorWallpaperConfig, WallpaperItem,
    WallpaperKind, ALL_KEY, SPAN_KEY,
};
use crate::desktop_host::{attach_wallpaper_window, discover_desktop_target, restore_system_wallpaper, DesktopMode};
use crate::game_mode::{
    list_running_processes, query_power_state, spawn_game_mode_monitor, PowerState,
    SharedMonitorConfig,
};
use crate::ipc::{
    DiagnosticsSnapshot, MonitorRunState, MonitorSnapshot, PlaybackState, RendererCommand,
    RendererMessage, UiCommand, YoutubeJobProgress, YoutubeMetadata,
};
use crate::media_server::MediaServer;
use crate::monitors::{enumerate_monitors, get_virtual_screen_rect, MonitorInfoData};
use crate::startup::{apply_process_priority, open_folder_in_explorer, pick_wallpaper_file, set_start_with_windows};
use crate::tray::{
    TrayIcon, IDM_EXIT, IDM_OPEN_UI, IDM_REATTACH, IDM_TOGGLE_GAME_MODE, IDM_TOGGLE_PAUSE,
    WM_TRAY_CALLBACK,
};
use crate::webview_host::{create_shared_environment, WebViewPanel};
use anyhow::Result;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use tracing::{error, info, warn};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetMessageW,
    KillTimer, LoadCursorW, LoadImageW, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SetTimer, SetWindowLongPtrW, ShowWindow, TranslateMessage,
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_USERDATA, HICON, IDC_ARROW,
    IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED, MINMAXINFO, MSG, SW_HIDE, SW_RESTORE, SW_SHOW,
    WM_CLOSE, WM_CREATE, WM_DESTROY, WM_DISPLAYCHANGE, WM_GETMINMAXINFO, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_POWERBROADCAST, WM_RBUTTONUP, WM_SIZE, WM_TIMER, WM_WTSSESSION_CHANGE,
    WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW, WS_POPUP,
};

const CONTROL_CLASS_NAME: PCWSTR = w!("WallpaperioControlClass");
const WALLPAPER_CLASS_NAME: PCWSTR = w!("WallpaperioHostClass");

const WM_APP_DRAIN_EVENTS: u32 = 0x8000 + 210;
const WM_APP_COMPACT: u32 = 0x8000 + 213;
const WM_APP_SHOW_UI: u32 = 0x8000 + 211;
const TIMER_TELEMETRY: usize = 1;
const TIMER_PLAYLIST: usize = 2;

const WTS_SESSION_LOCK: usize = 0x7;
const WTS_SESSION_UNLOCK: usize = 0x8;
const WTS_REMOTE_CONNECT: usize = 0x3;
const WTS_REMOTE_DISCONNECT: usize = 0x4;

enum AppEvent {
    UiCmd(UiCommand),
    RendererMsg(RendererMessage),
    GameModeUpdate(HashMap<String, MonitorRunState>, PowerState),
    YoutubeToolsLog {
        line: String,
        running: bool,
    },
    YoutubeMetadataResult(std::result::Result<YoutubeMetadata, String>),
    YoutubeDownloadProgress(YoutubeJobProgress),
    YoutubeDownloadFinished {
        result: std::result::Result<(String, String), String>,
        auto_assign_monitor_id: Option<String>,
    },
    FeedbackSendResult(feedback::DirectFeedbackOutcome),
    UpdateCheckResult(ipc::UpdateCheckResult),
    UpdateInstallStatus {
        stage: String,
        message: String,
        ok: bool,
        should_quit: bool,
    },
    NativeEv(native_renderer::NativeEvent),
}

enum WallpaperBackend {
    Native,
    WebView(WebViewPanel),
}

struct WallpaperHost {
    key: String, // monitor.id or SPAN_KEY
    hwnd: HWND,
    backend: WallpaperBackend,
    ready: bool,
    last_state: PlaybackState,
    width: u32,
    height: u32,
}

struct AppState {
    config: AppConfig,
    server: MediaServer,
    env: Option<ICoreWebView2Environment>,
    native_engine: Option<native_renderer::NativeEngine>,
    native_fallback_sources: HashSet<String>,
    control_hwnd: HWND,
    control_panel: Option<WebViewPanel>,
    compact: Option<HWND>,
    feedback_attachment: Option<String>,
    playlist_timer_running: bool,
    update_checking: bool,
    update_installing: bool,
    last_update: Option<(std::time::Instant, ipc::UpdateCheckResult)>,
    tray: Option<TrayIcon>,
    monitors: Vec<MonitorInfoData>,
    wallpaper_hosts: Vec<WallpaperHost>,
    desktop_mode: DesktopMode,
    monitor_states: HashMap<String, MonitorRunState>,
    power_state: PowerState,
    session_locked: bool,
    manual_pause_all: bool,
    manual_paused_monitors: HashSet<String>,
    running_processes: Vec<String>,
    palette: Option<LivePalette>,
    last_applied_rgb: Option<color_sync::Rgb>,
    last_is_dark: Option<bool>,
    renderer_telemetry: HashMap<String, (f32, String, String)>,
    ui_visible: bool,
    yt_tools_busy: bool,
    yt_tools_log: Vec<String>,
    yt_progress: YoutubeJobProgress,
    yt_cancel_flag: Arc<AtomicBool>,
    yt_active_pid: Arc<AtomicU32>,
    last_error: Option<String>,
    shared_gm: Arc<Mutex<SharedMonitorConfig>>,
    gm_stop: Arc<AtomicBool>,
    event_tx: mpsc::Sender<AppEvent>,
    event_rx: mpsc::Receiver<AppEvent>,
    taskbar_created_msg: u32,
    quitting: bool,
}

thread_local! {
    static APP_PTR: RefCell<Option<*mut AppState>> = const { RefCell::new(None) };
}

fn with_app<F: FnOnce(&mut AppState)>(f: F) {
    APP_PTR.with(|cell| {
        if let Some(ptr) = *cell.borrow() {
            unsafe { f(&mut *ptr) };
        }
    });
}

fn run_smoke_test() -> Result<()> {
    let monitors = enumerate_monitors();
    let vs = get_virtual_screen_rect();
    let desktop = discover_desktop_target();
    let desktop_mode = desktop
        .as_ref()
        .map(|d| d.mode.as_str().to_string())
        .unwrap_or_else(|e| format!("Error: {e}"));
    let server = MediaServer::start()?;
    let http_ok = server.health_check();
    let windows_scanned = game_mode::scan_active_windows().len();
    let d3d_fullscreen = game_mode::query_fullscreen_notification();
    let power = query_power_state();
    let cfg = AppConfig::load();
    let mem = telemetry::sample_process_tree_memory();
    let (native_d3d11_ok, native_adapter) = native_renderer::probe_d3d11_support();

    let report = serde_json::json!({
        "ok": !monitors.is_empty() && http_ok,
        "monitors": monitors.len(),
        "virtual_screen": vs,
        "desktop_mode": desktop_mode,
        "http_server_port": server.port,
        "http_health_ok": http_ok,
        "native_d3d11_ok": native_d3d11_ok,
        "native_adapter": native_adapter,
        "active_windows_scanned": windows_scanned,
        "d3d_fullscreen_notification": d3d_fullscreen,
        "power_on_battery": power.on_battery,
        "power_saver": power.power_saver,
        "library_count": cfg.library.len(),
        "memory": mem,
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    if !http_ok || monitors.is_empty() {
        return Err(anyhow::anyhow!("Smoke test checks failed"));
    }
    Ok(())
}

fn main() {
    crash_log::install_crash_handlers();

    let args: Vec<String> = std::env::args().collect();
    let smoke_test = args.iter().any(|a| a == "--smoke-test");
    let start_compact = args.iter().any(|a| a == "--compact");
    let force_show = args.iter().any(|a| a == "--show");
    let start_minimized_arg = args.iter().any(|a| a == "--minimized");

    if let Some(pos) = args.iter().position(|a| a == "--probe-video") {
        unsafe {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
        let Some(video_path) = args.get(pos + 1) else {
            eprintln!("Usage: wallpaperio.exe --probe-video <path>");
            std::process::exit(2);
        };
        match native_renderer::probe_video_playback(video_path) {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| report.to_string())
                );
                return;
            }
            Err(e) => {
                eprintln!("Probe failed: {e:#}");
                std::process::exit(1);
            }
        }
    }

    if smoke_test {
        unsafe {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
        if let Err(e) = run_smoke_test() {
            eprintln!("Smoke test failed: {e:#}");
            std::process::exit(1);
        }
        return;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Single-instance check.
        let mutex = CreateMutexW(None, false, w!("Local\\Wallpaperio_SingleInstance_Mutex"));
        if let Ok(m) = mutex {
            let err = windows::Win32::Foundation::GetLastError();
            if err == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
                if let Ok(existing) = FindWindowW(CONTROL_CLASS_NAME, None) {
                    if !existing.0.is_null() {
                        let _ = PostMessageW(Some(existing), if start_compact { WM_APP_COMPACT } else { WM_APP_SHOW_UI }, WPARAM(0), LPARAM(0));
                    }
                }
                let _ = windows::Win32::Foundation::CloseHandle(m);
                return;
            }
        }
    }

    if let Err(e) = run_app(start_minimized_arg, start_compact, force_show) {
        let log_path = crash_log::log_fatal_error("run_app", &e);
        if let Some(path) = log_path {
            error!("Wallpaperio fatal error: {e:#} (crash log written to {})", path.display());
        } else {
            error!("Wallpaperio fatal error: {e:#}");
        }
        std::process::exit(1);
    }
}

fn hide_on_start(minimized: bool, compact: bool, force_show: bool, preference: bool) -> bool {
    compact || minimized || (preference && !force_show)
}

fn run_app(start_minimized_arg: bool, start_compact: bool, force_show: bool) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }

    let config = AppConfig::load();
    apply_process_priority(config.performance.process_priority);
    let _ = set_start_with_windows(config.general.start_with_windows);

    let server = MediaServer::start()?;
    let monitors = enumerate_monitors();
    let power_state = query_power_state();
    let running_processes = list_running_processes();

    let hinstance = unsafe { GetModuleHandleW(None)? };
    register_window_classes(HINSTANCE(hinstance.0))?;

    let taskbar_created_msg = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    let (event_tx, event_rx) = mpsc::channel::<AppEvent>();

    let control_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            CONTROL_CLASS_NAME,
            w!("Wallpaperio"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1180,
            760,
            None,
            None,
            Some(HINSTANCE(hinstance.0)),
            None,
        )?
    };
    apply_dark_mica_frame(control_hwnd);

    let shared_gm = Arc::new(Mutex::new(SharedMonitorConfig {
        monitors: monitors.clone(),
        performance: config.performance.clone(),
        game_mode: config.game_mode.clone(),
        always_run_mode: config.general.always_run_mode,
        manual_pause_all: false,
        manual_paused_monitors: HashSet::new(),
        session_locked: false,
    }));

    let tx_gm = event_tx.clone();
    let hwnd_raw = control_hwnd.0 as isize;
    let gm_stop = spawn_game_mode_monitor(shared_gm.clone(), move |states, power| {
        let _ = tx_gm.send(AppEvent::GameModeUpdate(states, power));
        unsafe {
            let _ = PostMessageW(
                Some(HWND(hwnd_raw as *mut _)),
                WM_APP_DRAIN_EVENTS,
                WPARAM(0),
                LPARAM(0),
            );
        }
    });

    let mut initial_states = HashMap::new();
    for m in &monitors {
        initial_states.insert(m.id.clone(), MonitorRunState::default());
    }

    let tx_native = event_tx.clone();
    let native_hwnd_raw = control_hwnd.0 as isize;
    let native_engine = match native_renderer::NativeEngine::start(
        config.performance.hardware_acceleration,
        move |ev| {
            let _ = tx_native.send(AppEvent::NativeEv(ev));
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(native_hwnd_raw as *mut _)),
                    WM_APP_DRAIN_EVENTS,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        },
    ) {
        Ok(eng) => Some(eng),
        Err(e) => {
            warn!("Native D3D11 engine unavailable; using WebView2 renderer: {e:#}");
            None
        }
    };

    let mut app = Box::new(AppState {
        config,
        server,
        env: None,
        native_engine,
        native_fallback_sources: HashSet::new(),
        control_hwnd,
        control_panel: None,
        compact: None,
        feedback_attachment: None,
        playlist_timer_running: false,
        update_checking: false,
        update_installing: false,
        last_update: None,
        tray: None,
        monitors,
        wallpaper_hosts: Vec::new(),
        desktop_mode: DesktopMode::RaisedDesktop24H2,
        monitor_states: initial_states,
        power_state,
        session_locked: false,
        manual_pause_all: false,
        manual_paused_monitors: HashSet::new(),
        running_processes,
        palette: None,
        last_applied_rgb: None,
        last_is_dark: None,
        renderer_telemetry: HashMap::new(),
        ui_visible: false,
        yt_tools_busy: false,
        yt_tools_log: Vec::new(),
        yt_progress: YoutubeJobProgress::default(),
        yt_cancel_flag: Arc::new(AtomicBool::new(false)),
        yt_active_pid: Arc::new(AtomicU32::new(0)),
        last_error: None,
        shared_gm,
        gm_stop,
        event_tx,
        event_rx,
        taskbar_created_msg,
        quitting: false,
    });

    let app_raw = &mut *app as *mut AppState;
    APP_PTR.with(|cell| *cell.borrow_mut() = Some(app_raw));
    unsafe {
        SetWindowLongPtrW(control_hwnd, GWLP_USERDATA, app_raw as isize);
        let _ = WTSRegisterSessionNotification(control_hwnd, NOTIFY_FOR_THIS_SESSION);
    }

    // Create system tray icon.
    app.tray = Some(TrayIcon::new(control_hwnd));

    // Build and attach per-monitor live wallpaper windows behind desktop icons!
    app.rebuild_wallpaper_hosts();

    // Seed initial palette from primary monitor's wallpaper accent hint.
    if let Some(primary) = app.monitors.first() {
        let (_, item) = app.config.wallpaper_for_monitor(&primary.id);
        if let Some(rgb) = color_sync::hex_to_rgb(&item.accent_hint) {
            let pal = build_live_palette([rgb.r, rgb.g, rgb.b], [rgb.r, rgb.g, rgb.b], None);
            app.palette = Some(pal);
        }
    }

    // Create Control Panel WebView2 on demand so starting minimized to tray uses 0 MB UI RAM.
    let hide_on_start = hide_on_start(
        start_minimized_arg, start_compact, force_show, app.config.general.start_minimized,
    );
    unsafe {
        let _ = ShowWindow(control_hwnd, if hide_on_start { SW_HIDE } else { SW_SHOW });
    }
    if hide_on_start {
        app.set_ui_visible(false);
    } else {
        app.ensure_control_panel();
        app.set_ui_visible(true);
    }

    if start_compact && !start_minimized_arg { compact::show(); }

    // Main Win32 message loop.
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if let Some(dialog) = app.compact {
                if windows::Win32::UI::WindowsAndMessaging::IsDialogMessageW(dialog, &msg).as_bool() {
                    continue;
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    // Clean shutdown.
    app.gm_stop.store(true, Ordering::Relaxed);
    youtube::cancel_active_process(&app.yt_cancel_flag, &app.yt_active_pid);
    if let Some(hwnd) = app.compact.take() { unsafe { let _ = DestroyWindow(hwnd); } }
    app.destroy_wallpaper_hosts();
    app.native_engine.take();
    app.control_panel.take();
    app.env.take();
    app.tray.take();
    restore_system_wallpaper();

    unsafe {
        let _ = WTSUnRegisterSessionNotification(control_hwnd);
        APP_PTR.with(|cell| *cell.borrow_mut() = None);
        CoUninitialize();
    }
    Ok(())
}

impl AppState {
    fn ensure_webview_env(&mut self) -> Result<ICoreWebView2Environment> {
        if let Some(ref env) = self.env {
            return Ok(env.clone());
        }
        let env = create_shared_environment(self.config.performance.hardware_acceleration)?;
        self.env = Some(env.clone());
        Ok(env)
    }

    fn release_webview_env_if_unused(&mut self) {
        let any_wv_host = self
            .wallpaper_hosts
            .iter()
            .any(|h| matches!(h.backend, WallpaperBackend::WebView(_)));
        if self.control_panel.is_none() && !any_wv_host {
            self.env.take();
        }
    }

    fn ensure_control_panel(&mut self) {
        if self.control_panel.is_some() {
            return;
        }
        let env = match self.ensure_webview_env() {
            Ok(e) => e,
            Err(e) => {
                error!("Failed to initialize WebView2 environment: {e:#}");
                self.last_error = Some(format!("WebView2 environment error: {e}"));
                return;
            }
        };
        let ui_url = self.server.ui_url();
        let tx_ui = self.event_tx.clone();
        let ctrl_hwnd_raw = self.control_hwnd.0 as isize;
        match WebViewPanel::create(
            &env,
            self.control_hwnd,
            &ui_url,
            (255, 13, 15, 20),
            false,
            move |msg| {
                match serde_json::from_str::<UiCommand>(&msg) {
                    Ok(cmd) => {
                        let _ = tx_ui.send(AppEvent::UiCmd(cmd));
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(ctrl_hwnd_raw as *mut _)),
                                WM_APP_DRAIN_EVENTS,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                    Err(e) => warn!("Unrecognized UI command: {e}"),
                }
            },
        ) {
            Ok(panel) => self.control_panel = Some(panel),
            Err(e) => {
                error!("Failed to initialize Control Panel WebView2: {e:#}");
                self.last_error = Some(format!("Control Panel WebView2 error: {e}"));
                self.release_webview_env_if_unused();
            }
        }
    }

    fn is_all_manually_paused(&self) -> bool {
        self.manual_pause_all
            || (!self.monitors.is_empty()
                && self
                    .monitors
                    .iter()
                    .all(|m| self.manual_paused_monitors.contains(&m.id)))
    }

    fn evaluate_and_apply_monitor_states_now(&mut self) {
        let windows = game_mode::scan_active_windows();
        let next = game_mode::evaluate_monitor_states(
            &self.monitors,
            &windows,
            self.power_state,
            self.session_locked,
            self.config.general.always_run_mode,
            self.manual_pause_all,
            &self.manual_paused_monitors,
            &self.config.performance,
            &self.config.game_mode,
        );
        self.monitor_states = next;
        self.apply_monitor_states_to_hosts();
        self.update_tray_tooltip();
    }

    fn sync_shared_gm(&self) {
        let mut s = self.shared_gm.lock().unwrap();
        s.monitors = self.monitors.clone();
        s.performance = self.config.performance.clone();
        s.game_mode = self.config.game_mode.clone();
        s.always_run_mode = self.config.general.always_run_mode;
        s.manual_pause_all = self.manual_pause_all;
        s.manual_paused_monitors = self.manual_paused_monitors.clone();
        s.session_locked = self.session_locked;
    }

    fn destroy_wallpaper_hosts(&mut self) {
        if let Some(ref eng) = self.native_engine {
            for h in &self.wallpaper_hosts {
                if matches!(h.backend, WallpaperBackend::Native) {
                    eng.remove_surface_sync(&h.key);
                }
            }
        }
        for host in std::mem::take(&mut self.wallpaper_hosts) {
            drop(host.backend);
            unsafe { let _ = DestroyWindow(host.hwnd); }
        }
        self.sync_playlist_timer();
        self.renderer_telemetry.clear();
        self.release_webview_env_if_unused();
    }

    fn create_webview_host_panel(&mut self, key: &str, hwnd: HWND) -> Result<WebViewPanel> {
        let env = self.ensure_webview_env()?;
        let url = self.server.renderer_url(key);
        let tx_r = self.event_tx.clone();
        let ctrl_raw = self.control_hwnd.0 as isize;
        WebViewPanel::create(
            &env,
            hwnd,
            &url,
            (255, 10, 10, 14),
            true,
            move |msg| {
                if let Ok(rm) = serde_json::from_str::<RendererMessage>(&msg) {
                    let _ = tx_r.send(AppEvent::RendererMsg(rm));
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(ctrl_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                }
            },
        )
    }

    fn rebuild_wallpaper_hosts(&mut self) {
        self.destroy_wallpaper_hosts();
        self.monitors = enumerate_monitors();
        self.monitor_states.retain(|id, _| self.monitors.iter().any(|m| &m.id == id));
        self.manual_paused_monitors
            .retain(|id| self.monitors.iter().any(|m| &m.id == id));
        self.sync_shared_gm();

        let target = match discover_desktop_target() {
            Ok(t) => t,
            Err(e) => {
                error!("Failed to discover desktop target: {e:#}");
                self.last_error = Some(format!("Desktop attach failed: {e}"));
                return;
            }
        };
        self.desktop_mode = target.mode;

        let hinstance = unsafe { GetModuleHandleW(None).unwrap_or_default() };
        let specs: Vec<(String, RECT)> = match self.config.monitor_layout_mode {
            MonitorLayoutMode::Span => {
                let vs = get_virtual_screen_rect();
                vec![(SPAN_KEY.to_string(), vs.to_rect())]
            }
            MonitorLayoutMode::PerMonitor | MonitorLayoutMode::Duplicate => self
                .monitors
                .iter()
                .map(|m| (m.id.clone(), m.rect()))
                .collect(),
        };

        for (key, rect) in specs {
            let width = (rect.right - rect.left).max(1) as u32;
            let height = (rect.bottom - rect.top).max(1) as u32;
            let hwnd = unsafe {
                CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    WALLPAPER_CLASS_NAME,
                    w!("Wallpaperio Surface"),
                    WS_POPUP,
                    rect.left,
                    rect.top,
                    width as i32,
                    height as i32,
                    None,
                    None,
                    Some(HINSTANCE(hinstance.0)),
                    None,
                )
            };
            let Ok(hwnd) = hwnd else {
                error!("Failed to create wallpaper host window for {key}");
                continue;
            };

            if let Err(e) = attach_wallpaper_window(hwnd, rect, &target) {
                error!("Failed to attach wallpaper window for {key}: {e:#}");
                self.last_error = Some(format!("Attach failed for {key}: {e}"));
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
                continue;
            }

            let (_, item) = self.config.wallpaper_for_monitor(&key);
            let fallback = self.native_fallback_sources.contains(&item.source);
            let want_native =
                self.native_engine.is_some() && native_renderer::should_use_native(item.kind, fallback);

            if want_native {
                if let Some(ref eng) = self.native_engine {
                    eng.attach_surface(key.clone(), hwnd, width, height);
                    eng.set_telemetry_enabled(self.ui_visible);
                }
                let host_idx = self.wallpaper_hosts.len();
                self.wallpaper_hosts.push(WallpaperHost {
                    key,
                    hwnd,
                    backend: WallpaperBackend::Native,
                    ready: true,
                    last_state: PlaybackState::Playing,
                    width,
                    height,
                });
                self.push_wallpaper_to_host(host_idx);
            } else {
                match self.create_webview_host_panel(&key, hwnd) {
                    Ok(panel) => {
                        self.wallpaper_hosts.push(WallpaperHost {
                            key,
                            hwnd,
                            backend: WallpaperBackend::WebView(panel),
                            ready: false,
                            last_state: PlaybackState::Playing,
                            width,
                            height,
                        });
                    }
                    Err(e) => {
                        error!("Failed to create wallpaper WebView2 for {key}: {e:#}");
                        self.last_error = Some(format!("Renderer WebView2 failed for {key}: {e}"));
                        unsafe {
                            let _ = DestroyWindow(hwnd);
                        }
                    }
                }
            }
        }
        self.apply_monitor_states_to_hosts();
        self.sync_playlist_timer();
        self.release_webview_env_if_unused();
        info!(
            hosts = self.wallpaper_hosts.len(),
            mode = self.desktop_mode.as_str(),
            "Rebuilt wallpaper hosts"
        );
    }

    fn resolve_renderer_url_and_builtin(&self, item: &WallpaperItem) -> (String, Option<String>) {
        match item.kind {
            WallpaperKind::Builtin => {
                let name = item
                    .source
                    .trim_start_matches("builtin://")
                    .to_string();
                (String::new(), Some(name))
            }
            WallpaperKind::WebUrl => (item.source.clone(), None),
            WallpaperKind::Html => {
                match self.server.mount_html_file(Path::new(&item.source)) {
                    Ok(url) => (url, None),
                    Err(e) => {
                        warn!("Failed to mount HTML wallpaper {}: {e}", item.source);
                        (self.server.media_url(&item.source), None)
                    }
                }
            }
            WallpaperKind::Video | WallpaperKind::AnimatedImage | WallpaperKind::Image => {
                (self.server.media_url(&item.source), None)
            }
        }
    }

    fn video_power_mode_for_monitor_str(&self, host_key: &str) -> String {
        match self.config.performance.effective_video_power_mode(host_key) {
            config::VideoPowerMode::DirectOverlay => "direct_overlay",
            config::VideoPowerMode::ThrottledCanvas => "throttled_canvas",
        }
        .to_string()
    }

    fn should_sample_monitor(&self, _host_key: &str) -> bool {
        // Color Sync is shelved for a future Beta release; skip GPU->CPU readbacks.
        false
    }

    fn set_ui_visible(&mut self, visible: bool) {
        self.ui_visible = visible;
        unsafe {
            if visible {
                let _ = SetTimer(Some(self.control_hwnd), TIMER_TELEMETRY, 1000, None);
            } else {
                let _ = KillTimer(Some(self.control_hwnd), TIMER_TELEMETRY);
            }
        }
        if let Some(ref eng) = self.native_engine {
            eng.set_telemetry_enabled(visible);
        }
        for host in &self.wallpaper_hosts {
            if host.ready {
                if let WallpaperBackend::WebView(ref panel) = host.backend {
                    panel.post_json(&RendererCommand::SetTelemetry { enabled: visible });
                }
            }
        }
        if visible {
            self.send_telemetry_update();
        }
    }

    fn build_telemetry_snapshot(&self) -> telemetry::TelemetrySnapshot {
        let memory = telemetry::sample_process_tree_memory();
        let any_native = self
            .wallpaper_hosts
            .iter()
            .any(|h| matches!(h.backend, WallpaperBackend::Native));
        let any_wv = self
            .wallpaper_hosts
            .iter()
            .any(|h| matches!(h.backend, WallpaperBackend::WebView(_)));
        let gpu_decode_mode = if any_native {
            if let Some(ref eng) = self.native_engine {
                let kind_label = if any_wv {
                    "Hybrid Native D3D11 + WebView2"
                } else if eng.is_hardware_gpu() {
                    "Native D3D11 + Media Foundation"
                } else {
                    "Native D3D11 (WARP Software)"
                };
                format!("{kind_label} · {}", eng.adapter_description())
            } else {
                telemetry::describe_gpu_decode_mode(
                    self.config.performance.hardware_acceleration,
                    self.config.performance.video_power_mode,
                    self.config.performance.fps_cap,
                    false,
                )
            }
        } else {
            telemetry::describe_gpu_decode_mode(
                self.config.performance.hardware_acceleration,
                self.config.performance.video_power_mode,
                self.config.performance.fps_cap,
                false,
            )
        };
        let monitors = self
            .monitors
            .iter()
            .map(|m| {
                let run_state = self
                    .monitor_states
                    .get(&m.id)
                    .cloned()
                    .unwrap_or_default();
                let tel_key = if self.config.monitor_layout_mode == MonitorLayoutMode::Span {
                    SPAN_KEY
                } else {
                    m.id.as_str()
                };
                let (fps, resolution, kind) = self
                    .renderer_telemetry
                    .get(tel_key)
                    .cloned()
                    .unwrap_or_else(|| (0.0, format!("{}x{}", m.width, m.height), "builtin".to_string()));
                telemetry::MonitorTelemetry {
                    monitor_id: m.id.clone(),
                    fps: if matches!(run_state.state, PlaybackState::Paused | PlaybackState::Hibernated) {
                        0.0
                    } else {
                        fps
                    },
                    fps_cap: self.config.performance.effective_fps_cap(tel_key),
                    resolution,
                    kind,
                    state: run_state.state,
                    reason: run_state.reason,
                }
            })
            .collect();

        telemetry::TelemetrySnapshot {
            memory,
            gpu_decode_mode,
            hardware_acceleration: self.config.performance.hardware_acceleration,
            monitors,
        }
    }

    fn send_telemetry_update(&self) {
        if !self.ui_visible {
            return;
        }
        if let Some(cp) = &self.control_panel {
            cp.post_json(&serde_json::json!({
                "event": "telemetry_updated",
                "telemetry": self.build_telemetry_snapshot(),
            }));
        }
    }

    fn push_wallpaper_to_host(&mut self, host_idx: usize) {
        let Some(host_key) = self.wallpaper_hosts.get(host_idx).map(|h| h.key.clone()) else {
            return;
        };
        let (assign, item) = self.config.wallpaper_for_monitor(&host_key);
        let fallback = self.native_fallback_sources.contains(&item.source);
        let want_native =
            self.native_engine.is_some() && native_renderer::should_use_native(item.kind, fallback);

        let is_currently_native = matches!(
            self.wallpaper_hosts[host_idx].backend,
            WallpaperBackend::Native
        );

        // Hot-swap backend per monitor if needed!
        if want_native != is_currently_native {
            let hwnd = self.wallpaper_hosts[host_idx].hwnd;
            let width = self.wallpaper_hosts[host_idx].width;
            let height = self.wallpaper_hosts[host_idx].height;
            if want_native {
                // Switch WebView2 -> Native D3D11 (frees WebView2 memory!).
                self.wallpaper_hosts[host_idx].backend = WallpaperBackend::Native;
                self.wallpaper_hosts[host_idx].ready = true;
                self.wallpaper_hosts[host_idx].last_state = PlaybackState::Playing;
                if let Some(ref eng) = self.native_engine {
                    eng.attach_surface(host_key.clone(), hwnd, width, height);
                    eng.set_telemetry_enabled(self.ui_visible);
                }
                self.release_webview_env_if_unused();
            } else {
                // Switch Native D3D11 -> WebView2 (HTML/Web URL/GIF/fallback codec).
                if let Some(ref eng) = self.native_engine {
                    eng.remove_surface_sync(&host_key);
                }
                match self.create_webview_host_panel(&host_key, hwnd) {
                    Ok(panel) => {
                        self.wallpaper_hosts[host_idx].backend = WallpaperBackend::WebView(panel);
                        self.wallpaper_hosts[host_idx].ready = false;
                        self.wallpaper_hosts[host_idx].last_state = PlaybackState::Playing;
                        return; // Will push once RendererMessage::Ready arrives.
                    }
                    Err(e) => {
                        error!("Failed to switch {host_key} to WebView2: {e:#}");
                        // The old swapchain was already detached. Recreate a
                        // usable native surface for subsequent assignments.
                        if let Some(eng) = &self.native_engine {
                            eng.attach_surface(host_key.clone(), hwnd, width, height);
                        }
                        self.release_webview_env_if_unused();
                        self.send_toast("error", &format!("WebView2 fallback failed: {e}"));
                        return;
                    }
                }
            }
        }

        let game_muted = self.wallpaper_hosts[host_idx].last_state == PlaybackState::Muted;
        // A load resets the renderer's audio and frame cap. Reapply Game Mode
        // even if the desired state did not change during the switch.
        self.wallpaper_hosts[host_idx].last_state = PlaybackState::Playing;
        let (url, builtin_name) = self.resolve_renderer_url_and_builtin(&item);
        let (muted, volume) = compute_effective_audio(
            self.config.performance.mute_all_audio,
            self.config.performance.global_volume,
            assign.muted,
            assign.volume,
        );
        let muted = muted || game_muted;
        let fps_cap = self.config.performance.effective_fps_cap(&host_key);
        let resolution_scale = self.config.performance.effective_resolution_scale(&host_key);

        match &self.wallpaper_hosts[host_idx].backend {
            WallpaperBackend::Native => {
                if let Some(ref eng) = self.native_engine {
                    eng.load(
                        &host_key,
                        native_renderer::NativeLoadSpec {
                            kind: item.kind,
                            source: item.source.clone(),
                            builtin_name,
                            fit: assign.fit,
                            speed: assign.speed,
                            muted,
                            volume,
                            ken_burns: assign.ken_burns,
                            fps_cap,
                            resolution_scale,
                        },
                    );
                }
            }
            WallpaperBackend::WebView(ref panel) => {
                let fit = fit_mode_str(assign.fit).to_string();
                panel.set_muted(muted);
                let cmd = RendererCommand::LoadWallpaper {
                    kind: item.kind,
                    url,
                    builtin_name,
                    fit,
                    speed: assign.speed,
                    muted,
                    volume,
                    ken_burns: assign.ken_burns,
                    fps_cap,
                    resolution_scale,
                    video_power_mode: self.video_power_mode_for_monitor_str(&host_key),
                    color_interval_ms: self.config.color_sync.interval_ms,
                    color_sampling_enabled: self.should_sample_monitor(&host_key),
                };
                panel.post_json(&cmd);
            }
        }
    }

    fn push_wallpaper_to_all_hosts(&mut self) {
        let len = self.wallpaper_hosts.len();
        for i in 0..len {
            self.push_wallpaper_to_host(i);
        }
    }

    fn push_wallpaper_for_target(&mut self, key: &str) {
        if self.config.monitor_layout_mode == MonitorLayoutMode::PerMonitor {
            if let Some(idx) = self.wallpaper_hosts.iter().position(|h| h.key == key) {
                self.push_wallpaper_to_host(idx);
                self.apply_monitor_states_to_hosts();
            }
        } else {
            self.push_wallpaper_to_all_hosts();
            self.apply_monitor_states_to_hosts();
        }
    }

    fn apply_monitor_states_to_hosts(&mut self) {
        let reduced_fps = self.config.game_mode.reduced_fps;
        let mute_all = self.config.performance.mute_all_audio;
        let global_vol = self.config.performance.global_volume;

        let mut any_paused_or_hibernated = false;
        for host in &mut self.wallpaper_hosts {
            let desired = if self.config.monitor_layout_mode == MonitorLayoutMode::Span {
                // In Span mode, use the most severe state across monitors (or primary).
                self.monitor_states
                    .values()
                    .map(|s| s.state)
                    .max_by_key(|s| match s {
                        PlaybackState::Playing => 0,
                        PlaybackState::Muted => 1,
                        PlaybackState::ReducedFps => 2,
                        PlaybackState::Paused => 3,
                        PlaybackState::Hibernated => 4,
                    })
                    .unwrap_or(PlaybackState::Playing)
            } else {
                self.monitor_states
                    .get(&host.key)
                    .map(|s| s.state)
                    .unwrap_or(PlaybackState::Playing)
            };

            if desired == host.last_state {
                continue;
            }
            host.last_state = desired;
            let assign = self.config.assignment_for_monitor(&host.key);
            let (normal_muted, normal_vol) = compute_effective_audio(
                mute_all,
                global_vol,
                assign.muted,
                assign.volume,
            );

            match &mut host.backend {
                WallpaperBackend::Native => {
                    if let Some(ref eng) = self.native_engine {
                        match desired {
                            PlaybackState::Playing => {
                                let normal_fps = self.config.performance.effective_fps_cap(&host.key);
                                eng.set_paused(&host.key, false);
                                eng.set_fps_cap(&host.key, normal_fps);
                                eng.set_audio(&host.key, normal_muted, normal_vol);
                            }
                            PlaybackState::Paused | PlaybackState::Hibernated => {
                                eng.set_paused(&host.key, true);
                                any_paused_or_hibernated = true;
                            }
                            PlaybackState::Muted => {
                                eng.set_paused(&host.key, false);
                                eng.set_audio(&host.key, true, 0);
                                eng.set_fps_cap(&host.key, self.config.performance.effective_fps_cap(&host.key));
                            }
                            PlaybackState::ReducedFps => {
                                eng.set_paused(&host.key, false);
                                eng.set_fps_cap(&host.key, reduced_fps);
                                eng.set_audio(&host.key, normal_muted, normal_vol);
                            }
                        }
                    }
                }
                WallpaperBackend::WebView(ref mut panel) => match desired {
                    PlaybackState::Playing => {
                        let normal_fps = self.config.performance.effective_fps_cap(&host.key);
                        panel.set_suspended(false);
                        panel.set_low_memory_mode(false);
                        panel.set_muted(normal_muted);
                        panel.post_json(&RendererCommand::Resume);
                        panel
                            .post_json(&RendererCommand::SetFpsLimit { fps_cap: normal_fps });
                        panel.post_json(&RendererCommand::SetAudio {
                            muted: normal_muted,
                            volume: normal_vol,
                        });
                    }
                    PlaybackState::Paused => {
                        panel.set_suspended(false);
                        panel.set_low_memory_mode(true);
                        panel.post_json(&RendererCommand::Pause);
                        any_paused_or_hibernated = true;
                    }
                    PlaybackState::Hibernated => {
                        panel.post_json(&RendererCommand::Pause);
                        panel.set_suspended(true);
                        any_paused_or_hibernated = true;
                    }
                    PlaybackState::Muted => {
                        panel.set_suspended(false);
                        panel.set_low_memory_mode(false);
                        panel.set_muted(true);
                        panel.post_json(&RendererCommand::SetFpsLimit {
                            fps_cap: self.config.performance.effective_fps_cap(&host.key),
                        });
                        panel.post_json(&RendererCommand::Resume);
                        panel
                            .post_json(&RendererCommand::SetAudio { muted: true, volume: 0 });
                    }
                    PlaybackState::ReducedFps => {
                        panel.set_suspended(false);
                        panel.set_low_memory_mode(false);
                        panel.set_muted(normal_muted);
                        panel.post_json(&RendererCommand::Resume);
                        panel.post_json(&RendererCommand::SetAudio { muted: normal_muted, volume: normal_vol });
                        panel.post_json(&RendererCommand::SetFpsLimit {
                            fps_cap: reduced_fps,
                        });
                    }
                },
            }
        }
        if any_paused_or_hibernated {
            telemetry::trim_process_tree_working_sets();
        }
    }

    fn handle_color_sample(&mut self, monitor_id: String, primary: [u8; 3], secondary: [u8; 3], luminance: f32) {
        let wanted = self
            .config
            .color_sync
            .source_monitor_id
            .as_deref()
            .or_else(|| self.monitors.first().map(|m| m.id.as_str()));

        if self.config.monitor_layout_mode != MonitorLayoutMode::Span {
            if let Some(w) = wanted {
                if monitor_id != w {
                    return;
                }
            }
        }

        let pal = build_live_palette(primary, secondary, Some(luminance));
        let threshold = self.config.color_sync.color_distance_threshold as f32;
        let should_apply = match self.last_applied_rgb {
            None => true,
            Some(prev) => color_distance(prev, pal.primary) >= threshold,
        };
        self.palette = Some(pal.clone());

        if let Some(cp) = &self.control_panel {
            cp.post_json(&serde_json::json!({
                "event": "palette_updated",
                "palette": pal.to_snapshot(Some(monitor_id.clone())),
            }));
        }

        if should_apply {
            self.last_applied_rgb = Some(pal.primary);
            if self.config.color_sync.enabled {
                if let Err(e) = color_sync::apply_windows_accent(
                    &pal,
                    &self.config.color_sync,
                    &mut self.last_is_dark,
                ) {
                    warn!("Color sync failed: {e}");
                }
            }
        }
    }

    fn send_toast(&self, level: &str, message: &str) {
        if let Some(cp) = &self.control_panel {
            cp.post_json(&serde_json::json!({
                "event": "toast",
                "level": level,
                "message": message,
            }));
        }
    }

    fn send_state_snapshot(&self) {
        compact::changed(self);
        let Some(cp) = &self.control_panel else {
            return;
        };

        let monitors_snap: Vec<MonitorSnapshot> = self
            .monitors
            .iter()
            .map(|m| {
                let assignment = self.config.assignment_for_monitor(&m.id);
                let run_state = self
                    .monitor_states
                    .get(&m.id)
                    .cloned()
                    .unwrap_or_default();
                MonitorSnapshot {
                    id: m.id.clone(),
                    friendly_name: m.friendly_name.clone(),
                    index: m.index,
                    is_primary: m.is_primary,
                    x: m.x,
                    y: m.y,
                    width: m.width,
                    height: m.height,
                    scale_percent: m.scale_percent,
                    assignment,
                    run_state,
                    manually_paused: self.manual_pause_all
                        || self.manual_paused_monitors.contains(&m.id),
                }
            })
            .collect();

        let palette_snap = self.palette.as_ref().map(|p| {
            p.to_snapshot(self.config.color_sync.source_monitor_id.clone())
        });

        let mut cfg_snap = self.config.clone();
        for item in &mut cfg_snap.library {
            item.has_thumbnail = config::thumbnail_path(&item.id)
                .map(|p| p.exists())
                .unwrap_or(false);
        }

        let (crash_log_count, latest_crash_log) = crash_log::count_crash_logs();
        let diagnostics = DiagnosticsSnapshot {
            desktop_mode: self.desktop_mode.as_str().to_string(),
            server_port: self.server.port,
            manual_pause_all: self.is_all_manually_paused(),
            manual_paused_monitors: self.manual_paused_monitors.iter().cloned().collect(),
            power_on_battery: self.power_state.on_battery,
            power_saver_active: self.power_state.power_saver,
            session_locked: self.session_locked,
            running_processes: self.running_processes.clone(),
            active_monitor_states: self.monitor_states.clone(),
            last_error: self.last_error.clone(),
            crash_log_count,
            latest_crash_log,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            github_repo_url: feedback::GITHUB_REPO_URL.to_string(),
            feedback_direct_configured: feedback::is_direct_feedback_configured(),
            feedback_uploads: feedback::uploads_enabled(),
        };

        let telemetry_snap = self.build_telemetry_snapshot();
        let yt_tools = youtube::detect_tools(self.yt_tools_busy, &self.yt_tools_log);

        cp.post_json(&serde_json::json!({
            "event": "state_snapshot",
            "config": cfg_snap,
            "monitors": monitors_snap,
            "palette": palette_snap,
            "telemetry": telemetry_snap,
            "youtube_tools": yt_tools,
            "youtube_progress": self.yt_progress,
            "diagnostics": diagnostics,
        }));
    }

    fn display_menus(&self, tr: bool) -> Vec<tray::DisplayMenu> {
        let mut displays = Vec::new();
        for monitor in &self.monitors {
            let key = self.target_key(&monitor.id);
            let title = match key {
                ALL_KEY | SPAN_KEY => if tr { "Tüm ekranlar" } else { "All displays" }.to_owned(),
                _ => format!("{} · {}", monitor.index + 1, monitor.friendly_name),
            };
            let mut actions = Vec::new();
            if let Some(p) = self.config.playlists.get(key).filter(|p| p.ids.len() >= 2) {
                let mut toggled = p.clone();
                toggled.enabled = !p.enabled;
                toggled.reset();
                actions.push((if tr { "Otomatik değiştir" } else { "Auto-rotate" }.into(), p.enabled,
                    UiCommand::SetPlaylist { target_monitor_id: key.into(), playlist: toggled }));
                actions.push((if tr { "Sıradaki" } else { "Next wallpaper" }.into(), false,
                    UiCommand::NextWallpaper { target_monitor_id: key.into() }));
            }
            let current = self.config.assignment_for_monitor(key);
            for item in &self.config.library {
                actions.push((item.name.clone(), item.id == current.wallpaper_id,
                    UiCommand::AssignWallpaper {
                        target_monitor_id: key.into(), wallpaper_id: item.id.clone()
                    }));
            }
            displays.push(tray::DisplayMenu { title, actions });
            if self.config.monitor_layout_mode != MonitorLayoutMode::PerMonitor { break; }
        }
        displays
    }

    fn sync_playlist_timer(&mut self) {
        let enabled = self.wallpaper_hosts.iter().any(|host| {
            let key = self.target_key(&host.key);
            self.config.playlists.get(key).is_some_and(|p| p.enabled)
        });
        if enabled == self.playlist_timer_running { return; }
        unsafe {
            if enabled {
                self.playlist_timer_running = SetTimer(Some(self.control_hwnd), TIMER_PLAYLIST, 1000, None) != 0;
            } else {
                let _ = KillTimer(Some(self.control_hwnd), TIMER_PLAYLIST);
                self.playlist_timer_running = false;
            }
        }
    }

    fn target_key<'a>(&self, monitor: &'a str) -> &'a str {
        match self.config.monitor_layout_mode {
            MonitorLayoutMode::Span => SPAN_KEY,
            MonitorLayoutMode::Duplicate => ALL_KEY,
            MonitorLayoutMode::PerMonitor => monitor,
        }
    }

    fn tick_playlists(&mut self) {
        // Duplicate has multiple surfaces but a single clock and assignment.
        let mut targets = HashMap::new();
        for host in &self.wallpaper_hosts {
            let key = self.target_key(&host.key);
            let paused = !host.ready || matches!(host.last_state, PlaybackState::Paused | PlaybackState::Hibernated);
            *targets.entry(key.to_owned()).or_insert(true) &= paused;
        }
        for (key, paused) in targets {
            if self.config.playlists.get_mut(&key).is_some_and(|p| p.tick(paused)) {
                self.advance_playlist(&key);
            }
        }
    }

    fn advance_playlist(&mut self, key: &str) {
        let Some(id) = self.config.next_wallpaper(key) else { return };
        let mut assignment = self.config.assignment_for_monitor(key);
        assignment.wallpaper_id = id;
        self.config.monitor_assignments.insert(key.to_owned(), assignment.clone());
        if let Some(p) = self.config.playlists.get_mut(key) { p.reset(); }
        self.push_wallpaper_for_target(key);
        compact::changed(self);
        if let Some(cp) = &self.control_panel {
            cp.post_json(&serde_json::json!({
                "event": "playlist_advanced", "key": key, "assignment": assignment,
            }));
        }
    }

    fn save_config(&mut self) {
        self.config.sanitize();
        self.sync_playlist_timer();
        if let Err(e) = self.config.save() {
            warn!("Failed to save config: {e}");
            self.last_error = Some(format!("Config save failed: {e}"));
        }
    }

    fn drain_events(&mut self) {
        let pending: Vec<AppEvent> = self.event_rx.try_iter().collect();
        for ev in pending {
            match ev {
                AppEvent::UiCmd(cmd) => self.handle_ui_command(cmd),
                AppEvent::RendererMsg(rm) => self.handle_renderer_msg(rm),
                AppEvent::GameModeUpdate(states, power) => {
                    self.monitor_states = states;
                    self.power_state = power;
                    self.apply_monitor_states_to_hosts();
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "monitor_states_updated",
                            "states": self.monitor_states,
                        }));
                    }
                    self.update_tray_tooltip();
                }
                AppEvent::YoutubeToolsLog { line, running } => {
                    self.yt_tools_busy = running;
                    if !line.is_empty() {
                        self.yt_tools_log.push(line.clone());
                        if self.yt_tools_log.len() > 250 {
                            self.yt_tools_log.remove(0);
                        }
                    }
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "youtube_tools_log",
                            "line": line,
                            "running": running,
                        }));
                    }
                    if !running {
                        let yt_tools = youtube::detect_tools(false, &self.yt_tools_log);
                        if let Some(cp) = &self.control_panel {
                            cp.post_json(&serde_json::json!({
                                "event": "youtube_tools_updated",
                                "youtube_tools": yt_tools,
                            }));
                        }
                    }
                }
                AppEvent::YoutubeMetadataResult(res) => {
                    if let Some(cp) = &self.control_panel {
                        match res {
                            Ok(meta) => cp.post_json(&serde_json::json!({
                                "event": "youtube_metadata",
                                "ok": true,
                                "metadata": meta,
                            })),
                            Err(err) => cp.post_json(&serde_json::json!({
                                "event": "youtube_metadata",
                                "ok": false,
                                "error": err,
                            })),
                        }
                    }
                }
                AppEvent::YoutubeDownloadProgress(prog) => {
                    self.yt_progress = prog.clone();
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "youtube_progress",
                            "progress": prog,
                        }));
                    }
                }
                AppEvent::YoutubeDownloadFinished {
                    result,
                    auto_assign_monitor_id,
                } => match result {
                    Ok((path, title)) => {
                        let item = WallpaperItem {
                            id: make_item_id(&path),
                            name: title.clone(),
                            source: path,
                            kind: WallpaperKind::Video,
                            accent_hint: "#38bdf8".to_string(),
                            created_at: now_unix_secs(),
                            has_thumbnail: false,
                            managed_file: true,
                        };
                        let new_id = item.id.clone();
                        self.config.library.push(item);

                        let mut assigned_key: Option<String> = None;
                        if let Some(target_mon) = auto_assign_monitor_id {
                            let key = match self.config.monitor_layout_mode {
                                MonitorLayoutMode::Span => SPAN_KEY.to_string(),
                                MonitorLayoutMode::Duplicate => ALL_KEY.to_string(),
                                MonitorLayoutMode::PerMonitor => target_mon,
                            };
                            let entry = self.config.monitor_assignments.entry(key.clone()).or_default();
                            entry.wallpaper_id = new_id.clone();
                            if let Some(p) = self.config.playlists.get_mut(&key) { p.enabled = false; }
                            assigned_key = Some(key);
                        }

                        self.save_config();
                        if let Some(ref key) = assigned_key {
                            self.push_wallpaper_for_target(key);
                        }
                        self.yt_progress = YoutubeJobProgress {
                            running: false,
                            stage: "done".to_string(),
                            percent: 100.0,
                            speed: String::new(),
                            eta: String::new(),
                            message: format!("Added \"{title}\" to Library!"),
                            wallpaper_id: Some(new_id.clone()),
                        };
                        if let Some(cp) = &self.control_panel {
                            cp.post_json(&serde_json::json!({
                                "event": "youtube_download_complete",
                                "wallpaper_id": new_id,
                                "title": title,
                            }));
                        }
                        self.send_toast("success", &format!("YouTube wallpaper ready: {title}"));
                        self.send_state_snapshot();
                    }
                    Err(err) => {
                        let cancelled = err.to_ascii_lowercase().contains("cancel");
                        self.yt_progress = YoutubeJobProgress {
                            running: false,
                            stage: if cancelled { "cancelled" } else { "error" }.to_string(),
                            percent: 0.0,
                            speed: String::new(),
                            eta: String::new(),
                            message: err.clone(),
                            wallpaper_id: None,
                        };
                        if let Some(cp) = &self.control_panel {
                            cp.post_json(&serde_json::json!({
                                "event": "youtube_progress",
                                "progress": self.yt_progress,
                            }));
                        }
                        self.send_toast(
                            if cancelled { "info" } else { "error" },
                            &format!("YouTube import: {err}"),
                        );
                        self.send_state_snapshot();
                    }
                },
                AppEvent::FeedbackSendResult(outcome) => {
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "feedback_send_result",
                            "ok": outcome.ok,
                            "message": outcome.message,
                            "needs_setup": outcome.needs_setup,
                        }));
                    }
                }
                AppEvent::UpdateCheckResult(result) => {
                    self.update_checking = false;
                    self.last_update = Some((std::time::Instant::now(), result.clone()));
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "update_check_result",
                            "result": result,
                        }));
                    }
                }
                AppEvent::UpdateInstallStatus {
                    stage,
                    message,
                    ok,
                    should_quit,
                } => {
                    self.update_installing = ok;
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "update_install_status",
                            "stage": stage,
                            "message": message,
                            "ok": ok,
                        }));
                    }
                    if !ok {
                        self.send_toast("error", &message);
                    }
                    if should_quit {
                        self.quitting = true;
                        unsafe {
                            PostQuitMessage(0);
                        }
                    }
                }
                AppEvent::NativeEv(ev) => match ev {
                    native_renderer::NativeEvent::Telemetry {
                        monitor_id,
                        fps,
                        resolution,
                        kind,
                    } => {
                        self.renderer_telemetry
                            .insert(monitor_id, (fps, resolution, kind));
                    }
                    native_renderer::NativeEvent::FallbackToWebView {
                        monitor_id,
                        source,
                        reason,
                    } => {
                        warn!(monitor = %monitor_id, %source, %reason, "Switching monitor to WebView2 fallback");
                        if self.config.wallpaper_for_monitor(&monitor_id).1.source != source {
                            continue;
                        }
                        self.native_fallback_sources.insert(source);
                        if let Some(idx) = self.wallpaper_hosts.iter().position(|h| h.key == monitor_id) {
                            self.push_wallpaper_to_host(idx);
                        }
                        self.send_toast(
                            "info",
                            &format!("Using WebView2 compatibility renderer on {monitor_id}."),
                        );
                    }
                    native_renderer::NativeEvent::AudioStatus {
                        monitor_id: _,
                        playing_audio,
                        note,
                    } => {
                        self.send_toast(if playing_audio { "success" } else { "warning" }, &note);
                    }
                },
            }
        }
    }

    fn update_tray_tooltip(&self) {
        if let Some(tray) = &self.tray {
            let active = self
                .monitor_states
                .values()
                .filter(|s| s.state == PlaybackState::Playing)
                .count();
            let total = self.monitors.len().max(1);
            let is_tr = self.config.general.language.eq_ignore_ascii_case("tr");
            let tip = match (is_tr, self.is_all_manually_paused()) {
                (true, true) => "Wallpaperio — Duraklatıldı".to_string(),
                (true, false) => format!("Wallpaperio — {active}/{total} ekran oynatılıyor"),
                (false, true) => "Wallpaperio — Paused".to_string(),
                (false, false) => format!("Wallpaperio — {active}/{total} monitors playing"),
            };
            tray.update_tooltip(&tip);
        }
    }

    fn handle_renderer_msg(&mut self, msg: RendererMessage) {
        match msg {
            RendererMessage::Ready { monitor_id } => {
                if let Some(idx) = self.wallpaper_hosts.iter().position(|h| h.key == monitor_id) {
                    self.wallpaper_hosts[idx].ready = true;
                    self.push_wallpaper_to_host(idx);
                    if let WallpaperBackend::WebView(ref panel) = self.wallpaper_hosts[idx].backend {
                        panel.post_json(&RendererCommand::SetTelemetry {
                            enabled: self.ui_visible,
                        });
                    }
                    self.wallpaper_hosts[idx].last_state = PlaybackState::Playing;
                    self.apply_monitor_states_to_hosts();
                }
            }
            RendererMessage::ColorSample {
                monitor_id,
                primary,
                secondary,
                luminance,
            } => {
                self.handle_color_sample(monitor_id, primary, secondary, luminance);
            }
            RendererMessage::MediaError {
                monitor_id,
                message,
            } => {
                warn!(monitor = %monitor_id, "Renderer media error: {message}");
                self.send_toast("error", &format!("Media error on {monitor_id}: {message}"));
            }
            RendererMessage::AudioStatus {
                monitor_id,
                playing_audio,
                note,
            } => {
                if !note.is_empty() {
                    if playing_audio {
                        info!(monitor = %monitor_id, "Audio status: {note}");
                        self.send_toast("success", &note);
                    } else {
                        warn!(monitor = %monitor_id, "Audio warning: {note}");
                        self.send_toast("warning", &note);
                    }
                }
            }
            RendererMessage::Telemetry {
                monitor_id,
                fps,
                resolution,
                kind,
            } => {
                self.renderer_telemetry
                    .insert(monitor_id, (fps, resolution, kind));
            }
        }
    }

    fn handle_ui_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::RequestState => {
                self.running_processes = list_running_processes();
                self.send_state_snapshot();
                if self.last_update.as_ref().is_none_or(|(when, _)| when.elapsed().as_secs() >= 86400) {
                    self.handle_ui_command(UiCommand::CheckForUpdates);
                } else if let (Some(panel), Some((_, result))) = (&self.control_panel, &self.last_update) {
                    panel.post_json(&serde_json::json!({
                        "event": "update_check_result", "result": result,
                    }));
                }
            }
            UiCommand::PickMediaFile => {
                if let Some(path) = pick_wallpaper_file(self.control_hwnd) {
                    self.add_wallpaper_source(path, None, None);
                }
            }
            UiCommand::AddWallpaperSource { source, name, kind } => {
                self.add_wallpaper_source(source, name, kind);
            }
            UiCommand::RemoveWallpaper { id } => {
                if id.starts_with("builtin-") {
                    self.send_toast("warning", "Built-in shaders cannot be removed.");
                    return;
                }
                let removed_managed = self
                    .config
                    .library
                    .iter()
                    .find(|w| w.id == id && w.managed_file)
                    .map(|w| w.source.clone());
                config::delete_thumbnail(&id);
                self.config.library.retain(|w| w.id != id);
                if let Some(path) = removed_managed {
                    if self.config.general.delete_downloaded_file_on_remove {
                        if config::delete_managed_download(&path) {
                            info!("Deleted managed download: {path}");
                        }
                    }
                }
                let affected: Vec<_> = self.wallpaper_hosts.iter().enumerate()
                    .filter(|(_, host)| self.config.assignment_for_monitor(&host.key).wallpaper_id == id)
                    .map(|(index, _)| index).collect();
                for assign in self.config.monitor_assignments.values_mut() {
                    if assign.wallpaper_id == id {
                        assign.wallpaper_id = "builtin-aurora".to_string();
                    }
                }
                self.save_config();
                for index in affected { self.push_wallpaper_to_host(index); }
                self.apply_monitor_states_to_hosts();
                telemetry::trim_process_tree_working_sets();
                self.send_toast("info", "Wallpaper removed from library.");
                self.send_state_snapshot();
            }
            UiCommand::SetPlaylist { target_monitor_id, playlist } => {
                let key = self.target_key(&target_monitor_id).to_owned();
                self.config.playlists.insert(key.clone(), playlist);
                self.config.sanitize();
                if let Some(p) = self.config.playlists.get(&key) {
                    let current = self.config.assignment_for_monitor(&key).wallpaper_id;
                    if p.enabled && !p.ids.contains(&current) {
                        self.advance_playlist(&key);
                    }
                }
                self.save_config();
                self.send_state_snapshot();
            }
            UiCommand::NextWallpaper { target_monitor_id } => {
                self.advance_playlist(self.target_key(&target_monitor_id));
            }
            UiCommand::AssignWallpaper {
                target_monitor_id,
                wallpaper_id,
            } => {
                if self.config.find_wallpaper(&wallpaper_id).is_none() { return; }
                let key = self.target_key(&target_monitor_id).to_owned();
                let entry = self
                    .config
                    .monitor_assignments
                    .entry(key.clone())
                    .or_default();
                entry.wallpaper_id = wallpaper_id;
                if let Some(p) = self.config.playlists.get_mut(&key) {
                    p.reset();
                    p.enabled &= p.ids.contains(&entry.wallpaper_id);
                }
                self.save_config();
                self.push_wallpaper_for_target(&key);
                self.last_applied_rgb = None;
                self.send_toast("success", "Wallpaper applied.");
                self.send_state_snapshot();
            }
            UiCommand::UpdateMonitorOptions {
                monitor_id,
                mut options,
            } => {
                let key = match self.config.monitor_layout_mode {
                    MonitorLayoutMode::Span => SPAN_KEY.to_string(),
                    MonitorLayoutMode::Duplicate => ALL_KEY.to_string(),
                    MonitorLayoutMode::PerMonitor => monitor_id,
                };
                let prev = self.config.monitor_assignments.get(&key).cloned();
                let wp_changed = prev
                    .as_ref()
                    .map(|p| p.wallpaper_id != options.wallpaper_id)
                    .unwrap_or(true);
                let prev_volume = prev.as_ref().map(|p| p.volume).unwrap_or(0);
                let auto_unmuted_master = normalize_monitor_audio_change(
                    &mut options,
                    prev_volume,
                    &mut self.config.performance,
                );
                if auto_unmuted_master {
                    self.send_toast("info", "Master audio enabled so video sound can play.");
                }

                self.config.monitor_assignments.insert(key.clone(), options.clone());
                self.save_config();

                if wp_changed {
                    self.push_wallpaper_for_target(&key);
                } else {
                    let (muted, volume) = compute_effective_audio(
                        self.config.performance.mute_all_audio,
                        self.config.performance.global_volume,
                        options.muted,
                        options.volume,
                    );
                    let fit = fit_mode_str(options.fit).to_string();
                    for host in &self.wallpaper_hosts {
                        if !host.ready {
                            continue;
                        }
                        if self.config.monitor_layout_mode == MonitorLayoutMode::PerMonitor
                            && host.key != key
                        {
                            continue;
                        }
                        let muted = muted || host.last_state == PlaybackState::Muted;
                        match &host.backend {
                            WallpaperBackend::Native => {
                                if let Some(ref eng) = self.native_engine {
                                    eng.set_audio(&host.key, muted, volume);
                                    eng.set_speed(&host.key, options.speed);
                                    eng.set_fit(&host.key, options.fit, options.ken_burns);
                                }
                            }
                            WallpaperBackend::WebView(ref panel) => {
                                panel.set_muted(muted);
                                panel.post_json(&RendererCommand::SetAudio { muted, volume });
                                panel.post_json(&RendererCommand::SetSpeed {
                                    speed: options.speed,
                                });
                                panel.post_json(&RendererCommand::SetFit {
                                    fit: fit.clone(),
                                    ken_burns: options.ken_burns,
                                });
                            }
                        }
                    }
                }
                self.send_state_snapshot();
            }
            UiCommand::SetLayoutMode { mode } => {
                self.config.monitor_layout_mode = mode;
                self.save_config();
                self.rebuild_wallpaper_hosts();
                self.send_toast("info", "Monitor layout mode updated.");
                self.send_state_snapshot();
            }
            UiCommand::SetManualPauseAll { paused } => {
                self.manual_pause_all = paused;
                self.manual_paused_monitors.clear();
                self.sync_shared_gm();
                self.evaluate_and_apply_monitor_states_now();
                self.send_state_snapshot();
            }
            UiCommand::SetManualPauseMonitor { monitor_id, paused } => {
                if self.config.monitor_layout_mode == MonitorLayoutMode::Span
                    || monitor_id == SPAN_KEY
                {
                    self.manual_pause_all = paused;
                    self.manual_paused_monitors.clear();
                } else if paused {
                    self.manual_paused_monitors.insert(monitor_id);
                } else if self.manual_pause_all {
                    self.manual_pause_all = false;
                    self.manual_paused_monitors.clear();
                    for m in &self.monitors {
                        if m.id != monitor_id {
                            self.manual_paused_monitors.insert(m.id.clone());
                        }
                    }
                } else {
                    self.manual_paused_monitors.remove(&monitor_id);
                }
                self.sync_shared_gm();
                self.evaluate_and_apply_monitor_states_now();
                self.send_state_snapshot();
            }
            UiCommand::UpdateGeneral { general } => {
                let startup_changed =
                    general.start_with_windows != self.config.general.start_with_windows;
                self.config.general = general;
                if startup_changed {
                    let _ = set_start_with_windows(self.config.general.start_with_windows);
                }
                self.save_config();
                self.sync_shared_gm();
                self.update_tray_tooltip();
                self.send_toast("success", "General settings saved.");
                self.send_state_snapshot();
            }
            UiCommand::ApplyPerformancePreset { preset } => {
                self.config.performance.apply_preset(preset);
                apply_process_priority(self.config.performance.process_priority);
                self.save_config();
                self.sync_shared_gm();
                self.broadcast_perf_to_hosts();
                self.send_telemetry_update();
                self.send_toast("success", "Performance preset applied.");
                self.send_state_snapshot();
            }
            UiCommand::UpdatePerformance { mut performance } => {
                let prio_changed =
                    performance.process_priority != self.config.performance.process_priority;
                let bumped_vol = normalize_master_audio_change(
                    &mut performance,
                    &self.config.performance,
                );
                if bumped_vol {
                    self.send_toast("info", "Global volume restored to 100%.");
                }
                self.config.performance = performance;
                if prio_changed {
                    apply_process_priority(self.config.performance.process_priority);
                }
                self.save_config();
                self.sync_shared_gm();
                self.broadcast_perf_to_hosts();
                self.send_telemetry_update();
                self.send_state_snapshot();
            }
            UiCommand::UpdateGameMode { game_mode } => {
                self.config.game_mode = game_mode;
                self.save_config();
                self.sync_shared_gm();
                self.send_state_snapshot();
            }
            UiCommand::AddAppRule { rule } => {
                let name = rule.process_name.trim().to_string();
                if name.is_empty() {
                    return;
                }
                self.config
                    .game_mode
                    .app_rules
                    .retain(|r| !r.process_name.eq_ignore_ascii_case(&name));
                self.config.game_mode.app_rules.push(config::AppRule {
                    process_name: name,
                    rule: rule.rule,
                });
                self.save_config();
                self.sync_shared_gm();
                self.send_toast("success", "Game Mode app rule added.");
                self.send_state_snapshot();
            }
            UiCommand::RemoveAppRule { process_name } => {
                self.config
                    .game_mode
                    .app_rules
                    .retain(|r| !r.process_name.eq_ignore_ascii_case(&process_name));
                self.save_config();
                self.sync_shared_gm();
                self.send_state_snapshot();
            }
            UiCommand::RefreshProcesses => {
                self.running_processes = list_running_processes();
                self.send_state_snapshot();
            }
            UiCommand::UpdateColorSync { color_sync } => {
                self.config.color_sync = color_sync;
                self.save_config();
                self.broadcast_color_sampling();
                if self.config.color_sync.enabled {
                    if let Some(pal) = self.palette.clone() {
                        let _ = color_sync::apply_windows_accent(
                            &pal,
                            &self.config.color_sync,
                            &mut self.last_is_dark,
                        );
                    }
                }
                self.send_state_snapshot();
            }
            UiCommand::ApplyCurrentColorNow => {
                if let Some(pal) = self.palette.clone() {
                    match color_sync::apply_windows_accent(
                        &pal,
                        &self.config.color_sync,
                        &mut self.last_is_dark,
                    ) {
                        Ok(()) => {
                            self.send_toast("success", "Windows accent colors updated.");
                        }
                        Err(e) => self.send_toast("error", &format!("Color sync error: {e}")),
                    }
                } else {
                    self.send_toast("warning", "No color sample extracted yet.");
                }
            }
            UiCommand::RestoreOriginalColors => match color_sync::restore_original_colors() {
                Ok(()) => self.send_toast("success", "Original Windows colors restored."),
                Err(e) => self.send_toast("error", &format!("Restore failed: {e}")),
            },
            UiCommand::SaveThumbnail {
                id,
                data_url,
                accent_hint,
            } => match config::save_thumbnail_jpeg(&id, &data_url) {
                Ok(_) => {
                    let mut saved_accent: Option<String> = None;
                    if let Some(item) = self.config.library.iter_mut().find(|w| w.id == id) {
                        item.has_thumbnail = true;
                        if let Some(hex) = accent_hint {
                            if color_sync::hex_to_rgb(&hex).is_some() {
                                item.accent_hint = hex.clone();
                                saved_accent = Some(hex);
                            }
                        }
                    }
                    self.save_config();
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "thumbnail_saved",
                            "id": id,
                            "accent_hint": saved_accent,
                        }));
                    }
                }
                Err(e) => warn!("Failed to save thumbnail for {id}: {e}"),
            },
            UiCommand::YoutubeCheckTools => {
                let yt_tools = youtube::detect_tools(self.yt_tools_busy, &self.yt_tools_log);
                if let Some(cp) = &self.control_panel {
                    cp.post_json(&serde_json::json!({
                        "event": "youtube_tools_updated",
                        "youtube_tools": yt_tools,
                    }));
                }
            }
            UiCommand::YoutubeInstallTools => {
                if self.yt_tools_busy {
                    return;
                }
                self.yt_tools_busy = true;
                self.yt_tools_log.clear();
                self.yt_tools_log
                    .push("Starting YouTube tool setup via winget...".to_string());
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                youtube::spawn_install_tools(move |line, running| {
                    let _ = tx.send(AppEvent::YoutubeToolsLog { line, running });
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                });
                let yt_tools = youtube::detect_tools(true, &self.yt_tools_log);
                if let Some(cp) = &self.control_panel {
                    cp.post_json(&serde_json::json!({
                        "event": "youtube_tools_updated",
                        "youtube_tools": yt_tools,
                    }));
                }
            }
            UiCommand::YoutubeUpdateYtDlp => {
                if self.yt_tools_busy {
                    return;
                }
                let Some(yt_path) = youtube::find_binary("yt-dlp.exe") else {
                    self.send_toast("warning", "yt-dlp is not installed yet. Click Install Tools first.");
                    return;
                };
                self.yt_tools_busy = true;
                self.yt_tools_log.clear();
                self.yt_tools_log.push("Updating yt-dlp...".to_string());
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                youtube::spawn_update_yt_dlp(yt_path.to_string_lossy().to_string(), move |line, running| {
                    let _ = tx.send(AppEvent::YoutubeToolsLog { line, running });
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                });
                let yt_tools = youtube::detect_tools(true, &self.yt_tools_log);
                if let Some(cp) = &self.control_panel {
                    cp.post_json(&serde_json::json!({
                        "event": "youtube_tools_updated",
                        "youtube_tools": yt_tools,
                    }));
                }
            }
            UiCommand::YoutubeFetchMetadata { url } => {
                let Some(yt_path) = youtube::find_binary("yt-dlp.exe") else {
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "youtube_metadata",
                            "ok": false,
                            "error": "yt-dlp is not installed. Click Install Tools (winget) above.",
                        }));
                    }
                    return;
                };
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                youtube::spawn_fetch_metadata(yt_path.to_string_lossy().to_string(), url, move |res| {
                    let _ = tx.send(AppEvent::YoutubeMetadataResult(res));
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                });
            }
            UiCommand::YoutubeStartDownload { mut request } => {
                if self.yt_progress.running {
                    self.send_toast("warning", "A YouTube download is already running.");
                    return;
                }
                let Some(yt_path) = youtube::find_binary("yt-dlp.exe") else {
                    self.send_toast("warning", "yt-dlp is not installed. Click Install Tools first.");
                    return;
                };
                let ff_path = youtube::find_binary("ffmpeg.exe").map(|p| p.to_string_lossy().to_string());

                // Resolve max_height == 0 (Auto) to the target monitor's height (capped reasonably).
                if request.max_height == 0 {
                    let target_h = request
                        .auto_assign_monitor_id
                        .as_deref()
                        .and_then(|id| self.monitors.iter().find(|m| m.id == id))
                        .or_else(|| self.monitors.first())
                        .map(|m| m.height.max(720) as u32)
                        .unwrap_or(1080);
                    request.max_height = if target_h >= 2000 {
                        2160
                    } else if target_h >= 1300 {
                        1440
                    } else {
                        1080
                    };
                }

                let auto_assign = request.auto_assign_monitor_id.clone();
                self.yt_cancel_flag.store(false, Ordering::SeqCst);
                self.yt_active_pid.store(0, Ordering::SeqCst);
                self.yt_progress = YoutubeJobProgress {
                    running: true,
                    stage: "fetching".to_string(),
                    percent: 0.0,
                    speed: String::new(),
                    eta: String::new(),
                    message: "Starting yt-dlp…".to_string(),
                    wallpaper_id: None,
                };
                if let Some(cp) = &self.control_panel {
                    cp.post_json(&serde_json::json!({
                        "event": "youtube_progress",
                        "progress": self.yt_progress,
                    }));
                }

                let tx_prog = self.event_tx.clone();
                let tx_done = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                youtube::spawn_download(
                    yt_path.to_string_lossy().to_string(),
                    ff_path,
                    request,
                    self.yt_cancel_flag.clone(),
                    self.yt_active_pid.clone(),
                    move |prog| {
                        let _ = tx_prog.send(AppEvent::YoutubeDownloadProgress(prog));
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_raw as *mut _)),
                                WM_APP_DRAIN_EVENTS,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    },
                    move |res| {
                        let _ = tx_done.send(AppEvent::YoutubeDownloadFinished {
                            result: res,
                            auto_assign_monitor_id: auto_assign.clone(),
                        });
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_raw as *mut _)),
                                WM_APP_DRAIN_EVENTS,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    },
                );
            }
            UiCommand::YoutubeCancelDownload => {
                youtube::cancel_active_process(&self.yt_cancel_flag, &self.yt_active_pid);
                self.send_toast("info", "Cancelling YouTube download…");
            }
            UiCommand::OpenDownloadsFolder => {
                let dir = config::downloads_dir();
                let _ = std::fs::create_dir_all(&dir);
                open_folder_in_explorer(&dir);
            }
            UiCommand::OpenCrashLogsFolder => {
                let dir = crash_log::crash_logs_dir();
                let _ = std::fs::create_dir_all(&dir);
                open_folder_in_explorer(&dir);
            }
            UiCommand::ReattachWallpapers => {
                self.rebuild_wallpaper_hosts();
                self.send_toast("success", "Wallpapers re-attached to desktop.");
                self.send_state_snapshot();
            }
            UiCommand::OpenAppDataFolder => {
                let dir = app_data_dir();
                let _ = std::fs::create_dir_all(&dir);
                open_folder_in_explorer(&dir);
            }
            UiCommand::TestAudio { monitor_id } => {
                let key = match self.config.monitor_layout_mode {
                    MonitorLayoutMode::Span => SPAN_KEY.to_string(),
                    MonitorLayoutMode::Duplicate => ALL_KEY.to_string(),
                    MonitorLayoutMode::PerMonitor => monitor_id,
                };
                if self.config.performance.mute_all_audio {
                    self.config.performance.mute_all_audio = false;
                }
                if self.config.performance.global_volume == 0 {
                    self.config.performance.global_volume = 100;
                }
                let entry = self.config.monitor_assignments.entry(key.clone()).or_default();
                entry.muted = false;
                if entry.volume == 0 {
                    entry.volume = 70;
                }
                let (muted, volume) = compute_effective_audio(
                    self.config.performance.mute_all_audio,
                    self.config.performance.global_volume,
                    entry.muted,
                    entry.volume,
                );
                self.save_config();
                let mut sent = false;
                for host in &self.wallpaper_hosts {
                    if !host.ready {
                        continue;
                    }
                    if self.config.monitor_layout_mode == MonitorLayoutMode::PerMonitor
                        && host.key != key
                    {
                        continue;
                    }
                    match &host.backend {
                        WallpaperBackend::Native => {
                            if let Some(ref eng) = self.native_engine {
                                eng.set_audio(&host.key, false, volume);
                            }
                            let tx = self.event_tx.clone();
                            let hwnd_raw = self.control_hwnd.0 as isize;
                            let mon = host.key.clone();
                            native_renderer::play_test_chime_wav(move |ok, note| {
                                let _ = tx.send(AppEvent::NativeEv(
                                    native_renderer::NativeEvent::AudioStatus {
                                        monitor_id: mon.clone(),
                                        playing_audio: ok,
                                        note,
                                    },
                                ));
                                unsafe {
                                    let _ = PostMessageW(
                                        Some(HWND(hwnd_raw as *mut _)),
                                        WM_APP_DRAIN_EVENTS,
                                        WPARAM(0),
                                        LPARAM(0),
                                    );
                                }
                            });
                            sent = true;
                        }
                        WallpaperBackend::WebView(ref panel) => {
                            panel.set_muted(false);
                            panel.post_json(&RendererCommand::SetAudio { muted, volume });
                            panel.post_json(&RendererCommand::TestAudio);
                            sent = true;
                        }
                    }
                }
                if !sent {
                    self.send_toast("warning", "No ready wallpaper host found to test audio.");
                }
                self.send_state_snapshot();
            }
            UiCommand::TrimMemory => {
                let before = telemetry::sample_process_tree_memory().total_ram_mb;
                for host in &self.wallpaper_hosts {
                    if matches!(host.last_state, PlaybackState::Paused | PlaybackState::Hibernated) {
                        if let WallpaperBackend::WebView(ref panel) = host.backend {
                            panel.set_low_memory_mode(true);
                        }
                    }
                }
                let trimmed = telemetry::trim_process_tree_working_sets();
                let after = telemetry::sample_process_tree_memory().total_ram_mb;
                self.send_telemetry_update();
                info!(before, after, trimmed, "Manual RAM optimization completed");
                self.send_toast(
                    "success",
                    &format!("Memory optimized: {before:.1} MB → {after:.1} MB"),
                );
            }
            UiCommand::OpenExternalUrl { url } => {
                if let Err(e) = startup::open_url_in_browser(&url) {
                    self.send_toast("error", &format!("Could not open link: {e}"));
                }
            }
            UiCommand::PickFeedbackAttachment => {
                if !feedback::uploads_enabled() { return; }
                if let Some(path) = startup::pick_attachment_file(self.control_hwnd) {
                    self.feedback_attachment = Some(path.clone());
                    let p = Path::new(&path);
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("attachment")
                        .to_string();
                    let size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({
                            "event": "feedback_attachment_picked",
                            "path": path,
                            "name": name,
                            "size_bytes": size_bytes,
                        }));
                    }
                }
            }
            UiCommand::OpenGithubIssue {
                category,
                title,
                message,
                include_diag,
                include_crash_log,
                diagnostics_text,
            } => {
                let diag_opt = if include_diag && !diagnostics_text.trim().is_empty() {
                    Some(diagnostics_text.as_str())
                } else {
                    None
                };
                let crash_snippet = if include_crash_log {
                    feedback::read_latest_crash_snippet(1500).map(|(_, s)| s)
                } else {
                    None
                };
                let url = feedback::build_github_issue_url(
                    &category,
                    &title,
                    &message,
                    diag_opt,
                    crash_snippet.as_deref(),
                );
                match startup::open_url_in_browser(&url) {
                    Ok(()) => self.send_toast("success", "Opened pre-filled GitHub Issue in browser."),
                    Err(e) => self.send_toast("error", &format!("Could not open GitHub Issue: {e}")),
                }
            }
            UiCommand::SendDirectFeedback {
                email,
                category,
                message,
                include_diag,
                diagnostics_text,
                attachment_path,
                attach_latest_crash,
            } => {
                if attachment_path.is_some() && attachment_path != self.feedback_attachment {
                    self.send_toast("error", "Please select the file again.");
                    return;
                }
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                std::thread::spawn(move || {
                    let diag_opt = if include_diag && !diagnostics_text.trim().is_empty() {
                        Some(diagnostics_text.as_str())
                    } else {
                        None
                    };
                    let outcome = feedback::send_direct_feedback(
                        &email,
                        &category,
                        &message,
                        diag_opt,
                        attachment_path.as_deref(),
                        attach_latest_crash,
                    );
                    let _ = tx.send(AppEvent::FeedbackSendResult(outcome));
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                });
            }
            UiCommand::CheckForUpdates => {
                if self.update_checking || self.update_installing { return; }
                self.update_checking = true;
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                std::thread::spawn(move || {
                    let result = updater::check_latest_release();
                    let _ = tx.send(AppEvent::UpdateCheckResult(result));
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                });
            }
            UiCommand::InstallUpdate {
                download_url,
                tag_name,
            } => {
                if self.update_installing { return; }
                if !self.last_update.as_ref().is_some_and(|(_, result)| {
                    result.update_available && result.download_url.as_ref() == Some(&download_url)
                        && result.latest_version.as_ref() == Some(&tag_name)
                }) {
                    if let Some(cp) = &self.control_panel {
                        cp.post_json(&serde_json::json!({"event":"update_install_status",
                            "stage":"error", "ok":false, "message":"Check for updates again."}));
                    }
                    return;
                }
                self.update_installing = true;
                let tx = self.event_tx.clone();
                let hwnd_raw = self.control_hwnd.0 as isize;
                let notify = move |stage: &str, message: String, ok: bool, should_quit: bool| {
                    let _ = tx.send(AppEvent::UpdateInstallStatus {
                        stage: stage.to_string(),
                        message,
                        ok,
                        should_quit,
                    });
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(hwnd_raw as *mut _)),
                            WM_APP_DRAIN_EVENTS,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                };
                std::thread::spawn(move || {
                    notify(
                        "downloading",
                        format!("Downloading Wallpaperio {tag_name}…"),
                        true,
                        false,
                    );
                    match updater::download_and_stage_update(&download_url) {
                        Ok(staged) => {
                            notify(
                                "installing",
                                "Applying update and restarting Wallpaperio…".to_string(),
                                true,
                                false,
                            );
                            match updater::spawn_self_replace_and_relaunch(&staged) {
                                Ok(()) => notify(
                                    "installing",
                                    "Restarting into updated version…".to_string(),
                                    true,
                                    true,
                                ),
                                Err(e) => notify(
                                    "error",
                                    format!("Failed to apply update: {e}"),
                                    false,
                                    false,
                                ),
                            }
                        }
                        Err(e) => notify(
                            "error",
                            format!("Update download failed: {e}"),
                            false,
                            false,
                        ),
                    }
                });
            }
            UiCommand::ExitApp => {
                self.quitting = true;
                unsafe {
                    PostQuitMessage(0);
                }
            }
        }
    }

    fn add_wallpaper_source(
        &mut self,
        source: String,
        name: Option<String>,
        kind: Option<WallpaperKind>,
    ) {
        let trimmed = source.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let resolved_kind = kind.unwrap_or_else(|| classify_wallpaper_source(&trimmed));
        if !matches!(resolved_kind, WallpaperKind::Builtin | WallpaperKind::WebUrl)
            && !Path::new(&trimmed).exists()
        {
            self.send_toast("error", "Selected file does not exist.");
            return;
        }
        let item = WallpaperItem {
            id: make_item_id(&trimmed),
            name: name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| friendly_name_from_source(&trimmed)),
            source: trimmed,
            kind: resolved_kind,
            accent_hint: "#38bdf8".to_string(),
            created_at: now_unix_secs(),
            has_thumbnail: false,
            managed_file: false,
        };
        let new_id = item.id.clone();
        self.config.library.push(item);

        // Assign automatically to primary monitor if none assigned yet, or just keep ready.
        if self.config.monitor_assignments.is_empty() {
            self.config.monitor_assignments.insert(
                ALL_KEY.to_string(),
                MonitorWallpaperConfig {
                    wallpaper_id: new_id,
                    ..Default::default()
                },
            );
        }
        self.save_config();
        self.send_toast("success", "Wallpaper added to library.");
        self.send_state_snapshot();
    }

    fn broadcast_perf_to_hosts(&self) {
        let reduced_fps = self.config.game_mode.reduced_fps;
        for host in &self.wallpaper_hosts {
            let effective_fps = if host.last_state == PlaybackState::ReducedFps {
                reduced_fps
            } else {
                self.config.performance.effective_fps_cap(&host.key)
            };
            let res_scale = self.config.performance.effective_resolution_scale(&host.key);
            let assign = self.config.assignment_for_monitor(&host.key);
            let (muted, vol) = compute_effective_audio(
                self.config.performance.mute_all_audio,
                self.config.performance.global_volume,
                assign.muted,
                assign.volume,
            );
            let muted = muted || host.last_state == PlaybackState::Muted;
            match &host.backend {
                WallpaperBackend::Native => {
                    if let Some(ref eng) = self.native_engine {
                        eng.set_fps_cap(&host.key, effective_fps);
                        eng.set_resolution_scale(&host.key, res_scale);
                        eng.set_audio(&host.key, muted, vol);
                    }
                }
                WallpaperBackend::WebView(ref panel) => {
                    panel.post_json(&RendererCommand::SetFpsLimit {
                        fps_cap: effective_fps,
                    });
                    panel.post_json(&RendererCommand::SetResolutionScale {
                        resolution_scale: res_scale,
                    });
                    panel.post_json(&RendererCommand::SetVideoPowerMode {
                        mode: self.video_power_mode_for_monitor_str(&host.key),
                    });
                    panel.set_muted(muted);
                    panel.post_json(&RendererCommand::SetAudio { muted, volume: vol });
                }
            }
        }
    }

    fn broadcast_color_sampling(&self) {
        let interval_ms = self.config.color_sync.interval_ms;
        for host in &self.wallpaper_hosts {
            if let WallpaperBackend::WebView(ref panel) = host.backend {
                panel.post_json(&RendererCommand::SetColorSampling {
                    enabled: self.should_sample_monitor(&host.key),
                    interval_ms,
                });
            }
        }
    }
}

fn fit_mode_str(fit: config::FitMode) -> &'static str {
    match fit {
        config::FitMode::Cover => "cover",
        config::FitMode::Contain => "contain",
        config::FitMode::Fill => "fill",
    }
}

pub fn compute_effective_audio(
    mute_all: bool,
    global_volume: u8,
    monitor_muted: bool,
    monitor_volume: u8,
) -> (bool, u8) {
    let muted = mute_all || monitor_muted || monitor_volume == 0 || global_volume == 0;
    let volume = if muted {
        0
    } else {
        ((monitor_volume as f32 * (global_volume as f32 / 100.0)).round() as u8).clamp(1, 100)
    };
    (muted, volume)
}

/// Ensures dragging Display Volume > 0 auto-unmutes, unmuting at 0% picks 70%,
/// and unmuting a display automatically enables master audio if silenced.
/// Returns `true` if master audio was automatically enabled.
pub fn normalize_monitor_audio_change(
    options: &mut MonitorWallpaperConfig,
    prev_volume: u8,
    perf: &mut config::PerformanceConfig,
) -> bool {
    if options.volume > prev_volume && options.volume > 0 {
        options.muted = false;
    }
    if !options.muted && options.volume == 0 {
        options.volume = 70;
    }
    if !options.muted && options.volume > 0 && (perf.mute_all_audio || perf.global_volume == 0) {
        perf.mute_all_audio = false;
        if perf.global_volume == 0 {
            perf.global_volume = 100;
        }
        return true;
    }
    false
}

/// Ensures raising Global Volume > 0 auto-unmutes master, and unmuting at 0% bumps to 100%.
/// Returns `true` if Global Volume was automatically restored to 100%.
pub fn normalize_master_audio_change(
    next: &mut config::PerformanceConfig,
    prev: &config::PerformanceConfig,
) -> bool {
    if next.global_volume > prev.global_volume && next.global_volume > 0 {
        next.mute_all_audio = false;
    }
    if !next.mute_all_audio && next.global_volume == 0 {
        next.global_volume = 100;
        return true;
    }
    false
}

fn restore_control_panel(hwnd: HWND) {
    with_app(|app| {
        app.ensure_control_panel();
        if let Some(cp) = &mut app.control_panel {
            cp.set_suspended(false);
        }
        app.set_ui_visible(true);
    });
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd);
    }
    with_app(|app| {
        if let Some(cp) = &app.control_panel {
            cp.resize_to_parent();
        }
    });
}

fn apply_dark_mica_frame(hwnd: HWND) {
    unsafe {
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let mica: i32 = 2; // DWMSBT_MAINWINDOW
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &mica as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

fn register_window_classes(hinstance: HINSTANCE) -> Result<()> {
    unsafe {
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let app_icon = LoadImageW(
            Some(hinstance),
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        )
        .map(|h| HICON(h.0))
        .unwrap_or_default();
        let app_icon_sm = LoadImageW(
            Some(hinstance),
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            16,
            16,
            LR_SHARED,
        )
        .map(|h| HICON(h.0))
        .unwrap_or(app_icon);

        let ctrl_cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(control_wnd_proc),
            hInstance: hinstance,
            hIcon: app_icon,
            hIconSm: app_icon_sm,
            hCursor: cursor,
            lpszClassName: CONTROL_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&ctrl_cls);

        let wp_cls = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wallpaper_wnd_proc),
            hInstance: hinstance,
            lpszClassName: WALLPAPER_CLASS_NAME,
            ..Default::default()
        };
        RegisterClassExW(&wp_cls);
    }
    Ok(())
}

unsafe extern "system" fn control_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            LRESULT(0)
        }
        WM_SIZE => {
            const SIZE_MINIMIZED: usize = 1;
            with_app(|app| {
                if let Some(cp) = &mut app.control_panel {
                    if wparam.0 == SIZE_MINIMIZED {
                        cp.set_suspended(true);
                        app.set_ui_visible(false);
                        telemetry::trim_process_tree_working_sets();
                    } else {
                        cp.set_suspended(false);
                        cp.resize_to_parent();
                        app.set_ui_visible(true);
                    }
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_TELEMETRY {
                with_app(|app| app.send_telemetry_update());
            } else if wparam.0 == TIMER_PLAYLIST {
                with_app(|app| app.tick_playlists());
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam.0 as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = 920;
            mmi.ptMinTrackSize.y = 600;
            LRESULT(0)
        }
        WM_CLOSE => {
            let mut hide_only = true;
            with_app(|app| {
                hide_only = app.config.general.minimize_to_tray_on_close && !app.quitting;
            });
            if hide_only {
                let _ = ShowWindow(hwnd, SW_HIDE);
                with_app(|app| {
                    // Destroy Control Panel WebView2 while hidden in tray so UI uses 0 MB RAM.
                    app.feedback_attachment = None;
                    app.control_panel.take();
                    app.release_webview_env_if_unused();
                    app.set_ui_visible(false);
                    telemetry::trim_process_tree_working_sets();
                });
            } else {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = PostQuitMessage(0);
            LRESULT(0)
        }
        WM_APP_DRAIN_EVENTS => {
            with_app(|app| app.drain_events());
            LRESULT(0)
        }
        WM_APP_COMPACT => { compact::show(); LRESULT(0) }
        WM_APP_SHOW_UI => {
            restore_control_panel(hwnd);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            with_app(|app| {
                app.rebuild_wallpaper_hosts();
                app.send_state_snapshot();
            });
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            with_app(|app| {
                app.power_state = query_power_state();
                app.send_state_snapshot();
            });
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            with_app(|app| {
                match wparam.0 {
                    WTS_SESSION_LOCK | WTS_REMOTE_CONNECT => app.session_locked = true,
                    WTS_SESSION_UNLOCK | WTS_REMOTE_DISCONNECT => app.session_locked = false,
                    _ => {}
                }
                app.sync_shared_gm();
            });
            LRESULT(0)
        }
        WM_TRAY_CALLBACK => {
            let event = (lparam.0 & 0xFFFF) as u32;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    restore_control_panel(hwnd);
                }
                WM_RBUTTONUP => {
                    // TrackPopupMenu pumps messages. Keep a snapshot rather than
                    // borrowing AppState across nested timer and renderer callbacks.
                    let mut menu = None;
                    with_app(|app| {
                        let tr = app.config.general.language == "tr";
                        menu = Some((app.display_menus(tr), app.is_all_manually_paused(),
                            app.config.game_mode.enabled, tr));
                    });
                    let Some((displays, paused, game, tr)) = menu else { return LRESULT(0) };
                    if let Some(id) = TrayIcon::show_context_menu(hwnd, &displays, paused, game, tr) {
                        match id {
                            tray::FIRST_ACTION.. => {
                                let mut actions = displays.into_iter().flat_map(|d| d.actions);
                                if let Some((_, _, cmd)) = actions.nth(id - tray::FIRST_ACTION) {
                                    with_app(|app| app.handle_ui_command(cmd));
                                }
                            }
                            tray::IDM_COMPACT => compact::show(),
                            IDM_OPEN_UI => {
                                restore_control_panel(hwnd);
                            }
                            IDM_TOGGLE_PAUSE => with_app(|app| {
                                let pause_next = !app.is_all_manually_paused();
                                app.manual_pause_all = pause_next;
                                app.manual_paused_monitors.clear();
                                app.sync_shared_gm();
                                app.evaluate_and_apply_monitor_states_now();
                                app.send_state_snapshot();
                            }),
                            IDM_TOGGLE_GAME_MODE => with_app(|app| {
                                app.config.game_mode.enabled = !app.config.game_mode.enabled;
                                app.save_config();
                                app.sync_shared_gm();
                                app.send_state_snapshot();
                            }),
                            IDM_REATTACH => with_app(|app| {
                                app.rebuild_wallpaper_hosts();
                                app.send_state_snapshot();
                            }),
                            IDM_EXIT => with_app(|app| {
                                app.quitting = true;
                                PostQuitMessage(0);
                            }),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        m => {
            let mut taskbar_recreated = false;
            with_app(|app| {
                if app.taskbar_created_msg != 0 && m == app.taskbar_created_msg {
                    taskbar_recreated = true;
                    if let Some(tray) = &mut app.tray {
                        tray.register();
                    }
                }
            });
            if taskbar_recreated {
                with_app(|app| app.rebuild_wallpaper_hosts());
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
    }
}

unsafe extern "system" fn wallpaper_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_SIZE {
        with_app(|app| {
            let mut client = RECT::default();
            let got = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut client).is_ok();
            let w = (client.right - client.left).max(1) as u32;
            let h = (client.bottom - client.top).max(1) as u32;
            if let Some(host) = app.wallpaper_hosts.iter_mut().find(|h| h.hwnd == hwnd) {
                if got {
                    host.width = w;
                    host.height = h;
                }
                match &host.backend {
                    WallpaperBackend::Native => {
                        if got {
                            if let Some(ref eng) = app.native_engine {
                                eng.resize_surface(&host.key, w, h);
                            }
                        }
                    }
                    WallpaperBackend::WebView(ref panel) => {
                        panel.resize_to_parent();
                        panel.notify_parent_window_moved();
                    }
                }
            }
        });
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_panel_launch_overrides_startup_preference() {
        assert!(!hide_on_start(false, false, true, true));
        assert!(hide_on_start(false, false, false, true));
        assert!(hide_on_start(false, true, false, false));
        assert!(hide_on_start(true, false, false, false));
    }

    #[test]
    fn effective_audio_respects_mute_and_volume() {
        assert_eq!(compute_effective_audio(false, 100, false, 70), (false, 70));
        assert_eq!(compute_effective_audio(false, 50, false, 80), (false, 40));
        assert_eq!(compute_effective_audio(true, 100, false, 70), (true, 0));
        assert_eq!(compute_effective_audio(false, 100, true, 70), (true, 0));
        assert_eq!(compute_effective_audio(false, 0, false, 70), (true, 0));
        assert_eq!(compute_effective_audio(false, 100, false, 0), (true, 0));
        assert_eq!(compute_effective_audio(false, 1, false, 1), (false, 1));
    }

    #[test]
    fn audio_normalization_prevents_silent_traps() {
        let mut perf = config::PerformanceConfig {
            mute_all_audio: true,
            global_volume: 0,
            ..Default::default()
        };
        let mut opts = MonitorWallpaperConfig {
            muted: true,
            volume: 45,
            ..Default::default()
        };
        let enabled_master = normalize_monitor_audio_change(&mut opts, 0, &mut perf);
        assert!(enabled_master);
        assert!(!opts.muted);
        assert_eq!(opts.volume, 45);
        assert!(!perf.mute_all_audio);
        assert_eq!(perf.global_volume, 100);

        let mut opts_zero = MonitorWallpaperConfig {
            muted: false,
            volume: 0,
            ..Default::default()
        };
        normalize_monitor_audio_change(&mut opts_zero, 0, &mut perf);
        assert_eq!(opts_zero.volume, 70);

        let prev = config::PerformanceConfig {
            mute_all_audio: true,
            global_volume: 0,
            ..Default::default()
        };
        let mut next = prev.clone();
        next.global_volume = 60;
        let bumped = normalize_master_audio_change(&mut next, &prev);
        assert!(!bumped);
        assert!(!next.mute_all_audio);

        let mut next2 = prev.clone();
        next2.mute_all_audio = false;
        let bumped2 = normalize_master_audio_change(&mut next2, &prev);
        assert!(bumped2);
        assert_eq!(next2.global_volume, 100);
    }
}
