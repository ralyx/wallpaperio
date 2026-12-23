use crate::ipc::UiCommand;
use windows::core::{w, HSTRING};
use windows::Win32::UI::WindowsAndMessaging::MF_POPUP;

pub struct DisplayMenu {
    pub title: String,
    pub actions: Vec<(String, bool, UiCommand)>,
}

pub const FIRST_ACTION: usize = 2000;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIcon, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    SetForegroundWindow, TrackPopupMenu, HICON, MENU_ITEM_FLAGS, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD,
};

pub const WM_TRAY_CALLBACK: u32 = 0x8000 + 201;

pub const IDM_OPEN_UI: usize = 1001;
pub const IDM_TOGGLE_PAUSE: usize = 1002;
pub const IDM_TOGGLE_GAME_MODE: usize = 1003;
pub const IDM_REATTACH: usize = 1005;
pub const IDM_EXIT: usize = 1006;
pub const IDM_COMPACT: usize = 1007;

pub struct TrayIcon {
    hwnd: HWND,
    hicon: HICON,
    registered: bool,
}

impl TrayIcon {
    pub fn new(hwnd: HWND) -> Self {
        let hicon = create_horizon_icon();
        let mut tray = Self {
            hwnd,
            hicon,
            registered: false,
        };
        tray.register();
        tray
    }

