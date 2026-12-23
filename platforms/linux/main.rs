//! Standalone Linux player. Build with rustc --edition=2021 -O main.rs -o wallpaperio
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[cfg(target_os = "linux")]
mod x11;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Wallpaperio: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.first().is_some_and(|p| p == Path::new("--help")) {
        println!("wallpaperio [FILE ...]\nPlay muted videos and images in order. With no files, open the Zenity file picker.\nClose the terminal or press Ctrl+C to stop.");
        return Ok(());
    }
    if paths.is_empty() {
        let title = if env::var("LANG").unwrap_or_default().starts_with("tr") {
            "Wallpaperio · Duvar kâğıtlarını seçin"
        } else {
            "Wallpaperio · Choose wallpapers"
        };
        let picker = Command::new("zenity")
            .args([
                "--file-selection",
                "--multiple",
                "--separator=\n",
                "--title",
                title,
            ])
            .output()
            .map_err(|_| "Install zenity for the picker or pass local files as arguments.")?;
        if !picker.status.success() {
            return Ok(());
        }
        let selection = String::from_utf8(picker.stdout).map_err(|_| "Invalid file name")?;
        paths.extend(selection.lines().map(PathBuf::from));
    }
    let paths = paths
        .iter()
        .map(|p| {
            let path = p
                .canonicalize()
                .map_err(|e| format!("{}: {e}", p.display()))?;
            if !path.is_file() || !supported(&path) {
                return Err(format!("Unsupported local media: {}", p.display()));
            }
            Ok(path)
        })
        .collect::<Result<Vec<_>, String>>()?;
    if paths.is_empty() {
        return Ok(());
    }
    if env::var_os("WAYLAND_DISPLAY").is_some() {
        let playlist = if paths.len() > 1 {
            Some(Playlist::create(&paths)?)
        } else {
            None
        };
        let source = playlist.as_ref().map_or(&paths[0], |list| &list.0);
        let mut cmd = Command::new("mpvpaper");
        cmd.args([
            "-o",
            "no-audio loop-playlist=inf image-display-duration=30 panscan=1 hwdec=auto-safe",
            "ALL",
        ])
        .arg(source);
        play(&mut cmd, "mpvpaper (requires a wlroots compositor)")
    } else {
        #[cfg(target_os = "linux")]
        {
            let window = x11::Desktop::open()?;
            play(&mut x11_command(window.id, &paths), "mpv")
        }
        #[cfg(not(target_os = "linux"))]
        Err("This build requires Linux.".into())
    }
}

fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "mp4"
            | "m4v"
            | "mov"
            | "webm"
            | "mkv"
            | "avi"
            | "ogv"
            | "wmv"
            | "gif"
            | "webp"
            | "jpg"
            | "jpeg"
            | "png"
            | "avif"
            | "bmp"
    )
}

fn x11_command(id: u64, paths: &[PathBuf]) -> Command {
    let mut cmd = Command::new("mpv");
    cmd.arg(format!("--wid={id}"))
        .args([
            "--no-config",
            "--no-audio",
            "--loop-playlist=inf",
            "--image-display-duration=30",
            "--panscan=1",
            "--hwdec=auto-safe",
            "--no-osc",
            "--osd-level=0",
            "--",
        ])
        .args(paths);
    cmd
}

fn play(cmd: &mut Command, backend: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("Cannot start {backend}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{backend} stopped with {status}"))
    }
}

// mpvpaper takes a single source. Keep the generated list private to the session.
struct Playlist(PathBuf);
impl Playlist {
    fn create(paths: &[PathBuf]) -> Result<Self, String> {
        use std::io::Write;
        let mut text = String::from("#EXTM3U\n");
        for path in paths {
            let line = path.to_str().ok_or("Playlist paths must be UTF-8.")?;
            if line.contains(['\n', '\r']) {
                return Err("Newlines in playlist paths are unsupported.".into());
            }
            text.push_str(line);
            text.push('\n');
        }
        let dir = env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set.")?;
        let path = PathBuf::from(dir).join(format!("wallpaperio-{}.m3u", std::process::id()));
        let mut file = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
        let list = Self(path);
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        Ok(list)
    }
}
impl Drop for Playlist {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_inputs_and_preserves_argument_boundaries() {
        assert!(supported(Path::new("Masaüstü.MP4")));
        assert!(!supported(Path::new("commands.m3u")));
        let paths = vec![
            PathBuf::from("/tmp/my movie.mp4"),
            PathBuf::from("/tmp/--mute=no.jpg"),
        ];
        let cmd = x11_command(42, &paths);
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args[0], "--wid=42");
        assert_eq!(args[args.len() - 3], "--");
        assert_eq!(args[args.len() - 2], paths[0]);
        assert_eq!(args[args.len() - 1], paths[1]);
    }
}
