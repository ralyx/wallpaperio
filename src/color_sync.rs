#![allow(dead_code)]

use crate::config::{app_data_dir, ColorSyncConfig};
use crate::ipc::PaletteSnapshot;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use windows::core::{w, HSTRING, PCSTR};
use windows::Win32::Foundation::{FreeLibrary, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_DWORD,
    REG_OPTION_NON_VOLATILE, REG_VALUE_TYPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendNotifyMessageW, HWND_BROADCAST, WM_DWMCOLORIZATIONCOLORCHANGED, WM_SETTINGCHANGE,
};

const DWM_KEY: &str = r"Software\Microsoft\Windows\DWM";
const EXPLORER_ACCENT_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

const BACKUP_FILE_NAME: &str = "original_colors.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivePalette {
    pub primary: Rgb,
    pub secondary: Rgb,
    pub shades: [Rgb; 8],
    pub luminance: f32,
    pub is_dark: bool,
    pub accent_hex: String,
    pub secondary_hex: String,
}

impl LivePalette {
    pub fn to_snapshot(&self, source_monitor_id: Option<String>) -> PaletteSnapshot {
        PaletteSnapshot {
            primary_hex: self.accent_hex.clone(),
            secondary_hex: self.secondary_hex.clone(),
            shades: self.shades.iter().copied().map(rgb_to_hex).collect(),
            luminance: self.luminance,
            is_dark: self.is_dark,
            source_monitor_id,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ColorBackup {
    dwm_accent_color: Option<u32>,
    dwm_colorization_color: Option<u32>,
    dwm_colorization_afterglow: Option<u32>,
    dwm_color_prevalence: Option<u32>,
    explorer_accent_color_menu: Option<u32>,
    explorer_start_color_menu: Option<u32>,
    explorer_accent_palette: Option<Vec<u8>>,
    personalize_color_prevalence: Option<u32>,
    personalize_apps_use_light_theme: Option<u32>,
    personalize_system_uses_light_theme: Option<u32>,
}

#[repr(C)]
struct DwmColorizationParams {
    colorization_color: u32,
    colorization_afterglow: u32,
    colorization_color_balance: u32,
    colorization_afterglow_balance: u32,
    colorization_blur_balance: u32,
    colorization_glass_reflection_intensity: u32,
    colorization_opaque_blend: u32,
}

pub fn rgb_to_hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
}

pub fn hex_to_rgb(hex: &str) -> Option<Rgb> {
    let cleaned = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if cleaned.len() != 6 || !cleaned.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&cleaned[0..2], 16).ok()?;
    let g = u8::from_str_radix(&cleaned[2..4], 16).ok()?;
    let b = u8::from_str_radix(&cleaned[4..6], 16).ok()?;
    Some(Rgb { r, g, b })
}

pub fn rgb_to_abgr(rgb: Rgb) -> u32 {
    0xFF_00_00_00 | ((rgb.b as u32) << 16) | ((rgb.g as u32) << 8) | (rgb.r as u32)
}

pub fn rgb_to_argb(rgb: Rgb, alpha: u8) -> u32 {
    ((alpha as u32) << 24) | ((rgb.r as u32) << 16) | ((rgb.g as u32) << 8) | (rgb.b as u32)
}

pub fn relative_luminance(rgb: Rgb) -> f32 {
    ((0.2126 * rgb.r as f32 + 0.7152 * rgb.g as f32 + 0.0722 * rgb.b as f32) / 255.0)
        .clamp(0.0, 1.0)
}

pub fn color_distance(a: Rgb, b: Rgb) -> f32 {
    let dr = a.r as f32 - b.r as f32;
    let dg = a.g as f32 - b.g as f32;
    let db = a.b as f32 - b.b as f32;
    (dr * dr + dg * dg + db * db).sqrt()
}

pub fn rgb_to_hsl(rgb: Rgb) -> (f32, f32, f32) {
    let r = rgb.r as f32 / 255.0;
    let g = rgb.g as f32 / 255.0;
    let b = rgb.b as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let l = (max + min) * 0.5;

    if delta <= f32::EPSILON {
        return (0.0, 0.0, l);
    }

    let s = if l < 0.5 {
        delta / (max + min)
    } else {
        delta / (2.0 - max - min)
    };

    let h = if (max - r).abs() <= f32::EPSILON {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= f32::EPSILON {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);

    if s <= f32::EPSILON {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return Rgb { r: v, g: v, b: v };
    }

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c * 0.5;

    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Rgb {
        r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    }
}

/// Builds Windows 11 AccentPalette shades:
/// [Light3, Light2, Light1, Base, Dark1, Dark2, Dark3, Extra]
pub fn build_accent_shades(base: Rgb) -> [Rgb; 8] {
    let (h, s, l) = rgb_to_hsl(base);
    let light3 = hsl_to_rgb(h, (s * 0.90).clamp(0.0, 1.0), (l + (1.0 - l) * 0.68).clamp(0.0, 0.97));
    let light2 = hsl_to_rgb(h, (s * 0.95).clamp(0.0, 1.0), (l + (1.0 - l) * 0.45).clamp(0.0, 0.92));
    let light1 = hsl_to_rgb(h, s, (l + (1.0 - l) * 0.22).clamp(0.0, 0.86));
    let dark1 = hsl_to_rgb(h, s, (l * 0.78).clamp(0.05, 1.0));
    let dark2 = hsl_to_rgb(h, (s * 1.04).clamp(0.0, 1.0), (l * 0.56).clamp(0.03, 1.0));
    let dark3 = hsl_to_rgb(h, (s * 1.08).clamp(0.0, 1.0), (l * 0.36).clamp(0.02, 1.0));
    let extra = hsl_to_rgb(
        (h + 24.0).rem_euclid(360.0),
        s.clamp(0.55, 0.95),
        l.clamp(0.38, 0.62),
    );
    [light3, light2, light1, base, dark1, dark2, dark3, extra]
}

pub fn build_accent_palette_bytes(shades: &[Rgb; 8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, shade) in shades.iter().enumerate() {
        let base = i * 4;
        out[base] = shade.r;
        out[base + 1] = shade.g;
        out[base + 2] = shade.b;
        out[base + 3] = 0xFF;
    }
    out
}

pub fn build_live_palette(
    primary: [u8; 3],
    secondary: [u8; 3],
    luminance_hint: Option<f32>,
) -> LivePalette {
    let primary_rgb = Rgb {
        r: primary[0],
        g: primary[1],
        b: primary[2],
    };
    let secondary_rgb = Rgb {
        r: secondary[0],
        g: secondary[1],
        b: secondary[2],
    };
    let shades = build_accent_shades(primary_rgb);
    let luminance = luminance_hint
        .unwrap_or_else(|| relative_luminance(primary_rgb))
        .clamp(0.0, 1.0);
    let is_dark = luminance < 0.5;
    let accent_hex = rgb_to_hex(primary_rgb);
    let secondary_hex = rgb_to_hex(secondary_rgb);

    LivePalette {
        primary: primary_rgb,
        secondary: secondary_rgb,
        shades,
        luminance,
        is_dark,
        accent_hex,
        secondary_hex,
    }
}

pub fn backup_file_path() -> PathBuf {
    app_data_dir().join(BACKUP_FILE_NAME)
}

pub fn ensure_backup_exists() -> Result<()> {
    let path = backup_file_path();
    if path.exists() {
        return Ok(());
    }

    let backup = ColorBackup {
        dwm_accent_color: read_hkcu_dword(DWM_KEY, "AccentColor"),
        dwm_colorization_color: read_hkcu_dword(DWM_KEY, "ColorizationColor"),
        dwm_colorization_afterglow: read_hkcu_dword(DWM_KEY, "ColorizationAfterglow"),
        dwm_color_prevalence: read_hkcu_dword(DWM_KEY, "ColorPrevalence"),
        explorer_accent_color_menu: read_hkcu_dword(EXPLORER_ACCENT_KEY, "AccentColorMenu"),
        explorer_start_color_menu: read_hkcu_dword(EXPLORER_ACCENT_KEY, "StartColorMenu"),
        explorer_accent_palette: read_hkcu_binary(EXPLORER_ACCENT_KEY, "AccentPalette"),
        personalize_color_prevalence: read_hkcu_dword(PERSONALIZE_KEY, "ColorPrevalence"),
        personalize_apps_use_light_theme: read_hkcu_dword(PERSONALIZE_KEY, "AppsUseLightTheme"),
        personalize_system_uses_light_theme: read_hkcu_dword(
            PERSONALIZE_KEY,
            "SystemUsesLightTheme",
        ),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&backup)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    tracing::info!("Backed up original Windows colors to {}", path.display());
    Ok(())
}

pub fn apply_windows_accent(
    palette: &LivePalette,
    cfg: &ColorSyncConfig,
    last_is_dark: &mut Option<bool>,
) -> Result<()> {
    ensure_backup_exists()?;

    let accent_abgr = rgb_to_abgr(palette.primary);
    let colorization_argb = rgb_to_argb(palette.primary, 0xC4);
    let afterglow_argb = rgb_to_argb(palette.secondary, 0xC4);
    let start_abgr = rgb_to_abgr(palette.shades[4]);
    let palette_bytes = build_accent_palette_bytes(&palette.shades);

    write_hkcu_dword(DWM_KEY, "AccentColor", accent_abgr)?;
    write_hkcu_dword(DWM_KEY, "ColorizationColor", colorization_argb)?;
    write_hkcu_dword(DWM_KEY, "ColorizationAfterglow", afterglow_argb)?;
    write_hkcu_dword(
        DWM_KEY,
        "ColorPrevalence",
        u32::from(cfg.apply_to_titlebars),
    )?;

    write_hkcu_dword(EXPLORER_ACCENT_KEY, "AccentColorMenu", accent_abgr)?;
    write_hkcu_dword(EXPLORER_ACCENT_KEY, "StartColorMenu", start_abgr)?;
    write_hkcu_binary(EXPLORER_ACCENT_KEY, "AccentPalette", &palette_bytes)?;

    write_hkcu_dword(
        PERSONALIZE_KEY,
        "ColorPrevalence",
        u32::from(cfg.apply_to_taskbar),
    )?;

    if cfg.auto_light_dark_theme {
        let desired_is_dark = if palette.luminance > 0.62 {
            Some(false)
        } else if palette.luminance < 0.42 {
            Some(true)
        } else {
            *last_is_dark
        };

        if let Some(is_dark) = desired_is_dark {
            if *last_is_dark != Some(is_dark) {
                let use_light = u32::from(!is_dark);
                write_hkcu_dword(PERSONALIZE_KEY, "AppsUseLightTheme", use_light)?;
                write_hkcu_dword(PERSONALIZE_KEY, "SystemUsesLightTheme", use_light)?;
                *last_is_dark = Some(is_dark);
            }
        }
    }

    trigger_dwm_colorization_update(colorization_argb, afterglow_argb);
    broadcast_color_change(colorization_argb);
    Ok(())
}

pub fn restore_original_colors() -> Result<()> {
    let path = backup_file_path();
    if !path.exists() {
        return Ok(());
    }

    let raw = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read color backup at {}", path.display()))?;
    let backup: ColorBackup = serde_json::from_str(&raw)
        .with_context(|| format!("Failed to parse color backup at {}", path.display()))?;

    restore_hkcu_dword(DWM_KEY, "AccentColor", backup.dwm_accent_color);
    restore_hkcu_dword(DWM_KEY, "ColorizationColor", backup.dwm_colorization_color);
    restore_hkcu_dword(
        DWM_KEY,
        "ColorizationAfterglow",
        backup.dwm_colorization_afterglow,
    );
    restore_hkcu_dword(DWM_KEY, "ColorPrevalence", backup.dwm_color_prevalence);

    restore_hkcu_dword(
        EXPLORER_ACCENT_KEY,
        "AccentColorMenu",
        backup.explorer_accent_color_menu,
    );
    restore_hkcu_dword(
        EXPLORER_ACCENT_KEY,
        "StartColorMenu",
        backup.explorer_start_color_menu,
    );
    restore_hkcu_binary(
        EXPLORER_ACCENT_KEY,
        "AccentPalette",
        backup.explorer_accent_palette.as_deref(),
    );

    restore_hkcu_dword(
        PERSONALIZE_KEY,
        "ColorPrevalence",
        backup.personalize_color_prevalence,
    );
    restore_hkcu_dword(
        PERSONALIZE_KEY,
        "AppsUseLightTheme",
        backup.personalize_apps_use_light_theme,
    );
    restore_hkcu_dword(
        PERSONALIZE_KEY,
        "SystemUsesLightTheme",
        backup.personalize_system_uses_light_theme,
    );

    let colorization = backup.dwm_colorization_color.unwrap_or(0xC4_00_78_D4);
    let afterglow = backup.dwm_colorization_afterglow.unwrap_or(colorization);
    trigger_dwm_colorization_update(colorization, afterglow);
    broadcast_color_change(colorization);
    tracing::info!("Restored original Windows colors from {}", path.display());
    Ok(())
}

fn trigger_dwm_colorization_update(colorization_argb: u32, afterglow_argb: u32) {
    type DwmSetColorizationParametersFn =
        unsafe extern "system" fn(*const DwmColorizationParams, i32) -> i32;

    unsafe {
        let Ok(module) = LoadLibraryW(w!("dwmapi.dll")) else {
            tracing::warn!("Failed to load dwmapi.dll for live colorization update");
            return;
        };

        if let Some(proc_addr) = GetProcAddress(module, PCSTR(131 as *const u8)) {
            let set_params: DwmSetColorizationParametersFn = std::mem::transmute(proc_addr);
            let params = DwmColorizationParams {
                colorization_color: colorization_argb,
                colorization_afterglow: afterglow_argb,
                colorization_color_balance: 89,
                colorization_afterglow_balance: 10,
                colorization_blur_balance: 1,
                colorization_glass_reflection_intensity: 0,
                colorization_opaque_blend: 0,
            };
            let hr = set_params(&params, 0);
            if hr < 0 {
                tracing::debug!("DwmSetColorizationParameters returned HRESULT 0x{:08x}", hr);
            }
        } else {
            tracing::debug!("dwmapi.dll ordinal 131 (DwmSetColorizationParameters) not found");
        }

        let _ = FreeLibrary(module);
    }
}

fn broadcast_color_change(colorization_argb: u32) {
    unsafe {
        let _ = SendNotifyMessageW(
            HWND_BROADCAST,
            WM_DWMCOLORIZATIONCOLORCHANGED,
            WPARAM(colorization_argb as usize),
            LPARAM(1),
        );
        let _ = SendNotifyMessageW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("ImmersiveColorSet").as_ptr() as isize),
        );
    }
}

