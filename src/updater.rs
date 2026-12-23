use crate::ipc::UpdateCheckResult;
use anyhow::{anyhow, Result};
use serde_json::Value;
use std::fs::{self, File};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{info, warn};

pub const GITHUB_RELEASES_URL: &str = "https://github.com/ralyx/wallpaperio/releases";
pub const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/ralyx/wallpaperio/releases/latest";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MIN_EXE_BYTES: u64 = 500_000;

pub fn parse_semver(tag: &str) -> Option<(u64, u64, u64)> {
    let trimmed = tag.trim();
    let without_v = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core = without_v
        .split('+')
        .next()
        .unwrap_or(without_v)
        .split('-')
        .next()
        .unwrap_or(without_v);
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    let patch: u64 = match parts.next() {
        Some(p) => p.parse().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

pub fn parse_release_json(current_version: &str, body: &str) -> Result<UpdateCheckResult> {
    let json: Value =
        serde_json::from_str(body).map_err(|e| anyhow!("Invalid release JSON: {e}"))?;

    let tag_name = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow!("Release JSON missing tag_name"))?
        .to_string();

    let release_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(GITHUB_RELEASES_URL)
        .to_string();

    let release_notes = json
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // An installer or a different platform build must never replace the running exe.
    let expected = format!("{GITHUB_RELEASES_URL}/download/{tag_name}/wallpaperio.exe");
    let has_asset = |name: &str, url: &str| {
        json["assets"].as_array().is_some_and(|assets| {
            assets.iter().any(|asset| asset["name"] == name && asset["browser_download_url"] == url)
        })
    };
    let portable = validate_release_download_url(&expected).is_ok()
        && has_asset("wallpaperio.exe", &expected)
        && has_asset("wallpaperio.exe.sha256", &format!("{expected}.sha256"));

    let update_available = is_newer_version(current_version, &tag_name);

    Ok(UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: Some(tag_name),
        update_available,
        release_url,
        download_url: portable.then_some(expected),
        release_notes,
        error: None,
    })
}

fn error_update_result(current_version: &str, message: impl Into<String>) -> UpdateCheckResult {
    UpdateCheckResult {
        current_version: current_version.to_string(),
        latest_version: None,
        update_available: false,
        release_url: GITHUB_RELEASES_URL.to_string(),
        download_url: None,
        release_notes: String::new(),
        error: Some(message.into()),
    }
}

pub fn check_latest_release() -> UpdateCheckResult {
    let current_version = env!("CARGO_PKG_VERSION");
    let user_agent = format!("Wallpaperio/{current_version}");

    let mut cmd = Command::new("curl.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "-q",
        "-sS",
        "--max-time",
        "15",
        "-w",
        "\n%{http_code}",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        &format!("User-Agent: {user_agent}"),
        GITHUB_LATEST_RELEASE_API,
    ]);

    let output = match cmd.output() {
        Ok(o) => o,
        Err(e) => {
            warn!("Failed to spawn curl.exe for update check: {e}");
            return error_update_result(
                current_version,
                format!("Could not run curl.exe to check for updates: {e}"),
            );
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            "Network request failed while checking GitHub Releases.".to_string()
        } else {
            format!("Network error checking for updates: {stderr}")
        };
        return error_update_result(current_version, detail);
    }

    let raw = String::from_utf8_lossy(&output.stdout);
    let trimmed = raw.trim_end_matches(&['\r', '\n'][..]);
    let (body, code_str) = match trimmed.rsplit_once('\n') {
        Some((b, c)) => (b.trim(), c.trim()),
        None => ("", trimmed.trim()),
    };

    match code_str {
        "200" => match parse_release_json(current_version, body) {
            Ok(res) => res,
            Err(e) => error_update_result(current_version, e.to_string()),
        },
        "404" => error_update_result(
            current_version,
            "No published releases found yet on GitHub.",
        ),
        other => error_update_result(
            current_version,
            format!("GitHub returned HTTP {other} while checking for updates."),
        ),
    }
}

pub fn validate_release_download_url(url: &str) -> Result<()> {
    let tag = url.strip_prefix("https://github.com/ralyx/wallpaperio/releases/download/")
        .and_then(|path| path.strip_suffix("/wallpaperio.exe"))
        .ok_or_else(|| anyhow!("Expected an official portable release URL."))?;
    if !tag.starts_with('v') || parse_semver(tag).is_none()
        || !tag[1..].bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(anyhow!("Invalid release tag."));
    }
    Ok(())
}

fn parse_checksum(text: &str) -> Result<&str> {
    let mut fields = text.split_whitespace();
    let hash = fields.next().unwrap_or_default();
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit())
        || fields.next() != Some("wallpaperio.exe") || fields.next().is_some() {
        return Err(anyhow!("Invalid release checksum file."));
    }
    Ok(hash)
}

