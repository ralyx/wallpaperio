use crate::config::{FitMode, WallpaperKind};
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::ffi::CStr;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};
use windows::core::{implement, Interface, BSTR, PCSTR, PCWSTR};
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{
    ID3DBlob, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_10_0,
    D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
    D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread,
    ID3D11PixelShader, ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView,
    ID3D11Texture2D, ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BUFFER_DESC, D3D11_COMPARISON_NEVER, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_FILTER_MIN_MAG_MIP_LINEAR, D3D11_SAMPLER_DESC,
    D3D11_SDK_VERSION, D3D11_SUBRESOURCE_DATA, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP,
    D3D11_USAGE_DEFAULT, D3D11_VIEWPORT, ID3D11BlendState, D3D11_BLEND_DESC,
    D3D11_BLEND_BLEND_FACTOR, D3D11_BLEND_INV_BLEND_FACTOR, D3D11_BLEND_OP_ADD,
    D3D11_BLEND_ONE, D3D11_BLEND_ZERO, D3D11_BIND_RENDER_TARGET, D3D11_COLOR_WRITE_ENABLE_ALL,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISwapChain1, DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_DISCARD, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::Media::MediaFoundation::{
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFDXGIDeviceManager, IMFMediaEngine,
    IMFMediaEngineClassFactory, IMFMediaEngineNotify, IMFMediaEngineNotify_Impl, MFARGB,
    MFCreateAttributes, MFCreateDXGIDeviceManager, MFShutdown, MFStartup, MFVideoNormalizedRect,
    MFSTARTUP_NOSOCKET, MF_MEDIA_ENGINE_CALLBACK, MF_MEDIA_ENGINE_DXGI_MANAGER,
    MF_MEDIA_ENGINE_EVENT_CANPLAY, MF_MEDIA_ENGINE_EVENT_ENDED, MF_MEDIA_ENGINE_EVENT_ERROR,
    MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY, MF_MEDIA_ENGINE_EVENT_LOADEDDATA,
    MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA, MF_MEDIA_ENGINE_EVENT_PLAYING,
    MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;

const HLSL_SOURCE: &str = include_str!("shaders.hlsl");

#[derive(Debug, Clone)]
pub struct NativeLoadSpec {
    pub kind: WallpaperKind,
    pub source: String,
    pub builtin_name: Option<String>,
    pub fit: FitMode,
    pub speed: f32,
    pub muted: bool,
    pub volume: u8,
    pub ken_burns: bool,
    pub fps_cap: u32,
    pub resolution_scale: u32,
}

#[derive(Debug, Clone)]
pub enum NativeEvent {
    Telemetry {
        monitor_id: String,
        fps: f32,
        resolution: String,
        kind: String,
    },
    FallbackToWebView {
        monitor_id: String,
        source: String,
        reason: String,
    },
    AudioStatus {
        #[allow(dead_code)]
        monitor_id: String,
        playing_audio: bool,
        note: String,
    },
}

/// Returns whether a wallpaper kind should use the native D3D11 + Media Foundation engine.
pub fn should_use_native(kind: WallpaperKind, fallback_forced: bool) -> bool {
    if fallback_forced {
        return false;
    }
    matches!(
        kind,
        WallpaperKind::Builtin | WallpaperKind::Image | WallpaperKind::Video
    )
}

#[derive(Clone, Copy, Debug)]
struct RenderSurfaceRect {
    src_norm: MFVideoNormalizedRect,
    dst_px: RECT,
}

/// Computes normalized source rect and pixel destination rect for Media Foundation video transfer.
fn compute_fit_rects(
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
    fit: FitMode,
) -> RenderSurfaceRect {
    let sw = src_w.max(1) as f32;
    let sh = src_h.max(1) as f32;
    let dw = dst_w.max(1) as f32;
    let dh = dst_h.max(1) as f32;
    let src_aspect = sw / sh;
    let dst_aspect = dw / dh;

    match fit {
        FitMode::Fill => RenderSurfaceRect {
            src_norm: MFVideoNormalizedRect {
                left: 0.0,
                top: 0.0,
                right: 1.0,
                bottom: 1.0,
            },
            dst_px: RECT {
                left: 0,
                top: 0,
                right: dst_w as i32,
                bottom: dst_h as i32,
            },
        },
        FitMode::Cover => {
            let (l, t, r, b) = if src_aspect > dst_aspect {
                let frac = (dst_aspect / src_aspect).clamp(0.0, 1.0);
                let pad = (1.0 - frac) * 0.5;
                (pad, 0.0, 1.0 - pad, 1.0)
            } else {
                let frac = (src_aspect / dst_aspect).clamp(0.0, 1.0);
                let pad = (1.0 - frac) * 0.5;
                (0.0, pad, 1.0, 1.0 - pad)
            };
            RenderSurfaceRect {
                src_norm: MFVideoNormalizedRect {
                    left: l,
                    top: t,
                    right: r,
                    bottom: b,
                },
                dst_px: RECT {
                    left: 0,
                    top: 0,
                    right: dst_w as i32,
                    bottom: dst_h as i32,
                },
            }
        }
        FitMode::Contain => {
            let (rw, rh) = if src_aspect > dst_aspect {
                (dw, (dw / src_aspect).min(dh))
            } else {
                ((dh * src_aspect).min(dw), dh)
            };
            let left = ((dw - rw) * 0.5).round() as i32;
            let top = ((dh - rh) * 0.5).round() as i32;
            RenderSurfaceRect {
                src_norm: MFVideoNormalizedRect {
                    left: 0.0,
                    top: 0.0,
                    right: 1.0,
                    bottom: 1.0,
                },
                dst_px: RECT {
                    left,
                    top,
                    right: left + rw.round().max(1.0) as i32,
                    bottom: top + rh.round().max(1.0) as i32,
                },
            }
        }
    }
}

/// Computes UV scale/offset for `ps_image` matching `Cover` / `Contain` / `Fill`.
fn compute_image_uv_rect(
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
    fit: FitMode,
) -> [f32; 4] {
    let sw = src_w.max(1) as f32;
    let sh = src_h.max(1) as f32;
    let dw = dst_w.max(1) as f32;
    let dh = dst_h.max(1) as f32;
    let src_aspect = sw / sh;
    let dst_aspect = dw / dh;

    match fit {
        FitMode::Fill => [1.0, 1.0, 0.0, 0.0],
        FitMode::Cover => {
            if src_aspect > dst_aspect {
                let sx = dst_aspect / src_aspect;
                [sx, 1.0, (1.0 - sx) * 0.5, 0.0]
            } else {
                let sy = src_aspect / dst_aspect;
                [1.0, sy, 0.0, (1.0 - sy) * 0.5]
            }
        }
        FitMode::Contain => {
            if src_aspect > dst_aspect {
                let sy = src_aspect / dst_aspect;
                [1.0, sy, 0.0, (1.0 - sy) * 0.5]
            } else {
                let sx = dst_aspect / src_aspect;
                [sx, 1.0, (1.0 - sx) * 0.5, 0.0]
            }
        }
    }
}

fn scaled_buffer_size(win_w: u32, win_h: u32, scale_pct: u32) -> (u32, u32) {
    let scale = scale_pct.clamp(50, 100) as f32 / 100.0;
    let w = ((win_w.max(16) as f32) * scale).round().max(160.0) as u32;
    let h = ((win_h.max(16) as f32) * scale).round().max(90.0) as u32;
    (w, h)
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ShaderParams {
    time_res_scale: [f32; 4],
    uv_rect: [f32; 4],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuiltinShaderKind {
    Aurora,
    LiquidPlasma,
    CyberGrid,
    Constellation,
}

fn parse_builtin_kind(name: Option<&str>) -> BuiltinShaderKind {
    let s = name.unwrap_or("aurora").trim().to_ascii_lowercase();
    let s = s.trim_start_matches("builtin://").trim_start_matches("builtin-");
    match s {
        "liquid-plasma" => BuiltinShaderKind::LiquidPlasma,
        "cyber-grid" => BuiltinShaderKind::CyberGrid,
        "constellation" => BuiltinShaderKind::Constellation,
        _ => BuiltinShaderKind::Aurora,
    }
}

struct MediaNotifyState {
    error_fired: AtomicBool,
    error_code: AtomicI32,
    loaded_metadata: AtomicBool,
    loaded_data: AtomicBool,
    can_play: AtomicBool,
    first_frame_ready: AtomicBool,
    playing: AtomicBool,
    ended: AtomicBool,
}

impl MediaNotifyState {
    fn new() -> Self {
        Self {
            error_fired: AtomicBool::new(false),
            error_code: AtomicI32::new(0),
            loaded_metadata: AtomicBool::new(false),
            loaded_data: AtomicBool::new(false),
            can_play: AtomicBool::new(false),
            first_frame_ready: AtomicBool::new(false),
            playing: AtomicBool::new(false),
            ended: AtomicBool::new(false),
        }
    }
}

#[implement(IMFMediaEngineNotify)]
struct MediaEngineCallback {
    state: Arc<MediaNotifyState>,
}

impl IMFMediaEngineNotify_Impl for MediaEngineCallback_Impl {
    fn EventNotify(&self, event: u32, param1: usize, _param2: u32) -> windows::core::Result<()> {
        if event == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 {
            self.state.error_code.store(param1 as i32, Ordering::SeqCst);
            self.state.error_fired.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32 {
            self.state.loaded_metadata.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_LOADEDDATA.0 as u32 {
            self.state.loaded_data.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 as u32 {
            self.state.can_play.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 as u32 {
            self.state.first_frame_ready.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_PLAYING.0 as u32 {
            self.state.playing.store(true, Ordering::SeqCst);
        } else if event == MF_MEDIA_ENGINE_EVENT_ENDED.0 as u32 {
            self.state.ended.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
}

fn file_path_to_mf_url(source_path: &str) -> String {
    let trimmed = source_path.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
    {
        return trimmed.to_string();
    }

    let mut normalized = trimmed.replace('\\', "/");
    if let Some(stripped) = normalized.strip_prefix("//?/") {
        if stripped.to_ascii_uppercase().starts_with("UNC/") {
            normalized = format!("//{}", &stripped[4..]);
        } else {
            normalized = stripped.to_string();
        }
    }

    let mut encoded = String::with_capacity(normalized.len() + 16);
    // IMFMediaEngine receives a wide BSTR. UTF-8 percent escapes for non-ASCII
    // names are interpreted as legacy code-page bytes on Windows.
    for ch in normalized.chars() {
        if !ch.is_ascii() {
            encoded.push(ch);
            continue;
        }
        let b = ch as u8;
        let needs_encode = b <= 0x20
            || b == 0x7F
            || matches!(b, b'%' | b'#' | b'?' | b'[' | b']' | b'{' | b'}' | b'"' | b'<' | b'>');
        if needs_encode {
            encoded.push_str(&format!("%{b:02X}"));
        } else {
            encoded.push(b as char);
        }
    }

    if encoded.starts_with("//") {
        format!("file:{encoded}")
    } else if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

enum EngineCmd {
    AttachSurface {
        monitor_id: String,
        hwnd_raw: isize,
        width: u32,
        height: u32,
    },
    RemoveSurfaceSync {
        monitor_id: String,
        ack: mpsc::SyncSender<()>,
    },
    ResizeSurface {
        monitor_id: String,
        width: u32,
        height: u32,
    },
    Load {
        monitor_id: String,
        spec: NativeLoadSpec,
    },
    SetPaused {
        monitor_id: String,
        paused: bool,
    },
    SetFpsCap {
        monitor_id: String,
        fps_cap: u32,
    },
    SetResolutionScale {
        monitor_id: String,
        scale: u32,
    },
    SetFit {
        monitor_id: String,
        fit: FitMode,
        ken_burns: bool,
    },
    SetAudio {
        monitor_id: String,
        muted: bool,
        volume: u8,
    },
    SetSpeed {
        monitor_id: String,
        speed: f32,
    },
    SetTelemetryEnabled(bool),
    Shutdown,
}

struct CompiledShaders {
    vs: ID3D11VertexShader,
    ps_aurora: ID3D11PixelShader,
    ps_plasma: ID3D11PixelShader,
    ps_cyber: ID3D11PixelShader,
    ps_constellation: ID3D11PixelShader,
    ps_image: ID3D11PixelShader,
    params_buf: ID3D11Buffer,
    sampler: ID3D11SamplerState,
}

struct SurfaceState {
    monitor_id: String,
    hwnd: HWND,
    win_w: u32,
    win_h: u32,
    buf_w: u32,
    buf_h: u32,
    swap_chain: Option<IDXGISwapChain1>,
    rtv: Option<ID3D11RenderTargetView>,
    kind: WallpaperKind,
    builtin: BuiltinShaderKind,
    source: String,
    fit: FitMode,
    speed: f32,
    muted: bool,
    volume: u8,
    ken_burns: bool,
    fps_cap: u32,
    resolution_scale: u32,
    paused: bool,
    sim_time: f32,
    last_frame_at: Instant,
    next_frame_at: Instant,
    dirty: bool,
    loaded: bool,
    // Video (Media Foundation)
    transition: Option<VideoTransition>,
    media_engine: Option<IMFMediaEngine>,
    media_notify: Option<Arc<MediaNotifyState>>,
    fallback_emitted: bool,
    video_w: u32,
    video_h: u32,
    video_load_started: Instant,
    video_first_frame_rendered: bool,
    video_frame_hint: bool,
    video_transfer_failures: u32,
    last_transfer_error: Option<String>,
    // Static image (WIC -> D3D11)
    image_srv: Option<ID3D11ShaderResourceView>,
    image_w: u32,
    image_h: u32,
    // Telemetry
    tel_frames: u32,
    tel_last_ts: Instant,
}

impl SurfaceState {
    fn release_media(&mut self) {
        if let Some(engine) = self.media_engine.take() {
            unsafe {
                let _ = engine.Pause();
                let _ = engine.Shutdown();
            }
        }
        self.media_notify = None;
        self.video_w = 0;
        self.video_h = 0;
        self.video_first_frame_rendered = false;
        self.video_frame_hint = false;
        self.video_transfer_failures = 0;
        self.last_transfer_error = None;
    }

    fn release_image(&mut self) {
        self.image_srv = None;
        self.image_w = 0;
        self.image_h = 0;
    }

    fn release_swap_chain(&mut self) {
        self.rtv = None;
        self.swap_chain = None;
    }

    fn target_interval(&self) -> Duration {
        let cap = if self.fps_cap > 0 { self.fps_cap } else { 60 };
        Duration::from_secs_f64(1.0 / (cap.clamp(1, 240) as f64))
    }

    fn needs_continuous_frames(&self) -> bool {
        if !self.loaded || self.paused || self.swap_chain.is_none() {
            return false;
        }
        match self.kind {
            WallpaperKind::Builtin => true,
            WallpaperKind::Video => self.media_engine.is_some(),
            WallpaperKind::Image => self.ken_burns && self.image_srv.is_some(),
            _ => false,
        }
    }
}

impl Drop for SurfaceState {
    fn drop(&mut self) {
        self.release_media();
        self.release_image();
        self.release_swap_chain();
    }
}

struct D3DContext {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    factory: IDXGIFactory2,
    dxgi_manager: Option<IMFDXGIDeviceManager>,
    shaders: CompiledShaders,
    adapter_name: String,
    is_hardware: bool,
}

pub struct NativeEngine {
    tx: mpsc::Sender<EngineCmd>,
    thread: Option<thread::JoinHandle<()>>,
    adapter_name: String,
    is_hardware: bool,
}

impl NativeEngine {
    pub fn start<F>(hardware_acceleration: bool, on_event: F) -> Result<Self>
    where
        F: Fn(NativeEvent) + Send + 'static,
    {
        let (tx, rx) = mpsc::channel::<EngineCmd>();
        let (init_tx, init_rx) = mpsc::channel::<Result<(String, bool)>>();

        let handle = thread::Builder::new()
            .name("wallpaperio-d3d11".to_string())
            .spawn(move || {
                render_thread_main(hardware_acceleration, rx, init_tx, on_event);
            })
            .map_err(|e| anyhow!("Failed to spawn D3D11 render thread: {e}"))?;

        let (adapter_name, is_hardware) = init_rx
            .recv()
            .map_err(|_| anyhow!("D3D11 render thread exited during initialization"))??;

        info!(
            adapter = %adapter_name,
            hardware = is_hardware,
            "Native D3D11 + Media Foundation engine started"
        );

        Ok(Self {
            tx,
            thread: Some(handle),
            adapter_name,
            is_hardware,
        })
    }

    pub fn adapter_description(&self) -> &str {
        &self.adapter_name
    }

    pub fn is_hardware_gpu(&self) -> bool {
        self.is_hardware
    }

    pub fn attach_surface(&self, monitor_id: String, hwnd: HWND, width: u32, height: u32) {
        let _ = self.tx.send(EngineCmd::AttachSurface {
            monitor_id,
            hwnd_raw: hwnd.0 as isize,
            width,
            height,
        });
    }

    pub fn remove_surface_sync(&self, monitor_id: &str) {
        let (ack_tx, ack_rx) = mpsc::sync_channel::<()>(1);
        if self
            .tx
            .send(EngineCmd::RemoveSurfaceSync {
                monitor_id: monitor_id.to_string(),
                ack: ack_tx,
            })
            .is_ok()
        {
            let _ = ack_rx.recv_timeout(Duration::from_secs(1));
        }
    }

    pub fn resize_surface(&self, monitor_id: &str, width: u32, height: u32) {
        let _ = self.tx.send(EngineCmd::ResizeSurface {
            monitor_id: monitor_id.to_string(),
            width,
            height,
        });
    }

    pub fn load(&self, monitor_id: &str, spec: NativeLoadSpec) {
        let _ = self.tx.send(EngineCmd::Load {
            monitor_id: monitor_id.to_string(),
            spec,
        });
    }

    pub fn set_paused(&self, monitor_id: &str, paused: bool) {
        let _ = self.tx.send(EngineCmd::SetPaused {
            monitor_id: monitor_id.to_string(),
            paused,
        });
    }

    pub fn set_fps_cap(&self, monitor_id: &str, fps_cap: u32) {
        let _ = self.tx.send(EngineCmd::SetFpsCap {
            monitor_id: monitor_id.to_string(),
            fps_cap,
        });
    }

    pub fn set_resolution_scale(&self, monitor_id: &str, scale: u32) {
        let _ = self.tx.send(EngineCmd::SetResolutionScale {
            monitor_id: monitor_id.to_string(),
            scale,
        });
    }

    pub fn set_fit(&self, monitor_id: &str, fit: FitMode, ken_burns: bool) {
        let _ = self.tx.send(EngineCmd::SetFit {
            monitor_id: monitor_id.to_string(),
            fit,
            ken_burns,
        });
    }

    pub fn set_audio(&self, monitor_id: &str, muted: bool, volume: u8) {
        let _ = self.tx.send(EngineCmd::SetAudio {
            monitor_id: monitor_id.to_string(),
            muted,
            volume,
        });
    }

    pub fn set_speed(&self, monitor_id: &str, speed: f32) {
        let _ = self.tx.send(EngineCmd::SetSpeed {
            monitor_id: monitor_id.to_string(),
            speed,
        });
    }

    pub fn set_telemetry_enabled(&self, enabled: bool) {
        let _ = self.tx.send(EngineCmd::SetTelemetryEnabled(enabled));
    }

    pub fn shutdown(&mut self) {
        let _ = self.tx.send(EngineCmd::Shutdown);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

impl Drop for NativeEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Plays a short pleasant in-memory PCM chime through Windows audio (appears in Volume Mixer).
pub fn play_test_chime_wav(on_done: impl Fn(bool, String) + Send + 'static) {
    thread::spawn(move || {
        let wav = build_chime_wav();
        let ok = unsafe {
            PlaySoundW(
                PCWSTR(wav.as_ptr() as *const u16),
                Some(GetModuleHandleW(None).unwrap_or(HMODULE::default())),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
            .as_bool()
        };
        // Keep buffer alive briefly while PlaySoundW copies/plays asynchronously.
        thread::sleep(Duration::from_millis(450));
        if ok {
            on_done(true, "Audio output verified via native Windows mixer.".to_string());
        } else {
            on_done(false, "Native Windows audio chime could not play.".to_string());
        }
    });
}

fn build_chime_wav() -> Vec<u8> {
    let sample_rate: u32 = 44_100;
    let duration_secs: f32 = 0.34;
    let num_samples = (sample_rate as f32 * duration_secs) as u32;
    let data_bytes = num_samples * 2;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    for n in 0..num_samples {
        let t = n as f32 / sample_rate as f32;
        let freq = if t < 0.14 { 523.25 } else { 659.25 };
        let env = (t / 0.015).min(1.0) * ((duration_secs - t) / 0.12).clamp(0.0, 1.0);
        let sample = (t * freq * std::f32::consts::TAU).sin() * 0.22 * env;
        let pcm = (sample * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        wav.extend_from_slice(&pcm.to_le_bytes());
    }
    wav
}

/// Lightweight D3D11 + HLSL compiler probe for `--smoke-test`.
pub fn probe_d3d11_support() -> (bool, String) {
    match create_d3d_device(true) {
        Ok((_, _, adapter, hw)) => (
            true,
            format!("{} ({})", adapter, if hw { "Hardware" } else { "WARP" }),
        ),
        Err(e) => (false, format!("D3D11 unavailable: {e}")),
    }
}

fn compile_hlsl(entry: &str, target: &str) -> Result<ID3DBlob> {
    let mut entry_c = entry.as_bytes().to_vec();
    entry_c.push(0);
    let mut target_c = target.as_bytes().to_vec();
    target_c.push(0);
    let mut blob: Option<ID3DBlob> = None;
    let mut err_blob: Option<ID3DBlob> = None;

    let res = unsafe {
        D3DCompile(
            HLSL_SOURCE.as_ptr() as *const _,
            HLSL_SOURCE.len(),
            PCSTR(b"shaders.hlsl\0".as_ptr()),
            None,
            None,
            PCSTR(entry_c.as_ptr()),
            PCSTR(target_c.as_ptr()),
            0,
            0,
            &mut blob,
            Some(&mut err_blob),
        )
    };

    if let Err(e) = res {
        let msg = if let Some(eb) = err_blob {
            unsafe {
                let ptr = eb.GetBufferPointer() as *const i8;
                if !ptr.is_null() {
                    CStr::from_ptr(ptr).to_string_lossy().to_string()
                } else {
                    e.to_string()
                }
            }
        } else {
            e.to_string()
        };
        return Err(anyhow!("HLSL compile failed for {entry} ({target}): {msg}"));
    }
    blob.ok_or_else(|| anyhow!("HLSL compile produced empty blob for {entry}"))
}

fn create_d3d_device(
    prefer_hardware: bool,
) -> Result<(ID3D11Device, ID3D11DeviceContext, String, bool)> {
    let levels = [
        D3D_FEATURE_LEVEL_11_1,
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
        D3D_FEATURE_LEVEL_10_0,
    ];

    let attempts: Vec<(windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE, u32, bool)> =
        if prefer_hardware {
            vec![
                (
                    D3D_DRIVER_TYPE_HARDWARE,
                    (D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT).0,
                    true,
                ),
                (
                    D3D_DRIVER_TYPE_HARDWARE,
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT.0,
                    true,
                ),
                (
                    D3D_DRIVER_TYPE_WARP,
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT.0,
                    false,
                ),
            ]
        } else {
            vec![(
                D3D_DRIVER_TYPE_WARP,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT.0,
                false,
            )]
        };

    let mut last_err = String::new();
    for (driver_type, flags, is_hw) in attempts {
        let mut dev: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        let res = unsafe {
            D3D11CreateDevice(
                None,
                driver_type,
                HMODULE::default(),
                windows::Win32::Graphics::Direct3D11::D3D11_CREATE_DEVICE_FLAG(flags),
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut dev),
                None,
                Some(&mut ctx),
            )
        };
        if res.is_ok() {
            if let (Some(device), Some(context)) = (dev, ctx) {
                let adapter_name = query_adapter_name(&device)
                    .unwrap_or_else(|| if is_hw { "Hardware GPU".into() } else { "WARP Software".into() });
                return Ok((device, context, adapter_name, is_hw));
            }
        } else if let Err(e) = res {
            last_err = e.to_string();
        }
    }

    Err(anyhow!("Unable to create D3D11 device: {last_err}"))
}

fn query_adapter_name(device: &ID3D11Device) -> Option<String> {
    unsafe {
        let dxgi_dev: IDXGIDevice = device.cast().ok()?;
        let adapter = dxgi_dev.GetAdapter().ok()?;
        let desc = adapter.GetDesc().ok()?;
        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        Some(String::from_utf16_lossy(&desc.Description[..len]))
    }
}

fn init_d3d_context(prefer_hardware: bool) -> Result<D3DContext> {
    let (device, context, adapter_name, is_hardware) = create_d3d_device(prefer_hardware)?;

    // Required for Media Foundation DXGI device manager sharing across threads.
    unsafe {
        if let Ok(mt) = device.cast::<ID3D11Multithread>() {
            let _ = mt.SetMultithreadProtected(true);
        }
    }

    let dxgi_dev: IDXGIDevice = device.cast()?;
    let adapter = unsafe { dxgi_dev.GetAdapter()? };
    let factory: IDXGIFactory2 = unsafe { adapter.GetParent()? };

    let mut dxgi_manager = None;
    unsafe {
        let mut reset_token: u32 = 0;
        if MFCreateDXGIDeviceManager(&mut reset_token, &mut dxgi_manager).is_ok() {
            if let Some(ref mgr) = dxgi_manager {
                let _ = mgr.ResetDevice(&device, reset_token);
            }
        }
    }

    let vs_blob = compile_hlsl("vs_fullscreen", "vs_4_0")?;
    let ps_aurora_blob = compile_hlsl("ps_aurora", "ps_4_0")?;
    let ps_plasma_blob = compile_hlsl("ps_liquid_plasma", "ps_4_0")?;
    let ps_cyber_blob = compile_hlsl("ps_cyber_grid", "ps_4_0")?;
    let ps_const_blob = compile_hlsl("ps_constellation", "ps_4_0")?;
    let ps_img_blob = compile_hlsl("ps_image", "ps_4_0")?;

    let blob_slice = |b: &ID3DBlob| unsafe {
        std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize())
    };

    let mut vs: Option<ID3D11VertexShader> = None;
    let mut ps_aurora: Option<ID3D11PixelShader> = None;
    let mut ps_plasma: Option<ID3D11PixelShader> = None;
    let mut ps_cyber: Option<ID3D11PixelShader> = None;
    let mut ps_constellation: Option<ID3D11PixelShader> = None;
    let mut ps_image: Option<ID3D11PixelShader> = None;

    unsafe {
        device.CreateVertexShader(blob_slice(&vs_blob), None, Some(&mut vs))?;
        device.CreatePixelShader(blob_slice(&ps_aurora_blob), None, Some(&mut ps_aurora))?;
        device.CreatePixelShader(blob_slice(&ps_plasma_blob), None, Some(&mut ps_plasma))?;
        device.CreatePixelShader(blob_slice(&ps_cyber_blob), None, Some(&mut ps_cyber))?;
        device.CreatePixelShader(blob_slice(&ps_const_blob), None, Some(&mut ps_constellation))?;
        device.CreatePixelShader(blob_slice(&ps_img_blob), None, Some(&mut ps_image))?;
    }

    let cb_desc = D3D11_BUFFER_DESC {
        ByteWidth: std::mem::size_of::<ShaderParams>() as u32,
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
        ..Default::default()
    };
    let mut params_buf: Option<ID3D11Buffer> = None;
    unsafe {
        device.CreateBuffer(&cb_desc, None, Some(&mut params_buf))?;
    }

    let samp_desc = D3D11_SAMPLER_DESC {
        Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
        AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
        AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
        ComparisonFunc: D3D11_COMPARISON_NEVER,
        MinLOD: 0.0,
        MaxLOD: f32::MAX,
        ..Default::default()
    };
    let mut sampler: Option<ID3D11SamplerState> = None;
    unsafe {
        device.CreateSamplerState(&samp_desc, Some(&mut sampler))?;
    }

    Ok(D3DContext {
        device,
        context,
        factory,
        dxgi_manager,
        shaders: CompiledShaders {
            vs: vs.ok_or_else(|| anyhow!("VS creation failed"))?,
            ps_aurora: ps_aurora.ok_or_else(|| anyhow!("PS aurora creation failed"))?,
            ps_plasma: ps_plasma.ok_or_else(|| anyhow!("PS plasma creation failed"))?,
            ps_cyber: ps_cyber.ok_or_else(|| anyhow!("PS cyber creation failed"))?,
            ps_constellation: ps_constellation
                .ok_or_else(|| anyhow!("PS constellation creation failed"))?,
            ps_image: ps_image.ok_or_else(|| anyhow!("PS image creation failed"))?,
            params_buf: params_buf.ok_or_else(|| anyhow!("Constant buffer creation failed"))?,
            sampler: sampler.ok_or_else(|| anyhow!("Sampler creation failed"))?,
        },
        adapter_name,
        is_hardware,
    })
}

fn create_swap_chain(
    d3d: &D3DContext,
    hwnd: HWND,
    buf_w: u32,
    buf_h: u32,
) -> Result<(IDXGISwapChain1, ID3D11RenderTargetView)> {
    let make_desc = |effect| DXGI_SWAP_CHAIN_DESC1 {
        Width: buf_w.max(16),
        Height: buf_h.max(16),
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        Stereo: false.into(),
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: effect,
        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
        Flags: 0,
    };

    let swap_chain = unsafe {
        d3d.factory
            .CreateSwapChainForHwnd(
                &d3d.device,
                hwnd,
                &make_desc(DXGI_SWAP_EFFECT_FLIP_DISCARD),
                None,
                None,
            )
            .or_else(|_| {
                d3d.factory.CreateSwapChainForHwnd(
                    &d3d.device,
                    hwnd,
                    &make_desc(DXGI_SWAP_EFFECT_DISCARD),
                    None,
                    None,
                )
            })?
    };

    let back_buf: ID3D11Texture2D = unsafe { swap_chain.GetBuffer(0)? };
    let mut rtv: Option<ID3D11RenderTargetView> = None;
    unsafe {
        d3d.device
            .CreateRenderTargetView(&back_buf, None, Some(&mut rtv))?;
    }
    Ok((
        swap_chain,
        rtv.ok_or_else(|| anyhow!("CreateRenderTargetView failed"))?,
    ))
}

fn resize_surface_swapchain(d3d: &D3DContext, surf: &mut SurfaceState) {
    let (new_w, new_h) = scaled_buffer_size(surf.win_w, surf.win_h, surf.resolution_scale);
    if surf.swap_chain.is_some() && surf.buf_w == new_w && surf.buf_h == new_h {
        return;
    }
    surf.buf_w = new_w;
    surf.buf_h = new_h;
    // Always release RTV before ResizeBuffers!
    surf.rtv = None;
    if let Some(ref sc) = surf.swap_chain {
        let resized = unsafe { sc.ResizeBuffers(0, new_w, new_h, DXGI_FORMAT_B8G8R8A8_UNORM, windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_FLAG(0)) };
        if resized.is_ok() {
            if let Ok(back_buf) = unsafe { sc.GetBuffer::<ID3D11Texture2D>(0) } {
                let mut rtv: Option<ID3D11RenderTargetView> = None;
                if unsafe { d3d.device.CreateRenderTargetView(&back_buf, None, Some(&mut rtv)) }
                    .is_ok()
                {
                    surf.rtv = rtv;
                    surf.dirty = true;
                    return;
                }
            }
        }
    }
    // Fallback recreate if resize failed.
    surf.swap_chain = None;
    if let Ok((sc, rtv)) = create_swap_chain(d3d, surf.hwnd, new_w, new_h) {
        surf.swap_chain = Some(sc);
        surf.rtv = Some(rtv);
        surf.dirty = true;
    }
}

fn load_image_texture(
    d3d: &D3DContext,
    path: &str,
) -> Result<(ID3D11ShaderResourceView, u32, u32)> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err(anyhow!("Image file not found: {path}"));
    }
    let path_w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let decoder = factory.CreateDecoderFromFilename(
            PCWSTR(path_w.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnDemand,
        )?;
        let frame = decoder.GetFrame(0)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let mut w = 0u32;
        let mut h = 0u32;
        converter.GetSize(&mut w, &mut h)?;
        if w == 0 || h == 0 {
            return Err(anyhow!("Image has zero dimensions"));
        }
        let stride = w * 4;
        let mut pixels = vec![0u8; (stride as usize) * (h as usize)];
        converter.CopyPixels(std::ptr::null(), stride, &mut pixels)?;

        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let init_data = D3D11_SUBRESOURCE_DATA {
            pSysMem: pixels.as_ptr() as *const _,
            SysMemPitch: stride,
            SysMemSlicePitch: 0,
        };
        let mut tex: Option<ID3D11Texture2D> = None;
        d3d.device
            .CreateTexture2D(&desc, Some(&init_data), Some(&mut tex))?;
        let tex = tex.ok_or_else(|| anyhow!("CreateTexture2D failed"))?;

        let mut srv: Option<ID3D11ShaderResourceView> = None;
        d3d.device
            .CreateShaderResourceView(&tex, None, Some(&mut srv))?;
        let srv = srv.ok_or_else(|| anyhow!("CreateShaderResourceView failed"))?;
        Ok((srv, w, h))
    }
}

fn create_media_engine(
    d3d: &D3DContext,
    source_path: &str,
    speed: f32,
    muted: bool,
    volume: u8,
    paused: bool,
) -> Result<(IMFMediaEngine, Arc<MediaNotifyState>)> {
    if !Path::new(source_path).is_file() {
        return Err(anyhow!("Video file not found: {source_path}"));
    }

    let notify_state = Arc::new(MediaNotifyState::new());
    let callback: IMFMediaEngineNotify = MediaEngineCallback {
        state: notify_state.clone(),
    }
    .into();

    unsafe {
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 3)?;
        let attrs = attrs.ok_or_else(|| anyhow!("MFCreateAttributes returned null"))?;
        attrs.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &callback)?;
        if let Some(ref mgr) = d3d.dxgi_manager {
            attrs.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, mgr)?;
        }
        attrs.SetUINT32(
            &MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT,
            DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32,
        )?;

        let factory: IMFMediaEngineClassFactory =
            CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
        let engine = factory.CreateInstance(0, &attrs)?;

        let _ = engine.SetLoop(true);
        let _ = engine.SetMuted(muted || volume == 0);
        let _ = engine.SetVolume((volume.min(100) as f64) / 100.0);
        let rate = speed.clamp(0.25, 2.0) as f64;
        let _ = engine.SetDefaultPlaybackRate(rate);
        let _ = engine.SetPlaybackRate(rate);
        let _ = engine.SetAutoPlay(!paused);

        let mf_url = file_path_to_mf_url(source_path);
        debug!(source = %source_path, url = %mf_url, paused, "Loading video in Media Foundation");
        let url = BSTR::from(mf_url.as_str());
        engine.SetSource(&url)?;
        if !paused {
            let _ = engine.Play();
        }
        Ok((engine, notify_state))
    }
}

fn clear_surface_dark(d3d: &D3DContext, surf: &SurfaceState) {
    let (Some(ref rtv), Some(ref sc)) = (&surf.rtv, &surf.swap_chain) else {
        return;
    };
    unsafe {
        let color = [0.039f32, 0.039f32, 0.055f32, 1.0f32];
        d3d.context.ClearRenderTargetView(rtv, &color);
        d3d.context.OMSetRenderTargets(None, None);
        let _ = sc.Present(0, DXGI_PRESENT(0));
    }
}

fn render_fullscreen_shader(
    d3d: &D3DContext,
    surf: &SurfaceState,
    ps: &ID3D11PixelShader,
    params: &ShaderParams,
    srv: Option<&ID3D11ShaderResourceView>,
) {
    let (Some(ref rtv), Some(ref sc)) = (&surf.rtv, &surf.swap_chain) else {
        return;
    };
    unsafe {
        let vp = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: surf.buf_w as f32,
            Height: surf.buf_h as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        d3d.context
            .UpdateSubresource(&d3d.shaders.params_buf, 0, None, params as *const _ as *const _, 0, 0);
        d3d.context.RSSetViewports(Some(&[vp]));
        d3d.context.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
        d3d.context
            .IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        d3d.context.IASetInputLayout(None);
        d3d.context.VSSetShader(&d3d.shaders.vs, None);
        d3d.context.PSSetShader(ps, None);
        d3d.context
            .PSSetConstantBuffers(0, Some(&[Some(d3d.shaders.params_buf.clone())]));
        d3d.context
            .PSSetSamplers(0, Some(&[Some(d3d.shaders.sampler.clone())]));
        if let Some(tex_srv) = srv {
            d3d.context
                .PSSetShaderResources(0, Some(&[Some(tex_srv.clone())]));
        }
        d3d.context.Draw(3, 0);
        if srv.is_some() {
            d3d.context.PSSetShaderResources(0, Some(&[None]));
        }
        d3d.context.OMSetRenderTargets(None, None);
        let _ = sc.Present(0, DXGI_PRESENT(0));
    }
}

// Snapshot once at handoff. No second decoder or per-frame copy in steady state.
struct VideoTransition {
    frame: ID3D11ShaderResourceView,
    blend: ID3D11BlendState,
    started: Option<Instant>,
}

fn snapshot_video(d3d: &D3DContext, surf: &SurfaceState) -> Option<VideoTransition> {
    if surf.paused || !surf.video_first_frame_rendered { return None; }
    let engine = surf.media_engine.as_ref()?;
    let rects = compute_fit_rects(surf.video_w.max(1), surf.video_h.max(1),
        surf.buf_w, surf.buf_h, surf.fit);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: surf.buf_w, Height: surf.buf_h, MipLevels: 1, ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
        ..Default::default()
    };
    let mut blend_desc = D3D11_BLEND_DESC::default();
    let target = &mut blend_desc.RenderTarget[0];
    target.BlendEnable = true.into();
    target.SrcBlend = D3D11_BLEND_BLEND_FACTOR;
    target.DestBlend = D3D11_BLEND_INV_BLEND_FACTOR;
    target.BlendOp = D3D11_BLEND_OP_ADD;
    target.SrcBlendAlpha = D3D11_BLEND_ONE;
    target.DestBlendAlpha = D3D11_BLEND_ZERO;
    target.BlendOpAlpha = D3D11_BLEND_OP_ADD;
    target.RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    unsafe {
        let (mut texture, mut frame, mut blend) = (None, None, None);
        d3d.device.CreateTexture2D(&desc, None, Some(&mut texture)).ok()?;
        let texture = texture?;
        let black = MFARGB { rgbAlpha: 255, ..Default::default() };
        engine.TransferVideoFrame(&texture, Some(&rects.src_norm), &rects.dst_px, Some(&black)).ok()?;
        d3d.device.CreateShaderResourceView(&texture, None, Some(&mut frame)).ok()?;
        d3d.device.CreateBlendState(&blend_desc, Some(&mut blend)).ok()?;
        Some(VideoTransition { frame: frame?, blend: blend?, started: None })
    }
}

fn outgoing_opacity(elapsed: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / 0.45).min(1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

// The projected Result<i64> maps S_FALSE (no new frame) to Ok(0), which
// makes a 24 fps source perform redundant transfers at the display rate.
fn has_video_frame(engine: &IMFMediaEngine) -> bool {
    let mut pts = 0;
    unsafe {
        (Interface::vtable(engine).OnVideoStreamTick)(Interface::as_raw(engine), &mut pts)
            == windows::Win32::Foundation::S_OK
    }
}

fn render_video_frame(d3d: &D3DContext, surf: &mut SurfaceState) -> bool {
    let (Some(ref engine), Some(ref sc)) = (&surf.media_engine, &surf.swap_chain) else {
        return false;
    };
    unsafe {
        let has_new_frame = has_video_frame(engine);
        let force_redraw = (surf.dirty && surf.video_first_frame_rendered)
            || (!surf.video_first_frame_rendered && surf.video_frame_hint);
        if !has_new_frame && !force_redraw {
            return false;
        }
        surf.video_frame_hint = false;

        let mut vw = 0u32;
        let mut vh = 0u32;
        let _ = engine.GetNativeVideoSize(Some(&mut vw), Some(&mut vh));
        if vw > 0 && vh > 0 {
            surf.video_w = vw;
            surf.video_h = vh;
        }
        let (src_w, src_h) = if surf.video_w > 0 && surf.video_h > 0 {
            (surf.video_w, surf.video_h)
        } else {
            (surf.buf_w.max(1), surf.buf_h.max(1))
        };
        let rects = compute_fit_rects(src_w, src_h, surf.buf_w, surf.buf_h, surf.fit);
        let black = MFARGB {
            rgbBlue: 0,
            rgbGreen: 0,
            rgbRed: 0,
            rgbAlpha: 255,
        };
        d3d.context.OMSetRenderTargets(None, None);
        let Ok(back_buf) = sc.GetBuffer::<ID3D11Texture2D>(0) else {
            return false;
        };
        match engine.TransferVideoFrame(&back_buf, Some(&rects.src_norm), &rects.dst_px, Some(&black)) {
            Ok(()) => {
                let alpha = surf.transition.as_mut().map_or(0.0, |fade| {
                    outgoing_opacity(fade.started.get_or_insert_with(Instant::now).elapsed())
                });
                if let Some(fade) = surf.transition.as_ref().filter(|_| alpha > 0.0) {
                    d3d.context.OMSetBlendState(&fade.blend, Some(&[alpha; 4]), u32::MAX);
                    let params = ShaderParams {
                        time_res_scale: [0.0, surf.buf_w as f32, surf.buf_h as f32, 0.0],
                        uv_rect: [1.0, 1.0, 0.0, 0.0],
                    };
                    // The fullscreen pass presents the blended back buffer.
                    render_fullscreen_shader(d3d, surf, &d3d.shaders.ps_image, &params, Some(&fade.frame));
                    d3d.context.OMSetBlendState(None, None, u32::MAX);
                } else {
                    surf.transition = None;
                    let _ = sc.Present(0, DXGI_PRESENT(0));
                }
                surf.dirty = false;
                surf.video_first_frame_rendered = true;
                surf.video_transfer_failures = 0;
                surf.last_transfer_error = None;
                return true;
            }
            Err(e) => {
                surf.video_transfer_failures = surf.video_transfer_failures.saturating_add(1);
                let hr = e.code().0 as u32;
                let msg = format!("{e} (0x{hr:08X})");
                if surf.video_transfer_failures == 1 || surf.video_transfer_failures % 60 == 0 {
                    warn!(
                        monitor = %surf.monitor_id,
                        failures = surf.video_transfer_failures,
                        error = %msg,
                        "TransferVideoFrame failed"
                    );
                }
                surf.last_transfer_error = Some(msg);
                surf.dirty = false;
            }
        }
    }
    false
}

fn apply_load(
    d3d: &D3DContext,
    surf: &mut SurfaceState,
    spec: NativeLoadSpec,
    on_event: &impl Fn(NativeEvent),
) {
    surf.transition = if spec.kind == WallpaperKind::Video && surf.source != spec.source {
        snapshot_video(d3d, surf)
    } else { None };
    surf.release_media();
    surf.release_image();
    surf.loaded = true;
    surf.kind = spec.kind;
    surf.source = spec.source.clone();
    surf.builtin = parse_builtin_kind(spec.builtin_name.as_deref());
    surf.fit = spec.fit;
    surf.speed = spec.speed.clamp(0.25, 2.0);
    surf.muted = spec.muted;
    surf.volume = spec.volume.min(100);
    surf.ken_burns = spec.ken_burns;
    surf.fps_cap = spec.fps_cap;
    surf.resolution_scale = spec.resolution_scale.clamp(50, 100);
    surf.fallback_emitted = false;
    let now = Instant::now();
    surf.video_load_started = now;
    surf.video_first_frame_rendered = false;
    surf.video_frame_hint = false;
    surf.video_transfer_failures = 0;
    surf.last_transfer_error = None;
    surf.dirty = spec.kind != WallpaperKind::Video;
    surf.tel_frames = 0;
    surf.tel_last_ts = now;
    surf.next_frame_at = now;

    resize_surface_swapchain(d3d, surf);

    if surf.swap_chain.is_none() {
        surf.fallback_emitted = true;
        on_event(NativeEvent::FallbackToWebView {
            monitor_id: surf.monitor_id.clone(),
            source: surf.source.clone(),
            reason: "Could not initialize Direct3D 11 swapchain".to_string(),
        });
        return;
    }

    match surf.kind {
        WallpaperKind::Builtin => {}
        WallpaperKind::Image => match load_image_texture(d3d, &surf.source) {
            Ok((srv, w, h)) => {
                surf.image_srv = Some(srv);
                surf.image_w = w;
                surf.image_h = h;
            }
            Err(e) => {
                warn!(monitor = %surf.monitor_id, error = %e, "WIC image decode failed; falling back to WebView2");
                surf.fallback_emitted = true;
                on_event(NativeEvent::FallbackToWebView {
                    monitor_id: surf.monitor_id.clone(),
                    source: surf.source.clone(),
                    reason: format!("Image decode failed: {e}"),
                });
            }
        },
        WallpaperKind::Video => {
            // Keep the last presented frame visible until decoding succeeds.
            surf.dirty = false;
            match create_media_engine(
                d3d,
                &surf.source,
                surf.speed,
                surf.muted,
                surf.volume,
                surf.paused,
            ) {
                Ok((engine, notify)) => {
                    surf.media_engine = Some(engine);
                    surf.media_notify = Some(notify);
                    surf.video_load_started = Instant::now();
                }
                Err(e) => {
                    warn!(monitor = %surf.monitor_id, error = %e, "Media Foundation init failed; falling back to WebView2");
                    surf.fallback_emitted = true;
                    on_event(NativeEvent::FallbackToWebView {
                        monitor_id: surf.monitor_id.clone(),
                        source: surf.source.clone(),
                        reason: format!("Media Foundation init failed: {e}"),
                    });
                }
            }
        }
        _ => {}
    }
}

fn new_surface(
    d3d: &D3DContext,
    monitor_id: &str,
    hwnd: HWND,
    width: u32,
    height: u32,
) -> SurfaceState {
    let (buf_w, buf_h) = scaled_buffer_size(width, height, 100);
    let (sc, rtv) = match create_swap_chain(d3d, hwnd, buf_w, buf_h) {
        Ok((s, r)) => (Some(s), Some(r)),
        Err(e) => {
            warn!(monitor = %monitor_id, error = %e, "Swapchain creation failed");
            (None, None)
        }
    };
    let now = Instant::now();
    let surf = SurfaceState {
        monitor_id: monitor_id.to_owned(),
        hwnd,
        win_w: width.max(16),
        win_h: height.max(16),
        buf_w,
        buf_h,
        swap_chain: sc,
        rtv,
        kind: WallpaperKind::Builtin,
        builtin: BuiltinShaderKind::Aurora,
        source: String::new(),
        fit: FitMode::Cover,
        speed: 1.0,
        muted: false,
        volume: 70,
        ken_burns: true,
        fps_cap: 30,
        resolution_scale: 100,
        paused: false,
        sim_time: 0.0,
        last_frame_at: now,
        next_frame_at: now,
        dirty: false,
        loaded: false,
        transition: None,
        media_engine: None,
        media_notify: None,
        fallback_emitted: false,
        video_w: 0,
        video_h: 0,
        video_load_started: now,
        video_first_frame_rendered: false,
        video_frame_hint: false,
        video_transfer_failures: 0,
        last_transfer_error: None,
        image_srv: None,
        image_w: 0,
        image_h: 0,
        tel_frames: 0,
        tel_last_ts: now,
    };
    clear_surface_dark(d3d, &surf);
    surf
}

fn render_thread_main<F>(
    prefer_hardware: bool,
    rx: mpsc::Receiver<EngineCmd>,
    init_tx: mpsc::Sender<Result<(String, bool)>>,
    on_event: F,
) where
    F: Fn(NativeEvent) + Send + 'static,
{
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET);
    }

    let d3d = match init_d3d_context(prefer_hardware) {
        Ok(ctx) => {
            let _ = init_tx.send(Ok((ctx.adapter_name.clone(), ctx.is_hardware)));
            ctx
        }
        Err(e) => {
            let _ = init_tx.send(Err(e));
            unsafe {
                let _ = MFShutdown();
                CoUninitialize();
            }
            return;
        }
    };

    let mut surfaces: HashMap<String, SurfaceState> = HashMap::new();
    let mut telemetry_enabled = false;
    let mut running = true;

    while running {
        // Compute tight wait timeout until earliest surface needs its next frame.
        let now = Instant::now();
        let mut wait_dur = Duration::from_millis(60);
        for surf in surfaces.values() {
            if !surf.loaded || surf.fallback_emitted || surf.swap_chain.is_none() {
                continue;
            }
            let wants_immediate_dirty =
                surf.dirty && (surf.kind != WallpaperKind::Video || surf.video_first_frame_rendered);
            let wants_first_video_frame = surf.kind == WallpaperKind::Video
                && !surf.video_first_frame_rendered
                && surf.video_frame_hint;
            if wants_immediate_dirty || wants_first_video_frame {
                wait_dur = Duration::from_millis(0);
                break;
            }
            if surf.needs_continuous_frames() {
                if surf.next_frame_at <= now {
                    wait_dur = Duration::from_millis(0);
                    break;
                }
                wait_dur = wait_dur.min(surf.next_frame_at - now);
            }
        }

        let first_cmd = if wait_dur.is_zero() {
            rx.try_recv().ok()
        } else {
            rx.recv_timeout(wait_dur).ok()
        };

        let mut cmds = Vec::new();
        if let Some(c) = first_cmd {
            cmds.push(c);
        }
        while let Ok(c) = rx.try_recv() {
            cmds.push(c);
        }

        for cmd in cmds {
            match cmd {
                EngineCmd::AttachSurface {
                    monitor_id,
                    hwnd_raw,
                    width,
                    height,
                } => {
                    let hwnd = HWND(hwnd_raw as *mut _);
                    let surf = new_surface(&d3d, &monitor_id, hwnd, width, height);
                    surfaces.insert(monitor_id, surf);
                }
                EngineCmd::RemoveSurfaceSync { monitor_id, ack } => {
                    surfaces.remove(&monitor_id);
                    let _ = ack.send(());
                }
                EngineCmd::ResizeSurface {
                    monitor_id,
                    width,
                    height,
                } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.win_w = width.max(16);
                        surf.win_h = height.max(16);
                        resize_surface_swapchain(&d3d, surf);
                    }
                }
                EngineCmd::Load { monitor_id, spec } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        apply_load(&d3d, surf, spec, &on_event);
                    }
                }
                EngineCmd::SetPaused { monitor_id, paused } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        if surf.paused && !paused && !surf.video_first_frame_rendered {
                            surf.video_load_started = Instant::now();
                        }
                        if paused { surf.transition = None; }
                        surf.paused = paused;
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                if paused {
                                    let _ = engine.Pause();
                                } else {
                                    let _ = engine.Play();
                                }
                            }
                        }
                        if !paused {
                            let now = Instant::now();
                            surf.last_frame_at = now;
                            surf.next_frame_at = now;
                            surf.dirty = true;
                        }
                    }
                }
                EngineCmd::SetFpsCap {
                    monitor_id,
                    fps_cap,
                } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.fps_cap = fps_cap;
                        surf.next_frame_at = Instant::now();
                    }
                }
                EngineCmd::SetResolutionScale { monitor_id, scale } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.resolution_scale = scale.clamp(50, 100);
                        resize_surface_swapchain(&d3d, surf);
                    }
                }
                EngineCmd::SetFit {
                    monitor_id,
                    fit,
                    ken_burns,
                } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.fit = fit;
                        surf.ken_burns = ken_burns;
                        surf.dirty = true;
                    }
                }
                EngineCmd::SetAudio {
                    monitor_id,
                    muted,
                    volume,
                } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.muted = muted;
                        surf.volume = volume.min(100);
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                let _ = engine.SetMuted(muted || volume == 0);
                                let _ = engine.SetVolume((volume.min(100) as f64) / 100.0);
                            }
                        }
                    }
                }
                EngineCmd::SetSpeed { monitor_id, speed } => {
                    if let Some(surf) = surfaces.get_mut(&monitor_id) {
                        surf.speed = speed.clamp(0.25, 2.0);
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                let _ = engine.SetPlaybackRate(surf.speed as f64);
                            }
                        }
                    }
                }
                EngineCmd::SetTelemetryEnabled(enabled) => {
                    telemetry_enabled = enabled;
                    let now = Instant::now();
                    for surf in surfaces.values_mut() {
                        surf.tel_frames = 0;
                        surf.tel_last_ts = now;
                    }
                }
                EngineCmd::Shutdown => {
                    running = false;
                }
            }
        }

        if !running {
            break;
        }

        let now = Instant::now();
        for surf in surfaces.values_mut() {
            if !surf.loaded || surf.fallback_emitted {
                continue;
            }

            // Check Media Foundation lifecycle/error callbacks & silent-decode fallback.
            let mut trigger_fallback: Option<String> = None;
            if let Some(notify) = surf.media_notify.clone() {
                if notify.error_fired.load(Ordering::SeqCst) && !surf.fallback_emitted {
                    let code = notify.error_code.load(Ordering::SeqCst);
                    trigger_fallback = Some(format!("Media Foundation codec/decode error (code {code})"));
                } else {
                    if notify.loaded_metadata.swap(false, Ordering::SeqCst) {
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                let mut vw = 0u32;
                                let mut vh = 0u32;
                                let _ = engine.GetNativeVideoSize(Some(&mut vw), Some(&mut vh));
                                if vw > 0 && vh > 0 {
                                    surf.video_w = vw;
                                    surf.video_h = vh;
                                }
                                let _ = engine.SetPlaybackRate(surf.speed as f64);
                                let _ = engine.SetMuted(surf.muted || surf.volume == 0);
                                let _ = engine.SetVolume((surf.volume.min(100) as f64) / 100.0);
                                if !engine.HasVideo().as_bool() && !surf.fallback_emitted {
                                    trigger_fallback = Some(
                                        "Media Foundation could not decode this video stream (audio-only)"
                                            .to_string(),
                                    );
                                }
                            }
                        }
                    }
                    if trigger_fallback.is_none()
                        && (notify.loaded_data.swap(false, Ordering::SeqCst)
                            || notify.can_play.swap(false, Ordering::SeqCst))
                    {
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                if !surf.paused && engine.IsPaused().as_bool() {
                                    let _ = engine.Play();
                                }
                            }
                        }
                        surf.video_frame_hint = true;
                        surf.next_frame_at = now;
                    }
                    if trigger_fallback.is_none()
                        && notify.first_frame_ready.swap(false, Ordering::SeqCst)
                    {
                        surf.video_frame_hint = true;
                        surf.next_frame_at = now;
                    }
                    if trigger_fallback.is_none() && notify.ended.swap(false, Ordering::SeqCst) && !surf.paused {
                        if let Some(ref engine) = surf.media_engine {
                            unsafe {
                                let _ = engine.SetCurrentTime(0.0);
                                let _ = engine.Play();
                            }
                        }
                    }
                }
            }

            if let Some(reason) = trigger_fallback {
                surf.fallback_emitted = true;
                let src = surf.source.clone();
                let mid = surf.monitor_id.clone();
                surf.release_media();
                warn!(monitor = %mid, %reason, "Media Foundation playback fallback to WebView2");
                on_event(NativeEvent::FallbackToWebView {
                    monitor_id: mid,
                    source: src,
                    reason,
                });
                continue;
            }

            // Silent-decode / stalled-video watchdog (e.g., VP9/AV1 audio plays while video never renders).
            if surf.kind == WallpaperKind::Video
                && !surf.paused
                && !surf.video_first_frame_rendered
                && !surf.fallback_emitted
            {
                if let Some(ref engine) = surf.media_engine {
                    let elapsed = surf.video_load_started.elapsed();
                    let playback_time = unsafe { engine.GetCurrentTime() };
                    let stalled_reason = if playback_time > 0.6
                        && elapsed >= Duration::from_millis(800)
                    {
                        Some(format!(
                            "Video clock advancing ({playback_time:.2}s) with no decoded frame after {}ms",
                            elapsed.as_millis()
                        ))
                    } else if surf.video_transfer_failures >= 15
                        && elapsed >= Duration::from_millis(500)
                    {
                        Some(format!(
                            "TransferVideoFrame failed {} times ({})",
                            surf.video_transfer_failures,
                            surf.last_transfer_error.as_deref().unwrap_or("unknown error")
                        ))
                    } else if elapsed >= Duration::from_millis(3000) {
                        Some(format!(
                            "No first video frame decoded after {}ms ({})",
                            elapsed.as_millis(),
                            surf.last_transfer_error.as_deref().unwrap_or("timeout")
                        ))
                    } else {
                        None
                    };

                    if let Some(reason) = stalled_reason {
                        surf.fallback_emitted = true;
                        let src = surf.source.clone();
                        let mid = surf.monitor_id.clone();
                        surf.release_media();
                        warn!(monitor = %mid, %reason, "Video watchdog triggered WebView2 fallback");
                        on_event(NativeEvent::FallbackToWebView {
                            monitor_id: mid,
                            source: src,
                            reason,
                        });
                        continue;
                    }
                }
            }

            let wants_first_video_frame = surf.kind == WallpaperKind::Video
                && !surf.video_first_frame_rendered
                && surf.video_frame_hint;
            let wants_dirty_redraw =
                surf.dirty && (surf.kind != WallpaperKind::Video || surf.video_first_frame_rendered);
            let due = wants_dirty_redraw
                || wants_first_video_frame
                || (surf.needs_continuous_frames() && now >= surf.next_frame_at);
            if due {
                let dt = (now - surf.last_frame_at).as_secs_f32().clamp(0.0, 0.1);
                surf.last_frame_at = now;
                let interval = if surf.kind == WallpaperKind::Video && !surf.video_first_frame_rendered {
                    Duration::from_millis(16)
                } else {
                    surf.target_interval()
                };
                surf.next_frame_at = if surf.next_frame_at + interval < now {
                    now + interval
                } else {
                    surf.next_frame_at + interval
                };

                let mut rendered = false;
                match surf.kind {
                    WallpaperKind::Builtin => {
                        if !surf.paused {
                            surf.sim_time += dt * surf.speed;
                        }
                        let ps = match surf.builtin {
                            BuiltinShaderKind::Aurora => &d3d.shaders.ps_aurora,
                            BuiltinShaderKind::LiquidPlasma => &d3d.shaders.ps_plasma,
                            BuiltinShaderKind::CyberGrid => &d3d.shaders.ps_cyber,
                            BuiltinShaderKind::Constellation => &d3d.shaders.ps_constellation,
                        };
                        let params = ShaderParams {
                            time_res_scale: [surf.sim_time, surf.buf_w as f32, surf.buf_h as f32, 0.0],
                            uv_rect: [1.0, 1.0, 0.0, 0.0],
                        };
                        render_fullscreen_shader(&d3d, surf, ps, &params, None);
                        surf.dirty = false;
                        rendered = true;
                    }
                    WallpaperKind::Image => {
                        if let Some(srv) = surf.image_srv.clone() {
                            if !surf.paused && surf.ken_burns {
                                surf.sim_time += dt * surf.speed;
                            }
                            let uv_rect = compute_image_uv_rect(
                                surf.image_w,
                                surf.image_h,
                                surf.buf_w,
                                surf.buf_h,
                                surf.fit,
                            );
                            let params = ShaderParams {
                                time_res_scale: [
                                    surf.sim_time,
                                    surf.buf_w as f32,
                                    surf.buf_h as f32,
                                    if surf.ken_burns { 1.0 } else { 0.0 },
                                ],
                                uv_rect,
                            };
                            render_fullscreen_shader(
                                &d3d,
                                surf,
                                &d3d.shaders.ps_image,
                                &params,
                                Some(&srv),
                            );
                            surf.dirty = false;
                            rendered = true;
                        }
                    }
                    WallpaperKind::Video => {
                        if render_video_frame(&d3d, surf) {
                            rendered = true;
                        }
                    }
                    _ => {}
                }

                if rendered && telemetry_enabled && !surf.paused {
                    surf.tel_frames += 1;
                }
            }

            if telemetry_enabled {
                let elapsed = (now - surf.tel_last_ts).as_secs_f32();
                if elapsed >= 1.0 {
                    let fps = if surf.paused {
                        0.0
                    } else if surf.kind == WallpaperKind::Image && !surf.ken_burns {
                        0.0
                    } else {
                        (surf.tel_frames as f32 / elapsed).clamp(0.0, 360.0)
                    };
                    let res = if surf.kind == WallpaperKind::Video && surf.video_w > 0 {
                        format!("{}x{}", surf.video_w, surf.video_h)
                    } else if surf.kind == WallpaperKind::Image && surf.image_w > 0 {
                        format!("{}x{}", surf.image_w, surf.image_h)
                    } else {
                        format!("{}x{}", surf.buf_w, surf.buf_h)
                    };
                    let kind_str = match surf.kind {
                        WallpaperKind::Builtin => "native-d3d11",
                        WallpaperKind::Video => "native-mf",
                        WallpaperKind::Image => "native-wic",
                        _ => "native",
                    }
                    .to_string();
                    debug!(monitor = %surf.monitor_id, fps, %res, "Native telemetry tick");
                    on_event(NativeEvent::Telemetry {
                        monitor_id: surf.monitor_id.clone(),
                        fps: (fps * 10.0).round() / 10.0,
                        resolution: res,
                        kind: kind_str,
                    });
                    surf.tel_frames = 0;
                    surf.tel_last_ts = now;
                }
            }
        }
    }

    surfaces.clear();
    drop(d3d);
    unsafe {
        let _ = MFShutdown();
        CoUninitialize();
    }
}

