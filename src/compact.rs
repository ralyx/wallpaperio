//! Modeless native player controls. This path never creates the settings WebView.
use crate::{with_app, AppState, UiCommand, ALL_KEY, SPAN_KEY, WM_APP_SHOW_UI};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const REFRESH: u32 = WM_APP + 214;
const DISPLAY: i32 = 101;
const WALLPAPER: i32 = 102;
const ADD: i32 = 103;
const NEXT: i32 = 104;
const PAUSE: i32 = 105;
const FULL: i32 = 106;

fn create() -> windows::core::Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        CreateDialogParamW(
            Some(instance),
            PCWSTR(102usize as *const u16),
            None,
            Some(dialog_proc),
            LPARAM(0),
        )
    }
}

pub fn show() {
    let mut existing = None;
    with_app(|app| existing = app.compact);
    let hwnd = match existing.map(Ok).unwrap_or_else(create) {
        Ok(hwnd) => hwnd,
        Err(e) => {
            tracing::warn!("Native controls unavailable: {e}");
            with_app(|app| unsafe {
                let _ = PostMessageW(Some(app.control_hwnd), WM_APP_SHOW_UI, WPARAM(0), LPARAM(0));
            });
            return;
        }
    };
    with_app(|app| {
        app.compact = Some(hwnd);
        refresh(hwnd, app);
    });
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub fn changed(app: &AppState) {
    if let Some(hwnd) = app.compact {
        unsafe {
            let _ = PostMessageW(Some(hwnd), REFRESH, WPARAM(0), LPARAM(0));
        }
    }
}

fn selected(hwnd: HWND, control: i32) -> usize {
    unsafe {
        SendDlgItemMessageW(hwnd, control, CB_GETCURSEL, WPARAM(0), LPARAM(0))
            .0
            .max(0) as usize
    }
}

fn fill(hwnd: HWND, id: i32, items: impl Iterator<Item = String>, index: usize) {
    unsafe {
        SendDlgItemMessageW(hwnd, id, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for item in items {
            let name = HSTRING::from(item);
            SendDlgItemMessageW(
                hwnd,
                id,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(name.as_ptr() as isize),
            );
        }
        SendDlgItemMessageW(hwnd, id, CB_SETCURSEL, WPARAM(index), LPARAM(0));
    }
}

fn target(app: &AppState, index: usize) -> Option<String> {
    app.monitors
        .get(index)
        .map(|m| app.target_key(&m.id).to_owned())
}

fn refresh(hwnd: HWND, app: &AppState) {
    let tr = app.config.general.language == "tr";
    let display = selected(hwnd, DISPLAY).min(app.monitors.len().saturating_sub(1));
    let Some(key) = target(app, display) else {
        return;
    };
    let current = app.config.assignment_for_monitor(&key).wallpaper_id;
    let library = &app.config.library;
    let active = library
        .iter()
        .position(|item| item.id == current)
        .unwrap_or(0);
    let paused = app.is_all_manually_paused();
    let has_list = app
        .config
        .playlists
        .get(&key)
        .is_some_and(|p| p.ids.len() >= 2);
    let label = |id, en: &str, turkish: &str| unsafe {
        let _ = SetDlgItemTextW(hwnd, id, &HSTRING::from(if tr { turkish } else { en }));
    };
    label(110, "Display", "Ekran");
    label(111, "Wallpaper", "Duvar kâğıdı");
    label(ADD, "Add file…", "Dosya ekle…");
    label(NEXT, "Next", "Sıradaki");
    label(FULL, "Full control panel", "Denetim masası");
    label(2, "Close", "Kapat");
    if paused {
        label(PAUSE, "Resume all", "Tümünü sürdür");
    } else {
        label(PAUSE, "Pause all", "Tümünü duraklat");
    }
    unsafe {
        if let Ok(button) = GetDlgItem(Some(hwnd), NEXT) {
            let _ = ShowWindow(button, if has_list { SW_SHOW } else { SW_HIDE });
        }
    }
    if matches!(key.as_str(), ALL_KEY | SPAN_KEY) {
        fill(
            hwnd,
            DISPLAY,
            std::iter::once(if tr { "Tüm ekranlar" } else { "All displays" }.to_owned()),
            0,
        );
    } else {
        fill(
            hwnd,
            DISPLAY,
            app.monitors
                .iter()
                .map(|m| format!("{} · {}", m.index + 1, m.friendly_name)),
            display,
        );
    }
    fill(
        hwnd,
        WALLPAPER,
        library.iter().map(|w| w.name.clone()),
        active,
    );
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wp: WPARAM, _: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => return 1,
        REFRESH => with_app(|app| refresh(hwnd, app)),
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
        }
        WM_DESTROY => with_app(|app| app.compact = None),
        WM_COMMAND => {
            let id = (wp.0 & 0xffff) as i32;
            if id == 2 || id == FULL {
                let _ = DestroyWindow(hwnd);
                if id == FULL {
                    with_app(|app| {
                        let _ = PostMessageW(
                            Some(app.control_hwnd),
                            WM_APP_SHOW_UI,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    });
                }
                return 1;
            }
            if matches!(id, DISPLAY | WALLPAPER) && (wp.0 >> 16) as u32 != CBN_SELCHANGE {
                return 0;
            }
            let file = if id == ADD {
                crate::pick_wallpaper_file(hwnd)
            } else {
                None
            };
            with_app(|app| {
                let Some(key) = target(app, selected(hwnd, DISPLAY)) else {
                    return;
                };
                let cmd = match id {
                    DISPLAY => {
                        refresh(hwnd, app);
                        return;
                    }
                    PAUSE => UiCommand::SetManualPauseAll {
                        paused: !app.is_all_manually_paused(),
                    },
                    NEXT => UiCommand::NextWallpaper {
                        target_monitor_id: key,
                    },
                    WALLPAPER => {
                        let Some(item) = app.config.library.get(selected(hwnd, WALLPAPER)) else {
                            return;
                        };
                        UiCommand::AssignWallpaper {
                            target_monitor_id: key,
                            wallpaper_id: item.id.clone(),
                        }
                    }
                    ADD => {
                        let Some(path) = file else { return };
                        let previous = app.config.library.len();
                        app.add_wallpaper_source(path, None, None);
                        let Some(item) = app.config.library.get(previous) else {
                            return;
                        };
                        UiCommand::AssignWallpaper {
                            target_monitor_id: key,
                            wallpaper_id: item.id.clone(),
                        }
                    }
                    _ => return,
                };
                app.handle_ui_command(cmd);
            });
        }
        _ => return 0,
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_resource_contains_controls_and_supports_unicode() {
        let hwnd = create().unwrap();
        unsafe {
            for id in [DISPLAY, WALLPAPER, ADD, NEXT, PAUSE, FULL, 2] {
                assert!(GetDlgItem(Some(hwnd), id).is_ok());
            }
            fill(
                hwnd,
                WALLPAPER,
                ["Aurora".into(), "Gökyüzü".into()].into_iter(),
                1,
            );
            assert_eq!(selected(hwnd, WALLPAPER), 1);
            DestroyWindow(hwnd).unwrap();
        }
    }
}
