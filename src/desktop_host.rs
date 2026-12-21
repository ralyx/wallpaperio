use anyhow::{anyhow, Result};
use tracing::{debug, info, warn};
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    MapWindowPoints, RedrawWindow, RDW_ALLCHILDREN, RDW_ERASE, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetWindowLongPtrW, SendMessageTimeoutW,
    SetLayeredWindowAttributes, SetParent, SetWindowLongPtrW, SetWindowPos,
    SystemParametersInfoW, GWL_EXSTYLE, GWL_STYLE, HWND_BOTTOM, HWND_TOP, LWA_ALPHA, SMTO_NORMAL,
    SPIF_SENDCHANGE, SPI_SETDESKWALLPAPER, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP, WS_THICKFRAME,
    WS_VISIBLE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopMode {
    RaisedDesktop24H2,
    ClassicWorkerW,
    FallbackProgman,
}

impl DesktopMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            DesktopMode::RaisedDesktop24H2 => "RaisedDesktop24H2",
            DesktopMode::ClassicWorkerW => "ClassicWorkerW",
            DesktopMode::FallbackProgman => "FallbackProgman",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DesktopTarget {
    pub parent_hwnd: HWND,
    pub insert_after_hwnd: Option<HWND>,
    pub mode: DesktopMode,
}

struct WorkerSearchCtx {
    worker_hwnd: HWND,
}

unsafe extern "system" fn find_worker_after_defview(
    hwnd: HWND,
    lparam: LPARAM,
) -> windows::core::BOOL {
    let ctx = &mut *(lparam.0 as *mut WorkerSearchCtx);
    let def_view = FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), None).unwrap_or_default();
    if !def_view.0.is_null() {
        let next_worker =
            FindWindowExW(None, Some(hwnd), w!("WorkerW"), None).unwrap_or_default();
        if !next_worker.0.is_null() {
            ctx.worker_hwnd = next_worker;
            return false.into();
        }
    }
    true.into()
}

pub fn discover_desktop_target() -> Result<DesktopTarget> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None)
            .map_err(|_| anyhow!("Failed to locate Progman window"))?;
        if progman.0.is_null() {
            return Err(anyhow!("Progman window handle is null"));
        }

        // Send 0x052C to ensure Explorer spawns the background WorkerW layer
        // (or activates the Windows 11 24H2+ raised desktop composition).
        let mut msg_result: usize = 0;
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0x0D),
            LPARAM(0x01),
            SMTO_NORMAL,
            1000,
            Some(&mut msg_result),
        );

        let def_view =
            FindWindowExW(Some(progman), None, w!("SHELLDLL_DefView"), None).unwrap_or_default();
        let child_worker =
            FindWindowExW(Some(progman), None, w!("WorkerW"), None).unwrap_or_default();
        let progman_ex = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32;

        debug!(
            progman = ?progman.0,
            def_view = ?def_view.0,
            child_worker = ?child_worker.0,
            progman_ex = format!("0x{:X}", progman_ex),
            "Inspected desktop window hierarchy"
        );

        // Windows 11 24H2+ Raised Desktop architecture:
        // Progman hosts SHELLDLL_DefView and a child WorkerW (or uses WS_EX_NOREDIRECTIONBITMAP).
        if !def_view.0.is_null()
            && (!child_worker.0.is_null() || (progman_ex & WS_EX_NOREDIRECTIONBITMAP.0) != 0)
        {
            info!("Detected Windows 11 24H2+ Raised Desktop architecture");
            return Ok(DesktopTarget {
                parent_hwnd: progman,
                insert_after_hwnd: Some(def_view),
                mode: DesktopMode::RaisedDesktop24H2,
            });
        }

        // Classic Windows 10 / Windows 11 <=23H2 WorkerW architecture:
        let mut ctx = WorkerSearchCtx {
            worker_hwnd: HWND::default(),
        };
        let _ = EnumWindows(
            Some(find_worker_after_defview),
            LPARAM(&mut ctx as *mut _ as isize),
        );

        if ctx.worker_hwnd.0.is_null() {
            // Retry with the classic (0, 0) payload once.
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL,
                1000,
                Some(&mut msg_result),
            );
            let _ = EnumWindows(
                Some(find_worker_after_defview),
                LPARAM(&mut ctx as *mut _ as isize),
            );
        }

        if !ctx.worker_hwnd.0.is_null() {
            info!(worker = ?ctx.worker_hwnd.0, "Detected Classic WorkerW desktop architecture");
            return Ok(DesktopTarget {
                parent_hwnd: ctx.worker_hwnd,
                insert_after_hwnd: None,
                mode: DesktopMode::ClassicWorkerW,
            });
        }

        warn!("Could not find ideal WorkerW; falling back to Progman child host");
        let insert_after = if !def_view.0.is_null() {
            Some(def_view)
        } else {
            Some(HWND_BOTTOM)
        };
        Ok(DesktopTarget {
            parent_hwnd: progman,
            insert_after_hwnd: insert_after,
            mode: DesktopMode::FallbackProgman,
        })
    }
}

pub fn attach_wallpaper_window(hwnd: HWND, screen_rect: RECT, target: &DesktopTarget) -> Result<()> {
    unsafe {
        // Convert screen coordinates to parent client coordinates so negative monitor origins work.
        let mut pts = [
            POINT {
                x: screen_rect.left,
                y: screen_rect.top,
            },
            POINT {
                x: screen_rect.right,
                y: screen_rect.bottom,
            },
        ];
        MapWindowPoints(None, Some(target.parent_hwnd), &mut pts);
        let rel_x = pts[0].x;
        let rel_y = pts[0].y;
        let width = (screen_rect.right - screen_rect.left).max(1);
        let height = (screen_rect.bottom - screen_rect.top).max(1);

        // Update style to child window cleanly.
        let mut style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        style &= !(WS_POPUP.0 | WS_CAPTION.0 | WS_THICKFRAME.0);
        style |= WS_CHILD.0 | WS_VISIBLE.0 | WS_CLIPSIBLINGS.0 | WS_CLIPCHILDREN.0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as isize);

        // Extended styles: on 24H2+ Raised Desktop we MUST apply WS_EX_LAYERED + SetLayeredWindowAttributes.
        let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        ex_style |= WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0;
        if target.mode == DesktopMode::RaisedDesktop24H2 {
            ex_style |= WS_EX_LAYERED.0;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style as isize);

        if target.mode == DesktopMode::RaisedDesktop24H2 {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
        }

        let _ = SetParent(hwnd, Some(target.parent_hwnd));

        let insert_after = target.insert_after_hwnd.unwrap_or(HWND_TOP);
        SetWindowPos(
            hwnd,
            Some(insert_after),
            rel_x,
            rel_y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        )?;

        debug!(
            hwnd = ?hwnd.0,
            mode = target.mode.as_str(),
            rel_x,
            rel_y,
            width,
            height,
            "Attached wallpaper window behind desktop icons"
        );
    }
    Ok(())
}

pub fn restore_system_wallpaper() {
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_SENDCHANGE);
        if let Ok(progman) = FindWindowW(w!("Progman"), None) {
            if !progman.0.is_null() {
                let _ = RedrawWindow(
                    Some(progman),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
                );
            }
        }
    }
}
