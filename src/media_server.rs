use anyhow::Result;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{debug, warn};
use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};

const UI_INDEX_HTML: &str = include_str!("../assets/ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../assets/ui/styles.css");
const UI_APP_JS: &str = include_str!("../assets/ui/app.js");
const RENDERER_HTML: &str = include_str!("../assets/renderer/wallpaper.html");

const STREAM_CHUNK_SIZE: usize = 64 * 1024;

#[derive(Clone)]
pub struct MediaServer {
    pub port: u16,
    pub token: String,
    mounts: Arc<Mutex<HashMap<String, PathBuf>>>,
}

impl MediaServer {
    pub fn start() -> Result<Self> {
        Self::start_with_thumbs_dir(crate::config::thumbnails_dir())
    }

    pub fn start_with_thumbs_dir(thumbs_dir: PathBuf) -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let token = generate_token();
        let mounts: Arc<Mutex<HashMap<String, PathBuf>>> = Arc::new(Mutex::new(HashMap::new()));

        let token_clone = token.clone();
        let mounts_clone = mounts.clone();
        let thumbs_clone = thumbs_dir.clone();
        thread::Builder::new()
            .name("wallpaperio-http".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    match stream {
                        Ok(stream) => {
                            let tok = token_clone.clone();
                            let mnt = mounts_clone.clone();
                            let td = thumbs_clone.clone();
                            thread::spawn(move || {
                                if let Err(e) = handle_connection(stream, &tok, &mnt, &td) {
                                    debug!("HTTP connection ended: {}", e);
                                }
                            });
                        }
                        Err(e) => warn!("HTTP accept error: {}", e),
                    }
                }
            })?;

        Ok(Self {
            port,
            token,
            mounts,
        })
    }

    pub fn ui_url(&self) -> String {
        format!(
            "http://127.0.0.1:{}/ui/index.html?token={}",
            self.port, self.token
        )
    }

    pub fn renderer_url(&self, monitor_id: &str) -> String {
        format!(
            "http://127.0.0.1:{}/renderer/wallpaper.html?token={}&monitor={}",
            self.port,
            self.token,
            percent_encode(monitor_id)
        )
    }

    pub fn media_url(&self, path: &str) -> String {
        format!(
            "http://127.0.0.1:{}/media?token={}&path={}",
            self.port,
            self.token,
            percent_encode(path)
        )
    }

    pub fn mount_html_file(&self, html_path: &Path) -> Result<String> {
        let canonical = std::fs::canonicalize(html_path)?;
        let parent = canonical
            .parent()
            .ok_or_else(|| anyhow::anyhow!("HTML wallpaper has no parent directory"))?
            .to_path_buf();
        let file_name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| anyhow::anyhow!("Invalid HTML filename"))?
            .to_string();

        let mount_id = hash_path(&parent);
        {
            let mut map = self.mounts.lock().unwrap();
            map.insert(mount_id.clone(), parent);
        }

        Ok(format!(
            "http://127.0.0.1:{}/web/{}/{}?token={}",
            self.port,
            mount_id,
            percent_encode(&file_name),
            self.token
        ))
    }

    pub fn health_check(&self) -> bool {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", self.port)) {
            let req = format!(
                "GET /health?token={} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
                self.token
            );
            if stream.write_all(req.as_bytes()).is_ok() {
                let mut resp = String::new();
                let _ = stream.read_to_string(&mut resp);
                return resp.starts_with("HTTP/1.1 200");
            }
        }
        false
    }
}

fn generate_token() -> String {
    let mut bytes = [0u8; 16];
    let ok = unsafe {
        BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG).is_ok()
    };
    if !ok {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id() as u128;
        let combined = nanos ^ (pid.wrapping_shl(32));
        bytes.copy_from_slice(&combined.to_le_bytes());
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hash_path(path: &Path) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in path.to_string_lossy().as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{:02X}", b));
            }
        }
    }
    out
}

pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn parse_query(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        } else {
            map.insert(percent_decode(pair), String::new());
        }
    }
    map
}

pub fn mime_type_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" | "apng" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "ogv" | "ogg" => "video/ogg",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "wmv" => "video/x-ms-wmv",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "wasm" => "application/wasm",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}

fn parse_range_header(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = header_val.trim().strip_prefix("bytes=")?;
    let first = spec.split(',').next()?.trim();
    let (start_s, end_s) = first.split_once('-')?;
    if total_len == 0 {
        return None;
    }
    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }
    let start: u64 = start_s.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let end = if end_s.is_empty() {
        total_len - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_len - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

fn write_simple_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    is_head: bool,
) -> Result<()> {
    let headers = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(headers.as_bytes())?;
    if !is_head {
        stream.write_all(body)?;
    }
    stream.flush()?;
    Ok(())
}