fn verify_checksum(path: &Path, url: &str) -> Result<()> {
    let result = Command::new("curl.exe").creation_flags(CREATE_NO_WINDOW)
        .args(["-q", "-fsSL", "--proto", "=https", "--max-time", "30", "--max-filesize", "1024"])
        .arg(format!("{url}.sha256")).output()?;
    if !result.status.success() { return Err(anyhow!("Could not download release checksum.")); }
    let expected = parse_checksum(std::str::from_utf8(&result.stdout)?)?;
    let actual = Command::new("powershell.exe").creation_flags(CREATE_NO_WINDOW)
        .env("WALLPAPERIO_STAGED", path)
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "(Get-FileHash -LiteralPath $env:WALLPAPERIO_STAGED -Algorithm SHA256).Hash"])
        .output()?;
    if !actual.status.success() || !String::from_utf8_lossy(&actual.stdout).trim().eq_ignore_ascii_case(expected) {
        return Err(anyhow!("Release SHA256 verification failed."));
    }
    Ok(())
}

pub fn download_and_stage_update(download_url: &str) -> Result<PathBuf> {
    validate_release_download_url(download_url)?;

    let current_exe = std::env::current_exe()?;
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| anyhow!("Unable to determine executable directory."))?;
    let staged_path = exe_dir.join("wallpaperio.exe.new");

    if staged_path.exists() {
        let _ = fs::remove_file(&staged_path);
    }

    let mut cmd = Command::new("curl.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "-q", "--proto", "=https",
        "-sSL",
        "-f",
        "--max-time",
        "120",
        "-o",
    ]);
    cmd.arg(&staged_path);
    cmd.arg(download_url.trim());

    let output = cmd.output().map_err(|e| {
        anyhow!("Could not launch curl.exe to download update: {e}")
    })?;

    if !output.status.success() {
        let _ = fs::remove_file(&staged_path);
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            format!("curl exited with status {:?}", output.status.code())
        } else {
            stderr
        };
        return Err(anyhow!("Update download failed: {detail}"));
    }

    let meta = match fs::metadata(&staged_path) {
        Ok(m) => m,
        Err(e) => {
            let _ = fs::remove_file(&staged_path);
            return Err(anyhow!("Downloaded update file is unreadable: {e}"));
        }
    };
    if meta.len() < MIN_EXE_BYTES {
        let _ = fs::remove_file(&staged_path);
        return Err(anyhow!(
            "Downloaded update is unexpectedly small ({} bytes); aborting update.",
            meta.len()
        ));
    }

    let mut header = [0u8; 2];
    let read_ok = File::open(&staged_path)
        .and_then(|mut f| f.read_exact(&mut header))
        .is_ok();
    if !read_ok || header != [0x4D, 0x5A] {
        let _ = fs::remove_file(&staged_path);
        return Err(anyhow!(
            "Downloaded file is not a valid Windows executable (missing MZ header)."
        ));
    }

    if let Err(error) = verify_checksum(&staged_path, download_url) {
        let _ = fs::remove_file(&staged_path);
        return Err(error);
    }

    info!(
        "Downloaded and verified update ({} bytes) at {}",
        meta.len(),
        staged_path.display()
    );
    Ok(staged_path)
}

fn escape_ps_single_quoted(value: &str) -> String {
    value.replace('\'', "''")
}

