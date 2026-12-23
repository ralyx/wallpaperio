use crate::config::{
    AppRule, ColorSyncConfig, GameModeConfig, GeneralConfig, MonitorLayoutMode,
    MonitorWallpaperConfig, PerformanceConfig, PerformancePreset, WallpaperKind,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackState {
    Playing,
    Paused,
    Hibernated,
    Muted,
    ReducedFps,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonitorRunState {
    pub state: PlaybackState,
    pub reason: String,
    #[serde(default)]
    pub active_process: Option<String>,
}

impl Default for MonitorRunState {
    fn default() -> Self {
        Self {
            state: PlaybackState::Playing,
            reason: "Playing".to_string(),
            active_process: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorSnapshot {
    pub id: String,
    pub friendly_name: String,
    pub index: usize,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale_percent: u32,
    pub assignment: MonitorWallpaperConfig,
    pub run_state: MonitorRunState,
    #[serde(default)]
    pub manually_paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaletteSnapshot {
    pub primary_hex: String,
    pub secondary_hex: String,
    pub shades: Vec<String>,
    pub luminance: f32,
    pub is_dark: bool,
    pub source_monitor_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct YoutubeToolsSnapshot {
    pub yt_dlp_found: bool,
    pub yt_dlp_path: Option<String>,
    pub ffmpeg_found: bool,
    pub ffmpeg_path: Option<String>,
    pub winget_available: bool,
    pub tools_busy: bool,
    pub tools_log: Vec<String>,
    pub downloads_dir: String,
    pub downloads_bytes: u64,
    pub downloads_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeMetadata {
    pub url: String,
    pub title: String,
    pub uploader: String,
    pub duration_secs: Option<f64>,
    pub thumbnail_url: Option<String>,
    pub is_clip: bool,
    pub available_heights: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeDownloadRequest {
    pub url: String,
    #[serde(default)]
    pub max_height: u32, // 0 = auto match monitor
    #[serde(default = "default_yt_true")]
    pub include_audio: bool,
    #[serde(default)]
    pub trim_enabled: bool,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
    #[serde(default)]
    pub loop_crossfade: bool,
    #[serde(default = "default_crossfade_secs")]
    pub crossfade_secs: f32,
    pub auto_assign_monitor_id: Option<String>,
    pub custom_name: Option<String>,
}

fn default_yt_true() -> bool {
    true
}

fn default_crossfade_secs() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YoutubeJobProgress {
    pub running: bool,
    pub stage: String,
    pub percent: f32,
    pub speed: String,
    pub eta: String,
    pub message: String,
    pub wallpaper_id: Option<String>,
}

impl Default for YoutubeJobProgress {
    fn default() -> Self {
        Self {
            running: false,
            stage: "idle".to_string(),
            percent: 0.0,
            speed: String::new(),
            eta: String::new(),
            message: String::new(),
            wallpaper_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: String,
    pub download_url: Option<String>,
    pub release_notes: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsSnapshot {
    pub desktop_mode: String,
    pub server_port: u16,
    pub manual_pause_all: bool,
    #[serde(default)]
    pub manual_paused_monitors: Vec<String>,
    pub power_on_battery: bool,
    pub power_saver_active: bool,
    pub session_locked: bool,
    pub running_processes: Vec<String>,
    pub active_monitor_states: HashMap<String, MonitorRunState>,
    pub last_error: Option<String>,
    #[serde(default)]
    pub crash_log_count: usize,
    #[serde(default)]
    pub latest_crash_log: Option<String>,
    #[serde(default)]
    pub app_version: String,
    #[serde(default)]
    pub github_repo_url: String,
    #[serde(default)]
    pub feedback_direct_configured: bool,
    #[serde(default)]
    pub feedback_uploads: bool,
}

/// Messages sent from the Control Panel UI (app.js) -> Rust backend.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum UiCommand {
    RequestState,
    PickMediaFile,
    AddWallpaperSource {
        source: String,
        name: Option<String>,
        kind: Option<WallpaperKind>,
    },
    RemoveWallpaper {
        id: String,
    },
    SetPlaylist {
        target_monitor_id: String,
        playlist: crate::playlist::Playlist,
    },
    NextWallpaper {
        target_monitor_id: String,
    },
    AssignWallpaper {
        target_monitor_id: String,
        wallpaper_id: String,
    },
    UpdateMonitorOptions {
        monitor_id: String,
        options: MonitorWallpaperConfig,
    },
    SetLayoutMode {
        mode: MonitorLayoutMode,
    },
    SetManualPauseAll {
        paused: bool,
    },
    SetManualPauseMonitor {
        monitor_id: String,
        paused: bool,
    },
    UpdateGeneral {
        general: GeneralConfig,
    },
    ApplyPerformancePreset {
        preset: PerformancePreset,
    },
    UpdatePerformance {
        performance: PerformanceConfig,
    },
    UpdateGameMode {
        game_mode: GameModeConfig,
    },
    AddAppRule {
        rule: AppRule,
    },
    RemoveAppRule {
        process_name: String,
    },
    RefreshProcesses,
    UpdateColorSync {
        color_sync: ColorSyncConfig,
    },
    RestoreOriginalColors,
    ApplyCurrentColorNow,
    SaveThumbnail {
        id: String,
        data_url: String,
        accent_hint: Option<String>,
    },
    YoutubeCheckTools,
    YoutubeInstallTools,
    YoutubeUpdateYtDlp,
    YoutubeFetchMetadata {
        url: String,
    },
    YoutubeStartDownload {
        request: YoutubeDownloadRequest,
    },
    YoutubeCancelDownload,
    OpenDownloadsFolder,
    OpenCrashLogsFolder,
    OpenExternalUrl {
        url: String,
    },
    PickFeedbackAttachment,
    OpenGithubIssue {
        category: String,
        title: String,
        message: String,
        include_diag: bool,
        include_crash_log: bool,
        diagnostics_text: String,
    },
    SendDirectFeedback {
        email: String,
        category: String,
        message: String,
        include_diag: bool,
        diagnostics_text: String,
        attachment_path: Option<String>,
        attach_latest_crash: bool,
    },
    CheckForUpdates,
    InstallUpdate {
        download_url: String,
        tag_name: String,
    },
    ReattachWallpapers,
    OpenAppDataFolder,
    TestAudio {
        monitor_id: String,
    },
    TrimMemory,
    ExitApp,
}

/// Messages sent from a Wallpaper Renderer (wallpaper.html) -> Rust backend.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RendererMessage {
    Ready {
        monitor_id: String,
    },
    ColorSample {
        monitor_id: String,
        primary: [u8; 3],
        secondary: [u8; 3],
        luminance: f32,
    },
    MediaError {
        monitor_id: String,
        message: String,
    },
    AudioStatus {
        monitor_id: String,
        playing_audio: bool,
        note: String,
    },
    Telemetry {
        monitor_id: String,
        fps: f32,
        resolution: String,
        kind: String,
    },
}

/// Messages sent from Rust backend -> Wallpaper Renderer (wallpaper.html).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RendererCommand {
    LoadWallpaper {
        kind: WallpaperKind,
        url: String,
        builtin_name: Option<String>,
        fit: String,
        speed: f32,
        muted: bool,
        volume: u8,
        ken_burns: bool,
        fps_cap: u32,
        resolution_scale: u32,
        video_power_mode: String,
        color_interval_ms: u64,
        color_sampling_enabled: bool,
    },
    Pause,
    Resume,
    SetFpsLimit {
        fps_cap: u32,
    },
    SetResolutionScale {
        resolution_scale: u32,
    },
    SetVideoPowerMode {
        mode: String,
    },
    SetFit {
        fit: String,
        ken_burns: bool,
    },
    SetAudio {
        muted: bool,
        volume: u8,
    },
    SetSpeed {
        speed: f32,
    },
    SetColorSampling {
        enabled: bool,
        interval_ms: u64,
    },
    SetTelemetry {
        enabled: bool,
    },
    TestAudio,
}
