# Wallpaperio desktop players

These are separate local-media previews. They have independent playback and do not read Windows settings. Neither preview includes the Direct3D shader library, WebView wallpapers, Windows Game Mode, YouTube import, feedback or self-update.

## Linux x64

Run `sh platforms/linux/build.sh` from the repository with Rust 1.77+ and the X11 development library installed. The archive contains a Rust executable. Install mpv and libX11 for X11, or [mpvpaper](https://github.com/GhostNaN/mpvpaper) and libX11 for wlroots Wayland. Install Zenity for the optional file picker.

```sh
./wallpaperio
./wallpaperio "/home/me/Videos/Dawn.mp4" "/home/me/Pictures/Night.png"
```

Files play muted in order, looping the list. Images stay up for 30 seconds. Stop playback with Ctrl+C in the launching terminal. The X11 player creates a desktop window across the X screen and embeds [mpv](https://mpv.io/manual/stable/). A desktop manager that draws its own opaque desktop window may cover the wallpaper. On wlroots Wayland the player targets all outputs. GNOME and KDE Wayland are outside this preview. Restart the player after changing monitor layout.

## macOS 12 and later

Run `bash platforms/macos/build.sh` on macOS with the Xcode command line tools. It produces a universal Intel and Apple Silicon app with an ad hoc signature. The preview is not notarized. Build locally if Gatekeeper blocks a downloaded archive.

Open Wallpaperio.app and choose one or more MP4, MOV, JPEG, PNG or HEIC files. The menu bar photo icon offers choose, next, pause/resume and quit in English and Turkish. Each screen shows the same selection. Video playback uses [AVPlayerLooper](https://developer.apple.com/documentation/avfoundation/avplayerlooper) with muted audio. Multiple items rotate every five minutes. The app remembers local paths in user defaults and pauses during display sleep.

## Manual release checks

Test a video and a still image with spaces and non-ASCII names, verify placement behind ordinary windows, change spaces, check multi-monitor layout, then quit and confirm the desktop returns. Test the macOS menu after sleep and a monitor reconnect. For Linux test both X11 and wlroots independently.