/// Probes Media Foundation + D3D11 video decoding on an offscreen texture for `--probe-video`.
pub fn probe_video_playback(path: &str) -> Result<serde_json::Value> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET);
    }

    let result = (|| -> Result<serde_json::Value> {
        let d3d = init_d3d_context(true)?;
        let tex_desc = D3D11_TEXTURE2D_DESC {
            Width: 1280,
            Height: 720,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (windows::Win32::Graphics::Direct3D11::D3D11_BIND_RENDER_TARGET
                | D3D11_BIND_SHADER_RESOURCE)
                .0 as u32,
            ..Default::default()
        };
        let mut tex: Option<ID3D11Texture2D> = None;
        unsafe {
            d3d.device.CreateTexture2D(&tex_desc, None, Some(&mut tex))?;
        }
        let tex = tex.ok_or_else(|| anyhow!("Failed to create probe D3D11 texture"))?;

        let started = Instant::now();
        let (engine, notify) = create_media_engine(&d3d, path, 1.0, true, 0, false)?;
        let mut has_video: Option<bool> = None;
        let mut native_w = 0u32;
        let mut native_h = 0u32;
        let mut time_to_first_frame_ms: Option<u64> = None;
        let mut frames_transferred = 0u32;
        let mut transfer_failures = 0u32;
        let mut last_transfer_error: Option<String> = None;
        let mut fallback_reason: Option<String> = None;

        while started.elapsed() < Duration::from_millis(3500) {
            if notify.error_fired.load(Ordering::SeqCst) {
                let code = notify.error_code.load(Ordering::SeqCst);
                fallback_reason = Some(format!("Media Foundation error event (code {code})"));
                break;
            }
            if notify.loaded_metadata.swap(false, Ordering::SeqCst) {
                unsafe {
                    let hv = engine.HasVideo().as_bool();
                    has_video = Some(hv);
                    let _ = engine.GetNativeVideoSize(Some(&mut native_w), Some(&mut native_h));
                    if !hv {
                        fallback_reason = Some(
                            "Media Foundation could not decode this video stream (audio-only)"
                                .to_string(),
                        );
                        break;
                    }
                }
            }
            let has_new_frame = has_video_frame(&engine);
            let hinted = notify.first_frame_ready.swap(false, Ordering::SeqCst)
                || notify.loaded_data.swap(false, Ordering::SeqCst)
                || notify.can_play.swap(false, Ordering::SeqCst);
            if has_new_frame || (frames_transferred == 0 && hinted) {
                unsafe {
                    if native_w == 0 || native_h == 0 {
                        let _ = engine.GetNativeVideoSize(Some(&mut native_w), Some(&mut native_h));
                    }
                    let (sw, sh) = if native_w > 0 && native_h > 0 {
                        (native_w, native_h)
                    } else {
                        (1280, 720)
                    };
                    let rects = compute_fit_rects(sw, sh, 1280, 720, FitMode::Contain);
                    let black = MFARGB {
                        rgbBlue: 0,
                        rgbGreen: 0,
                        rgbRed: 0,
                        rgbAlpha: 255,
                    };
                    match engine.TransferVideoFrame(
                        &tex,
                        Some(&rects.src_norm),
                        &rects.dst_px,
                        Some(&black),
                    ) {
                        Ok(()) => {
                            frames_transferred += 1;
                            if time_to_first_frame_ms.is_none() {
                                time_to_first_frame_ms =
                                    Some(started.elapsed().as_millis() as u64);
                            }
                            if frames_transferred >= 5 {
                                break;
                            }
                        }
                        Err(e) => {
                            transfer_failures += 1;
                            last_transfer_error =
                                Some(format!("{e} (0x{:08X})", e.code().0 as u32));
                        }
                    }
                }
            }
            if frames_transferred == 0 {
                let elapsed = started.elapsed();
                let playback_time = unsafe { engine.GetCurrentTime() };
                if playback_time > 0.6 && elapsed >= Duration::from_millis(800) {
                    fallback_reason = Some(format!(
                        "Video clock advancing ({playback_time:.2}s) with no decoded frame after {}ms",
                        elapsed.as_millis()
                    ));
                    break;
                }
                if transfer_failures >= 15 && elapsed >= Duration::from_millis(500) {
                    fallback_reason = Some(format!(
                        "TransferVideoFrame failed {transfer_failures} times ({})",
                        last_transfer_error.as_deref().unwrap_or("unknown error")
                    ));
                    break;
                }
            }
            thread::sleep(Duration::from_millis(16));
        }

        let error_fired = notify.error_fired.load(Ordering::SeqCst);
        let error_code = notify.error_code.load(Ordering::SeqCst);
        let final_playback_time = unsafe { engine.GetCurrentTime() };
        if has_video.is_none() {
            has_video = Some(unsafe { engine.HasVideo().as_bool() });
        }
        unsafe {
            let _ = engine.Pause();
            let _ = engine.Shutdown();
        }
        drop(engine);
        drop(tex);
        drop(d3d);

        let would_fallback = fallback_reason.is_some() || frames_transferred == 0;
        Ok(serde_json::json!({
            "path": path,
            "mf_url": file_path_to_mf_url(path),
            "has_video": has_video,
            "native_size": format!("{native_w}x{native_h}"),
            "time_to_first_frame_ms": time_to_first_frame_ms,
            "frames_transferred": frames_transferred,
            "transfer_failures": transfer_failures,
            "last_transfer_error": last_transfer_error,
            "playback_time_secs": (final_playback_time * 100.0).round() / 100.0,
            "error_fired": error_fired,
            "error_code": error_code,
            "would_fallback_to_webview": would_fallback,
            "fallback_reason": fallback_reason,
        }))
    })();

    unsafe {
        let _ = MFShutdown();
        CoUninitialize();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // Optional GPU integration test, run with two local videos on a desktop.
    #[test]
    #[ignore = "requires a Windows desktop and WALLPAPERIO_TEST_VIDEO_1 and _2"]
    fn video_handoff_releases_texture() {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WS_POPUP, WINDOW_EX_STYLE,
        };
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).unwrap();
            let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!("Video test"),
                WS_POPUP, 0, 0, 640, 360, None, None, None, None).unwrap();
            let d3d = init_d3d_context(true).unwrap();
            let mut surface = new_surface(&d3d, "probe", hwnd, 640, 360);
            for index in 1..=2 {
                let spec = NativeLoadSpec {
                    kind: WallpaperKind::Video,
                    source: std::env::var(format!("WALLPAPERIO_TEST_VIDEO_{index}")).unwrap(),
                    builtin_name: None, fit: FitMode::Cover, speed: 1.0, muted: true,
                    volume: 0, ken_burns: false, fps_cap: 60, resolution_scale: 100,
                };
                apply_load(&d3d, &mut surface, spec, &|event| panic!("{event:?}"));
                assert_eq!(surface.transition.is_some(), index == 2);
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut frames = 0;
                while Instant::now() < deadline {
                    if render_video_frame(&d3d, &mut surface) {
                        frames += 1;
                        if frames == 1 && index == 2 {
                            assert!(surface.transition.as_ref().unwrap().started.is_some());
                        }
                        if frames >= 3 && surface.transition.is_none() { break; }
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                assert!(frames >= 3);
                assert!(surface.transition.is_none());
            }
            drop(surface);
            drop(d3d);
            DestroyWindow(hwnd).unwrap();
            MFShutdown().unwrap();
            CoUninitialize();
        }
    }

    #[test]
    fn video_fade_is_monotonic_and_finishes() {
        assert_eq!(outgoing_opacity(Duration::ZERO), 1.0);
        assert_eq!(outgoing_opacity(Duration::from_millis(225)), 0.5);
        assert_eq!(outgoing_opacity(Duration::from_millis(450)), 0.0);
        assert_eq!(outgoing_opacity(Duration::from_secs(10)), 0.0);
    }

    #[test]
    fn test_file_path_to_mf_url_encoding() {
        assert_eq!(
            file_path_to_mf_url("C:\\Users\\topra\\Videos\\clip.mp4"),
            "file:///C:/Users/topra/Videos/clip.mp4"
        );
        assert_eq!(
            file_path_to_mf_url("C:\\Users\\Masaüstü\\my clip #1?v=2%ok.mp4"),
            "file:///C:/Users/Masaüstü/my%20clip%20%231%3Fv=2%25ok.mp4"
        );
        assert_eq!(
            file_path_to_mf_url("\\\\server\\share\\video 1.mp4"),
            "file://server/share/video%201.mp4"
        );
        assert_eq!(
            file_path_to_mf_url("https://example.com/a.mp4"),
            "https://example.com/a.mp4"
        );
    }

    #[test]
    fn test_hlsl_shaders_compile_cleanly() {
        compile_hlsl("vs_fullscreen", "vs_4_0").expect("vs_fullscreen");
        compile_hlsl("ps_aurora", "ps_4_0").expect("ps_aurora");
        compile_hlsl("ps_liquid_plasma", "ps_4_0").expect("ps_liquid_plasma");
        compile_hlsl("ps_cyber_grid", "ps_4_0").expect("ps_cyber_grid");
        compile_hlsl("ps_constellation", "ps_4_0").expect("ps_constellation");
        compile_hlsl("ps_image", "ps_4_0").expect("ps_image");
    }

    #[test]
    fn test_compute_fit_rects_cover_contain_fill() {
        let fill = compute_fit_rects(1920, 1080, 1000, 1000, FitMode::Fill);
        assert_eq!(fill.src_norm.left, 0.0);
        assert_eq!(fill.src_norm.right, 1.0);
        assert_eq!(fill.dst_px.right, 1000);
        assert_eq!(fill.dst_px.bottom, 1000);

        let cover = compute_fit_rects(1920, 1080, 1000, 1000, FitMode::Cover);
        assert!(cover.src_norm.left > 0.2);
        assert!(cover.src_norm.right < 0.8);
        assert_eq!(cover.src_norm.top, 0.0);
        assert_eq!(cover.src_norm.bottom, 1.0);

        let contain = compute_fit_rects(1920, 1080, 1000, 1000, FitMode::Contain);
        assert_eq!(contain.dst_px.left, 0);
        assert_eq!(contain.dst_px.right, 1000);
        assert!(contain.dst_px.top > 200);
        assert!(contain.dst_px.bottom < 800);
    }

    #[test]
    fn test_should_use_native_routing() {
        assert!(should_use_native(WallpaperKind::Builtin, false));
        assert!(should_use_native(WallpaperKind::Image, false));
        assert!(should_use_native(WallpaperKind::Video, false));
        assert!(!should_use_native(WallpaperKind::Video, true));
        assert!(!should_use_native(WallpaperKind::Html, false));
        assert!(!should_use_native(WallpaperKind::WebUrl, false));
        assert!(!should_use_native(WallpaperKind::AnimatedImage, false));
    }
}
