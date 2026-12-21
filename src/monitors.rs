use serde::Serialize;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, DISPLAY_DEVICEW, HDC, HMONITOR,
    MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MONITORINFOF_PRIMARY, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfoData {
    pub id: String,
    pub friendly_name: String,
    pub index: usize,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub work_x: i32,
    pub work_y: i32,
    pub work_width: i32,
    pub work_height: i32,
    pub dpi_x: u32,
    pub scale_percent: u32,
    pub hmonitor_raw: isize,
}

impl MonitorInfoData {
    pub fn rect(&self) -> RECT {
        RECT {
            left: self.x,
            top: self.y,
            right: self.x + self.width,
            bottom: self.y + self.height,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct VirtualScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl VirtualScreenRect {
    pub fn to_rect(self) -> RECT {
        RECT {
            left: self.x,
            top: self.y,
            right: self.x + self.width,
            bottom: self.y + self.height,
        }
    }
}

pub fn get_virtual_screen_rect() -> VirtualScreenRect {
    unsafe {
        let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let width = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let height = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        VirtualScreenRect {
            x,
            y,
            width,
            height,
        }
    }
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn get_friendly_monitor_name(device_name_wide: &[u16], fallback_index: usize) -> String {
    unsafe {
        let mut dd = DISPLAY_DEVICEW {
            cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if EnumDisplayDevicesW(PCWSTR(device_name_wide.as_ptr()), 0, &mut dd, 0).as_bool() {
            let name = wide_to_string(&dd.DeviceString);
            if !name.trim().is_empty() && name != "Generic PnP Monitor" {
                return name;
            }
        }
        // Fallback to adapter description
        let mut adapter = DISPLAY_DEVICEW {
            cb: std::mem::size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if EnumDisplayDevicesW(PCWSTR::null(), fallback_index as u32, &mut adapter, 0).as_bool() {
            let name = wide_to_string(&adapter.DeviceString);
            if !name.trim().is_empty() {
                return format!("Display {} ({})", fallback_index + 1, name);
            }
        }
    }
    format!("Display {}", fallback_index + 1)
}

unsafe extern "system" fn enum_monitor_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _lprect: *mut RECT,
    lparam: LPARAM,
) -> windows::core::BOOL {
    let list = &mut *(lparam.0 as *mut Vec<MonitorInfoData>);

    let mut info = MONITORINFOEXW {
        monitorInfo: MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFOEXW>() as u32,
            ..Default::default()
        },
        ..Default::default()
    };

    if GetMonitorInfoW(hmonitor, &mut info.monitorInfo as *mut _ as *mut MONITORINFO).as_bool() {
        let device_name = wide_to_string(&info.szDevice);
        let rc = info.monitorInfo.rcMonitor;
        let work = info.monitorInfo.rcWork;
        let is_primary = (info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0;

        let mut dpi_x: u32 = 96;
        let mut dpi_y: u32 = 96;
        let _ = GetDpiForMonitor(hmonitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        let scale_percent = ((dpi_x as f32 / 96.0) * 100.0).round() as u32;

        let idx = list.len();
        let friendly_name = get_friendly_monitor_name(&info.szDevice, idx);

        list.push(MonitorInfoData {
            id: device_name,
            friendly_name,
            index: idx,
            is_primary,
            x: rc.left,
            y: rc.top,
            width: (rc.right - rc.left).max(1),
            height: (rc.bottom - rc.top).max(1),
            work_x: work.left,
            work_y: work.top,
            work_width: (work.right - work.left).max(1),
            work_height: (work.bottom - work.top).max(1),
            dpi_x,
            scale_percent: scale_percent.max(100),
            hmonitor_raw: hmonitor.0 as isize,
        });
    }

    true.into()
}

pub fn enumerate_monitors() -> Vec<MonitorInfoData> {
    let mut monitors: Vec<MonitorInfoData> = Vec::new();
    unsafe {
        let ptr = &mut monitors as *mut Vec<MonitorInfoData> as isize;
        let _ = EnumDisplayMonitors(None, None, Some(enum_monitor_proc), LPARAM(ptr));
    }

    monitors.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.x.cmp(&b.x))
            .then_with(|| a.y.cmp(&b.y))
    });

    for (idx, m) in monitors.iter_mut().enumerate() {
        m.index = idx;
    }

    monitors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_at_least_one_monitor() {
        let monitors = enumerate_monitors();
        assert!(!monitors.is_empty(), "Expected at least one monitor");
        assert!(monitors[0].width > 0);
        assert!(monitors[0].height > 0);
        let vs = get_virtual_screen_rect();
        assert!(vs.width >= monitors[0].width);
        assert!(vs.height >= monitors[0].height);
    }
}
