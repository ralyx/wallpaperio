use crate::config::VideoPowerMode;
use crate::ipc::PlaybackState;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    EmptyWorkingSet, GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    PROCESS_MEMORY_COUNTERS_EX2,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_VM_READ,
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryStats {
    pub core_ram_mb: f32,
    pub webview_ram_mb: f32,
    pub total_ram_mb: f32,
    pub process_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorTelemetry {
    pub monitor_id: String,
    pub fps: f32,
    #[serde(default)]
    pub fps_cap: u32,
    pub resolution: String,
    pub kind: String,
    pub state: PlaybackState,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub memory: MemoryStats,
    pub gpu_decode_mode: String,
    pub hardware_acceleration: bool,
    pub monitors: Vec<MonitorTelemetry>,
}

fn round_1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

fn query_private_memory_bytes(pid: u32) -> Option<u64> {
    unsafe {
        let handle = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
            false,
            pid,
        )
        .or_else(|_| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid))
        .ok()?;

        // Prefer PrivateWorkingSetSize (matches Task Manager "Memory" column, avoiding shared DLL double-counting).
        let mut pmc2 = PROCESS_MEMORY_COUNTERS_EX2 {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        let bytes = if GetProcessMemoryInfo(
            handle,
            &mut pmc2 as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
            pmc2.cb,
        )
        .is_ok()
            && pmc2.PrivateWorkingSetSize > 0
        {
            Some(pmc2.PrivateWorkingSetSize as u64)
        } else {
            let mut pmc_ex = PROCESS_MEMORY_COUNTERS_EX {
                cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                ..Default::default()
            };
            if GetProcessMemoryInfo(
                handle,
                &mut pmc_ex as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
                pmc_ex.cb,
            )
            .is_ok()
            {
                if pmc_ex.PrivateUsage > 0 {
                    Some(pmc_ex.PrivateUsage as u64)
                } else {
                    Some(pmc_ex.WorkingSetSize as u64)
                }
            } else {
                None
            }
        };

        let _ = CloseHandle(handle);
        bytes
    }
}

fn collect_process_tree_pids() -> (u32, Vec<u32>) {
    let own_pid = std::process::id();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();

    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    children
                        .entry(entry.th32ParentProcessID)
                        .or_default()
                        .push(entry.th32ProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    // BFS from own PID to capture all msedgewebview2.exe child/grandchild processes.
    let mut queue = VecDeque::new();
    let mut tree_pids = Vec::new();
    queue.push_back(own_pid);
    tree_pids.push(own_pid);

    while let Some(pid) = queue.pop_front() {
        if let Some(kids) = children.get(&pid) {
            for &kid in kids {
                if !tree_pids.contains(&kid) {
                    tree_pids.push(kid);
                    queue.push_back(kid);
                }
            }
        }
    }

    (own_pid, tree_pids)
}

/// Samples Private Working Set RAM across `wallpaperio.exe` and all descendant WebView2 processes.
pub fn sample_process_tree_memory() -> MemoryStats {
    let (own_pid, tree_pids) = collect_process_tree_pids();

    let mut core_bytes: u64 = 0;
    let mut webview_bytes: u64 = 0;
    let mut process_count: usize = 0;

    for pid in tree_pids {
        if let Some(bytes) = query_private_memory_bytes(pid) {
            process_count += 1;
            if pid == own_pid {
                core_bytes = bytes;
            } else {
                webview_bytes = webview_bytes.saturating_add(bytes);
            }
        }
    }

    let mb = 1024.0 * 1024.0;
    let core_ram_mb = round_1(core_bytes as f32 / mb);
    let webview_ram_mb = round_1(webview_bytes as f32 / mb);
    let total_ram_mb = round_1((core_bytes + webview_bytes) as f32 / mb);

    MemoryStats {
        core_ram_mb,
        webview_ram_mb,
        total_ram_mb,
        process_count: process_count.max(1),
    }
}

/// Hints Windows to trim idle working-set pages across `wallpaperio.exe` and WebView2 descendants.
pub fn trim_process_tree_working_sets() -> usize {
    let (_, tree_pids) = collect_process_tree_pids();
    let mut trimmed = 0usize;
    for pid in tree_pids {
        unsafe {
            if let Ok(handle) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA,
                false,
                pid,
            ) {
                if EmptyWorkingSet(handle).is_ok() {
                    trimmed += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }
    trimmed
}

pub fn describe_gpu_decode_mode(
    hw_accel: bool,
    video_power_mode: VideoPowerMode,
    fps_cap: u32,
    color_sampling_active: bool,
) -> String {
    if !hw_accel {
        return "Software CPU Decode (0% GPU)".to_string();
    }
    match video_power_mode {
        VideoPowerMode::ThrottledCanvas => {
            if fps_cap > 0 {
                format!("D3D11 HW Decode → Canvas ({fps_cap} FPS)")
            } else {
                "D3D11 HW Decode → Throttled Canvas".to_string()
            }
        }
        VideoPowerMode::DirectOverlay => {
            if fps_cap > 0 {
                format!("D3D11 HW Decode → FPS Cap ({fps_cap} FPS)")
            } else if color_sampling_active {
                "D3D11 HW Decode (Color Sync Active)".to_string()
            } else {
                "D3D11 DirectComposition HW Overlay".to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_process_tree_reports_own_memory() {
        let stats = sample_process_tree_memory();
        assert!(stats.core_ram_mb > 0.0, "expected core RAM > 0");
        assert!(stats.total_ram_mb >= stats.core_ram_mb);
        assert!(stats.process_count >= 1);
    }

    #[test]
    fn trim_process_tree_succeeds_on_self() {
        let trimmed = trim_process_tree_working_sets();
        assert!(trimmed >= 1, "expected at least own process to be trimmed");
    }

    #[test]
    fn gpu_decode_mode_descriptions() {
        assert_eq!(
            describe_gpu_decode_mode(false, VideoPowerMode::DirectOverlay, 0, false),
            "Software CPU Decode (0% GPU)"
        );
        assert_eq!(
            describe_gpu_decode_mode(true, VideoPowerMode::ThrottledCanvas, 0, false),
            "D3D11 HW Decode → Throttled Canvas"
        );
        assert_eq!(
            describe_gpu_decode_mode(true, VideoPowerMode::DirectOverlay, 30, false),
            "D3D11 HW Decode → FPS Cap (30 FPS)"
        );
        assert_eq!(
            describe_gpu_decode_mode(true, VideoPowerMode::DirectOverlay, 0, true),
            "D3D11 HW Decode (Color Sync Active)"
        );
        assert_eq!(
            describe_gpu_decode_mode(true, VideoPowerMode::DirectOverlay, 0, false),
            "D3D11 DirectComposition HW Overlay"
        );
    }
}
