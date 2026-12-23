use crate::crash_log::crash_logs_dir;
use crate::media_server::percent_encode;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{info, warn};

#[allow(dead_code)]
pub const GITHUB_OWNER: &str = "ralyx";
#[allow(dead_code)]
pub const GITHUB_REPO: &str = "wallpaperio";
pub const GITHUB_REPO_URL: &str = "https://github.com/ralyx/wallpaperio";
pub const GITHUB_NEW_ISSUE_URL: &str = "https://github.com/ralyx/wallpaperio/issues/new";

// Public submission URL, never an account credential. Set an empty override
// for GitHub-only builds. File uploads require a compatible provider plan.
pub const FEEDBACK_FORM_ENDPOINT: &str = match option_env!("FEEDBACK_FORM_ENDPOINT") {
    Some(endpoint) => endpoint,
    None => "https://formspree.io/f/xyejbpjy",
};

pub fn uploads_enabled() -> bool {
    matches!(option_env!("FEEDBACK_UPLOADS"), Some("1"))
}

fn submission_accepted(response: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(response) else { return false };
    let Some((body, code)) = text.rsplit_once('\n') else { return false };
    if !matches!(code.parse::<u16>(), Ok(200..=299)) { return false; }
    let Ok(json) = serde_json::from_str::<serde_json::Value>(body) else { return false };
    json["ok"] == true || json["success"] == true || json["success"] == "true"
}

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_ATTACHMENT_BYTES: u64 = 10 * 1024 * 1024;
const MAX_ISSUE_URL_LEN: usize = 5500;
const MAX_TITLE_CHARS: usize = 160;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectFeedbackOutcome {
    pub ok: bool,
    pub message: String,
    pub needs_setup: bool,
}

pub fn is_direct_feedback_configured() -> bool {
    !FEEDBACK_FORM_ENDPOINT.trim().is_empty()
}

pub fn validate_email_address(email: &str) -> Result<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("Please enter an email address."));
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(anyhow!(
            "Email address cannot contain spaces or control characters."
        ));
    }
    let mut parts = trimmed.split('@');
    let local = parts.next().unwrap_or("");
    let domain = parts.next().unwrap_or("");
    if parts.next().is_some() || local.is_empty() || domain.is_empty() {
        return Err(anyhow!("Please enter a valid email address."));
    }
    if !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return Err(anyhow!("Please enter a valid email domain."));
    }
    Ok(trimmed.to_string())
}

pub fn category_to_github_label(category: &str) -> &'static str {
    match category.trim().to_ascii_lowercase().as_str() {
        "bug" => "bug",
        "feature" => "enhancement",
        "performance" => "performance",
        _ => "feedback",
    }
}

pub fn latest_crash_file_path() -> Option<PathBuf> {
    let path = crash_logs_dir().join("latest_crash.log");
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub fn read_latest_crash_snippet(max_chars: usize) -> Option<(String, String)> {
    let path = latest_crash_file_path()?;
    let contents = fs::read_to_string(&path).ok()?;
    let truncated = truncate_chars(&contents, max_chars);
    Some(("latest_crash.log".to_string(), truncated))
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let mut chars = text.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        const SUFFIX: &str = "\n...(truncated)";
        let keep = max_chars.saturating_sub(SUFFIX.chars().count());
        let mut out: String = text.chars().take(keep).collect();
        out.push_str(SUFFIX);
        out
    } else {
        collected
    }
}