fn read_hkcu_dword(subkey: &str, name: &str) -> Option<u32> {
    unsafe {
        let mut key = HKEY::default();
        let subkey_w = HSTRING::from(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey_w, None, KEY_READ, &mut key).is_err() {
            return None;
        }
        let name_w = HSTRING::from(name);
        let mut value_type = REG_VALUE_TYPE::default();
        let mut data = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = RegQueryValueExW(
            key,
            &name_w,
            None,
            Some(&mut value_type),
            Some((&mut data as *mut u32) as *mut u8),
            Some(&mut size),
        );
        let _ = RegCloseKey(key);
        if status.is_ok() && value_type == REG_DWORD && size == 4 {
            Some(data)
        } else {
            None
        }
    }
}

fn read_hkcu_binary(subkey: &str, name: &str) -> Option<Vec<u8>> {
    unsafe {
        let mut key = HKEY::default();
        let subkey_w = HSTRING::from(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey_w, None, KEY_READ, &mut key).is_err() {
            return None;
        }
        let name_w = HSTRING::from(name);
        let mut value_type = REG_VALUE_TYPE::default();
        let mut size = 0u32;
        let probe = RegQueryValueExW(
            key,
            &name_w,
            None,
            Some(&mut value_type),
            None,
            Some(&mut size),
        );
        if probe.is_err() || value_type != REG_BINARY || size == 0 {
            let _ = RegCloseKey(key);
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        let status = RegQueryValueExW(
            key,
            &name_w,
            None,
            Some(&mut value_type),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(key);
        if status.is_ok() {
            buf.truncate(size as usize);
            Some(buf)
        } else {
            None
        }
    }
}

fn write_hkcu_dword(subkey: &str, name: &str, value: u32) -> Result<()> {
    unsafe {
        let mut key = HKEY::default();
        let subkey_w = HSTRING::from(subkey);
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &subkey_w,
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        );
        if status.is_err() {
            return Err(anyhow::anyhow!(
                "RegCreateKeyExW failed for HKCU\\{} (code {})",
                subkey,
                status.0
            ));
        }
        let name_w = HSTRING::from(name);
        let bytes = value.to_le_bytes();
        let write_status = RegSetValueExW(key, &name_w, None, REG_DWORD, Some(&bytes));
        let _ = RegCloseKey(key);
        if write_status.is_err() {
            return Err(anyhow::anyhow!(
                "RegSetValueExW failed for HKCU\\{}\\{} (code {})",
                subkey,
                name,
                write_status.0
            ));
        }
    }
    Ok(())
}

fn write_hkcu_binary(subkey: &str, name: &str, bytes: &[u8]) -> Result<()> {
    unsafe {
        let mut key = HKEY::default();
        let subkey_w = HSTRING::from(subkey);
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &subkey_w,
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        );
        if status.is_err() {
            return Err(anyhow::anyhow!(
                "RegCreateKeyExW failed for HKCU\\{} (code {})",
                subkey,
                status.0
            ));
        }
        let name_w = HSTRING::from(name);
        let write_status = RegSetValueExW(key, &name_w, None, REG_BINARY, Some(bytes));
        let _ = RegCloseKey(key);
        if write_status.is_err() {
            return Err(anyhow::anyhow!(
                "RegSetValueExW failed for HKCU\\{}\\{} (code {})",
                subkey,
                name,
                write_status.0
            ));
        }
    }
    Ok(())
}