    pub fn register(&mut self) {
        unsafe {
            let mut nid = self.build_nid("Wallpaperio");
            if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
                self.registered = true;
            } else {
                nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
                let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
                self.registered = true;
            }
        }
    }

    pub fn update_tooltip(&self, text: &str) {
        if !self.registered {
            return;
        }
        unsafe {
            let nid = self.build_nid(text);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    pub fn show_context_menu(
        hwnd: HWND,
        displays: &[DisplayMenu],
        paused_all: bool,
        game_mode_enabled: bool,
        turkish: bool,
    ) -> Option<usize> {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return None;
            };
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                IDM_OPEN_UI,
                if turkish {
                    w!("Wallpaperio'yu Aç")
                } else {
                    w!("Open Wallpaperio")
                },
            );
            let _ = AppendMenuW(menu, MF_STRING, IDM_COMPACT,
                if turkish { w!("Kompakt oynatıcı") } else { w!("Compact player") });
            let mut id = FIRST_ACTION;
            for display in displays {
                let Ok(sub) = CreatePopupMenu() else {
                    let _ = DestroyMenu(menu);
                    return None;
                };
                for (label, checked, _) in &display.actions {
                    let flags = if *checked { MF_CHECKED } else { MF_STRING };
                    let label = HSTRING::from(label.replace('&', "&&"));
                    let _ = AppendMenuW(sub, flags, id, &label);
                    id += 1;
                }
                let label = HSTRING::from(display.title.replace('&', "&&"));
                if AppendMenuW(menu, MF_POPUP, sub.0 as usize, &label).is_err() {
                    let _ = DestroyMenu(sub);
                }
            }
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(
                menu,
                MF_STRING | if paused_all { MF_CHECKED } else { MENU_ITEM_FLAGS(0) },
                IDM_TOGGLE_PAUSE,
                match (turkish, paused_all) {
                    (true, true) => w!("Tüm Duvar Kağıtlarını Devam Ettir"),
                    (true, false) => w!("Tüm Duvar Kağıtlarını Duraklat"),
                    (false, true) => w!("Resume All Wallpapers"),
                    (false, false) => w!("Pause All Wallpapers"),
                },
            );
            let _ = AppendMenuW(
                menu,
                MF_STRING | if game_mode_enabled { MF_CHECKED } else { MENU_ITEM_FLAGS(0) },
                IDM_TOGGLE_GAME_MODE,
                if turkish {
                    w!("Oyun Modu")
                } else {
                    w!("Game Mode")
                },
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                IDM_REATTACH,
                if turkish {
                    w!("Duvar Kağıtlarını Yeniden Bağla")
                } else {
                    w!("Re-attach Wallpapers")
                },
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                IDM_EXIT,
                if turkish {
                    w!("Wallpaperio'dan Çık")
                } else {
                    w!("Exit Wallpaperio")
                },
            );

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_NONOTIFY,
                pt.x,
                pt.y,
                None,
                hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            if cmd.0 > 0 {
                Some(cmd.0 as usize)
            } else {
                None
            }
        }
    }

    fn build_nid(&self, tooltip: &str) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: self.hicon,
            ..Default::default()
        };
        let encoded: Vec<u16> = tooltip.encode_utf16().take(127).collect();
        for (i, ch) in encoded.iter().enumerate() {
            nid.szTip[i] = *ch;
        }
        nid
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            if self.registered {
                let nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: self.hwnd,
                    uID: 1,
                    ..Default::default()
                };
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
            if !self.hicon.0.is_null() {
                let _ = DestroyIcon(self.hicon);
            }
        }
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Generates a crisp 32x32 "Horizon Frame" icon (obsidian squircle, silver rim,
/// smooth pearl-white to opal-blue wave ribbon) in memory.
fn create_horizon_icon() -> HICON {
    const W: usize = 32;
    const H: usize = 32;
    let mut bgra = vec![0u8; W * H * 4];
    let mut and_mask = vec![0xFFu8; (W / 8) * H];
    const SS: usize = 4;
    let samples = (SS * SS) as f32;

    for y in 0..H {
        for x in 0..W {
            let mut ar = 0.0f32;
            let mut ag = 0.0f32;
            let mut ab = 0.0f32;
            let mut aa = 0.0f32;

            for sy in 0..SS {
                for sx in 0..SS {
                    let fx = (x as f32 + (sx as f32 + 0.5) / SS as f32) / W as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / SS as f32) / H as f32;

                    let dx = (fx - 0.5).abs() - 0.25;
                    let dy = (fy - 0.5).abs() - 0.25;
                    let sdf = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 0.20;
                    if sdf > 0.012 {
                        continue;
                    }

                    let mut r = lerp(24.0, 12.0, fy);
                    let mut g = lerp(26.0, 13.0, fy);
                    let mut b = lerp(31.0, 17.0, fy);

                    let rim_w = 0.028;
                    let rim_d = (sdf + rim_w * 0.5).abs();
                    if rim_d < rim_w {
                        let rt = 1.0 - smoothstep(0.0, rim_w, rim_d);
                        let lum = lerp(142.0, 92.0, fy);
                        r = lerp(r, lum, rt * 0.85);
                        g = lerp(g, lum + 4.0, rt * 0.85);
                        b = lerp(b, lum + 10.0, rt * 0.85);
                    }

                    if sdf < -0.006 {
                        let wave_y = 0.50 - 0.088 * ((fx - 0.05) * std::f32::consts::TAU * 1.11).sin();
                        let d_wave = (fy - wave_y).abs();
                        if d_wave < 0.052 {
                            let wt = 1.0 - smoothstep(0.028, 0.048, d_wave);
                            r = lerp(r, lerp(246.0, 188.0, fx * 0.85), wt);
                            g = lerp(g, lerp(248.0, 210.0, fx * 0.85), wt);
                            b = lerp(b, lerp(251.0, 224.0, fx * 0.85), wt);
                        }
                    }

                    let a = 1.0 - smoothstep(-0.012, 0.012, sdf);
                    ar += r * a;
                    ag += g * a;
                    ab += b * a;
                    aa += a;
                }
            }

            let out_a = aa / samples;
            if out_a > 0.01 {
                let idx = (y * W + x) * 4;
                let inv_a = 1.0 / aa;
                bgra[idx] = (ab * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 1] = (ag * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 2] = (ar * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;

                if out_a > 0.5 {
                    let byte_idx = y * (W / 8) + (x / 8);
                    and_mask[byte_idx] &= !(1 << (7 - (x % 8)));
                }
            }
        }
    }

    unsafe {
        CreateIcon(None, W as i32, H as i32, 1, 32, and_mask.as_ptr(), bgra.as_ptr())
            .unwrap_or_default()
    }
}