fn format_issue_body(
    message: &str,
    diagnostics: Option<&str>,
    crash_log_snippet: Option<&str>,
) -> String {
    let mut sections = Vec::new();
    let msg = message.trim();
    if !msg.is_empty() {
        sections.push(format!("### Description\n\n{msg}"));
    }

    if let Some(diag) = diagnostics.map(str::trim).filter(|s| !s.is_empty()) {
        sections.push(format!(
            "### Diagnostics\n\n<details>\n<summary>System & Wallpaperio diagnostics</summary>\n\n```\n{diag}\n```\n\n</details>"
        ));
    }

    if let Some(crash) = crash_log_snippet.map(str::trim).filter(|s| !s.is_empty()) {
        sections.push(format!("### Latest Crash Log\n\n```\n{crash}\n```"));
    }

    sections.push(format!(
        "---\n*Submitted from Wallpaperio v{} ({} / {})*",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    ));

    sections.join("\n\n")
}

fn assemble_issue_url(title: &str, label: &str, body: &str) -> String {
    format!(
        "{GITHUB_NEW_ISSUE_URL}?title={}&labels={}&body={}",
        percent_encode(title),
        percent_encode(label),
        percent_encode(body),
    )
}

pub fn build_github_issue_url(
    category: &str,
    title: &str,
    message: &str,
    diagnostics: Option<&str>,
    crash_log_snippet: Option<&str>,
) -> String {
    let label = category_to_github_label(category);
    let clean_title = truncate_chars(title.trim(), MAX_TITLE_CHARS);
    let title_final = if clean_title.is_empty() {
        format!("[{}] Feedback", label)
    } else {
        clean_title
    };

    let mut msg = message.trim().to_string();
    let mut diag = diagnostics.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let mut crash = crash_log_snippet
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut url = assemble_issue_url(
        &title_final,
        label,
        &format_issue_body(&msg, diag.as_deref(), crash.as_deref()),
    );
    if url.len() < MAX_ISSUE_URL_LEN {
        return url;
    }

    // 1. Truncate crash log snippet first.
    if let Some(ref current_crash) = crash {
        let mut limit = current_crash.chars().count().min(1200);
        while limit > 0 {
            let next = truncate_chars(current_crash, limit);
            url = assemble_issue_url(
                &title_final,
                label,
                &format_issue_body(&msg, diag.as_deref(), Some(&next)),
            );
            if url.len() < MAX_ISSUE_URL_LEN {
                return url;
            }
            if limit <= 120 {
                break;
            }
            limit = limit * 2 / 3;
        }
        crash = None;
        url = assemble_issue_url(
            &title_final,
            label,
            &format_issue_body(&msg, diag.as_deref(), None),
        );
        if url.len() < MAX_ISSUE_URL_LEN {
            return url;
        }
    }

    // 2. Truncate diagnostics next if still over limit.
    if let Some(ref current_diag) = diag {
        let mut limit = current_diag.chars().count().min(1500);
        while limit > 0 {
            let next = truncate_chars(current_diag, limit);
            url = assemble_issue_url(
                &title_final,
                label,
                &format_issue_body(&msg, Some(&next), crash.as_deref()),
            );
            if url.len() < MAX_ISSUE_URL_LEN {
                return url;
            }
            if limit <= 150 {
                break;
            }
            limit = limit * 2 / 3;
        }
        diag = None;
        url = assemble_issue_url(
            &title_final,
            label,
            &format_issue_body(&msg, None, None),
        );
        if url.len() < MAX_ISSUE_URL_LEN {
            return url;
        }
    }

    // 3. Finally truncate the message body.
    let mut limit = msg.chars().count().min(1500);
    while limit > 0 {
        let next = truncate_chars(&msg, limit);
        url = assemble_issue_url(&title_final, label, &format_issue_body(&next, None, None));
        if url.len() < MAX_ISSUE_URL_LEN {
            return url;
        }
        if limit <= 80 {
            break;
        }
        limit = limit * 2 / 3;
    }

    msg.clear();
    assemble_issue_url(&title_final, label, &format_issue_body(&msg, diag.as_deref(), None))
}

