use crate::config::{AppRuleAction, GameModeAction, GameModeConfig, MultiMonitorPolicy, PerformanceConfig};
use crate::ipc::{MonitorRunState, PlaybackState};
use crate::monitors::MonitorInfoData;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, GWL_EXSTYLE, GWL_STYLE,
    WS_CAPTION, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP, WS_THICKFRAME,
};

#[derive(Debug, Clone)]
pub struct ScannedWindow {
    pub process_name: String,
    #[allow(dead_code)]
    pub class_name: String,
    pub rect: (i32, i32, i32, i32), // left, top, right, bottom
    pub is_foreground: bool,
    pub is_maximized: bool,
    pub is_borderless_style: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PowerState {
    pub on_battery: bool,
    pub power_saver: bool,
}

pub fn query_power_state() -> PowerState {
    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_ok() {
            PowerState {
                on_battery: status.ACLineStatus == 0,
                power_saver: status.SystemStatusFlag == 1,
            }
        } else {
            PowerState::default()
        }
    }
}

pub fn query_fullscreen_notification() -> bool {
    unsafe {
        if let Ok(state) = SHQueryUserNotificationState() {
            return state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_BUSY;
        }
    }
    false
}

fn is_shell_class(cls: &str) -> bool {
    matches!(
        cls,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "ApplicationManager_ImmersiveShellWindow"
            | "ForegroundStaging"
            | "Xaml_WindowedPopupClass"
            | "CEF-OSC-WIDGET"
            | "Windows.UI.Core.CoreWindow"
            | "MultitaskingViewFrame"
            | "TaskListThumbnailWnd"
    )
}

fn get_process_name_for_hwnd(hwnd: HWND) -> String {
    unsafe {
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string()
    }
}

struct EnumCtx {
    own_pid: u32,
    fg_hwnd: HWND,
    windows: Vec<ScannedWindow>,
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumCtx);

    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return true.into();
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == ctx.own_pid {
        return true.into();
    }

    // Skip cloaked UWP/virtual-desktop windows.
    let mut cloaked: u32 = 0;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut _ as *mut _,
        std::mem::size_of::<u32>() as u32,
    )
    .is_ok()
        && cloaked != 0
    {
        return true.into();
    }

    let mut cls_buf = [0u16; 128];
    let cls_len = GetClassNameW(hwnd, &mut cls_buf);
    let class_name = String::from_utf16_lossy(&cls_buf[..cls_len.max(0) as usize]);
    if is_shell_class(&class_name) {
        return true.into();
    }

    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 && (ex_style & WS_EX_TRANSPARENT.0) != 0 {
        return true.into();
    }

    let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
    let is_borderless_style = (style & WS_POPUP.0) != 0 || ((style & WS_CAPTION.0) == 0 && (style & WS_THICKFRAME.0) == 0);

    let mut rect = RECT::default();
    let got_rect = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        &mut rect as *mut _ as *mut _,
        std::mem::size_of::<RECT>() as u32,
    )
    .is_ok()
        || GetWindowRect(hwnd, &mut rect).is_ok();

    if !got_rect || rect.right <= rect.left || rect.bottom <= rect.top {
        return true.into();
    }

    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width < 200 || height < 150 {
        return true.into();
    }

    let process_name = get_process_name_for_hwnd(hwnd);
    if process_name.is_empty() {
        return true.into();
    }

    ctx.windows.push(ScannedWindow {
        process_name,
        class_name,
        rect: (rect.left, rect.top, rect.right, rect.bottom),
        is_foreground: hwnd == ctx.fg_hwnd,
        is_maximized: IsZoomed(hwnd).as_bool(),
        is_borderless_style,
    });

    true.into()
}

pub fn scan_active_windows() -> Vec<ScannedWindow> {
    unsafe {
        let mut ctx = EnumCtx {
            own_pid: std::process::id(),
            fg_hwnd: GetForegroundWindow(),
            windows: Vec::new(),
        };
        let _ = EnumWindows(Some(enum_windows_proc), LPARAM(&mut ctx as *mut _ as isize));
        ctx.windows
    }
}

pub fn list_running_processes() -> Vec<String> {
    let mut set = BTreeSet::new();
    for w in scan_active_windows() {
        if !w.process_name.is_empty() {
            set.insert(w.process_name);
        }
    }
    set.into_iter().collect()
}

