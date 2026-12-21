use crate::config::{app_data_dir, now_unix_secs};
use std::backtrace::Backtrace;
use std::fs;
use std::panic;
use std::path::{Path, PathBuf};
use windows::Win32::System::Diagnostics::Debug::{
    SetUnhandledExceptionFilter, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
};

const MAX_CRASH_LOGS: usize = 20;

pub fn crash_logs_dir() -> PathBuf {
    app_data_dir().join("crash_logs")
}

/// Converts Unix epoch seconds to `(human_utc, filename_stamp)` without external crates.
pub fn format_utc_timestamp(unix_secs: u64) -> (String, String) {
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };

    let human = format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}:{second:02} UTC");
    let stamp = format!("{year:04}{m:02}{d:02}-{hour:02}{minute:02}{second:02}");
    (human, stamp)
}

fn format_exception_code(code: u32) -> &'static str {
    match code {
        0xC000_0005 => "ACCESS_VIOLATION",
        0xC000_00FD => "STACK_OVERFLOW",
        0xC000_001D => "ILLEGAL_INSTRUCTION",
        0xC000_0094 => "INT_DIVIDE_BY_ZERO",
        0xC000_0095 => "INT_OVERFLOW",
        0xC000_0374 => "HEAP_CORRUPTION",
        0xC000_0409 => "STACK_BUFFER_OVERRUN",
        0xC000_008C => "ARRAY_BOUNDS_EXCEEDED",
        0xC000_008E => "FLT_DIVIDE_BY_ZERO",
        0x8000_0003 => "BREAKPOINT",
        _ => "WINDOWS_EXCEPTION",
    }
}

fn prune_old_crash_logs(dir: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut logs: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            if name.starts_with("crash-") && name.ends_with(".log") {
                Some((name, path))
            } else {
                None
            }
        })
        .collect();

    if logs.len() <= keep {
        return;
    }
    logs.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, old_path) in logs.into_iter().skip(keep) {
        let _ = fs::remove_file(old_path);
    }
}

pub fn write_crash_report_in_dir(
    dir: &Path,
    kind: &str,
    summary: &str,
    backtrace: &str,
) -> Option<PathBuf> {
    if fs::create_dir_all(dir).is_err() {
        return None;
    }
    let (human_ts, stamp) = format_utc_timestamp(now_unix_secs());
    let pid = std::process::id();
    let args: Vec<String> = std::env::args().collect();

    let report = format!(
        "=== Wallpaperio Crash Report ===\n\
         Version:   v{}\n\
         Timestamp: {human_ts}\n\
         OS / Arch: {} / {}\n\
         PID:       {pid}\n\
         Args:      {args:?}\n\
         Kind:      {kind}\n\
         Summary:   {summary}\n\
         \n\
         --- Backtrace ---\n\
         {backtrace}\n\
         \n\
         --- Sharing Tip ---\n\
         Attach this file (or paste its contents) when reporting the issue.\n\
         No personal files or wallpaper media are included.\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );

    let mut file_name = format!("crash-{stamp}-{pid}.log");
    let mut file_path = dir.join(&file_name);
    if file_path.exists() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(1);
        file_name = format!("crash-{stamp}-{pid}-{nanos}.log");
        file_path = dir.join(&file_name);
    }

    if fs::write(&file_path, &report).is_err() {
        return None;
    }
    let _ = fs::write(dir.join("latest_crash.log"), &report);
    prune_old_crash_logs(dir, MAX_CRASH_LOGS);
    Some(file_path)
}

pub fn log_fatal_error(context: &str, err: &anyhow::Error) -> Option<PathBuf> {
    let bt = Backtrace::force_capture();
    let summary = format!("{context}: {err:#}");
    write_crash_report_in_dir(&crash_logs_dir(), "FATAL ERROR", &summary, &bt.to_string())
}

unsafe extern "system" fn unhandled_exception_filter(
    exception_info: *const EXCEPTION_POINTERS,
) -> i32 {
    let (code, addr) = if !exception_info.is_null() {
        let rec = (*exception_info).ExceptionRecord;
        if !rec.is_null() {
            ((*rec).ExceptionCode.0 as u32, (*rec).ExceptionAddress as usize)
        } else {
            (0, 0)
        }
    } else {
        (0, 0)
    };
    let name = format_exception_code(code);
    let summary = format!("{name} (0x{code:08X}) at address 0x{addr:016X}");
    let bt = Backtrace::force_capture();
    let _ = write_crash_report_in_dir(
        &crash_logs_dir(),
        "UNHANDLED WINDOWS EXCEPTION",
        &summary,
        &bt.to_string(),
    );
    EXCEPTION_CONTINUE_SEARCH
}

/// Installs both a Rust panic hook and a Windows unhandled exception filter
/// so unexpected crashes write readable reports to `%LOCALAPPDATA%\Wallpaperio\crash_logs`.
pub fn install_crash_handlers() {
    panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed");
        let summary = format!("thread '{thread_name}' panicked at {location}: {payload}");
        let bt = Backtrace::force_capture();
        let _ = write_crash_report_in_dir(
            &crash_logs_dir(),
            "RUST PANIC",
            &summary,
            &bt.to_string(),
        );
    }));

    unsafe {
        let _ = SetUnhandledExceptionFilter(Some(unhandled_exception_filter));
    }
}

/// Returns `(count, latest_filename)` for `crash-*.log` files in `crash_logs_dir()`.
pub fn count_crash_logs() -> (usize, Option<String>) {
    let dir = crash_logs_dir();
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, None);
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?.to_string();
            if name.starts_with("crash-") && name.ends_with(".log") {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    names.sort_by(|a, b| b.cmp(a));
    let count = names.len();
    let latest = names.into_iter().next();
    (count, latest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_utc_timestamp_is_accurate() {
        let (human, stamp) = format_utc_timestamp(0);
        assert_eq!(human, "1970-01-01 00:00:00 UTC");
        assert_eq!(stamp, "19700101-000000");

        let (human2, stamp2) = format_utc_timestamp(1_767_225_600); // 2026-01-01 00:00:00 UTC
        assert_eq!(human2, "2026-01-01 00:00:00 UTC");
        assert_eq!(stamp2, "20260101-000000");
    }

    #[test]
    fn write_crash_report_creates_log_and_prunes_old() {
        let tmp = std::env::temp_dir().join(format!(
            "wallpaperio_crash_test_{}_{}",
            std::process::id(),
            now_unix_secs()
        ));
        let _ = fs::remove_dir_all(&tmp);

        let first = write_crash_report_in_dir(&tmp, "RUST PANIC", "boom", "trace-here")
            .expect("expected crash report to be written");
        assert!(first.is_file());
        let text = fs::read_to_string(&first).unwrap();
        assert!(text.contains("Wallpaperio Crash Report"));
        assert!(text.contains("RUST PANIC"));
        assert!(text.contains("boom"));
        assert!(text.contains("trace-here"));
        assert!(tmp.join("latest_crash.log").is_file());

        // Write 24 more logs so total created > MAX_CRASH_LOGS (20).
        for i in 0..24 {
            let fake = tmp.join(format!("crash-20260101-0000{i:02}-1.log"));
            fs::write(fake, "old").unwrap();
        }
        prune_old_crash_logs(&tmp, MAX_CRASH_LOGS);
        let remaining = fs::read_dir(&tmp)
            .unwrap()
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("crash-")
            })
            .count();
        assert_eq!(remaining, MAX_CRASH_LOGS);

        let _ = fs::remove_dir_all(&tmp);
    }
}
