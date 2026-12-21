use crate::config::{downloads_dir, now_unix_secs, tools_dir};
use crate::ipc::{
    YoutubeDownloadRequest, YoutubeJobProgress, YoutubeMetadata, YoutubeToolsSnapshot,
};
use anyhow::{anyhow, Result};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use tracing::{info, warn};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const WINGET_PACKAGES_MAX_DEPTH: usize = 6;
const PROGRESS_PREFIX: &str = "WP_PROG|";
const OUTPUT_PREFIX: &str = "WP_OUT|";

fn new_hidden_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

struct PidGuard(Arc<AtomicU32>);

impl Drop for PidGuard {
    fn drop(&mut self) {
        self.0.store(0, Ordering::SeqCst);
    }
}

fn find_file_recursive(dir: &Path, target_name: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 || !dir.is_dir() {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.eq_ignore_ascii_case(target_name) {
                    return Some(path);
                }
            }
        } else if path.is_dir() {
            subdirs.push(path);
        }
    }
    for subdir in subdirs {
        if let Some(found) = find_file_recursive(&subdir, target_name, max_depth - 1) {
            return Some(found);
        }
    }
    None
}

fn winget_local_apps_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|local| PathBuf::from(local).join("Microsoft").join("WindowsApps").join("winget.exe"))
}

/// Discovers a CLI executable in Wallpaperio's managed tools dir, WinGet links/packages, and `PATH`.
pub fn find_binary(name: &str) -> Option<PathBuf> {
    // 1. Managed tools directory
    let managed = tools_dir().join(name);
    if managed.is_file() {
        return Some(managed);
    }

    // 2 & 3. WinGet Links and Packages (recursive depth <= 4, case-insensitive)
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let winget_root = PathBuf::from(local).join("Microsoft").join("WinGet");
        let link_candidate = winget_root.join("Links").join(name);
        if link_candidate.is_file() {
            return Some(link_candidate);
        }
        let packages_dir = winget_root.join("Packages");
        if let Some(found) = find_file_recursive(&packages_dir, name, WINGET_PACKAGES_MAX_DEPTH) {
            return Some(found);
        }
    }

    // 4. Every directory in PATH
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

/// Returns whether `winget.exe` is available on the system.
pub fn is_winget_available() -> bool {
    if find_binary("winget.exe").is_some() {
        return true;
    }
    winget_local_apps_path()
        .map(|p| p.is_file())
        .unwrap_or(false)
}

/// Returns `(total_bytes, file_count)` for files directly inside `downloads_dir()`,
/// ignoring `.part` and `.tmp` files.
pub fn compute_downloads_stats() -> (u64, usize) {
    let dir = downloads_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut total_bytes = 0u64;
    let mut count = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let lower_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if lower_name.ends_with(".part") || lower_name.ends_with(".tmp") {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            total_bytes = total_bytes.saturating_add(meta.len());
            count += 1;
        }
    }
    (total_bytes, count)
}

/// Detects `yt-dlp`, `ffmpeg`, `winget`, and downloads folder statistics.
pub fn detect_tools(tools_busy: bool, tools_log: &[String]) -> YoutubeToolsSnapshot {
    let yt_dlp = find_binary("yt-dlp.exe");
    let ffmpeg = find_binary("ffmpeg.exe");
    let (downloads_bytes, downloads_count) = compute_downloads_stats();
    YoutubeToolsSnapshot {
        yt_dlp_found: yt_dlp.is_some(),
        yt_dlp_path: yt_dlp.map(|p| p.to_string_lossy().to_string()),
        ffmpeg_found: ffmpeg.is_some(),
        ffmpeg_path: ffmpeg.map(|p| p.to_string_lossy().to_string()),
        winget_available: is_winget_available(),
        tools_busy,
        tools_log: tools_log.to_vec(),
        downloads_dir: downloads_dir().to_string_lossy().to_string(),
        downloads_bytes,
        downloads_count,
    }
}

/// Validates and trims a user-supplied HTTP/HTTPS URL, preventing blank values, control
/// characters, and leading `-` flag injection.
pub fn validate_supported_url(url: &str) -> Result<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("URL cannot be empty."));
    }
    if trimmed.starts_with('-') {
        return Err(anyhow!("Invalid URL: must not start with '-'."));
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(anyhow!(
            "Invalid URL: contains control characters or internal whitespace."
        ));
    }
    let lower = trimmed.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return Err(anyhow!("Only http:// and https:// URLs are supported."));
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host.is_empty() {
        return Err(anyhow!("Invalid URL: missing host name."));
    }
    Ok(trimmed.to_string())
}

/// Parses `"90"`, `"90.5"`, `"01:30"`, or `"1:02:03.5"` into seconds.
pub fn parse_time_to_secs(input: &str) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    let secs = match parts.as_slice() {
        [s] => s.trim().parse::<f64>().ok()?,
        [m, s] => {
            let m = m.trim().parse::<f64>().ok()?;
            let s = s.trim().parse::<f64>().ok()?;
            if m < 0.0 || s < 0.0 {
                return None;
            }
            m * 60.0 + s
        }
        [h, m, s] => {
            let h = h.trim().parse::<f64>().ok()?;
            let m = m.trim().parse::<f64>().ok()?;
            let s = s.trim().parse::<f64>().ok()?;
            if h < 0.0 || m < 0.0 || s < 0.0 {
                return None;
            }
            h * 3600.0 + m * 60.0 + s
        }
        _ => return None,
    };
    if secs.is_finite() && secs >= 0.0 {
        Some(secs)
    } else {
        None
    }
}