fn delete_hkcu_value(subkey: &str, name: &str) {
    unsafe {
        let mut key = HKEY::default();
        let subkey_w = HSTRING::from(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey_w, None, KEY_SET_VALUE, &mut key).is_ok() {
            let name_w = HSTRING::from(name);
            let _ = RegDeleteValueW(key, &name_w);
            let _ = RegCloseKey(key);
        }
    }
}

fn restore_hkcu_dword(subkey: &str, name: &str, value: Option<u32>) {
    match value {
        Some(v) => {
            if let Err(err) = write_hkcu_dword(subkey, name, v) {
                tracing::warn!("Failed to restore HKCU\\{}\\{}: {}", subkey, name, err);
            }
        }
        None => delete_hkcu_value(subkey, name),
    }
}

fn restore_hkcu_binary(subkey: &str, name: &str, value: Option<&[u8]>) {
    match value {
        Some(bytes) => {
            if let Err(err) = write_hkcu_binary(subkey, name, bytes) {
                tracing::warn!("Failed to restore HKCU\\{}\\{}: {}", subkey, name, err);
            }
        }
        None => delete_hkcu_value(subkey, name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_conversion_round_trip() {
        let rgb = Rgb {
            r: 0x22,
            g: 0xd3,
            b: 0xee,
        };
        assert_eq!(rgb_to_hex(rgb), "#22d3ee");
        assert_eq!(hex_to_rgb("#22d3ee"), Some(rgb));
        assert_eq!(hex_to_rgb("22D3EE"), Some(rgb));
        assert_eq!(hex_to_rgb("#12345"), None);
        assert_eq!(hex_to_rgb("#zzzzzz"), None);
    }

    #[test]
    fn abgr_and_argb_packing() {
        let rgb = Rgb {
            r: 0x11,
            g: 0x22,
            b: 0x33,
        };
        assert_eq!(rgb_to_abgr(rgb), 0xFF_33_22_11);
        assert_eq!(rgb_to_argb(rgb, 0xC4), 0xC4_11_22_33);
        assert_eq!(rgb_to_argb(rgb, 0x00), 0x00_11_22_33);
    }

    #[test]
    fn hsl_round_trip_various_colors() {
        let samples = [
            Rgb { r: 0, g: 0, b: 0 },
            Rgb { r: 255, g: 255, b: 255 },
            Rgb { r: 128, g: 128, b: 128 },
            Rgb { r: 34, g: 211, b: 238 },
            Rgb { r: 168, g: 85, b: 247 },
            Rgb { r: 236, g: 72, b: 153 },
            Rgb { r: 255, g: 120, b: 15 },
        ];

        for sample in samples {
            let (h, s, l) = rgb_to_hsl(sample);
            assert!((0.0..360.0).contains(&h));
            assert!((0.0..=1.0).contains(&s));
            assert!((0.0..=1.0).contains(&l));
            let back = hsl_to_rgb(h, s, l);
            assert!(
                color_distance(sample, back) <= 2.0,
                "Expected {:?} close to {:?} (h={h}, s={s}, l={l})",
                sample,
                back
            );
        }
    }

    #[test]
    fn accent_shades_ordered_and_distinct() {
        let base = Rgb {
            r: 0x22,
            g: 0xd3,
            b: 0xee,
        };
        let shades = build_accent_shades(base);
        assert_eq!(shades[3], base);

        let lums: Vec<f32> = shades[..7].iter().copied().map(relative_luminance).collect();
        for pair in lums.windows(2) {
            assert!(
                pair[0] > pair[1],
                "Expected shades[0..7] strictly descending in luminance: {:?}",
                lums
            );
        }

        for i in 0..shades.len() {
            for j in (i + 1)..shades.len() {
                assert_ne!(shades[i], shades[j], "Shades {} and {} collided", i, j);
            }
        }
    }

    #[test]
    fn accent_palette_bytes_format() {
        let base = Rgb {
            r: 0x3b,
            g: 0x82,
            b: 0xf6,
        };
        let shades = build_accent_shades(base);
        let bytes = build_accent_palette_bytes(&shades);
        assert_eq!(bytes.len(), 32);
        for (i, shade) in shades.iter().enumerate() {
            assert_eq!(bytes[i * 4], shade.r);
            assert_eq!(bytes[i * 4 + 1], shade.g);
            assert_eq!(bytes[i * 4 + 2], shade.b);
            assert_eq!(bytes[i * 4 + 3], 0xFF);
        }
    }

    #[test]
    fn color_distance_and_luminance() {
        let black = Rgb { r: 0, g: 0, b: 0 };
        let white = Rgb {
            r: 255,
            g: 255,
            b: 255,
        };
        assert_eq!(color_distance(black, black), 0.0);
        assert!((color_distance(black, white) - (3.0f32 * 255.0 * 255.0).sqrt()).abs() < 0.01);
        assert!((relative_luminance(black) - 0.0).abs() < 0.0001);
        assert!((relative_luminance(white) - 1.0).abs() < 0.0001);
        assert!(
            relative_luminance(Rgb { r: 0, g: 255, b: 0 })
                > relative_luminance(Rgb { r: 255, g: 0, b: 0 })
        );
        assert!(
            relative_luminance(Rgb { r: 255, g: 0, b: 0 })
                > relative_luminance(Rgb { r: 0, g: 0, b: 255 })
        );
    }

    #[test]
    fn live_palette_snapshot_fields() {
        let palette = build_live_palette([0x22, 0xd3, 0xee], [0xa8, 0x55, 0xf7], Some(0.32));
        assert_eq!(palette.accent_hex, "#22d3ee");
        assert_eq!(palette.secondary_hex, "#a855f7");
        assert!(palette.is_dark);
        let snap = palette.to_snapshot(Some("MONITOR1".to_string()));
        assert_eq!(snap.primary_hex, "#22d3ee");
        assert_eq!(snap.secondary_hex, "#a855f7");
        assert_eq!(snap.shades.len(), 8);
        assert_eq!(snap.source_monitor_id.as_deref(), Some("MONITOR1"));
    }
}
