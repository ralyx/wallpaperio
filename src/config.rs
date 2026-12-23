use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_DIR_NAME: &str = "Wallpaperio";
pub const CONFIG_FILE_NAME: &str = "config.json";
pub const SPAN_KEY: &str = "__span__";
pub const ALL_KEY: &str = "__all__";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MonitorLayoutMode {
    PerMonitor,
    Span,
    Duplicate,
}

impl Default for MonitorLayoutMode {
    fn default() -> Self {
        Self::PerMonitor
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperKind {
    Builtin,
    Video,
    AnimatedImage,
    Image,
    Html,
    WebUrl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitMode {
    Cover,
    Contain,
    Fill,
}

impl Default for FitMode {
    fn default() -> Self {
        Self::Cover
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerformancePreset {
    Low,
    Balanced,
    High,
    Ultra,
}

impl Default for PerformancePreset {
    fn default() -> Self {
        Self::Balanced
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessPriority {
    Idle,
    BelowNormal,
    Normal,
}

impl Default for ProcessPriority {
    fn default() -> Self {
        Self::BelowNormal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoPowerMode {
    DirectOverlay,
    ThrottledCanvas,
}

impl Default for VideoPowerMode {
    fn default() -> Self {
        Self::DirectOverlay
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MultiMonitorPolicy {
    PerMonitor,
    PauseAll,
    AlwaysRun,
}

impl Default for MultiMonitorPolicy {
    fn default() -> Self {
        Self::PerMonitor
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameModeAction {
    Pause,
    Hibernate,
    Mute,
    ReduceFps,
}

impl Default for GameModeAction {
    fn default() -> Self {
        Self::Pause
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppRuleAction {
    Pause,
    Hibernate,
    Mute,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    pub process_name: String,
    pub rule: AppRuleAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperItem {
    pub id: String,
    pub name: String,
    pub source: String,
    pub kind: WallpaperKind,
    #[serde(default = "default_accent_hint")]
    pub accent_hint: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub has_thumbnail: bool,
    #[serde(default)]
    pub managed_file: bool,
}

fn default_accent_hint() -> String {
    "#38bdf8".to_string()
}

fn default_volume() -> u8 {
    70
}

fn default_global_volume() -> u8 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorWallpaperConfig {
    pub wallpaper_id: String,
    #[serde(default)]
    pub fit: FitMode,
    #[serde(default = "default_speed")]
    pub speed: f32,
    #[serde(default = "default_volume")]
    pub volume: u8,
    #[serde(default)]
    pub muted: bool,
    #[serde(default = "default_true")]
    pub ken_burns: bool,
}

fn default_speed() -> f32 {
    1.0
}

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "en".to_string()
}

fn default_fps_cap() -> u32 {
    30
}

fn default_res_scale() -> u32 {
    100
}

fn default_poll_interval() -> u64 {
    350
}

fn default_resume_delay() -> u64 {
    500
}

fn default_reduced_fps() -> u32 {
    10
}

fn default_color_interval() -> u64 {
    2500
}

fn default_color_threshold() -> u8 {
    18
}

impl Default for MonitorWallpaperConfig {
    fn default() -> Self {
        Self {
            wallpaper_id: "builtin-aurora".to_string(),
            fit: FitMode::Cover,
            speed: 1.0,
            volume: default_volume(),
            muted: false,
            ken_burns: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray_on_close: bool,
    #[serde(default)]
    pub always_run_mode: bool,
    #[serde(default = "default_true")]
    pub delete_downloaded_file_on_remove: bool,
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            start_minimized: false,
            minimize_to_tray_on_close: true,
            always_run_mode: false,
            delete_downloaded_file_on_remove: true,
            language: default_language(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorRenderOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_cap: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_scale: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_power_mode: Option<VideoPowerMode>,
}

impl MonitorRenderOverride {
    pub fn is_empty(&self) -> bool {
        self.fps_cap.is_none()
            && self.resolution_scale.is_none()
            && self.video_power_mode.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {
    #[serde(default)]
    pub preset: PerformancePreset,
    #[serde(default = "default_fps_cap")]
    pub fps_cap: u32,
    #[serde(default = "default_res_scale")]
    pub resolution_scale: u32,
    #[serde(default)]
    pub video_power_mode: VideoPowerMode,
    #[serde(default = "default_true")]
    pub hardware_acceleration: bool,
    #[serde(default)]
    pub process_priority: ProcessPriority,
    #[serde(default = "default_true")]
    pub pause_on_battery: bool,
    #[serde(default = "default_true")]
    pub pause_on_power_saver: bool,
    #[serde(default = "default_true")]
    pub pause_on_lock_or_rdp: bool,
    #[serde(default)]
    pub mute_all_audio: bool,
    #[serde(default = "default_global_volume")]
    pub global_volume: u8,
    #[serde(default)]
    pub monitor_overrides: HashMap<String, MonitorRenderOverride>,
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            preset: PerformancePreset::Balanced,
            fps_cap: default_fps_cap(),
            resolution_scale: default_res_scale(),
            video_power_mode: VideoPowerMode::DirectOverlay,
            hardware_acceleration: true,
            process_priority: ProcessPriority::BelowNormal,
            pause_on_battery: true,
            pause_on_power_saver: true,
            pause_on_lock_or_rdp: true,
            mute_all_audio: false,
            global_volume: default_global_volume(),
            monitor_overrides: HashMap::new(),
        }
    }
}

impl PerformanceConfig {
    pub fn effective_fps_cap(&self, monitor_id: &str) -> u32 {
        self.monitor_overrides
            .get(monitor_id)
            .and_then(|o| o.fps_cap)
            .unwrap_or(self.fps_cap)
    }

    pub fn effective_resolution_scale(&self, monitor_id: &str) -> u32 {
        self.monitor_overrides
            .get(monitor_id)
            .and_then(|o| o.resolution_scale)
            .unwrap_or(self.resolution_scale)
    }

    pub fn effective_video_power_mode(&self, monitor_id: &str) -> VideoPowerMode {
        self.monitor_overrides
            .get(monitor_id)
            .and_then(|o| o.video_power_mode)
            .unwrap_or(self.video_power_mode)
    }

    pub fn apply_preset(&mut self, preset: PerformancePreset) {
        self.preset = preset;
        self.monitor_overrides.clear();
        match preset {
            PerformancePreset::Low => {
                self.fps_cap = 15;
                self.resolution_scale = 50;
                self.video_power_mode = VideoPowerMode::ThrottledCanvas;
                self.process_priority = ProcessPriority::Idle;
                self.pause_on_battery = true;
                self.pause_on_power_saver = true;
                self.pause_on_lock_or_rdp = true;
            }
            PerformancePreset::Balanced => {
                self.fps_cap = 30;
                self.resolution_scale = 75;
                self.video_power_mode = VideoPowerMode::DirectOverlay;
                self.process_priority = ProcessPriority::BelowNormal;
                self.pause_on_battery = true;
                self.pause_on_power_saver = true;
                self.pause_on_lock_or_rdp = true;
            }
            PerformancePreset::High => {
                self.fps_cap = 60;
                self.resolution_scale = 100;
                self.video_power_mode = VideoPowerMode::DirectOverlay;
                self.process_priority = ProcessPriority::BelowNormal;
                self.pause_on_battery = false;
                self.pause_on_power_saver = true;
                self.pause_on_lock_or_rdp = true;
            }
            PerformancePreset::Ultra => {
                self.fps_cap = 0;
                self.resolution_scale = 100;
                self.video_power_mode = VideoPowerMode::DirectOverlay;
                self.process_priority = ProcessPriority::Normal;
                self.pause_on_battery = false;
                self.pause_on_power_saver = false;
                self.pause_on_lock_or_rdp = false;
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameModeConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub multi_monitor_policy: MultiMonitorPolicy,
    #[serde(default)]
    pub action: GameModeAction,
    #[serde(default = "default_true")]
    pub detect_fullscreen: bool,
    #[serde(default = "default_true")]
    pub detect_borderless_windowed: bool,
    #[serde(default = "default_true")]
    pub detect_any_monitor: bool,
    #[serde(default)]
    pub pause_on_maximized: bool,
    #[serde(default = "default_poll_interval")]
    pub poll_interval_ms: u64,
    #[serde(default = "default_resume_delay")]
    pub resume_delay_ms: u64,
    #[serde(default = "default_reduced_fps")]
    pub reduced_fps: u32,
    #[serde(default)]
    pub app_rules: Vec<AppRule>,
}

impl Default for GameModeConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            multi_monitor_policy: MultiMonitorPolicy::PerMonitor,
            action: GameModeAction::Pause,
            detect_fullscreen: true,
            detect_borderless_windowed: true,
            detect_any_monitor: true,
            pause_on_maximized: false,
            poll_interval_ms: default_poll_interval(),
            resume_delay_ms: default_resume_delay(),
            reduced_fps: default_reduced_fps(),
            app_rules: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorSyncConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub source_monitor_id: Option<String>,
    #[serde(default = "default_color_interval")]
    pub interval_ms: u64,
    #[serde(default)]
    pub on_wallpaper_change_only: bool,
    #[serde(default = "default_color_threshold")]
    pub color_distance_threshold: u8,
    #[serde(default = "default_true")]
    pub apply_to_titlebars: bool,
    #[serde(default = "default_true")]
    pub apply_to_taskbar: bool,
    #[serde(default)]
    pub auto_light_dark_theme: bool,
    #[serde(default = "default_true")]
    pub restore_on_exit: bool,
}

impl Default for ColorSyncConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source_monitor_id: None,
            interval_ms: default_color_interval(),
            on_wallpaper_change_only: false,
            color_distance_threshold: default_color_threshold(),
            apply_to_titlebars: true,
            apply_to_taskbar: true,
            auto_light_dark_theme: false,
            restore_on_exit: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub monitor_layout_mode: MonitorLayoutMode,
    #[serde(default)]
    pub monitor_assignments: HashMap<String, MonitorWallpaperConfig>,
    #[serde(default)]
    pub playlists: HashMap<String, crate::playlist::Playlist>,
    #[serde(default = "default_library")]
    pub library: Vec<WallpaperItem>,
    #[serde(default)]
    pub performance: PerformanceConfig,
    #[serde(default)]
    pub game_mode: GameModeConfig,
    #[serde(default)]
    pub color_sync: ColorSyncConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut monitor_assignments = HashMap::new();
        monitor_assignments.insert(ALL_KEY.to_string(), MonitorWallpaperConfig::default());
        monitor_assignments.insert(SPAN_KEY.to_string(), MonitorWallpaperConfig::default());
        Self {
            general: GeneralConfig::default(),
            monitor_layout_mode: MonitorLayoutMode::PerMonitor,
            monitor_assignments,
            playlists: HashMap::new(),
            library: default_library(),
            performance: PerformanceConfig::default(),
            game_mode: GameModeConfig::default(),
            color_sync: ColorSyncConfig::default(),
        }
    }
}

pub fn default_library() -> Vec<WallpaperItem> {
    vec![
        WallpaperItem {
            id: "builtin-aurora".to_string(),
            name: "Aurora Borealis".to_string(),
            source: "builtin://aurora".to_string(),
            kind: WallpaperKind::Builtin,
            accent_hint: "#22d3ee".to_string(),
            created_at: 1,
            has_thumbnail: false,
            managed_file: false,
        },
        WallpaperItem {
            id: "builtin-liquid-plasma".to_string(),
            name: "Liquid Plasma".to_string(),
            source: "builtin://liquid-plasma".to_string(),
            kind: WallpaperKind::Builtin,
            accent_hint: "#a855f7".to_string(),
            created_at: 2,
            has_thumbnail: false,
            managed_file: false,
        },
        WallpaperItem {
            id: "builtin-cyber-grid".to_string(),
            name: "Cyber Horizon".to_string(),
            source: "builtin://cyber-grid".to_string(),
            kind: WallpaperKind::Builtin,
            accent_hint: "#ec4899".to_string(),
            created_at: 3,
            has_thumbnail: false,
            managed_file: false,
        },
        WallpaperItem {
            id: "builtin-constellation".to_string(),
            name: "Constellation Drift".to_string(),
            source: "builtin://constellation".to_string(),
            kind: WallpaperKind::Builtin,
            accent_hint: "#3b82f6".to_string(),
            created_at: 4,
            has_thumbnail: false,
            managed_file: false,
        },
    ]
}

pub fn app_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join(APP_DIR_NAME)
    } else {
        PathBuf::from(".").join(APP_DIR_NAME)
    }
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join(CONFIG_FILE_NAME)
}

pub fn thumbnails_dir() -> PathBuf {
    app_data_dir().join("thumbnails")
}

pub fn tools_dir() -> PathBuf {
    app_data_dir().join("tools")
}

pub fn downloads_dir() -> PathBuf {
    app_data_dir().join("downloads")
}

pub fn delete_managed_download_in_dir(base_dir: &Path, path_str: &str) -> bool {
    let Ok(base_canon) = fs::canonicalize(base_dir) else {
        return false;
    };
    let Ok(target_canon) = fs::canonicalize(Path::new(path_str)) else {
        return false;
    };
    if target_canon != base_canon && target_canon.starts_with(&base_canon) && target_canon.is_file() {
        return fs::remove_file(target_canon).is_ok();
    }
    false
}

pub fn delete_managed_download(path_str: &str) -> bool {
    delete_managed_download_in_dir(&downloads_dir(), path_str)
}

pub fn is_safe_item_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn thumbnail_path_in_dir(dir: &Path, item_id: &str) -> Option<PathBuf> {
    if !is_safe_item_id(item_id) {
        return None;
    }
    Some(dir.join(format!("{item_id}.jpg")))
}

pub fn thumbnail_path(item_id: &str) -> Option<PathBuf> {
    thumbnail_path_in_dir(&thumbnails_dir(), item_id)
}

pub fn decode_base64(input: &str) -> anyhow::Result<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if cleaned.len() % 4 != 0 {
        return Err(anyhow::anyhow!("Invalid base64 length"));
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for chunk in cleaned.chunks_exact(4) {
        let a = val(chunk[0]).ok_or_else(|| anyhow::anyhow!("Invalid base64 character"))?;
        let b = val(chunk[1]).ok_or_else(|| anyhow::anyhow!("Invalid base64 character"))?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2]).ok_or_else(|| anyhow::anyhow!("Invalid base64 character"))?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3]).ok_or_else(|| anyhow::anyhow!("Invalid base64 character"))?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

pub fn save_thumbnail_jpeg(item_id: &str, data_url_or_b64: &str) -> anyhow::Result<PathBuf> {
    let path = thumbnail_path(item_id)
        .ok_or_else(|| anyhow::anyhow!("Invalid wallpaper id for thumbnail"))?;
    let b64 = match data_url_or_b64.split_once(',') {
        Some((_, rest)) => rest,
        None => data_url_or_b64,
    };
    let bytes = decode_base64(b64)?;
    if bytes.is_empty() || bytes.len() > 512 * 1024 {
        return Err(anyhow::anyhow!("Thumbnail size out of bounds"));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("jpg.tmp");
    fs::write(&tmp, &bytes)?;
    fs::rename(&tmp, &path)?;
    Ok(path)
}

pub fn delete_thumbnail(item_id: &str) {
    if let Some(path) = thumbnail_path(item_id) {
        let _ = fs::remove_file(path);
    }
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn classify_wallpaper_source(source: &str) -> WallpaperKind {
    let lower = source.trim().to_ascii_lowercase();
    if lower.starts_with("builtin://") {
        return WallpaperKind::Builtin;
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return WallpaperKind::WebUrl;
    }
    let path_part = lower.split('?').next().unwrap_or(&lower);
    let ext = Path::new(path_part)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "mp4" | "webm" | "mkv" | "mov" | "m4v" | "ogv" | "avi" | "wmv" => WallpaperKind::Video,
        "gif" | "webp" | "apng" => WallpaperKind::AnimatedImage,
        "png" | "jpg" | "jpeg" | "bmp" | "avif" => WallpaperKind::Image,
        "html" | "htm" => WallpaperKind::Html,
        _ => WallpaperKind::Video,
    }
}

pub fn make_item_id(source: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in source.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    format!("wp-{:08x}-{:06x}", (hash & 0xffff_ffff) as u32, (ts & 0xff_ffff) as u32)
}

pub fn friendly_name_from_source(source: &str) -> String {
    let trimmed = source.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split('/')
            .next()
            .unwrap_or("Web Wallpaper")
            .to_string();
    }
    Path::new(trimmed)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Custom Wallpaper".to_string())
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        // Ensure all 4 built-in shaders exist in the library.
        for item in default_library() {
            if !self.library.iter().any(|existing| existing.id == item.id) {
                self.library.push(item);
            }
        }
        let valid = self.library.iter().map(|w| w.id.as_str()).collect();
        self.playlists.retain(|_, p| {
            p.sanitize(&valid);
            !p.ids.is_empty()
        });
        self.general.language = if self.general.language.trim().to_ascii_lowercase().starts_with("tr")
        {
            "tr".to_string()
        } else {
            "en".to_string()
        };
        self.performance.resolution_scale = match self.performance.resolution_scale {
            0..=62 => 50,
            63..=87 => 75,
            _ => 100,
        };
        if !matches!(self.performance.fps_cap, 0 | 10 | 15 | 24 | 30 | 60 | 120 | 144) {
            self.performance.fps_cap = self.performance.fps_cap.clamp(5, 240);
        }
        for ov in self.performance.monitor_overrides.values_mut() {
            if let Some(fps) = ov.fps_cap {
                if !matches!(fps, 0 | 10 | 15 | 24 | 30 | 60 | 120 | 144) {
                    ov.fps_cap = Some(fps.clamp(5, 240));
                }
            }
            if let Some(scale) = ov.resolution_scale {
                ov.resolution_scale = Some(match scale {
                    0..=62 => 50,
                    63..=87 => 75,
                    _ => 100,
                });
            }
        }
        self.performance.monitor_overrides.retain(|_, o| !o.is_empty());
        self.performance.global_volume = self.performance.global_volume.min(100);
        self.game_mode.poll_interval_ms = self.game_mode.poll_interval_ms.clamp(150, 2000);
        self.game_mode.resume_delay_ms = self.game_mode.resume_delay_ms.clamp(0, 5000);
        self.game_mode.reduced_fps = self.game_mode.reduced_fps.clamp(1, 60);
        self.color_sync.interval_ms = self.color_sync.interval_ms.clamp(500, 60_000);
        self.color_sync.color_distance_threshold =
            self.color_sync.color_distance_threshold.clamp(2, 120);

        for assign in self.monitor_assignments.values_mut() {
            assign.speed = assign.speed.clamp(0.25, 2.0);
            assign.volume = assign.volume.min(100);
            if !self.library.iter().any(|w| w.id == assign.wallpaper_id) {
                assign.wallpaper_id = "builtin-aurora".to_string();
            }
        }
        self.monitor_assignments
            .entry(ALL_KEY.to_string())
            .or_default();
        self.monitor_assignments
            .entry(SPAN_KEY.to_string())
            .or_default();
    }

    pub fn load() -> Self {
        let path = config_file_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                cfg.sanitize();
                return cfg;
            }
        }
        let mut cfg = AppConfig::default();
        cfg.sanitize();
        cfg
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = config_file_path();
        Self::save_to_path(self, &path)
    }

    pub fn save_to_path(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn find_wallpaper(&self, id: &str) -> Option<&WallpaperItem> {
        self.library.iter().find(|item| item.id == id)
    }

    pub fn assignment_for_monitor(&self, monitor_id: &str) -> MonitorWallpaperConfig {
        let key = match self.monitor_layout_mode {
            MonitorLayoutMode::Span => SPAN_KEY,
            MonitorLayoutMode::Duplicate => ALL_KEY,
            MonitorLayoutMode::PerMonitor => monitor_id,
        };
        self.monitor_assignments
            .get(key)
            .or_else(|| self.monitor_assignments.get(ALL_KEY))
            .cloned()
            .unwrap_or_default()
    }

    pub fn wallpaper_for_monitor(&self, monitor_id: &str) -> (MonitorWallpaperConfig, WallpaperItem) {
        let assignment = self.assignment_for_monitor(monitor_id);
        let item = self
            .find_wallpaper(&assignment.wallpaper_id)
            .cloned()
            .unwrap_or_else(|| default_library().into_iter().next().unwrap());
        (assignment, item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_round_trip() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string(&cfg).expect("serialize");
        let mut parsed: AppConfig = serde_json::from_str(&json).expect("deserialize");
        parsed.sanitize();
        assert_eq!(parsed.library.len(), 4);
        assert_eq!(parsed.monitor_layout_mode, MonitorLayoutMode::PerMonitor);
        assert_eq!(
            parsed.game_mode.multi_monitor_policy,
            MultiMonitorPolicy::PerMonitor
        );
    }

    #[test]
    fn atomic_save_and_load() {
        let tmp_dir = std::env::temp_dir().join("wallpaperio_cfg_test");
        let _ = fs::remove_dir_all(&tmp_dir);
        let file = tmp_dir.join("config.json");
        let mut cfg = AppConfig::default();
        cfg.performance.apply_preset(PerformancePreset::Low);
        cfg.save_to_path(&file).expect("save");
        let loaded: AppConfig =
            serde_json::from_str(&fs::read_to_string(&file).expect("read")).expect("parse");
        assert_eq!(loaded.performance.fps_cap, 15);
        assert_eq!(loaded.performance.resolution_scale, 50);
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn classify_sources() {
        assert_eq!(classify_wallpaper_source("builtin://aurora"), WallpaperKind::Builtin);
        assert_eq!(classify_wallpaper_source("C:\\w\\loop.mp4"), WallpaperKind::Video);
        assert_eq!(classify_wallpaper_source("C:\\w\\cat.GIF"), WallpaperKind::AnimatedImage);
        assert_eq!(classify_wallpaper_source("C:\\w\\scene.webp"), WallpaperKind::AnimatedImage);
        assert_eq!(classify_wallpaper_source("C:\\w\\bg.jpg"), WallpaperKind::Image);
        assert_eq!(classify_wallpaper_source("C:\\w\\index.html"), WallpaperKind::Html);
        assert_eq!(classify_wallpaper_source("https://example.com"), WallpaperKind::WebUrl);
    }

    #[test]
    fn sanitize_clamps_bounds() {
        let mut cfg = AppConfig::default();
        cfg.game_mode.poll_interval_ms = 5;
        cfg.game_mode.resume_delay_ms = 99_999;
        cfg.performance.resolution_scale = 20;
        cfg.performance.global_volume = 250;
        cfg.color_sync.interval_ms = 100;
        cfg.library.clear();
        cfg.sanitize();
        assert_eq!(cfg.game_mode.poll_interval_ms, 150);
        assert_eq!(cfg.game_mode.resume_delay_ms, 5000);
        assert_eq!(cfg.performance.resolution_scale, 50);
        assert_eq!(cfg.performance.global_volume, 100);
        assert_eq!(cfg.color_sync.interval_ms, 500);
        assert_eq!(cfg.library.len(), 4);
    }

    #[test]
    fn legacy_config_without_video_power_mode_deserializes() {
        let legacy = r#"{
            "preset": "balanced",
            "fps_cap": 30,
            "resolution_scale": 75,
            "hardware_acceleration": true,
            "process_priority": "below_normal",
            "pause_on_battery": true,
            "pause_on_power_saver": true,
            "pause_on_lock_or_rdp": true,
            "mute_all_audio": false,
            "global_volume": 80
        }"#;
        let perf: PerformanceConfig = serde_json::from_str(legacy).expect("deserialize legacy");
        assert_eq!(perf.video_power_mode, VideoPowerMode::DirectOverlay);
        assert_eq!(perf.global_volume, 80);
        assert!(!perf.mute_all_audio);
    }

    #[test]
    fn preset_low_selects_throttled_canvas_and_audio_defaults_unmuted() {
        let mut cfg = AppConfig::default();
        assert!(!cfg.performance.mute_all_audio);
        assert_eq!(cfg.performance.global_volume, 100);
        assert_eq!(cfg.performance.video_power_mode, VideoPowerMode::DirectOverlay);
        let mon = MonitorWallpaperConfig::default();
        assert!(!mon.muted);
        assert_eq!(mon.volume, 70);
        cfg.performance.apply_preset(PerformancePreset::Low);
        assert_eq!(cfg.performance.video_power_mode, VideoPowerMode::ThrottledCanvas);
    }

    #[test]
    fn base64_decode_and_safe_thumbnail_id() {
        assert_eq!(decode_base64("SGVsbG8=").expect("decode"), b"Hello");
        assert_eq!(decode_base64("V2FsbA==").expect("decode"), b"Wall");
        assert_eq!(decode_base64("YWJj").expect("decode"), b"abc");
        assert!(is_safe_item_id("wp-1234abcd-001122"));
        assert!(!is_safe_item_id("../evil"));
        assert!(!is_safe_item_id("a/b"));
        assert!(!is_safe_item_id(""));
    }

    #[test]
    fn legacy_config_with_windhawk_field_still_loads() {
        let json = r#"{
            "windhawk": {
                "bridge_enabled": true,
                "taskbar_tint_alpha": 180
            }
        }"#;
        let mut parsed: AppConfig = serde_json::from_str(json).expect("deserialize");
        parsed.sanitize();
        assert_eq!(parsed.library.len(), 4);
        assert!(parsed.general.delete_downloaded_file_on_remove);
    }

    #[test]
    fn delete_managed_download_respects_directory_boundary() {
        let root = std::env::temp_dir().join("wallpaperio_dl_guard_test");
        let _ = fs::remove_dir_all(&root);
        let dl = root.join("downloads");
        fs::create_dir_all(&dl).expect("mkdir dl");
        let inside = dl.join("clip.mp4");
        let outside = root.join("keep_me.mp4");
        fs::write(&inside, b"abc").expect("write inside");
        fs::write(&outside, b"xyz").expect("write outside");

        assert!(delete_managed_download_in_dir(&dl, &inside.to_string_lossy()));
        assert!(!inside.exists());
        assert!(!delete_managed_download_in_dir(&dl, &outside.to_string_lossy()));
        assert!(outside.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn per_display_render_overrides_round_trip_and_sanitize() {
        let mut cfg = AppConfig::default();
        cfg.performance.fps_cap = 30;
        cfg.performance.resolution_scale = 75;
        cfg.performance.video_power_mode = VideoPowerMode::DirectOverlay;
        cfg.performance.monitor_overrides.insert(
            "M2".to_string(),
            MonitorRenderOverride {
                fps_cap: Some(1), // sanitized to 5
                resolution_scale: Some(60), // sanitized to 50
                video_power_mode: Some(VideoPowerMode::ThrottledCanvas),
            },
        );
        cfg.performance
            .monitor_overrides
            .insert("EMPTY".to_string(), MonitorRenderOverride::default());

        let json = serde_json::to_string(&cfg).expect("serialize");
        let mut parsed: AppConfig = serde_json::from_str(&json).expect("deserialize");
        parsed.sanitize();

        assert!(!parsed.performance.monitor_overrides.contains_key("EMPTY"));
        assert_eq!(parsed.performance.effective_fps_cap("M1"), 30);
        assert_eq!(parsed.performance.effective_resolution_scale("M1"), 75);
        assert_eq!(
            parsed.performance.effective_video_power_mode("M1"),
            VideoPowerMode::DirectOverlay
        );
        assert_eq!(parsed.performance.effective_fps_cap("M2"), 5);
        assert_eq!(parsed.performance.effective_resolution_scale("M2"), 50);
        assert_eq!(
            parsed.performance.effective_video_power_mode("M2"),
            VideoPowerMode::ThrottledCanvas
        );

        parsed.performance.apply_preset(PerformancePreset::High);
        assert!(parsed.performance.monitor_overrides.is_empty());
        assert_eq!(parsed.performance.effective_fps_cap("M2"), 60);
    }

    #[test]
    fn language_sanitizes_to_supported_locales() {
        let mut cfg = AppConfig::default();
        cfg.general.language = "tr".to_string();
        cfg.sanitize();
        assert_eq!(cfg.general.language, "tr");

        cfg.general.language = "TR-tr".to_string();
        cfg.sanitize();
        assert_eq!(cfg.general.language, "tr");

        cfg.general.language = "en".to_string();
        cfg.sanitize();
        assert_eq!(cfg.general.language, "en");

        cfg.general.language = "fr".to_string();
        cfg.sanitize();
        assert_eq!(cfg.general.language, "en");
    }
}