fn overlap_ratio(win: (i32, i32, i32, i32), mon: &MonitorInfoData) -> f32 {
    let mx1 = mon.x;
    let my1 = mon.y;
    let mx2 = mon.x + mon.width;
    let my2 = mon.y + mon.height;
    let ix1 = win.0.max(mx1);
    let iy1 = win.1.max(my1);
    let ix2 = win.2.min(mx2);
    let iy2 = win.3.min(my2);
    if ix2 <= ix1 || iy2 <= iy1 {
        return 0.0;
    }
    let inter = (ix2 - ix1) as f64 * (iy2 - iy1) as f64;
    let mon_area = (mon.width as f64 * mon.height as f64).max(1.0);
    (inter / mon_area) as f32
}

fn action_to_playback(action: GameModeAction) -> PlaybackState {
    match action {
        GameModeAction::Pause => PlaybackState::Paused,
        GameModeAction::Hibernate => PlaybackState::Hibernated,
        GameModeAction::Mute => PlaybackState::Muted,
        GameModeAction::ReduceFps => PlaybackState::ReducedFps,
    }
}

fn rule_action_to_playback(action: AppRuleAction) -> Option<PlaybackState> {
    match action {
        AppRuleAction::Pause => Some(PlaybackState::Paused),
        AppRuleAction::Hibernate => Some(PlaybackState::Hibernated),
        AppRuleAction::Mute => Some(PlaybackState::Muted),
        AppRuleAction::Ignore => None,
    }
}

fn severity(state: PlaybackState) -> u8 {
    match state {
        PlaybackState::Playing => 0,
        PlaybackState::Muted => 1,
        PlaybackState::ReducedFps => 2,
        PlaybackState::Paused => 3,
        PlaybackState::Hibernated => 4,
    }
}