pub fn spawn_self_replace_and_relaunch(staged_path: &Path) -> Result<()> {
    if !staged_path.is_file() {
        return Err(anyhow!(
            "Staged update file does not exist: {}",
            staged_path.display()
        ));
    }

    let current_exe = std::env::current_exe()?;
    let pid = std::process::id();
    let script_path = std::env::temp_dir().join(format!("wallpaperio_apply_{pid}.ps1"));

    let staged_ps = escape_ps_single_quoted(&staged_path.to_string_lossy());
    let target_ps = escape_ps_single_quoted(&current_exe.to_string_lossy());

    let script = format!(
        r#"$ErrorActionPreference = 'Stop'
$targetPid = {pid}
$staged = '{staged_ps}'
$target = '{target_ps}'

# Wait up to 30 seconds for the running Wallpaperio process to exit.
for ($i = 0; $i -lt 60; $i++) {{
    $proc = Get-Process -Id $targetPid -ErrorAction SilentlyContinue
    if (-not $proc) {{ break }}
    Start-Sleep -Milliseconds 500
}}

# Move the staged executable over the current binary, retrying while locks clear.
$moved = $false
for ($j = 0; $j -lt 20; $j++) {{
    try {{
        Move-Item -LiteralPath $staged -Destination $target -Force
        $moved = $true
        break
    }} catch {{
        Start-Sleep -Milliseconds 300
    }}
}}

if ($moved) {{
    Start-Process -FilePath $target
}}

Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
"#
    );

    // Windows PowerShell needs the BOM for non-ASCII installation paths.
    fs::write(&script_path, format!("\u{feff}{script}"))
        .map_err(|e| anyhow!("Failed to write update helper script: {e}"))?;

    let mut cmd = Command::new("powershell.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-File",
    ]);
    cmd.arg(&script_path);

    cmd.spawn()
        .map_err(|e| anyhow!("Failed to spawn update helper PowerShell process: {e}"))?;

    info!("Spawned self-replace updater script at {}", script_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert_eq!(parse_semver("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_semver("V2.4.10-beta.1"), Some((2, 4, 10)));
        assert_eq!(parse_semver("1.5"), Some((1, 5, 0)));
        assert_eq!(parse_semver("1.2.3+build.42"), Some((1, 2, 3)));
        assert_eq!(parse_semver("invalid"), None);
        assert_eq!(parse_semver("1.2.3.4"), None);

        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.0", "1.0.0-rc.1"));
        assert!(!is_newer_version("0.2.0", "v0.2.0"));
        assert!(!is_newer_version("0.2.1", "v0.2.0"));
        assert!(!is_newer_version("0.1.0", "nightly"));
    }

    #[test]
    fn test_parse_release_json() {
        let sample = serde_json::json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/ralyx/wallpaperio/releases/tag/v0.2.0",
            "body": "### Highlights\n- Faster playback",
            "assets": [
                {
                    "name": "wallpaperio.exe.sha256",
                    "browser_download_url": "https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/wallpaperio.exe.sha256"
                },
                {
                    "name": "checksums.txt",
                    "browser_download_url": "https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/checksums.txt"
                },
                {
                    "name": "other-tool.exe",
                    "browser_download_url": "https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/other-tool.exe"
                },
                {
                    "name": "wallpaperio.exe",
                    "browser_download_url": "https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/wallpaperio.exe"
                }
            ]
        })
        .to_string();

        let res = parse_release_json("0.1.0", &sample).expect("parse ok");
        assert_eq!(res.current_version, "0.1.0");
        assert_eq!(res.latest_version.as_deref(), Some("v0.2.0"));
        assert!(res.update_available);
        assert_eq!(
            res.release_url,
            "https://github.com/ralyx/wallpaperio/releases/tag/v0.2.0"
        );
        assert_eq!(
            res.download_url.as_deref(),
            Some("https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/wallpaperio.exe")
        );
        assert_eq!(res.release_notes, "### Highlights\n- Faster playback");
        assert!(res.error.is_none());

        let up_to_date = parse_release_json("0.2.0", &sample).expect("parse ok");
        assert!(!up_to_date.update_available);
    }

    #[test]
    fn ignores_installers_and_requires_portable_checksum() {
        for name in ["setup.exe", "wallpaperio.exe", "fake-wallpaperio.exe"] {
            let release = serde_json::json!({
                "tag_name":"v1.2.0", "assets":[{
                    "name":name, "browser_download_url":format!("{GITHUB_RELEASES_URL}/download/v1.2.0/{name}")
                }]
            });
            let result = parse_release_json("0.1.0", &release.to_string()).unwrap();
            assert!(result.update_available && result.download_url.is_none());
        }
        let hash = "ab".repeat(32);
        assert_eq!(parse_checksum(&format!("{hash}  wallpaperio.exe")).unwrap(), hash);
        assert!(parse_checksum(&format!("{hash}  setup.exe")).is_err());
        assert!(parse_checksum("bad  wallpaperio.exe").is_err());
    }

    #[test]
    fn test_validate_release_download_url() {
        assert!(validate_release_download_url(
            "https://github.com/ralyx/wallpaperio/releases/download/v0.2.0/wallpaperio.exe"
        )
        .is_ok());
        assert!(validate_release_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset-2e65be/12345"
        )
        .is_err());
        assert!(validate_release_download_url(
            "http://github.com/ralyx/wallpaperio/releases/download/v0.2.0/wallpaperio.exe"
        )
        .is_err());
        assert!(validate_release_download_url(
            "https://evil.example.com/ralyx/wallpaperio/wallpaperio.exe"
        )
        .is_err());
        assert!(validate_release_download_url(
            "https://github.com/ralyx/wallpaperio/file.exe\r\ninjected"
        )
        .is_err());
        assert!(validate_release_download_url("").is_err());
    }
}