fn serve_file(
    stream: &mut TcpStream,
    file_path: &Path,
    range_header: Option<&str>,
    is_head: bool,
) -> Result<()> {
    let mut file = match File::open(file_path) {
        Ok(f) => f,
        Err(_) => return write_simple_response(stream, "404 Not Found", "text/plain", b"File not found", is_head),
    };
    let total_len = file.metadata()?.len();
    let mime = mime_type_for_path(file_path);

    if let Some(rh) = range_header {
        if let Some((start, end)) = parse_range_header(rh, total_len) {
            let chunk_len = (end - start) + 1;
            let headers = format!(
                "HTTP/1.1 206 Partial Content\r\n\
                 Content-Type: {mime}\r\n\
                 Accept-Ranges: bytes\r\n\
                 Content-Range: bytes {start}-{end}/{total_len}\r\n\
                 Content-Length: {chunk_len}\r\n\
                 Access-Control-Allow-Origin: *\r\n\
                 Cache-Control: no-store\r\n\
                 Connection: close\r\n\r\n"
            );
            stream.write_all(headers.as_bytes())?;
            if !is_head {
                file.seek(SeekFrom::Start(start))?;
                stream_file_range(stream, &mut file, chunk_len)?;
            }
            stream.flush()?;
            return Ok(());
        } else {
            let headers = format!(
                "HTTP/1.1 416 Range Not Satisfiable\r\n\
                 Content-Range: bytes */{total_len}\r\n\
                 Content-Length: 0\r\n\
                 Connection: close\r\n\r\n"
            );
            stream.write_all(headers.as_bytes())?;
            stream.flush()?;
            return Ok(());
        }
    }

    let headers = format!(
        "HTTP/1.1 200 OK\r\n\
         Content-Type: {mime}\r\n\
         Accept-Ranges: bytes\r\n\
         Content-Length: {total_len}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n"
    );
    stream.write_all(headers.as_bytes())?;
    if !is_head {
        stream_file_range(stream, &mut file, total_len)?;
    }
    stream.flush()?;
    Ok(())
}

fn stream_file_range(stream: &mut TcpStream, file: &mut File, mut remaining: u64) -> Result<()> {
    let mut buf = vec![0u8; STREAM_CHUNK_SIZE];
    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let n = file.read(&mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        stream.write_all(&buf[..n])?;
        remaining -= n as u64;
    }
    Ok(())
}