/// Pure, unit-testable evaluation engine that decides per-monitor playback states.
pub fn evaluate_monitor_states(
    monitors: &[MonitorInfoData],
    windows: &[ScannedWindow],
    power: PowerState,
    session_locked: bool,
    always_run_mode: bool,
    manual_pause_all: bool,
    manual_paused_monitors: &HashSet<String>,
    perf: &PerformanceConfig,
    gm: &GameModeConfig,
) -> HashMap<String, MonitorRunState> {
    let mut result = HashMap::new();

    if manual_pause_all {
        for m in monitors {
            result.insert(
                m.id.clone(),
                MonitorRunState {
                    state: PlaybackState::Paused,
                    reason: "Manual Pause".to_string(),
                    active_process: None,
                },
            );
        }
        return result;
    }

    if session_locked && perf.pause_on_lock_or_rdp {
        for m in monitors {
            result.insert(
                m.id.clone(),
                MonitorRunState {
                    state: PlaybackState::Hibernated,
                    reason: "Session Locked / RDP".to_string(),
                    active_process: None,
                },
            );
        }
        return result;
    }

    // "Always Run" mode (either general toggle or game mode policy).
    if always_run_mode {
        for m in monitors {
            result.insert(m.id.clone(), MonitorRunState::default());
        }
    } else if perf.pause_on_power_saver && power.power_saver {
        for m in monitors {
            result.insert(
                m.id.clone(),
                MonitorRunState {
                    state: PlaybackState::Paused,
                    reason: "Power Saver".to_string(),
                    active_process: None,
                },
            );
        }
    } else if perf.pause_on_battery && power.on_battery {
        for m in monitors {
            result.insert(
                m.id.clone(),
                MonitorRunState {
                    state: PlaybackState::Paused,
                    reason: "On Battery".to_string(),
                    active_process: None,
                },
            );
        }
    } else if !gm.enabled || gm.multi_monitor_policy == MultiMonitorPolicy::AlwaysRun {
        for m in monitors {
            result.insert(m.id.clone(), MonitorRunState::default());
        }
    } else {
        // Evaluate each monitor independently first.
        let mut per_mon: HashMap<String, MonitorRunState> = HashMap::new();
        let mut global_trigger: Option<MonitorRunState> = None;

        for mon in monitors {
            let mut best: Option<MonitorRunState> = None;

            for win in windows {
                if !gm.detect_any_monitor && !win.is_foreground {
                    continue;
                }

                let rule_match = gm
                    .app_rules
                    .iter()
                    .find(|r| r.process_name.eq_ignore_ascii_case(&win.process_name));

                if let Some(r) = rule_match {
                    if r.rule == AppRuleAction::Ignore {
                        continue;
                    }
                }

                let ov = overlap_ratio(win.rect, mon);
                let is_full = ov >= 0.96;
                let triggered = (is_full && gm.detect_fullscreen && !win.is_borderless_style)
                    || (is_full && gm.detect_borderless_windowed && win.is_borderless_style)
                    || (gm.pause_on_maximized && win.is_maximized && ov >= 0.70);

                if !triggered {
                    continue;
                }

                let candidate_state = if let Some(r) = rule_match {
                    match rule_action_to_playback(r.rule) {
                        Some(s) => s,
                        None => continue,
                    }
                } else {
                    action_to_playback(gm.action)
                };

                let label = if is_full {
                    if win.is_borderless_style {
                        "Borderless Fullscreen"
                    } else {
                        "Fullscreen"
                    }
                } else {
                    "Maximized"
                };

                let candidate = MonitorRunState {
                    state: candidate_state,
                    reason: format!("{label}: {}", win.process_name),
                    active_process: Some(win.process_name.clone()),
                };

                if best
                    .as_ref()
                    .map(|b| severity(candidate.state) > severity(b.state))
                    .unwrap_or(true)
                {
                    best = Some(candidate);
                }
            }

            let mon_state = best.unwrap_or_default();
            if mon_state.state != PlaybackState::Playing {
                if global_trigger
                    .as_ref()
                    .map(|g| severity(mon_state.state) > severity(g.state))
                    .unwrap_or(true)
                {
                    global_trigger = Some(mon_state.clone());
                }
            }
            per_mon.insert(mon.id.clone(), mon_state);
        }

        if gm.multi_monitor_policy == MultiMonitorPolicy::PauseAll {
            if let Some(trigger) = global_trigger {
                for m in monitors {
                    result.insert(m.id.clone(), trigger.clone());
                }
            } else {
                result = per_mon;
            }
        } else {
            result = per_mon;
        }
    }

    // Apply per-display manual pause overlay (takes priority over Always Run and Game Mode,
    // without overriding Hibernated).
    for m in monitors {
        if manual_paused_monitors.contains(&m.id) {
            let is_hibernated = result
                .get(&m.id)
                .map(|s| s.state == PlaybackState::Hibernated)
                .unwrap_or(false);
            if !is_hibernated {
                result.insert(
                    m.id.clone(),
                    MonitorRunState {
                        state: PlaybackState::Paused,
                        reason: "Paused by User".to_string(),
                        active_process: None,
                    },
                );
            }
        }
    }

    result
}

pub struct SharedMonitorConfig {
    pub monitors: Vec<MonitorInfoData>,
    pub performance: PerformanceConfig,
    pub game_mode: GameModeConfig,
    pub always_run_mode: bool,
    pub manual_pause_all: bool,
    pub manual_paused_monitors: HashSet<String>,
    pub session_locked: bool,
}

