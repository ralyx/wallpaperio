use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Renders the minimalist "Horizon Frame" logo (obsidian squircle, razor-thin silver rim,
/// smooth pearl-white to opal-blue sinusoidal wave ribbon) at `size x size` BGRA pixels.
fn render_horizon_frame_bgra(size: u32) -> Vec<u8> {
    let s = size as usize;
    let mut bgra = vec![0u8; s * s * 4];
    let inv = 1.0 / s as f32;
    let ss = if size <= 48 { 4 } else { 2 }; // supersampling for razor-sharp edges
    let ss_inv = 1.0 / ss as f32;
    let samples = (ss * ss) as f32;

    for y in 0..s {
        for x in 0..s {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;

            for sy in 0..ss {
                for sx in 0..ss {
                    let fx = (x as f32 + (sx as f32 + 0.5) * ss_inv) * inv;
                    let fy = (y as f32 + (sy as f32 + 0.5) * ss_inv) * inv;

                    // Superellipse-like rounded square (Apple squircle feel)
                    let dx = (fx - 0.5).abs() - 0.25;
                    let dy = (fy - 0.5).abs() - 0.25;
                    let sdf = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 0.20;

                    if sdf > 0.008 {
                        continue;
                    }

                    // Matte obsidian base with very subtle vertical sheen
                    let mut r = lerp(24.0, 12.0, fy);
                    let mut g = lerp(26.0, 13.0, fy);
                    let mut b = lerp(31.0, 17.0, fy);

                    // Hairline silver rim
                    let rim_width = if size <= 24 { 0.036 } else { 0.018 };
                    let rim_dist = (sdf + rim_width * 0.5).abs();
                    if rim_dist < rim_width {
                        let rim_t = 1.0 - smoothstep(0.0, rim_width, rim_dist);
                        let rim_lum = lerp(138.0, 88.0, fy);
                        r = lerp(r, rim_lum, rim_t * 0.85);
                        g = lerp(g, rim_lum + 4.0, rim_t * 0.85);
                        b = lerp(b, rim_lum + 10.0, rim_t * 0.85);
                    }

                    // Smooth edge-to-edge sinusoidal horizon wave ribbon
                    if sdf < -0.006 {
                        let wave_y = 0.50 - 0.088 * ((fx - 0.05) * std::f32::consts::TAU * 1.11).sin();
                        let half_thick = if size <= 24 { 0.046 } else { 0.032 };
                        let d_wave = (fy - wave_y).abs();
                        if d_wave < half_thick + 0.012 {
                            let wt = 1.0 - smoothstep(half_thick - 0.008, half_thick + 0.008, d_wave);
                            // Pearl white (#F5F7FA) softly shifting toward Opal Iceberg Blue (#B5CCD9)
                            let wr = lerp(246.0, 188.0, fx * 0.85);
                            let wg = lerp(248.0, 210.0, fx * 0.85);
                            let wb = lerp(251.0, 224.0, fx * 0.85);
                            r = lerp(r, wr, wt);
                            g = lerp(g, wg, wt);
                            b = lerp(b, wb, wt);
                        }
                    }

                    let a = 1.0 - smoothstep(-0.008, 0.008, sdf);
                    acc_r += r * a;
                    acc_g += g * a;
                    acc_b += b * a;
                    acc_a += a;
                }
            }

            let out_a = acc_a / samples;
            if out_a > 0.001 {
                let idx = (y * s + x) * 4;
                let inv_a = 1.0 / acc_a;
                bgra[idx] = (acc_b * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 1] = (acc_g * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 2] = (acc_r * inv_a).clamp(0.0, 255.0) as u8;
                bgra[idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    bgra
}

/// Builds a 32-bit bottom-up BMP-in-ICO image entry (including AND mask).
fn build_ico_dib_entry(size: u32) -> Vec<u8> {
    let top_down = render_horizon_frame_bgra(size);
    let s = size as usize;
    let xor_size = s * s * 4;
    let mask_row_bytes = ((s + 31) / 32) * 4;
    let and_size = mask_row_bytes * s;
    let mut dib = Vec::with_capacity(40 + xor_size + and_size);

    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    dib.extend_from_slice(&((xor_size + and_size) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Bottom-up XOR BGRA rows
    for y in (0..s).rev() {
        let start = y * s * 4;
        dib.extend_from_slice(&top_down[start..start + s * 4]);
    }

    // Bottom-up AND mask (1 = transparent, 0 = opaque)
    let mut and_mask = vec![0u8; and_size];
    for y in (0..s).rev() {
        let dst_row = (s - 1 - y) * mask_row_bytes;
        for x in 0..s {
            let alpha = top_down[(y * s + x) * 4 + 3];
            if alpha < 128 {
                and_mask[dst_row + (x / 8)] |= 1 << (7 - (x % 8));
            }
        }
    }
    dib.extend_from_slice(&and_mask);
    dib
}

fn write_multi_size_ico(out_path: &Path) -> std::io::Result<()> {
    let sizes = [16u32, 32, 48, 256];
    let entries: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&sz| (sz, build_ico_dib_entry(sz)))
        .collect();

    let mut ico = Vec::new();
    // ICONDIR header
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    ico.extend_from_slice(&(entries.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (entries.len() as u32) * 16;
    for (sz, data) in &entries {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        ico.push(dim); // width
        ico.push(dim); // height
        ico.push(0); // colors
        ico.push(0); // reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }

    for (_, data) in entries {
        ico.extend_from_slice(&data);
    }

    fs::write(out_path, ico)
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(output) = Command::new("where").arg("rc.exe").output() {
        if output.status.success() {
            if let Some(first) = String::from_utf8_lossy(&output.stdout).lines().next() {
                let p = PathBuf::from(first.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(rd) = fs::read_dir(&kits) {
        let mut candidates: Vec<PathBuf> = rd
            .filter_map(|e| e.ok())
            .map(|e| e.path().join("x64").join("rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        return candidates.pop();
    }
    None
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let manifest_path = PathBuf::from(&manifest_dir).join("app.manifest");
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/compact.rc");

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "msvc" {
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            manifest_path.display()
        );

        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
        let ico_path = out_dir.join("app.ico");
        let rc_path = out_dir.join("app.rc");
        let res_path = out_dir.join("app.res");

        if write_multi_size_ico(&ico_path).is_ok() {
            // Use relative filename inside OUT_DIR so rc.exe handles Unicode parent paths (e.g. "Masaüstü").
            let rc_content = concat!("1 ICON \"app.ico\"\r\n", include_str!("assets/compact.rc"));
            if fs::write(&rc_path, rc_content).is_ok() {
                if let Some(rc_exe) = find_rc_exe() {
                    let output = Command::new(rc_exe)
                        .current_dir(&out_dir)
                        .arg("/nologo")
                        .arg("/fo")
                        .arg("app.res")
                        .arg("app.rc")
                        .output();
                    match output {
                        Ok(out) if out.status.success() && res_path.is_file() => {
                            println!("cargo:rustc-link-arg={}", res_path.display());
                        }
                        Ok(out) => {
                            let err = String::from_utf8_lossy(&out.stderr);
                            let stdout = String::from_utf8_lossy(&out.stdout);
                            println!(
                                "cargo:warning=rc.exe failed ({}): {} {}",
                                out.status,
                                err.trim(),
                                stdout.trim()
                            );
                        }
                        Err(e) => {
                            println!("cargo:warning=failed to launch rc.exe: {e}");
                        }
                    }
                } else {
                    println!("cargo:warning=rc.exe not found; exe icon not embedded");
                }
            }
        }
    }
}