fn handle_connection(
    mut stream: TcpStream,
    expected_token: &str,
    mounts: &Arc<Mutex<HashMap<String, PathBuf>>>,
    thumbs_dir: &Path,
) -> Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim().split_whitespace().collect();
    if parts.len() < 2 {
        return write_simple_response(&mut stream, "400 Bad Request", "text/plain", b"Bad Request", false);
    }
    let method = parts[0];
    let is_head = method.eq_ignore_ascii_case("HEAD");
    let target = parts[1];

    let mut range_header: Option<String> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("range") {
                range_header = Some(v.trim().to_string());
            }
        }
    }

    let (path, query_str) = match target.split_once('?') {
        Some((p, q)) => (p, q),
        None => (target, ""),
    };
    let query = parse_query(query_str);

    // Static assets (CSS/JS loaded relative to index.html) and mounted HTML sibling assets
    // might not repeat the token query param, so check carefully per route.
    match path {
        "/health" => {
            if query.get("token").map(String::as_str) != Some(expected_token) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", is_head);
            }
            write_simple_response(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#, is_head)
        }
        "/ui/index.html" => {
            if query.get("token").map(String::as_str) != Some(expected_token) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", is_head);
            }
            write_simple_response(&mut stream, "200 OK", "text/html; charset=utf-8", UI_INDEX_HTML.as_bytes(), is_head)
        }
        "/ui/styles.css" => {
            write_simple_response(&mut stream, "200 OK", "text/css; charset=utf-8", UI_STYLES_CSS.as_bytes(), is_head)
        }
        "/ui/app.js" => {
            write_simple_response(&mut stream, "200 OK", "application/javascript; charset=utf-8", UI_APP_JS.as_bytes(), is_head)
        }
        "/renderer/wallpaper.html" => {
            if query.get("token").map(String::as_str) != Some(expected_token) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", is_head);
            }
            write_simple_response(&mut stream, "200 OK", "text/html; charset=utf-8", RENDERER_HTML.as_bytes(), is_head)
        }
        "/media" => {
            if query.get("token").map(String::as_str) != Some(expected_token) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", is_head);
            }
            let Some(file_path_str) = query.get("path") else {
                return write_simple_response(&mut stream, "400 Bad Request", "text/plain", b"Missing path", is_head);
            };
            serve_file(&mut stream, Path::new(file_path_str), range_header.as_deref(), is_head)
        }
        "/thumb" => {
            if query.get("token").map(String::as_str) != Some(expected_token) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", is_head);
            }
            let Some(id) = query.get("id") else {
                return write_simple_response(&mut stream, "400 Bad Request", "text/plain", b"Missing id", is_head);
            };
            let Some(thumb_path) = crate::config::thumbnail_path_in_dir(thumbs_dir, id) else {
                return write_simple_response(&mut stream, "400 Bad Request", "text/plain", b"Invalid id", is_head);
            };
            serve_file(&mut stream, &thumb_path, None, is_head)
        }
        p if p.starts_with("/web/") => {
            let rest = &p[5..];
            let Some((mount_id, rel_encoded)) = rest.split_once('/') else {
                return write_simple_response(&mut stream, "404 Not Found", "text/plain", b"Invalid mount path", is_head);
            };
            let mount_root = {
                let map = mounts.lock().unwrap();
                map.get(mount_id).cloned()
            };
            let Some(root) = mount_root else {
                return write_simple_response(&mut stream, "404 Not Found", "text/plain", b"Unknown mount", is_head);
            };
            let rel_decoded = percent_decode(rel_encoded);
            let rel_clean = rel_decoded.replace('/', std::path::MAIN_SEPARATOR_STR);
            let candidate = root.join(rel_clean);
            let Ok(canon_candidate) = std::fs::canonicalize(&candidate) else {
                return write_simple_response(&mut stream, "404 Not Found", "text/plain", b"Asset not found", is_head);
            };
            // Prevent directory traversal outside mount root.
            if !canon_candidate.starts_with(&root) {
                return write_simple_response(&mut stream, "403 Forbidden", "text/plain", b"Access denied", is_head);
            }
            serve_file(&mut stream, &canon_candidate, range_header.as_deref(), is_head)
        }
        _ => write_simple_response(&mut stream, "404 Not Found", "text/plain", b"Not Found", is_head),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_header_parsing() {
        assert_eq!(parse_range_header("bytes=0-9", 100), Some((0, 9)));
        assert_eq!(parse_range_header("bytes=50-", 100), Some((50, 99)));
        assert_eq!(parse_range_header("bytes=-10", 100), Some((90, 99)));
        assert_eq!(parse_range_header("bytes=100-120", 100), None);
        assert_eq!(parse_range_header("bytes=20-10", 100), None);
    }

    #[test]
    fn percent_codec_round_trip() {
        let s = r"C:\Users\topra\Videos\my clip (1).mp4";
        assert_eq!(percent_decode(&percent_encode(s)), s);
    }

    #[test]
    fn http_206_range_streaming_works() {
        let server = MediaServer::start().expect("start server");
        assert!(server.health_check());

        let tmp = std::env::temp_dir().join("wallpaperio_range_test.bin");
        let payload: Vec<u8> = (0..1024u32).map(|i| (i % 256) as u8).collect();
        std::fs::write(&tmp, &payload).expect("write temp");

        let mut stream = TcpStream::connect(("127.0.0.1", server.port)).expect("connect");
        let req = format!(
            "GET /media?token={}&path={} HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=10-25\r\nConnection: close\r\n\r\n",
            server.token,
            percent_encode(&tmp.to_string_lossy())
        );
        stream.write_all(req.as_bytes()).expect("write");
        let mut resp = Vec::new();
        stream.read_to_end(&mut resp).expect("read");
        let split = resp.windows(4).position(|w| w == b"\r\n\r\n").expect("header sep");
        let headers = String::from_utf8_lossy(&resp[..split]);
        let body = &resp[split + 4..];

        assert!(headers.starts_with("HTTP/1.1 206 Partial Content"), "{headers}");
        assert!(headers.contains("Content-Range: bytes 10-25/1024"), "{headers}");
        assert_eq!(body, &payload[10..=25]);

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn thumb_route_serves_jpeg_and_blocks_traversal() {
        let tmp_dir = std::env::temp_dir().join("wallpaperio_thumb_test");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).expect("mkdir");
        let server = MediaServer::start_with_thumbs_dir(tmp_dir.clone()).expect("start server");
        let id = "test_thumb_route_unit";
        let path = crate::config::thumbnail_path_in_dir(&tmp_dir, id).expect("path");
        let fake_jpg = [0xFFu8, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        std::fs::write(&path, fake_jpg).expect("write jpg");

        let mut stream = TcpStream::connect(("127.0.0.1", server.port)).expect("connect");
        let req = format!(
            "GET /thumb?token={}&id={} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            server.token, id
        );
        stream.write_all(req.as_bytes()).expect("write");
        let mut resp = Vec::new();
        stream.read_to_end(&mut resp).expect("read");
        let resp_str = String::from_utf8_lossy(&resp);
        assert!(resp_str.starts_with("HTTP/1.1 200 OK"), "{resp_str}");
        assert!(resp_str.contains("Content-Type: image/jpeg"), "{resp_str}");

        let mut bad_stream = TcpStream::connect(("127.0.0.1", server.port)).expect("connect");
        let bad_req = format!(
            "GET /thumb?token={}&id=..%2Fsecret HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            server.token
        );
        bad_stream.write_all(bad_req.as_bytes()).expect("write");
        let mut bad_resp = String::new();
        bad_stream.read_to_string(&mut bad_resp).expect("read");
        assert!(bad_resp.starts_with("HTTP/1.1 400 Bad Request"), "{bad_resp}");

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