pub fn spawn_game_mode_monitor<F>(
    shared: Arc<Mutex<SharedMonitorConfig>>,
    on_change: F,
) -> Arc<std::sync::atomic::AtomicBool>
where
    F: Fn(HashMap<String, MonitorRunState>, PowerState) + Send + 'static,
{
    let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_clone = stop_flag.clone();

    thread::Builder::new()
        .name("wallpaperio-gamemode".to_string())
        .spawn(move || {
            let mut last_emitted: HashMap<String, MonitorRunState> = HashMap::new();
            let mut last_power = PowerState::default();
            let mut resume_deadlines: HashMap<String, Instant> = HashMap::new();

            while !stop_clone.load(std::sync::atomic::Ordering::Relaxed) {
                let (monitors, perf, gm, always_run, manual_pause, manual_paused_monitors, locked) = {
                    let s = shared.lock().unwrap();
                    (
                        s.monitors.clone(),
                        s.performance.clone(),
                        s.game_mode.clone(),
                        s.always_run_mode,
                        s.manual_pause_all,
                        s.manual_paused_monitors.clone(),
                        s.session_locked,
                    )
                };

                let power = query_power_state();
                let windows = scan_active_windows();
                let desired = evaluate_monitor_states(
                    &monitors,
                    &windows,
                    power,
                    locked,
                    always_run,
                    manual_pause,
                    &manual_paused_monitors,
                    &perf,
                    &gm,
                );

                let now = Instant::now();
                let mut smoothed = HashMap::new();
                for mon in &monitors {
                    let next = desired.get(&mon.id).cloned().unwrap_or_default();
                    let prev = last_emitted.get(&mon.id).cloned().unwrap_or_default();
                    let prev_was_manual =
                        prev.reason == "Paused by User" || prev.reason == "Manual Pause";

                    if next.state == PlaybackState::Playing
                        && prev.state != PlaybackState::Playing
                        && gm.resume_delay_ms > 0
                        && !manual_pause
                        && !prev_was_manual
                        && !always_run
                    {
                        let deadline = resume_deadlines
                            .entry(mon.id.clone())
                            .or_insert_with(|| now + Duration::from_millis(gm.resume_delay_ms));
                        if now < *deadline {
                            smoothed.insert(mon.id.clone(), prev);
                            continue;
                        } else {
                            resume_deadlines.remove(&mon.id);
                        }
                    } else {
                        resume_deadlines.remove(&mon.id);
                    }

                    smoothed.insert(mon.id.clone(), next);
                }

                let power_changed = power.on_battery != last_power.on_battery
                    || power.power_saver != last_power.power_saver;
                if smoothed != last_emitted || power_changed {
                    last_emitted = smoothed.clone();
                    last_power = power;
                    on_change(smoothed, power);
                }

                let sleep_ms = gm.poll_interval_ms.clamp(150, 2000);
                thread::sleep(Duration::from_millis(sleep_ms));
            }
        })
        .expect("spawn game mode thread");

    stop_flag
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppRule;

    fn make_mon(id: &str, x: i32) -> MonitorInfoData {
        MonitorInfoData {
            id: id.to_string(),
            friendly_name: id.to_string(),
            index: 0,
            is_primary: x == 0,
            x,
            y: 0,
            width: 1920,
            height: 1080,
            work_x: x,
            work_y: 0,
            work_width: 1920,
            work_height: 1040,
            dpi_x: 96,
            scale_percent: 100,
            hmonitor_raw: 0,
        }
    }

    #[test]
    fn per_monitor_pauses_only_gaming_monitor() {
        let monitors = vec![make_mon("M1", 0), make_mon("M2", 1920)];
        let windows = vec![ScannedWindow {
            process_name: "cs2.exe".to_string(),
            class_name: "SDL_app".to_string(),
            rect: (0, 0, 1920, 1080),
            is_foreground: true,
            is_maximized: false,
            is_borderless_style: true,
        }];
        let empty_manual = HashSet::new();
        let states = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &empty_manual,
            &PerformanceConfig::default(),
            &GameModeConfig::default(),
        );
        assert_eq!(states["M1"].state, PlaybackState::Paused);
        assert!(states["M1"].reason.contains("cs2.exe"));
        assert_eq!(states["M2"].state, PlaybackState::Playing);
    }

    #[test]
    fn pause_all_pauses_both_monitors() {
        let monitors = vec![make_mon("M1", 0), make_mon("M2", 1920)];
        let windows = vec![ScannedWindow {
            process_name: "eldenring.exe".to_string(),
            class_name: "ELDEN RING".to_string(),
            rect: (0, 0, 1920, 1080),
            is_foreground: true,
            is_maximized: false,
            is_borderless_style: false,
        }];
        let mut gm = GameModeConfig::default();
        gm.multi_monitor_policy = MultiMonitorPolicy::PauseAll;
        gm.action = GameModeAction::Hibernate;

        let empty_manual = HashSet::new();
        let states = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &empty_manual,
            &PerformanceConfig::default(),
            &gm,
        );
        assert_eq!(states["M1"].state, PlaybackState::Hibernated);
        assert_eq!(states["M2"].state, PlaybackState::Hibernated);
    }

    #[test]
    fn always_run_ignores_fullscreen_games() {
        let monitors = vec![make_mon("M1", 0), make_mon("M2", 1920)];
        let windows = vec![ScannedWindow {
            process_name: "game.exe".to_string(),
            class_name: "Game".to_string(),
            rect: (0, 0, 1920, 1080),
            is_foreground: true,
            is_maximized: false,
            is_borderless_style: true,
        }];
        let mut gm = GameModeConfig::default();
        gm.multi_monitor_policy = MultiMonitorPolicy::AlwaysRun;

        let empty_manual = HashSet::new();
        let states = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &empty_manual,
            &PerformanceConfig::default(),
            &gm,
        );
        assert_eq!(states["M1"].state, PlaybackState::Playing);
        assert_eq!(states["M2"].state, PlaybackState::Playing);
    }

    #[test]
    fn app_rule_ignore_and_override() {
        let monitors = vec![make_mon("M1", 0)];
        let windows = vec![ScannedWindow {
            process_name: "obs64.exe".to_string(),
            class_name: "Qt6".to_string(),
            rect: (0, 0, 1920, 1080),
            is_foreground: true,
            is_maximized: false,
            is_borderless_style: true,
        }];
        let mut gm = GameModeConfig::default();
        gm.app_rules.push(AppRule {
            process_name: "obs64.exe".to_string(),
            rule: AppRuleAction::Ignore,
        });
        let empty_manual = HashSet::new();
        let states = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &empty_manual,
            &PerformanceConfig::default(),
            &gm,
        );
        assert_eq!(states["M1"].state, PlaybackState::Playing);

        gm.app_rules[0].rule = AppRuleAction::Mute;
        let states2 = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &empty_manual,
            &PerformanceConfig::default(),
            &gm,
        );
        assert_eq!(states2["M1"].state, PlaybackState::Muted);
    }

    #[test]
    fn manual_pause_single_monitor_keeps_other_playing() {
        let monitors = vec![make_mon("M1", 0), make_mon("M2", 1920)];
        let mut manual_paused = HashSet::new();
        manual_paused.insert("M1".to_string());

        let states = evaluate_monitor_states(
            &monitors,
            &[],
            PowerState::default(),
            false,
            false,
            false,
            &manual_paused,
            &PerformanceConfig::default(),
            &GameModeConfig::default(),
        );
        assert_eq!(states["M1"].state, PlaybackState::Paused);
        assert_eq!(states["M1"].reason, "Paused by User");
        assert_eq!(states["M2"].state, PlaybackState::Playing);

        // Even with always_run_mode enabled, explicit per-display manual pause still applies.
        let states_always_run = evaluate_monitor_states(
            &monitors,
            &[],
            PowerState::default(),
            false,
            true,
            false,
            &manual_paused,
            &PerformanceConfig::default(),
            &GameModeConfig::default(),
        );
        assert_eq!(states_always_run["M1"].state, PlaybackState::Paused);
        assert_eq!(states_always_run["M1"].reason, "Paused by User");
        assert_eq!(states_always_run["M2"].state, PlaybackState::Playing);
    }

    #[test]
    fn manual_pause_single_monitor_coexists_with_game_mode() {
        let monitors = vec![make_mon("M1", 0), make_mon("M2", 1920)];
        let mut manual_paused = HashSet::new();
        manual_paused.insert("M1".to_string());

        let windows = vec![ScannedWindow {
            process_name: "valorant.exe".to_string(),
            class_name: "UnrealWindow".to_string(),
            rect: (1920, 0, 3840, 1080),
            is_foreground: true,
            is_maximized: false,
            is_borderless_style: true,
        }];

        let states_gaming = evaluate_monitor_states(
            &monitors,
            &windows,
            PowerState::default(),
            false,
            false,
            false,
            &manual_paused,
            &PerformanceConfig::default(),
            &GameModeConfig::default(),
        );
        assert_eq!(states_gaming["M1"].state, PlaybackState::Paused);
        assert_eq!(states_gaming["M1"].reason, "Paused by User");
        assert_eq!(states_gaming["M2"].state, PlaybackState::Paused);
        assert!(states_gaming["M2"].reason.contains("valorant.exe"));

        // After the fullscreen app closes, M2 resumes while M1 remains manually paused.
        let states_after = evaluate_monitor_states(
            &monitors,
            &[],
            PowerState::default(),
            false,
            false,
            false,
            &manual_paused,
            &PerformanceConfig::default(),
            &GameModeConfig::default(),
        );
        assert_eq!(states_after["M1"].state, PlaybackState::Paused);
        assert_eq!(states_after["M1"].reason, "Paused by User");
        assert_eq!(states_after["M2"].state, PlaybackState::Playing);
    }
}
