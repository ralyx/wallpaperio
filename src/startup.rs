use crate::config::ProcessPriority;
use anyhow::Result;
use std::path::Path;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS, IDLE_PRIORITY_CLASS,
    NORMAL_PRIORITY_CLASS,
};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "Wallpaperio";

pub fn set_start_with_windows(enabled: bool) -> Result<()> {
    unsafe {
        if enabled {
            let exe = std::env::current_exe()?;
            let cmd = format!("\"{}\" --minimized", exe.to_string_lossy());
            let mut key = HKEY::default();
            let subkey = HSTRING::from(RUN_KEY_PATH);
            let status = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &subkey,
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut key,
                None,
            );
            if status.is_ok() {
                let name = HSTRING::from(RUN_VALUE_NAME);
                let wide_val: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(
                    wide_val.as_ptr() as *const u8,
                    wide_val.len() * 2,
                );
                let _ = RegSetValueExW(key, &name, None, REG_SZ, Some(bytes));
                let _ = RegCloseKey(key);
            }
        } else {
            let mut key = HKEY::default();
            let subkey = HSTRING::from(RUN_KEY_PATH);
            if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, None, KEY_SET_VALUE, &mut key).is_ok() {
                let name = HSTRING::from(RUN_VALUE_NAME);
                let _ = RegDeleteValueW(key, &name);
                let _ = RegCloseKey(key);
            }
        }
    }
    Ok(())
}

pub fn apply_process_priority(priority: ProcessPriority) {
    let class = match priority {
        ProcessPriority::Idle => IDLE_PRIORITY_CLASS,
        ProcessPriority::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
        ProcessPriority::Normal => NORMAL_PRIORITY_CLASS,
    };
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), class);
    }
}

pub fn pick_wallpaper_file(owner: HWND) -> Option<String> {
    // Double-null terminated UTF-16 filter pairs.
    let filter_str = concat!(
        "All Supported Media (*.mp4;*.webm;*.mkv;*.mov;*.m4v;*.avi;*.wmv;*.gif;*.webp;*.apng;*.png;*.jpg;*.jpeg;*.bmp;*.avif;*.html;*.htm)\0",
        "*.mp4;*.webm;*.mkv;*.mov;*.m4v;*.avi;*.wmv;*.gif;*.webp;*.apng;*.png;*.jpg;*.jpeg;*.bmp;*.avif;*.html;*.htm\0",
        "Videos (*.mp4;*.webm;*.mkv;*.mov;*.m4v;*.avi;*.wmv;*.ogv)\0",
        "*.mp4;*.webm;*.mkv;*.mov;*.m4v;*.avi;*.wmv;*.ogv\0",
        "Animated Images (*.gif;*.webp;*.apng)\0",
        "*.gif;*.webp;*.apng\0",
        "Static Images (*.png;*.jpg;*.jpeg;*.bmp;*.avif)\0",
        "*.png;*.jpg;*.jpeg;*.bmp;*.avif\0",
        "Interactive HTML (*.html;*.htm)\0",
        "*.html;*.htm\0",
        "All Files (*.*)\0*.*\0\0"
    );
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let mut file_buf = vec![0u16; 1024];

    unsafe {
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            nFilterIndex: 1,
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            lpstrTitle: w!("Choose a Wallpaper File"),
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
            ..Default::default()
        };

        if GetOpenFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let s = String::from_utf16_lossy(&file_buf[..end]);
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

pub fn open_folder_in_explorer(path: &Path) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

pub fn open_url_in_browser(url: &str) -> Result<()> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(anyhow::anyhow!("URL cannot be empty"));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(anyhow::anyhow!("URL contains invalid control characters"));
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("https://")
        && !lower.starts_with("http://")
        && !lower.starts_with("mailto:")
    {
        return Err(anyhow::anyhow!(
            "Unsupported URL scheme (only https://, http://, and mailto: are allowed)"
        ));
    }

    let url_h = HSTRING::from(trimmed);
    let res = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(url_h.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = res.0 as isize;
    if code <= 32 {
        return Err(anyhow::anyhow!(
            "Failed to open URL in browser (ShellExecuteW code {code})"
        ));
    }
    Ok(())
}

pub fn pick_attachment_file(owner: HWND) -> Option<String> {
    let filter_str = concat!(
        "Logs, Images & Archives (*.log;*.txt;*.png;*.jpg;*.jpeg;*.zip;*.json)\0",
        "*.log;*.txt;*.png;*.jpg;*.jpeg;*.zip;*.json\0",
        "All Files (*.*)\0*.*\0\0"
    );
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let mut file_buf = vec![0u16; 1024];

    unsafe {
        let mut ofn = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            nFilterIndex: 1,
            lpstrFile: windows::core::PWSTR(file_buf.as_mut_ptr()),
            nMaxFile: file_buf.len() as u32,
            lpstrTitle: w!("Choose an Attachment File"),
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
            ..Default::default()
        };

        if GetOpenFileNameW(&mut ofn).as_bool() {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let s = String::from_utf16_lossy(&file_buf[..end]);
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}