/// Formats seconds as `"MM:SS"` or `"HH:MM:SS"`.
#[allow(dead_code)]
pub fn format_secs(secs: f64) -> String {
    let safe = if secs.is_finite() && secs > 0.0 {
        secs
    } else {
        0.0
    };
    let total = safe.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Builds a resolution-first `yt-dlp` format selector (pair with `build_format_sort`).
pub fn build_format_selector(_max_height: u32, include_audio: bool) -> String {
    if include_audio {
        "bestvideo+bestaudio/best".to_string()
    } else {
        "bestvideo/best".to_string()
    }
}

/// Builds a `yt-dlp -S` sort order that prioritizes target resolution (portrait & landscape safe),
/// frame rate, and HDR, using H.264/AAC/MP4 only as same-resolution tie-breakers.
pub fn build_format_sort(max_height: u32) -> String {
    if max_height > 0 {
        format!("res:{max_height},fps,hdr:12,vcodec:h264,acodec:aac,ext:mp4:m4a")
    } else {
        "res,fps,hdr:12,vcodec:h264,acodec:aac,ext:mp4:m4a".to_string()
    }
}

/// Sanitizes a video title into a safe Windows filename stem (<= 64 chars).
pub fn sanitize_filename(title: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;

    for ch in title.chars() {
        if ch.is_control() || matches!(ch, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            if !out.is_empty() && !last_sep {
                out.push('_');
                last_sep = true;
            }
            continue;
        }
        if ch.is_whitespace() || ch == '_' {
            if !out.is_empty() && !last_sep {
                out.push('_');
                last_sep = true;
            }
            continue;
        }
        out.push(ch);
        last_sep = false;
    }

    let trimmed = out.trim_matches(|c| c == '_' || c == '.');
    let mut truncated = String::new();
    for ch in trimmed.chars().take(64) {
        truncated.push(ch);
    }
    let final_stem = truncated.trim_matches(|c| c == '_' || c == '.');
    if final_stem.is_empty() {
        "youtube_clip".to_string()
    } else {
        final_stem.to_string()
    }
}

fn clean_na_field(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty()
        || t.eq_ignore_ascii_case("na")
        || t.eq_ignore_ascii_case("n/a")
        || t.eq_ignore_ascii_case("unknown")
    {
        String::new()
    } else {
        t.to_string()
    }
}

/// Parses a `yt-dlp` progress line formatted as `WP_PROG|<percent>|<speed>|<eta>|<status>`.
pub fn parse_progress_line(line: &str) -> Option<(f32, String, String, String)> {
    let trimmed = line.trim();
    let payload = trimmed.strip_prefix(PROGRESS_PREFIX)?;
    let mut parts = payload.splitn(4, '|');
    let pct_raw = parts.next()?.trim();
    let speed_raw = parts.next()?;
    let eta_raw = parts.next()?;
    let status_raw = parts.next()?;

    let pct_cleaned = pct_raw
        .trim_start_matches('~')
        .trim_end_matches('%')
        .trim();
    let percent = if pct_cleaned.is_empty()
        || pct_cleaned.eq_ignore_ascii_case("na")
        || pct_cleaned.eq_ignore_ascii_case("n/a")
        || pct_cleaned.eq_ignore_ascii_case("unknown")
    {
        0.0
    } else {
        pct_cleaned
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
            .clamp(0.0, 100.0)
    };

    Some((
        percent,
        clean_na_field(speed_raw),
        clean_na_field(eta_raw),
        status_raw.trim().to_string(),
    ))
}

/// Extracts clip duration in seconds from `ffmpeg -i` stderr (`Duration: HH:MM:SS.xx`).
pub fn parse_ffmpeg_duration(stderr: &str) -> Option<f64> {
    let idx = stderr.find("Duration:")?;
    let after = stderr[idx + "Duration:".len()..].trim_start();
    let token = after.split([',', ' ', '\r', '\n', '\t']).next()?;
    if token.eq_ignore_ascii_case("N/A") {
        return None;
    }
    parse_time_to_secs(token)
}

fn parse_ffmpeg_time_progress(line: &str) -> Option<f64> {
    let idx = line.find("time=")?;
    let after = line[idx + "time=".len()..].trim_start();
    let token = after.split([' ', '\r', '\n', '\t']).next()?;
    parse_time_to_secs(token)
}

/// Builds a seamless loop crossfade filtergraph for `ffmpeg`.
/// Returns `(filter_complex, includes_audio)`.
pub fn build_crossfade_filter(duration: f64, fade: f64, has_audio: bool) -> Result<(String, bool)> {
    if !duration.is_finite() || duration <= 0.0 {
        return Err(anyhow!("Invalid clip duration for crossfade loop."));
    }
    let fade_val = if fade.is_finite() { fade } else { 1.0 }.clamp(0.25, 3.0);
    let min_duration = fade_val * 2.2;
    if duration <= min_duration {
        return Err(anyhow!(
            "Clip is too short ({duration:.2}s) for a {fade_val:.2}s crossfade loop (needs more than {min_duration:.2}s)."
        ));
    }

    let mid_start = fade_val;
    let mid_end = duration - fade_val;
    let tail_start = duration - fade_val;

    let mut graph = format!(
        "[0:v]split=3[v0][v1][v2];\
         [v0]trim=0:{fade:.3},setpts=PTS-STARTPTS[vh];\
         [v1]trim={mid_start:.3}:{mid_end:.3},setpts=PTS-STARTPTS[vm];\
         [v2]trim={tail_start:.3}:{duration:.3},setpts=PTS-STARTPTS[vt];\
         [vt][vh]xfade=transition=fade:duration={fade:.3}:offset=0[vx];\
         [vm][vx]concat=n=2:v=1:a=0[vout]",
        fade = fade_val,
        mid_start = mid_start,
        mid_end = mid_end,
        tail_start = tail_start,
        duration = duration
    );

    if has_audio {
        graph.push_str(&format!(
            ";[0:a]asplit=3[a0][a1][a2];\
             [a0]atrim=0:{fade:.3},asetpts=PTS-STARTPTS[ah];\
             [a1]atrim={mid_start:.3}:{mid_end:.3},asetpts=PTS-STARTPTS[am];\
             [a2]atrim={tail_start:.3}:{duration:.3},asetpts=PTS-STARTPTS[at];\
             [at][ah]acrossfade=d={fade:.3}:c1=tri:c2=tri[ax];\
             [am][ax]concat=n=2:v=0:a=1[aout]",
            fade = fade_val,
            mid_start = mid_start,
            mid_end = mid_end,
            tail_start = tail_start,
            duration = duration
        ));
    }

    Ok((graph, has_audio))
}

/// Signals cancellation and terminates the active child process tree without flashing a console.
pub fn cancel_active_process(cancel_flag: &AtomicBool, active_pid: &AtomicU32) {
    cancel_flag.store(true, Ordering::SeqCst);
    let pid = active_pid.load(Ordering::SeqCst);
    if pid != 0 {
        let _ = new_hidden_command("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn spawn_cr_lf_reader<R, F>(reader: R, on_line: F) -> thread::JoinHandle<()>
where
    R: Read + Send + 'static,
    F: Fn(String) + Send + 'static,
{
    thread::spawn(move || {
        let mut buf_reader = BufReader::new(reader);
        let mut bytes = Vec::with_capacity(256);
        loop {
            bytes.clear();
            let mut read_any = false;
            loop {
                let avail = match buf_reader.fill_buf() {
                    Ok(b) => b,
                    Err(_) => return,
                };
                if avail.is_empty() {
                    break;
                }
                read_any = true;
                if let Some(pos) = avail.iter().position(|&b| b == b'\n' || b == b'\r') {
                    bytes.extend_from_slice(&avail[..pos]);
                    buf_reader.consume(pos + 1);
                    break;
                } else {
                    let len = avail.len();
                    bytes.extend_from_slice(avail);
                    buf_reader.consume(len);
                }
            }
            if !read_any && bytes.is_empty() {
                break;
            }
            if !bytes.is_empty() {
                let line = String::from_utf8_lossy(&bytes).trim().to_string();
                if !line.is_empty() {
                    on_line(line);
                }
            }
        }
    })
}

fn run_streaming_command<F>(mut cmd: Command, on_line: Arc<Mutex<F>>) -> Result<i32>
where
    F: Fn(String) + Send + 'static,
{
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let cb_out = Arc::clone(&on_line);
    let h_out = stdout.map(|out| {
        spawn_cr_lf_reader(out, move |line| {
            if let Ok(cb) = cb_out.lock() {
                cb(line);
            }
        })
    });
    let cb_err = Arc::clone(&on_line);
    let h_err = stderr.map(|err| {
        spawn_cr_lf_reader(err, move |line| {
            if let Ok(cb) = cb_err.lock() {
                cb(line);
            }
        })
    });

    let status = child.wait()?;
    if let Some(h) = h_out {
        let _ = h.join();
    }
    if let Some(h) = h_err {
        let _ = h.join();
    }
    Ok(status.code().unwrap_or(-1))
}

/// Returns progressive `yt-dlp` YouTube client strategies: default high-res client first,
/// then alternate clients only if YouTube returns HTTP 403 / stream-block errors.
pub fn youtube_client_attempts(url: &str) -> Vec<Option<&'static str>> {
    let lower = url.to_ascii_lowercase();
    let is_youtube = lower.contains("youtube.com/")
        || lower.contains("youtu.be/")
        || lower.contains("youtube-nocookie.com/");
    if is_youtube {
        vec![
            None,
            Some("youtube:player_client=default,-tv,web_safari,web_embedded"),
            Some("youtube:player_client=android_vr,web_creator"),
        ]
    } else {
        vec![None]
    }
}

/// Detects HTTP 403 / stream-block errors that warrant retrying with an alternate YouTube client.
pub fn is_retryable_http_403(stderr_lines: &[String]) -> bool {
    let combined = stderr_lines.join(" ").to_ascii_lowercase();
    combined.contains("403")
        || combined.contains("forbidden")
        || combined.contains("unable to download video data")
        || combined.contains("sign in to confirm")
}

/// Installs whichever of `yt-dlp.exe` and `ffmpeg.exe` are missing via `winget`.
pub fn spawn_install_tools<F>(on_log: F) -> thread::JoinHandle<()>
where
    F: Fn(String, bool) + Send + 'static,
{
    thread::spawn(move || {
        let on_log = Arc::new(Mutex::new(on_log));
        let emit_log = |msg: String, running: bool| {
            if let Ok(cb) = on_log.lock() {
                cb(msg, running);
            }
        };

        let mut packages: Vec<(&str, &str)> = Vec::new();
        if find_binary("yt-dlp.exe").is_none() {
            packages.push(("yt-dlp", "yt-dlp.yt-dlp"));
        }
        if find_binary("ffmpeg.exe").is_none() {
            packages.push(("ffmpeg", "Gyan.FFmpeg"));
        }

        if packages.is_empty() {
            emit_log("yt-dlp and ffmpeg are already installed.".to_string(), false);
            return;
        }

        let winget_bin = find_binary("winget.exe")
            .or_else(|| winget_local_apps_path().filter(|p| p.is_file()))
            .unwrap_or_else(|| PathBuf::from("winget.exe"));

        let mut all_ok = true;
        for (label, id) in packages {
            emit_log(format!("Installing {label} ({id}) via winget..."), true);
            let mut cmd = new_hidden_command(&winget_bin);
            cmd.args([
                "install",
                "--id",
                id,
                "-e",
                "--source",
                "winget",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ]);
            let logger = Arc::clone(&on_log);
            let line_cb = Arc::new(Mutex::new(move |line: String| {
                if let Ok(cb) = logger.lock() {
                    cb(line, true);
                }
            }));
            match run_streaming_command(cmd, line_cb) {
                Ok(0) => {
                    info!(tool = label, "winget installation succeeded");
                    emit_log(format!("{label} installed successfully."), true);
                }
                Ok(code) => {
                    all_ok = false;
                    warn!(tool = label, code, "winget exited with non-zero status");
                    emit_log(
                        format!("{label} installation failed (exit code {code})."),
                        true,
                    );
                }
                Err(err) => {
                    all_ok = false;
                    warn!(tool = label, error = %err, "failed to launch winget");
                    emit_log(format!("Failed to launch winget for {label}: {err}"), true);
                }
            }
        }

        if all_ok {
            emit_log("Tool installation completed.".to_string(), false);
        } else {
            emit_log(
                "Tool installation finished with errors. Check log above.".to_string(),
                false,
            );
        }
    })
}

/// Updates `yt-dlp` by running `<yt_dlp_path> -U`.
pub fn spawn_update_yt_dlp<F>(yt_dlp_path: String, on_log: F) -> thread::JoinHandle<()>
where
    F: Fn(String, bool) + Send + 'static,
{
    thread::spawn(move || {
        let on_log = Arc::new(Mutex::new(on_log));
        let emit_log = |msg: String, running: bool| {
            if let Ok(cb) = on_log.lock() {
                cb(msg, running);
            }
        };

        emit_log("Checking for yt-dlp updates...".to_string(), true);
        let mut cmd = new_hidden_command(&yt_dlp_path);
        cmd.arg("-U");
        let logger = Arc::clone(&on_log);
        let line_cb = Arc::new(Mutex::new(move |line: String| {
            if let Ok(cb) = logger.lock() {
                cb(line, true);
            }
        }));
        match run_streaming_command(cmd, line_cb) {
            Ok(0) => emit_log("yt-dlp update completed.".to_string(), false),
            Ok(code) => emit_log(format!("yt-dlp update exited with code {code}."), false),
            Err(err) => emit_log(format!("Failed to run yt-dlp update: {err}"), false),
        }
    })
}

/// Fetches metadata JSON for a supported video/clip URL via `yt-dlp --dump-single-json`.
pub fn spawn_fetch_metadata<F>(yt_dlp_path: String, url: String, on_done: F) -> thread::JoinHandle<()>
where
    F: Fn(std::result::Result<YoutubeMetadata, String>) + Send + 'static,
{
    thread::spawn(move || {
        let clean_url = match validate_supported_url(&url) {
            Ok(u) => u,
            Err(err) => {
                on_done(Err(err.to_string()));
                return;
            }
        };

        let mut output_opt = None;
        let mut last_err = String::new();
        for ext_args in youtube_client_attempts(&clean_url) {
            let mut cmd = new_hidden_command(&yt_dlp_path);
            cmd.args([
                "--dump-single-json",
                "--no-playlist",
                "--no-warnings",
                "--force-ipv4",
                "--no-cache-dir",
            ]);
            if let Some(args) = ext_args {
                cmd.args(["--extractor-args", args]);
            }
            cmd.arg("--").arg(&clean_url);
            match cmd.output() {
                Ok(o) if o.status.success() => {
                    output_opt = Some(o);
                    break;
                }
                Ok(o) => {
                    let stderr = String::from_utf8_lossy(&o.stderr).trim().to_string();
                    last_err = if stderr.is_empty() {
                        format!("yt-dlp exited with status {}", o.status)
                    } else {
                        stderr.lines().last().unwrap_or(&stderr).to_string()
                    };
                }
                Err(err) => {
                    on_done(Err(format!("Failed to run yt-dlp: {err}")));
                    return;
                }
            }
        }

        let Some(output) = output_opt else {
            on_done(Err(if last_err.is_empty() {
                "Failed to fetch video metadata.".to_string()
            } else {
                last_err
            }));
            return;
        };

        let val: Value = match serde_json::from_slice(&output.stdout) {
            Ok(v) => v,
            Err(err) => {
                on_done(Err(format!("Failed to parse yt-dlp metadata: {err}")));
                return;
            }
        };

        let title = val
            .get("title")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Untitled Video")
            .to_string();
        let uploader = val
            .get("uploader")
            .or_else(|| val.get("channel"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unknown")
            .to_string();
        let duration_secs = val
            .get("duration")
            .and_then(|v| v.as_f64())
            .filter(|d| d.is_finite() && *d >= 0.0);
        let thumbnail_url = val
            .get("thumbnail")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string());

        let mut heights: Vec<u32> = val
            .get("formats")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|f| f.get("height").and_then(|h| h.as_u64()))
                    .filter(|&h| h >= 360)
                    .map(|h| h as u32)
                    .collect()
            })
            .unwrap_or_default();
        heights.sort_unstable_by(|a, b| b.cmp(a));
        heights.dedup();

        let is_clip = clean_url.to_ascii_lowercase().contains("/clip/");

        on_done(Ok(YoutubeMetadata {
            url: clean_url,
            title,
            uploader,
            duration_secs,
            thumbnail_url,
            is_clip,
            available_heights: heights,
        }));
    })
}

fn cleanup_job_files(paths: &[PathBuf]) {
    for p in paths {
        let _ = fs::remove_file(p);
        let name = p.to_string_lossy();
        let _ = fs::remove_file(format!("{name}.part"));
        let _ = fs::remove_file(format!("{name}.ytdl"));
    }
}

fn push_tail_line(buf: &Arc<Mutex<Vec<String>>>, line: String) {
    if let Ok(mut guard) = buf.lock() {
        if guard.len() >= 12 {
            guard.remove(0);
        }
        guard.push(line);
    }
}

fn last_tail_line(buf: &Arc<Mutex<Vec<String>>>) -> String {
    buf.lock()
        .ok()
        .and_then(|g| g.last().cloned())
        .unwrap_or_default()
}

/// Downloads a video/clip with `yt-dlp` and optionally applies a seamless `ffmpeg` loop crossfade.
pub fn spawn_download<FP, FC>(
    yt_dlp_path: String,
    ffmpeg_path: Option<String>,
    req: YoutubeDownloadRequest,
    cancel_flag: Arc<AtomicBool>,
    active_pid: Arc<AtomicU32>,
    on_progress: FP,
    on_complete: FC,
) -> thread::JoinHandle<()>
where
    FP: Fn(YoutubeJobProgress) + Send + 'static,
    FC: Fn(std::result::Result<(String, String), String>) + Send + 'static,
{
    thread::spawn(move || {
        let _pid_guard = PidGuard(Arc::clone(&active_pid));
        let on_progress = Arc::new(Mutex::new(on_progress));

        let emit = |stage: &str, percent: f32, speed: String, eta: String, message: String| {
            if let Ok(cb) = on_progress.lock() {
                cb(YoutubeJobProgress {
                    running: true,
                    stage: stage.to_string(),
                    percent,
                    speed,
                    eta,
                    message,
                    wallpaper_id: None,
                });
            }
        };

        if cancel_flag.load(Ordering::SeqCst) {
            on_complete(Err("Download cancelled.".to_string()));
            return;
        }

        let clean_url = match validate_supported_url(&req.url) {
            Ok(u) => u,
            Err(err) => {
                on_complete(Err(err.to_string()));
                return;
            }
        };

        if req.trim_enabled && ffmpeg_path.is_none() {
            on_complete(Err(
                "ffmpeg is required for trimming clips. Install tools first.".to_string(),
            ));
            return;
        }
        if req.loop_crossfade && ffmpeg_path.is_none() {
            on_complete(Err(
                "ffmpeg is required for seamless crossfade loops. Install tools first.".to_string(),
            ));
            return;
        }

        let trim_section = if req.trim_enabled {
            let start = req.start_secs.unwrap_or(0.0);
            if !start.is_finite() || start < 0.0 {
                on_complete(Err("Invalid trim start time.".to_string()));
                return;
            }
            match req.end_secs {
                Some(end) if end.is_finite() && end > start => {
                    Some(format!("*{start:.3}-{end:.3}"))
                }
                Some(_) => {
                    on_complete(Err("Trim end time must be greater than start time.".to_string()));
                    return;
                }
                None => Some(format!("*{start:.3}-inf")),
            }
        } else {
            None
        };

        let dl_dir = downloads_dir();
        if let Err(err) = fs::create_dir_all(&dl_dir) {
            on_complete(Err(format!("Failed to create downloads folder: {err}")));
            return;
        }

        let custom_name_trimmed = req
            .custom_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let stem_base = sanitize_filename(custom_name_trimmed.unwrap_or("youtube_clip"));
        let stem = format!("{stem_base}_{}", now_unix_secs());
        let final_path = dl_dir.join(format!("{stem}.mp4"));
        let raw_path = dl_dir.join(format!("{stem}.raw.mp4"));
        let download_target = if req.loop_crossfade {
            raw_path.clone()
        } else {
            final_path.clone()
        };
        let cleanup_paths = vec![raw_path.clone(), final_path.clone()];

        emit(
            "fetching",
            0.0,
            String::new(),
            String::new(),
            "Fetching video stream info...".to_string(),
        );

        let selector = build_format_selector(req.max_height, req.include_audio);
        let sort_order = build_format_sort(req.max_height);
        let attempts = youtube_client_attempts(&clean_url);
        let total_attempts = attempts.len();
        let reported_title = Arc::new(Mutex::new(None::<String>));
        let reported_path = Arc::new(Mutex::new(None::<PathBuf>));
        let mut final_err: Option<String> = None;
        let mut saw_403 = false;

        for (idx, ext_args) in attempts.into_iter().enumerate() {
            if cancel_flag.load(Ordering::SeqCst) {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err("Download cancelled.".to_string()));
                return;
            }
            if idx > 0 {
                cleanup_job_files(&cleanup_paths);
                emit(
                    "downloading",
                    0.0,
                    String::new(),
                    String::new(),
                    format!(
                        "Retrying with alternate YouTube stream client ({}/{})...",
                        idx + 1,
                        total_attempts
                    ),
                );
            }

            let mut cmd = new_hidden_command(&yt_dlp_path);
            cmd.args([
                "--newline",
                "--no-playlist",
                "--no-part",
                "--force-overwrites",
                "--force-ipv4",
                "--no-cache-dir",
                "--retries",
                "4",
                "--fragment-retries",
                "4",
                "--retry-sleep",
                "1",
                "--merge-output-format",
                "mp4",
                "--no-simulate",
                "--progress-template",
                "download:WP_PROG|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress.status)s",
                "--print",
                "after_move:WP_OUT|%(filepath)s|%(title)s|%(resolution)s",
                "-f",
                &selector,
                "-S",
                &sort_order,
            ]);

            if let Some(args) = ext_args {
                cmd.args(["--extractor-args", args]);
            }

            if let Some(ref fp) = ffmpeg_path {
                cmd.args(["--remux-video", "mp4"]);
                if let Some(parent) = Path::new(fp).parent() {
                    if parent.is_dir() {
                        cmd.arg("--ffmpeg-location").arg(parent);
                    }
                }
            }

            if let Some(ref section) = trim_section {
                cmd.args(["--download-sections", section, "--force-keyframes-at-cuts"]);
            }

            cmd.arg("-o").arg(&download_target);
            cmd.arg("--").arg(&clean_url);
            cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(err) => {
                    on_complete(Err(format!("Failed to start yt-dlp: {err}")));
                    return;
                }
            };
            active_pid.store(child.id(), Ordering::SeqCst);

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let stderr_tail = Arc::new(Mutex::new(Vec::<String>::new()));

            let h_out = stdout.map(|out| {
                let prog = Arc::clone(&on_progress);
                let title_slot = Arc::clone(&reported_title);
                let path_slot = Arc::clone(&reported_path);
                let cancel_check = Arc::clone(&cancel_flag);
                spawn_cr_lf_reader(out, move |line| {
                    if cancel_check.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Some((percent, speed, eta, status)) = parse_progress_line(&line) {
                        let stage = if status.eq_ignore_ascii_case("finished") {
                            "merging"
                        } else {
                            "downloading"
                        };
                        let msg = if stage == "merging" {
                            "Finalizing MP4 container...".to_string()
                        } else {
                            format!("Downloading ({percent:.0}%)")
                        };
                        if let Ok(cb) = prog.lock() {
                            cb(YoutubeJobProgress {
                                running: true,
                                stage: stage.to_string(),
                                percent,
                                speed,
                                eta,
                                message: msg,
                                wallpaper_id: None,
                            });
                        }
                    } else if let Some(rest) = line.strip_prefix(OUTPUT_PREFIX) {
                        let mut parts = rest.splitn(3, '|');
                        let p = parts.next().unwrap_or("").trim();
                        let t = parts.next().unwrap_or("").trim();
                        let res = parts.next().unwrap_or("").trim();
                        if !p.is_empty() {
                            if let Ok(mut guard) = path_slot.lock() {
                                *guard = Some(PathBuf::from(p));
                            }
                        }
                        if !t.is_empty() {
                            if let Ok(mut guard) = title_slot.lock() {
                                *guard = Some(t.to_string());
                            }
                        }
                        if !res.is_empty() {
                            info!(resolution = res, path = p, "yt-dlp downloaded video");
                        }
                    }
                })
            });

            let h_err = stderr.map(|err| {
                let tail = Arc::clone(&stderr_tail);
                spawn_cr_lf_reader(err, move |line| {
                    push_tail_line(&tail, line);
                })
            });

            let status = match child.wait() {
                Ok(s) => s,
                Err(err) => {
                    if let Some(h) = h_out {
                        let _ = h.join();
                    }
                    if let Some(h) = h_err {
                        let _ = h.join();
                    }
                    active_pid.store(0, Ordering::SeqCst);
                    cleanup_job_files(&cleanup_paths);
                    on_complete(Err(format!("Failed while waiting for yt-dlp: {err}")));
                    return;
                }
            };
            active_pid.store(0, Ordering::SeqCst);

            if let Some(h) = h_out {
                let _ = h.join();
            }
            if let Some(h) = h_err {
                let _ = h.join();
            }

            if cancel_flag.load(Ordering::SeqCst) {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err("Download cancelled.".to_string()));
                return;
            }

            if status.success() {
                final_err = None;
                break;
            }

            let lines = stderr_tail
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default();
            let retryable = is_retryable_http_403(&lines);
            if retryable {
                saw_403 = true;
            }
            let detail = lines.last().cloned().unwrap_or_default();
            final_err = Some(if detail.is_empty() {
                format!("yt-dlp failed with exit status {status}.")
            } else {
                detail
            });

            if !retryable || idx + 1 >= total_attempts {
                break;
            }
        }

        if let Some(err_msg) = final_err {
            cleanup_job_files(&cleanup_paths);
            let friendly = if saw_403 {
                "YouTube blocked the stream (HTTP 403). Click 'Update yt-dlp' above and try again.".to_string()
            } else {
                err_msg
            };
            on_complete(Err(friendly));
            return;
        }

        let downloaded_file = if download_target.is_file() {
            download_target.clone()
        } else if let Some(reported) = reported_path.lock().ok().and_then(|g| g.clone()) {
            if reported.is_file() {
                reported
            } else {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err("Downloaded file could not be located.".to_string()));
                return;
            }
        } else {
            cleanup_job_files(&cleanup_paths);
            on_complete(Err("Downloaded file was not created.".to_string()));
            return;
        };

        let display_title = custom_name_trimmed
            .map(|s| s.to_string())
            .or_else(|| reported_title.lock().ok().and_then(|g| g.clone()))
            .unwrap_or_else(|| "YouTube Wallpaper".to_string());

        if req.loop_crossfade {
            let Some(ffmpeg_bin) = ffmpeg_path else {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err("ffmpeg is missing for crossfade processing.".to_string()));
                return;
            };

            emit(
                "crossfading",
                0.0,
                String::new(),
                String::new(),
                "Analyzing clip for seamless crossfade loop...".to_string(),
            );

            let probe = new_hidden_command(&ffmpeg_bin)
                .arg("-hide_banner")
                .arg("-i")
                .arg(&downloaded_file)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output();

            let probe_stderr = match probe {
                Ok(out) => String::from_utf8_lossy(&out.stderr).to_string(),
                Err(err) => {
                    cleanup_job_files(&cleanup_paths);
                    on_complete(Err(format!("Failed to probe clip with ffmpeg: {err}")));
                    return;
                }
            };

            let Some(duration) = parse_ffmpeg_duration(&probe_stderr) else {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err(
                    "Could not detect video duration for crossfade loop.".to_string(),
                ));
                return;
            };

            let has_audio = req.include_audio && probe_stderr.contains("Audio:");
            let (filter_graph, map_audio) =
                match build_crossfade_filter(duration, req.crossfade_secs as f64, has_audio) {
                    Ok(res) => res,
                    Err(err) => {
                        cleanup_job_files(&cleanup_paths);
                        on_complete(Err(err.to_string()));
                        return;
                    }
                };

            emit(
                "crossfading",
                0.0,
                String::new(),
                String::new(),
                "Rendering seamless crossfade loop...".to_string(),
            );

            let mut ff_cmd = new_hidden_command(&ffmpeg_bin);
            ff_cmd
                .args(["-y", "-hide_banner", "-i"])
                .arg(&downloaded_file)
                .args(["-filter_complex", &filter_graph, "-map", "[vout]"]);

            if map_audio {
                ff_cmd.args(["-map", "[aout]"]);
            }

            ff_cmd.args([
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "20",
                "-pix_fmt",
                "yuv420p",
            ]);

            if map_audio {
                ff_cmd.args(["-c:a", "aac", "-b:a", "160k"]);
            } else {
                ff_cmd.arg("-an");
            }

            ff_cmd
                .args(["-movflags", "+faststart"])
                .arg(&final_path)
                .stdout(Stdio::null())
                .stderr(Stdio::piped());

            let mut ff_child = match ff_cmd.spawn() {
                Ok(c) => c,
                Err(err) => {
                    cleanup_job_files(&cleanup_paths);
                    on_complete(Err(format!("Failed to start ffmpeg: {err}")));
                    return;
                }
            };
            active_pid.store(ff_child.id(), Ordering::SeqCst);

            let ff_err = ff_child.stderr.take();
            let ff_tail = Arc::new(Mutex::new(Vec::<String>::new()));
            let out_duration = (duration - req.crossfade_secs.clamp(0.25, 3.0) as f64).max(1.0);
            let h_ff = ff_err.map(|err| {
                let tail = Arc::clone(&ff_tail);
                let prog = Arc::clone(&on_progress);
                let cancel_check = Arc::clone(&cancel_flag);
                spawn_cr_lf_reader(err, move |line| {
                    if cancel_check.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Some(t) = parse_ffmpeg_time_progress(&line) {
                        let pct = ((t / out_duration) * 100.0).clamp(0.0, 99.0) as f32;
                        if let Ok(cb) = prog.lock() {
                            cb(YoutubeJobProgress {
                                running: true,
                                stage: "crossfading".to_string(),
                                percent: pct,
                                speed: String::new(),
                                eta: String::new(),
                                message: format!("Crossfading loop ({pct:.0}%)"),
                                wallpaper_id: None,
                            });
                        }
                    } else {
                        push_tail_line(&tail, line);
                    }
                })
            });

            let ff_status = match ff_child.wait() {
                Ok(s) => s,
                Err(err) => {
                    if let Some(h) = h_ff {
                        let _ = h.join();
                    }
                    active_pid.store(0, Ordering::SeqCst);
                    cleanup_job_files(&cleanup_paths);
                    on_complete(Err(format!("Failed while waiting for ffmpeg: {err}")));
                    return;
                }
            };
            active_pid.store(0, Ordering::SeqCst);
            if let Some(h) = h_ff {
                let _ = h.join();
            }

            if cancel_flag.load(Ordering::SeqCst) {
                cleanup_job_files(&cleanup_paths);
                on_complete(Err("Download cancelled.".to_string()));
                return;
            }

            if !ff_status.success() {
                cleanup_job_files(&cleanup_paths);
                let detail = last_tail_line(&ff_tail);
                let msg = if detail.is_empty() {
                    format!("ffmpeg crossfade failed with exit status {ff_status}.")
                } else {
                    detail
                };
                on_complete(Err(msg));
                return;
            }

            let _ = fs::remove_file(&downloaded_file);
        }

        let final_output = if req.loop_crossfade {
            &final_path
        } else {
            &downloaded_file
        };
        let is_valid_output = fs::metadata(final_output)
            .map(|m| m.is_file() && m.len() > 0)
            .unwrap_or(false);
        if !is_valid_output {
            cleanup_job_files(&cleanup_paths);
            on_complete(Err("Final MP4 file is missing or empty.".to_string()));
            return;
        }

        on_complete(Ok((
            final_output.to_string_lossy().to_string(),
            display_title,
        )));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_supported_url() {
        assert_eq!(
            validate_supported_url("  https://www.youtube.com/watch?v=dQw4w9WgXcQ  ").unwrap(),
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
        );
        assert_eq!(
            validate_supported_url("http://example.com/clip.mp4").unwrap(),
            "http://example.com/clip.mp4"
        );
        assert!(validate_supported_url("").is_err());
        assert!(validate_supported_url("   ").is_err());
        assert!(validate_supported_url("--exec calc").is_err());
        assert!(validate_supported_url("-f best").is_err());
        assert!(validate_supported_url("ftp://example.com/file").is_err());
        assert!(validate_supported_url("https://example.com/a\nb").is_err());
        assert!(validate_supported_url("https://example.com/a b").is_err());
        assert!(validate_supported_url("https://").is_err());
        assert!(validate_supported_url("http:///path").is_err());
    }

    #[test]
    fn test_parse_time_to_secs() {
        assert_eq!(parse_time_to_secs("90"), Some(90.0));
        assert_eq!(parse_time_to_secs("90.5"), Some(90.5));
        assert_eq!(parse_time_to_secs("01:30"), Some(90.0));
        assert_eq!(parse_time_to_secs("1:02:03.5"), Some(3723.5));
        assert_eq!(parse_time_to_secs(" 00:00 "), Some(0.0));
        assert_eq!(parse_time_to_secs(""), None);
        assert_eq!(parse_time_to_secs("-5"), None);
        assert_eq!(parse_time_to_secs("1:2:3:4"), None);
        assert_eq!(parse_time_to_secs("abc"), None);
    }

    #[test]
    fn test_format_secs() {
        assert_eq!(format_secs(45.0), "00:45");
        assert_eq!(format_secs(90.0), "01:30");
        assert_eq!(format_secs(3723.0), "01:02:03");
        assert_eq!(format_secs(-10.0), "00:00");
        assert_eq!(format_secs(f64::NAN), "00:00");
    }

    #[test]
    fn test_build_format_selector() {
        assert_eq!(build_format_selector(1080, true), "bestvideo+bestaudio/best");
        assert_eq!(build_format_selector(0, true), "bestvideo+bestaudio/best");
        assert_eq!(build_format_selector(1440, false), "bestvideo/best");
        assert_eq!(build_format_selector(0, false), "bestvideo/best");
    }

    #[test]
    fn test_build_format_sort() {
        assert_eq!(
            build_format_sort(1080),
            "res:1080,fps,hdr:12,vcodec:h264,acodec:aac,ext:mp4:m4a"
        );
        assert_eq!(
            build_format_sort(2160),
            "res:2160,fps,hdr:12,vcodec:h264,acodec:aac,ext:mp4:m4a"
        );
        assert_eq!(
            build_format_sort(0),
            "res,fps,hdr:12,vcodec:h264,acodec:aac,ext:mp4:m4a"
        );
    }

    #[test]
    fn test_sanitize_filename() {
        assert_eq!(
            sanitize_filename("Neon City: 4K / Live? *Wallpaper*"),
            "Neon_City_4K_Live_Wallpaper"
        );
        assert_eq!(sanitize_filename("   ___hello___   "), "hello");
        assert_eq!(sanitize_filename("///:::***\t\n"), "youtube_clip");
        assert_eq!(sanitize_filename(""), "youtube_clip");
        let long = "a".repeat(100);
        assert_eq!(sanitize_filename(&long).chars().count(), 64);
    }

    #[test]
    fn test_parse_progress_line() {
        let parsed = parse_progress_line("WP_PROG| 42.5%| 5.12MiB/s| 00:08|downloading").unwrap();
        assert!((parsed.0 - 42.5).abs() < 0.01);
        assert_eq!(parsed.1, "5.12MiB/s");
        assert_eq!(parsed.2, "00:08");
        assert_eq!(parsed.3, "downloading");

        let na = parse_progress_line("WP_PROG|NA|NA|NA|downloading").unwrap();
        assert_eq!(na.0, 0.0);
        assert_eq!(na.1, "");
        assert_eq!(na.2, "");
        assert_eq!(na.3, "downloading");

        let clamped = parse_progress_line("WP_PROG|150%|1MiB/s|00:00|finished").unwrap();
        assert_eq!(clamped.0, 100.0);

        let neg = parse_progress_line("WP_PROG|-5%|1MiB/s|00:00|downloading").unwrap();
        assert_eq!(neg.0, 0.0);

        assert!(parse_progress_line("random stdout line").is_none());
    }

    #[test]
    fn test_parse_ffmpeg_duration() {
        let stderr = "Input #0, mov,mp4:\n  Duration: 00:01:32.45, start: 0.000000, bitrate: 2500 kb/s\n";
        let d = parse_ffmpeg_duration(stderr).unwrap();
        assert!((d - 92.45).abs() < 0.001);

        assert!(parse_ffmpeg_duration("Duration: N/A, start: 0.0").is_none());
        assert!(parse_ffmpeg_duration("no duration here").is_none());
    }

    #[test]
    fn test_build_crossfade_filter() {
        let (v_only, has_a) = build_crossfade_filter(10.0, 1.0, false).unwrap();
        assert!(!has_a);
        assert!(v_only.contains("[0:v]split=3[v0][v1][v2]"));
        assert!(v_only.contains("xfade=transition=fade:duration=1.000:offset=0[vx]"));
        assert!(v_only.contains("[vm][vx]concat=n=2:v=1:a=0[vout]"));
        assert!(!v_only.contains("[0:a]"));

        let (v_and_a, has_a2) = build_crossfade_filter(10.0, 1.5, true).unwrap();
        assert!(has_a2);
        assert!(v_and_a.contains("[0:a]asplit=3[a0][a1][a2]"));
        assert!(v_and_a.contains("acrossfade=d=1.500:c1=tri:c2=tri[ax]"));
        assert!(v_and_a.contains("[am][ax]concat=n=2:v=0:a=1[aout]"));

        // Clamping fade lower bound to 0.25 and upper bound to 3.0
        let (clamped_low, _) = build_crossfade_filter(5.0, 0.05, false).unwrap();
        assert!(clamped_low.contains("duration=0.250"));

        let (clamped_high, _) = build_crossfade_filter(10.0, 9.0, false).unwrap();
        assert!(clamped_high.contains("duration=3.000"));

        // Too short for requested fade
        assert!(build_crossfade_filter(2.0, 1.0, false).is_err());
        assert!(build_crossfade_filter(0.0, 1.0, false).is_err());
    }

    #[test]
    fn test_detect_tools() {
        let log = vec!["ready".to_string()];
        let snap = detect_tools(true, &log);
        assert!(snap.tools_busy);
        assert_eq!(snap.tools_log, log);
        assert!(!snap.downloads_dir.is_empty());
        assert_eq!(snap.yt_dlp_found, snap.yt_dlp_path.is_some());
        assert_eq!(snap.ffmpeg_found, snap.ffmpeg_path.is_some());
    }

    #[test]
    fn test_youtube_client_attempts_and_403_detection() {
        let yt = youtube_client_attempts("https://www.youtube.com/watch?v=abc");
        assert_eq!(yt.len(), 3);
        assert!(yt[0].is_none());
        assert!(yt[1].unwrap().contains("web_safari"));
        assert!(yt[2].unwrap().contains("android_vr"));

        let short = youtube_client_attempts("https://youtu.be/xyz");
        assert_eq!(short.len(), 3);

        let other = youtube_client_attempts("https://vimeo.com/12345");
        assert_eq!(other, vec![None]);

        assert!(is_retryable_http_403(&[
            "ERROR: unable to download video data: HTTP Error 403: Forbidden".to_string()
        ]));
        assert!(is_retryable_http_403(&[
            "Sign in to confirm you're not a bot".to_string()
        ]));
        assert!(!is_retryable_http_403(&[
            "ERROR: Video unavailable".to_string()
        ]));
    }
}