fn validate_attachment_file(path: &Path, label: &str) -> Result<PathBuf> {
    if !path.is_file() {
        return Err(anyhow!("{label} file does not exist: {}", path.display()));
    }
    let meta = fs::metadata(path)
        .map_err(|e| anyhow!("Unable to read {label} metadata: {e}"))?;
    if meta.len() > MAX_ATTACHMENT_BYTES {
        let mb = meta.len() as f64 / (1024.0 * 1024.0);
        return Err(anyhow!(
            "{label} exceeds the 10 MB limit ({mb:.1} MB): {}",
            path.display()
        ));
    }
    Ok(path.to_path_buf())
}

pub fn send_direct_feedback(
    email: &str,
    category: &str,
    message: &str,
    diagnostics: Option<&str>,
    attachment_path: Option<&str>,
    attach_latest_crash: bool,
) -> DirectFeedbackOutcome {
    let valid_email = match (!email.trim().is_empty()).then(|| validate_email_address(email)).transpose() {
        Ok(e) => e,
        Err(e) => {
            return DirectFeedbackOutcome {
                ok: false,
                message: e.to_string(),
                needs_setup: false,
            };
        }
    };

    let msg_trimmed = message.trim();
    if msg_trimmed.is_empty() {
        return DirectFeedbackOutcome {
            ok: false,
            message: "Please enter a feedback message before sending.".to_string(),
            needs_setup: false,
        };
    }

    if !is_direct_feedback_configured() {
        return DirectFeedbackOutcome {
            ok: false,
            message: "Direct email feedback endpoint is not configured yet in this build. Use GitHub Issue or Copy Report instead.".to_string(),
            needs_setup: true,
        };
    }

    let endpoint = FEEDBACK_FORM_ENDPOINT.trim();
    if !endpoint.starts_with("https://")
        || endpoint.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        warn!("Invalid FEEDBACK_FORM_ENDPOINT configured");
        return DirectFeedbackOutcome {
            ok: false,
            message: "Direct feedback endpoint is misconfigured (must be an https:// URL)."
                .to_string(),
            needs_setup: true,
        };
    }

    if (attachment_path.is_some() || attach_latest_crash) && !uploads_enabled() {
        return DirectFeedbackOutcome {
            ok: false, needs_setup: false,
            message: "File uploads are disabled in this build.".to_owned(),
        };
    }

    let mut user_attachment: Option<PathBuf> = None;
    if let Some(raw_path) = attachment_path.map(str::trim).filter(|s| !s.is_empty()) {
        match validate_attachment_file(Path::new(raw_path), "Attachment") {
            Ok(p) => user_attachment = Some(p),
            Err(e) => {
                return DirectFeedbackOutcome {
                    ok: false,
                    message: e.to_string(),
                    needs_setup: false,
                };
            }
        }
    }

    let mut crash_attachment: Option<PathBuf> = None;
    if attach_latest_crash {
        if let Some(crash_path) = latest_crash_file_path() {
            match validate_attachment_file(&crash_path, "Crash log") {
                Ok(p) => crash_attachment = Some(p),
                Err(e) => {
                    return DirectFeedbackOutcome {
                        ok: false,
                        message: e.to_string(),
                        needs_setup: false,
                    };
                }
            }
        }
    }

    let version = format!("v{}", env!("CARGO_PKG_VERSION"));
    let clean_category = category.trim();
    let label = category_to_github_label(clean_category);

    let mut cmd = Command::new("curl.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args([
        "-q",
        "-sS",
        "-w",
        "\n%{http_code}",
        "--max-time",
        "30",
        "-X",
        "POST",
        "-H",
        "Accept: application/json",
    ]);

    // Use --form-string for all text fields so leading '@' or '<' never trigger curl file reads.
    if let Some(email) = valid_email {
        cmd.arg("--form-string").arg(format!("email={email}"));
    }
    cmd.arg("--form-string").arg(format!("category={label}"));
    cmd.arg("--form-string").arg(format!("message={msg_trimmed}"));
    cmd.arg("--form-string").arg(format!("version={version}"));

    if let Some(diag) = diagnostics.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.arg("--form-string").arg(format!("diagnostics={diag}"));
    }

    if let Some(ref p) = user_attachment {
        // Double-quote the path so spaces, commas, or semicolons aren't parsed as curl separators.
        cmd.arg("-F").arg(format!("attachment=@\"{}\"", p.display()));
    }
    if let Some(ref p) = crash_attachment {
        cmd.arg("-F").arg(format!("crash_log=@\"{}\"", p.display()));
    }

    cmd.arg(endpoint);

    match cmd.output() {
        Ok(output) if output.status.success() && submission_accepted(&output.stdout) => {
            info!("Direct feedback sent successfully");
            DirectFeedbackOutcome {
                ok: true,
                message: "Feedback sent! Thank you for helping improve Wallpaperio.".to_string(),
                needs_setup: false,
            }
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail = if stderr.is_empty() {
                let response = String::from_utf8_lossy(&output.stdout);
                let code = response.rsplit_once('\n').map_or("unknown", |(_, c)| c);
                format!("Form did not confirm submission (HTTP {code}).")
            } else {
                stderr
            };
            warn!("Direct feedback submission failed: {detail}");
            DirectFeedbackOutcome {
                ok: false,
                message: format!("Failed to send feedback: {detail}"),
                needs_setup: false,
            }
        }
        Err(e) => {
            warn!("Failed to spawn curl.exe for feedback: {e}");
            DirectFeedbackOutcome {
                ok: false,
                message: format!("Could not launch curl.exe to send feedback: {e}"),
                needs_setup: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_github_issue_url_encodes_and_caps_length() {
        let huge_crash = "stack frame error line\n".repeat(1000);
        let url = build_github_issue_url(
            "bug",
            "Crash on dual monitor & HDR",
            "Steps: click apply -> freeze & crash\n100% reproducible!",
            Some("OS: Windows 11\nMonitors: 2"),
            Some(&huge_crash),
        );

        assert!(url.starts_with(GITHUB_NEW_ISSUE_URL));
        assert!(url.contains("labels=bug"));
        assert!(url.contains("Crash%20on%20dual%20monitor%20%26%20HDR"));
        assert!(url.contains("Steps%3A%20click%20apply"));
        assert!(
            url.len() < MAX_ISSUE_URL_LEN,
            "URL length {} exceeded cap {}",
            url.len(),
            MAX_ISSUE_URL_LEN
        );
    }

    #[test]
    fn test_validate_email_address() {
        assert_eq!(
            validate_email_address("  user@example.com  ").unwrap(),
            "user@example.com"
        );
        assert!(validate_email_address("").is_err());
        assert!(validate_email_address("userexample.com").is_err());
        assert!(validate_email_address("user@localhost").is_err());
        assert!(validate_email_address("user@@example.com").is_err());
        assert!(validate_email_address("user name@example.com").is_err());
        assert!(validate_email_address("user@.example.com").is_err());
        assert!(validate_email_address("user@example.com.").is_err());
        assert!(validate_email_address("user@ex..ample.com").is_err());
    }

    #[test]
    fn requires_provider_confirmation_and_http_success() {
        assert!(submission_accepted(b"{\"ok\":true}\n200"));
        assert!(submission_accepted(b"{\"success\":\"true\"}\n201"));
        assert!(!submission_accepted(b"{\"ok\":false}\n200"));
        assert!(!submission_accepted(b"{\"ok\":true}\n429"));
        assert!(!submission_accepted(b"<html>captcha</html>\n200"));
    }

    #[test]
    fn feedback_validation_stops_before_network_io() {
        let result = send_direct_feedback("", "bug", "  ", None, None, false);
        assert!(!result.ok && result.message.contains("message"));
        let result = send_direct_feedback("invalid", "bug", "Valid", None, None, false);
        assert!(!result.ok && result.message.contains("email"));
    }
}
