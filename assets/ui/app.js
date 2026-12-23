(() => {
  "use strict";

  const ALL_KEY = "__all__";
  const SPAN_KEY = "__span__";
  const AUTH_TOKEN = new URLSearchParams(window.location.search).get("token") || "";

  const I18N = {
    en: {
      "pl.title": "Playlist",
      "pl.empty": "Add at least two wallpapers for this display to start rotating.",
      "pl.summary": "{n} wallpapers · Pauses with playback",
      "pl.rotate": "Auto-rotate",
      "pl.next": "Next",
      "pl.add": "Add to playlist",
      "pl.every": "Change every",
      "pl.pick": "Choose wallpaper",
      "pl.full": "All wallpapers added",
      "pl.up": "Move up",
      "pl.down": "Move down",
      "pl.remove": "Remove from playlist",
      "pl.sec": "{n} sec",
      "pl.min": "{n} min",
      "upd.review": "Review update",
      "upd.later": "Later",
      "upd.banner": "Wallpaperio {version} is available",
      "fb.notice": "Your report goes to the Wallpaperio team through Formspree.",
      "fb.public": "GitHub issues are public. Review the draft before posting.",
      "app.doc_title": "Wallpaperio — Control Panel",
      "brand.sub": "Win 11 Engine",
      "aria.primary_nav": "Primary navigation",
      "aria.sections": "Sections",
      "aria.layout_mode": "Monitor layout mode",
      "aria.monitor_map": "Connected monitors layout map",
      "aria.web_url": "Web wallpaper URL",
      "aria.web_name": "Wallpaper name",
      "aria.hide_tool_log": "Hide tool log",
      "aria.yt_url": "YouTube URL",
      "aria.yt_thumb": "YouTube preview thumbnail",
      "aria.yt_custom_title": "Custom wallpaper title",
      "aria.yt_trim": "Enable Experimental Clip Trimmer",
      "aria.perf_target": "Target display for rendering settings",
      "aria.gm_enable": "Enable Game Mode",
      "aria.running_procs": "Running processes",
      "aria.custom_proc": "Custom process name",
      "aria.rule_action": "Rule action",
      "aria.fb_method": "Feedback method",
      "aria.fb_category": "Feedback category",
      "aria.fb_rm_attach": "Remove attachment",
      "common.optional": "(optional)",
      "common.cancel": "Cancel",
      "common.close": "Close",
      "common.remove": "Remove",
      "nav.library": "Library",
      "nav.performance": "Performance",
      "nav.game_mode": "Game Mode",
      "nav.general": "General",
      "nav.feedback": "Send Feedback",
      "tab.library.title": "Library",
      "tab.library.subtitle": "Displays, shaders, videos, and web wallpapers.",
      "tab.performance.title": "Performance",
      "tab.performance.subtitle": "Live telemetry, frame caps, scaling, and power pausing.",
      "tab.game-mode.title": "Game Mode",
      "tab.game-mode.subtitle": "Pause automatically for fullscreen apps, or set per-app rules.",
      "tab.general.title": "General",
      "tab.general.subtitle": "Startup behavior, tray persistence, diagnostics, and feedback.",
      "topbar.connecting": "Connecting…",
      "topbar.paused_manually": "Paused Manually",
      "topbar.playing_count": "{count} Playing",
      "topbar.playing_paused": "{playing} Playing · {paused} Paused{reason}",
      "topbar.reason_manual": " · Manual",
      "topbar.engine_active": "Engine Active",
      "topbar.pause_all": "Pause All",
      "topbar.resume_all": "Resume All",
      "topbar.reattach_title": "Re-attach wallpapers to desktop",
      "topbar.reattach_aria": "Re-attach wallpapers",
      "kind.builtin": "Shader",
      "kind.video": "Video",
      "kind.animated_image": "GIF / Anim",
      "kind.image": "Image",
      "kind.html": "HTML",
      "kind.web_url": "Web URL",
      "state.playing": "Playing",
      "state.paused": "Paused",
      "state.hibernated": "Hibernated",
      "state.muted": "Muted",
      "state.reduced_fps": "Low FPS",
      "rule.pause": "Pause",
      "rule.hibernate": "Hibernate",
      "rule.mute": "Mute",
      "rule.ignore": "Ignore",
      "lib.layout_title": "Display Layout",
      "lib.layout_per_monitor": "Per-Monitor",
      "lib.layout_span": "Span",
      "lib.layout_duplicate": "Duplicate",
      "lib.waiting_topology": "Waiting for display topology…",
      "lib.no_displays": "No displays detected yet. Waiting for backend snapshot…",
      "lib.span_hint": "Span mode stretches one wallpaper across your entire virtual desktop.",
      "lib.span_title": "Span Canvas Options",
      "lib.span_sub": "Applies to the shared spanned wallpaper across all screens.",
      "lib.span_badge": "Span Mode",
      "lib.dup_hint": "Duplicate mode mirrors the same wallpaper onto every connected display.",
      "lib.dup_title": "All Displays Options",
      "lib.dup_sub": "Changes apply simultaneously to every monitor.",
      "lib.dup_badge": "Duplicate",
      "lib.per_mon_hint": "Click any monitor below to target it for wallpaper assignment and options.",
      "lib.display_n": "Display {n}",
      "lib.display_title": "Display {n}: {name}",
      "lib.sel_default_title": "Selected Display Options",
      "lib.sel_default_sub": "Configure fit, speed, audio, and Ken Burns motion.",
      "lib.mon_sub": "{w}×{h} · {scale}% scale{primary}",
      "lib.primary_suffix": " · Primary",
      "lib.primary": "Primary",
      "lib.pause_mon_title": "Pause or resume only this display",
      "lib.pause_span": "Pause Span",
      "lib.resume_span": "Resume Span",
      "lib.pause_display": "Pause Display",
      "lib.resume_display": "Resume Display",
      "lib.pause_display_n": "Pause Display {n}",
      "lib.resume_display_n": "Resume Display {n}",
      "lib.test_audio": "Test Sound",
      "lib.test_audio_title": "Play a short chime through the wallpaper renderer to verify Windows Volume Mixer output",
      "lib.fit_mode": "Fit Mode",
      "lib.fit_cover": "Cover (Fill & Crop)",
      "lib.fit_contain": "Contain (Fit Inside)",
      "lib.fit_fill": "Fill (Stretch)",
      "lib.playback_speed": "Playback Speed",
      "lib.display_volume": "Display Volume",
      "lib.mute_audio": "Mute Audio",
      "lib.ken_burns": "Ken Burns (Images)",
      "lib.master_mute_warn": "Master audio is currently muted (or Global Volume is 0%), so videos will not produce sound.",
      "lib.unmute_master": "Unmute Master",
      "lib.audio_muted_master": "Muted (Master)",
      "lib.audio_vol_zero_master": "Volume 0% (Master)",
      "lib.audio_muted_display": "Muted (Display)",
      "lib.audio_vol_zero": "Volume 0%",
      "lib.audio_sound_pct": "Sound {pct}%",
      "lib.add_local": "Add Local File",
      "lib.web_url_ph": "https://example.com/shader-or-live-page",
      "lib.web_name_ph": "Name (optional)",
      "lib.add_url": "Add Web URL",
      "lib.dropzone_tip": "Tip: Supports MP4, WebM, GIF, animated WebP, PNG/JPG, local HTML, or Web URLs. Drop a URL here or use <strong>Add Local File</strong> to browse.",
      "lib.section_title": "Wallpaper Library",
      "lib.count_one": "{n} item",
      "lib.count_other": "{n} items",
      "lib.active": "Active",
      "lib.assigned": "Assigned",
      "lib.assign": "Assign",
      "lib.click_assign": "Click to assign {name}",
      "lib.remove_title": "Remove from library",
      "lib.remove_aria": "Remove {name}",
      "yt.title": "Import from YouTube",
      "yt.exp_badge": "Experimental Trimmer",
      "yt.desc": "Download HD videos, Shorts, or Clips directly into your local wallpaper library.",
      "yt.checking": "{tool}: Checking…",
      "yt.ready": "{tool}: Ready",
      "yt.missing": "{tool}: Missing",
      "yt.storage_one": "Downloads: {size} · {n} file",
      "yt.storage_other": "Downloads: {size} · {n} files",
      "yt.install_tools": "Install Tools (winget)",
      "yt.installing": "Installing…",
      "yt.winget_unavail": "winget Unavailable",
      "yt.update_ytdlp": "Update yt-dlp",
      "yt.working": "Working…",
      "yt.open_folder": "Open Folder",
      "yt.refresh": "Refresh",
      "yt.tool_output": "Tool output",
      "yt.tool_running": "Running tool command…",
      "yt.hide": "Hide",
      "yt.url_ph": "https://www.youtube.com/watch?v=... or /clip/... or /shorts/...",
      "yt.fetch": "Fetch Preview",
      "yt.fetching": "Fetching…",
      "yt.clip": "Clip",
      "yt.long_warn": "This video is over 2 minutes long. Consider enabling the Clip Trimmer below to save disk space and keep loops snappy.",
      "yt.enable_trim": "Enable Trimmer",
      "yt.quality": "Quality / Resolution",
      "yt.quality_auto": "Auto (Match Display)",
      "yt.custom_title": "Custom Title",
      "yt.custom_title_ph": "Leave blank to use video title",
      "yt.include_audio": "Include Audio",
      "yt.auto_apply": "Auto-Apply to Selected Display",
      "yt.trimmer_title": "Clip Trimmer",
      "yt.experimental": "Experimental",
      "yt.trim_start": "Start (MM:SS)",
      "yt.trim_end": "End (MM:SS)",
      "yt.preset_15": "First 15s",
      "yt.preset_30": "First 30s",
      "yt.preset_mid": "Middle 20s",
      "yt.trim_invalid": "Invalid range",
      "yt.trim_disabled": "Disabled",
      "yt.trim_clip_len": "{n}s clip",
      "yt.crossfade_title": "Seamless Loop Crossfade",
      "yt.crossfade_sub": "Blends the end of the clip into the beginning for a smoother loop.",
      "yt.fade_duration": "Fade Duration",
      "yt.crossfade_note": "Requires <code>ffmpeg</code> to process seamless loop crossfades.",
      "yt.download_btn": "Download & Add to Library",
      "yt.downloading_btn": "Downloading…",
      "yt.stage.idle": "Idle",
      "yt.stage.fetching": "Fetching stream info…",
      "yt.stage.downloading": "Downloading video…",
      "yt.stage.merging": "Merging audio & video…",
      "yt.stage.crossfading": "Building seamless loop crossfade…",
      "yt.stage.done": "Complete!",
      "yt.stage.cancelled": "Cancelled",
      "yt.stage.error": "Error",
      "yt.up_to_res": "up to {h}p",
      "yt.eta": "ETA {eta}",
      "yt.default_title": "Untitled YouTube Video",
      "yt.default_meta": "YouTube Video",
      "yt.starting_import": "Starting YouTube import…",
      "yt.starting_winget": "Starting winget installation…",
      "yt.checking_updates": "Checking for yt-dlp updates…",
      "yt.meta_failed": "Failed to fetch YouTube video metadata.",
      "yt.toast_imported": "Imported \"{title}\" to Library.",
      "yt.toast_paste_url": "Paste a YouTube URL first.",
      "yt.toast_invalid_trim": "Enter a valid trim range (End must be after Start, e.g. 00:00 to 00:25).",
      "perf.tel_title": "Live Telemetry",
      "perf.trim_btn": "Optimize RAM",
      "perf.trim_title": "Trim idle WebView2 memory pages and reclaim cache",
      "perf.hw_decode": "Hardware Decode",
      "perf.cpu_decode": "CPU Software",
      "perf.ram_label": "Wallpaperio RAM (Private)",
      "perf.ram_measuring": "Measuring process tree…",
      "perf.ram_detail_one": "Core {core} MB · WebView2 {wv} MB · {n} proc",
      "perf.ram_detail_other": "Core {core} MB · WebView2 {wv} MB · {n} procs",
      "perf.gpu_mode_label": "Active GPU Decode Mode",
      "perf.mode_sub": "Updates every 1.5s while window is visible",
      "perf.waiting_fps": "Waiting for per-monitor FPS…",
      "perf.cap_n": "Cap {n}",
      "perf.cap_native": "Native",
      "perf.presets_title": "Performance Presets",
      "perf.presets_desc": "Balance visual smoothness against GPU, CPU, and battery draw.",
      "perf.preset_low": "Low",
      "perf.preset_low_badge": "Eco",
      "perf.preset_low_specs": "15 FPS · 50% scale · Idle priority",
      "perf.preset_low_desc": "Minimal GPU usage, ideal for laptops on battery or heavy multitasking.",
      "perf.preset_balanced": "Balanced",
      "perf.preset_balanced_badge": "Default",
      "perf.preset_balanced_specs": "30 FPS · 75% scale · Below Normal",
      "perf.preset_balanced_desc": "Crisp motion with whisper-quiet CPU/GPU usage for everyday work.",
      "perf.preset_high": "High",
      "perf.preset_high_badge": "Smooth",
      "perf.preset_high_specs": "60 FPS · 100% scale · Below Normal",
      "perf.preset_high_desc": "Full native resolution and silky 60 FPS motion on AC or battery.",
      "perf.preset_ultra": "Ultra",
      "perf.preset_ultra_badge": "Uncapped",
      "perf.preset_ultra_specs": "Native Hz · 100% scale · Normal",
      "perf.preset_ultra_desc": "Unrestricted refresh rate with automatic power pauses disabled.",
      "perf.rendering_title": "Rendering",
      "perf.reset_all": "Reset to All",
      "perf.target_display": "Target Display",
      "perf.all_displays": "All Displays",
      "perf.custom_override_suffix": " (custom override)",
      "perf.scope_all": "Applies to all displays.",
      "perf.scope_all_ov_one": "Global defaults ({n} display has custom settings). Changing a setting applies it to all displays.",
      "perf.scope_all_ov_other": "Global defaults ({n} displays have custom settings). Changing a setting applies it to all displays.",
      "perf.scope_custom": "Custom override active for {name}.",
      "perf.scope_default": "Using All Displays defaults for {name}. Change any setting below to customize.",
      "perf.selected_display": "Selected display",
      "perf.fps_cap": "FPS Cap",
      "perf.fps_native": "Native / Uncapped",
      "perf.res_scale": "Resolution Scale",
      "perf.video_gpu_mode": "Video GPU Mode",
      "perf.video_direct": "Direct Hardware Overlay (Lowest GPU)",
      "perf.video_throttled": "Throttled Canvas (Cap Video FPS & Scale)",
      "perf.global_engine": "Global Engine (All Displays)",
      "perf.priority": "Process Priority",
      "perf.prio_idle": "Idle (Lowest impact)",
      "perf.prio_below": "Below Normal (Recommended)",
      "perf.prio_normal": "Normal",
      "perf.hw_accel": "Hardware Acceleration",
      "perf.hw_accel_sub": "Uses GPU for WebView2 rendering (applies on restart).",
      "perf.power_title": "Power, Session & Audio",
      "perf.pause_battery": "Pause on Battery",
      "perf.pause_battery_sub": "Automatically pause rendering when unplugged.",
      "perf.pause_saver": "Pause on Power Saver",
      "perf.pause_saver_sub": "Pause when Windows Battery Saver / Energy Saver is active.",
      "perf.pause_lock": "Pause on Lock / RDP",
      "perf.pause_lock_sub": "Hibernate decoding while session is locked or remote.",
      "perf.mute_all": "Mute All Audio",
      "perf.mute_all_sub": "Master silence override across all displays.",
      "perf.global_vol": "Global Volume",
      "perf.tips_title": "GPU Optimization Tips",
      "perf.tip1": "<strong>Hardware Acceleration ON + Direct Hardware Overlay</strong> uses your GPU's dedicated video decoder (~1–3% 3D load).",
      "perf.tip2": "Use <strong>Throttled Canvas</strong> if a 4K/60 FPS video still uses too much GPU — it applies your FPS Cap and Resolution Scale directly to videos.",
      "perf.tip3": "Keeping <strong>Direct Hardware Overlay</strong> active preserves zero-copy video decoding on Windows 11.",
      "perf.tip4": "Enable <strong>Pause on Maximized Windows</strong> in Game Mode to drop GPU usage to ~0% whenever apps cover your desktop.",
      "perf.tip5": "Turn <strong>Hardware Acceleration OFF</strong> (restart required) to shift video decoding to CPU if you need 100% of your GPU for gaming or AI.",
      "gm.hero_title": "Smart Game Mode",
      "gm.hero_desc": "Detect fullscreen games and demanding apps to free GPU & CPU headroom automatically.",
      "gm.policy_title": "Multi-Monitor Policy",
      "gm.policy_desc": "Choose what happens to your other screens when a game runs fullscreen.",
      "gm.policy_per_mon": "Per-Monitor",
      "gm.badge_recommended": "Recommended",
      "gm.policy_per_mon_desc": "Pause only the monitor running the fullscreen game. <strong>Keep your other monitors playing smoothly!</strong>",
      "gm.policy_pause_all": "Pause All Monitors",
      "gm.badge_max_fps": "Max FPS",
      "gm.policy_pause_all_desc": "Suspend every wallpaper across all displays for maximum competitive performance.",
      "gm.policy_always_run": "Always Run",
      "gm.badge_never_pause": "Never Pause",
      "gm.policy_always_run_desc": "Keep all wallpapers animating continuously even during fullscreen games and videos.",
      "gm.action_title": "Action & Timing",
      "gm.action_label": "When Game/App Detected",
      "gm.act_pause": "Pause (Instant freeze, fastest resume)",
      "gm.act_hibernate": "Hibernate (Lowest memory & GPU)",
      "gm.act_mute": "Mute Audio Only (Keep animating)",
      "gm.act_reduce": "Reduce FPS Target",
      "gm.reduced_fps": "Reduced FPS Target",
      "gm.poll": "Detection Poll Interval",
      "gm.resume_delay": "Resume Delay",
      "gm.triggers_title": "Detection Triggers",
      "gm.trig_fs": "Exclusive Fullscreen",
      "gm.trig_fs_sub": "Detect DirectX/Vulkan fullscreen games.",
      "gm.trig_borderless": "Borderless Windowed",
      "gm.trig_borderless_sub": "Detect borderless windows covering a full monitor.",
      "gm.trig_any": "Detect Any Monitor",
      "gm.trig_any_sub": "Monitor secondary displays as well as primary.",
      "gm.trig_max": "Pause on Maximized Window",
      "gm.trig_max_sub": "Pause when an app like Chrome or VS Code is maximized.",
      "gm.rules_title": "Per-App Rules",
      "gm.rules_desc": "Override Game Mode behavior for specific processes (e.g., always ignore OBS or always hibernate Blender).",
      "gm.refresh_procs": "Refresh Processes",
      "gm.pick_proc": "Pick running process…",
      "gm.proc_input_ph": "Or type e.g. game.exe",
      "gm.add_rule": "Add Rule",
      "gm.th_proc": "Process Name",
      "gm.th_behavior": "Behavior",
      "gm.th_actions": "Actions",
      "gm.no_rules": "No per-app rules configured yet.",
      "gm.toast_enter_proc": "Enter or select a process name first.",
      "gen.startup_title": "Startup & System Tray",
      "gen.language": "Language",
      "gen.always_run": "Run All the Time (Keep Alive in Tray)",
      "gen.always_run_sub": "Keep wallpapers active continuously in the background.",
      "gen.start_win": "Start with Windows",
      "gen.start_win_sub": "Launch Wallpaperio automatically when you sign in.",
      "gen.start_min": "Start Minimized to Tray",
      "gen.start_min_sub": "Open silently in the notification area on startup.",
      "gen.min_close": "Minimize to Tray on Close",
      "gen.min_close_sub": "Closing this window keeps your wallpapers running.",
      "gen.delete_dl": "Delete downloaded file when removing from Library",
      "gen.delete_dl_sub": "Free disk space automatically when deleting imported YouTube wallpapers.",
      "gen.diag_title": "System Diagnostics",
      "gen.diag_desktop": "Desktop Mode",
      "gen.diag_server": "Local Media Server",
      "gen.diag_power": "Power Status",
      "gen.diag_session": "Session Status",
      "gen.diag_crash": "Crash Logs",
      "gen.last_error": "Last Error:",
      "gen.power_battery": "On Battery",
      "gen.power_ac": "AC Power",
      "gen.power_saver": "Power Saver",
      "gen.session_locked": "Locked / RDP",
      "gen.session_active": "Active Desktop",
      "gen.crash_none": "None",
      "gen.crash_none_title": "No crash logs recorded",
      "gen.crash_avail_title": "Crash logs available",
      "gen.crash_one": "{n} log",
      "gen.crash_other": "{n} logs",
      "gen.btn_reattach": "Re-attach Wallpapers",
      "gen.btn_appdata": "Open AppData Folder",
      "gen.btn_crash": "Open Crash Logs",
      "gen.btn_exit": "Exit Wallpaperio Completely",
      "upd.title": "Updates & GitHub",
      "upd.default_desc": "Check GitHub Releases for newer versions.",
      "upd.checking_desc": "Checking GitHub Releases for newer versions…",
      "upd.check_btn": "Check for Updates",
      "upd.checking_btn": "Checking…",
      "upd.install_btn": "Download & Install Update",
      "upd.installing_btn": "Installing…",
      "upd.installing_desc": "Downloading & installing update…",
      "upd.starting_dl": "Starting update download…",
      "upd.install_failed": "Update installation failed.",
      "upd.installed_default": "Update installed.",
      "upd.view_github": "View on GitHub",
      "upd.available": "Update available: {latest} (installed: {cur}).",
      "upd.available_manual": "Update available: {latest} (installed: {cur}). Download from GitHub Releases.",
      "upd.up_to_date": "You're up to date ({cur}).",
      "fb.card_title": "Feedback",
      "fb.card_badge": "GitHub & Formspree",
      "fb.card_desc": "Report bugs, request features, or share performance notes via GitHub Issues or the feedback form.",
      "fb.badge_github": "GitHub Issues",
      "fb.badge_email": "Formspree",
      "fb.mode_github": "GitHub Issue",
      "fb.mode_email": "Direct feedback",
      "fb.category": "Category",
      "fb.cat_bug": "Bug",
      "fb.cat_feature": "Feature",
      "fb.cat_perf": "Performance",
      "fb.cat_other": "Other",
      "fb.title_label": "Title",
      "fb.title_ph": "Short summary (e.g. Second monitor video stutters)",
      "fb.email_label": "Your Email",
      "fb.email_opt": "(optional for reply)",
      "fb.email_ph": "you@example.com",
      "fb.attachment": "Attachment",
      "fb.attach_btn": "Attach File",
      "fb.attach_crash": "Attach latest crash log file",
      "fb.attach_crash_default": "Attach latest crash log",
      "fb.message": "Message",
      "fb.message_ph": "Share a bug, idea, or anything that could feel smoother…",
      "fb.include_diag": "Include system diagnostics (monitors, RAM, desktop mode)",
      "fb.include_crash": "Include latest crash log snippet",
      "fb.copy_report": "Copy Report",
      "fb.submit_github": "Open GitHub Issue",
      "fb.submit_email": "Send feedback",
      "fb.sending": "Sending…",
      "fb.unconfigured": "Direct email submission isn't configured on this build yet. Use GitHub Issue or Copy Report instead.",
      "fb.sent_ok": "Feedback sent. Thank you!",
      "fb.send_failed": "Failed to send feedback.",
      "fb.warn_empty_msg": "Please enter a message before sending.",
      "fb.warn_bad_email": "Please enter a valid email address or leave it blank.",
      "fb.copied_report": "Feedback report copied to clipboard.",
      "fb.copied": "Copied to clipboard.",
      "fb.copy_failed": "Unable to copy automatically.",
      "fb.drop_url_ok": "Added dropped web URL.",
      "fb.drop_local_hint": "For local files, click 'Add Local File' so Windows provides full disk access.",
      "fb.master_unmuted": "Master & display audio unmuted.",
      "exit.title": "Exit Wallpaperio?",
      "exit.desc": "This will stop all moving wallpapers across your displays and restore your desktop.",
      "exit.confirm": "Exit Completely",
    },
    tr: {
      "pl.title": "Oynatma listesi",
      "pl.empty": "Bu ekranda otomatik geçiş için en az iki duvar kâğıdı ekleyin.",
      "pl.summary": "{n} duvar kâğıdı · Oynatma durduğunda geçişler de durur",
      "pl.rotate": "Otomatik değiştir",
      "pl.next": "Sıradaki",
      "pl.add": "Listeye ekle",
      "pl.every": "Geçiş aralığı",
      "pl.pick": "Duvar kâğıdı seçin",
      "pl.full": "Tümü eklendi",
      "pl.up": "Yukarı taşı",
      "pl.down": "Aşağı taşı",
      "pl.remove": "Listeden çıkar",
      "pl.sec": "{n} sn",
      "pl.min": "{n} dk",
      "upd.review": "Güncellemeyi incele",
      "upd.later": "Daha sonra",
      "upd.banner": "Wallpaperio {version} çıktı",
      "fb.notice": "Bildiriminiz Formspree üzerinden Wallpaperio ekibine iletilir.",
      "fb.public": "GitHub bildirimleri herkese açıktır. Göndermeden önce taslağı kontrol edin.",
      "app.doc_title": "Wallpaperio — Kontrol Paneli",
      "brand.sub": "Win 11 Motoru",
      "aria.primary_nav": "Ana gezinme",
      "aria.sections": "Bölümler",
      "aria.layout_mode": "Ekran düzeni modu",
      "aria.monitor_map": "Bağlı ekranlar düzen haritası",
      "aria.web_url": "Web duvar kağıdı URL'si",
      "aria.web_name": "Duvar kağıdı adı",
      "aria.hide_tool_log": "Araç günlüğünü gizle",
      "aria.yt_url": "YouTube URL'si",
      "aria.yt_thumb": "YouTube önizleme küçük resmi",
      "aria.yt_custom_title": "Özel duvar kağıdı başlığı",
      "aria.yt_trim": "Deneysel Klip Kırpıcıyı etkinleştir",
      "aria.perf_target": "İşleme ayarları için hedef ekran",
      "aria.gm_enable": "Oyun Modunu etkinleştir",
      "aria.running_procs": "Çalışan işlemler",
      "aria.custom_proc": "Özel işlem adı",
      "aria.rule_action": "Kural eylemi",
      "aria.fb_method": "Geri bildirim yöntemi",
      "aria.fb_category": "Geri bildirim kategorisi",
      "aria.fb_rm_attach": "Eki kaldır",
      "common.optional": "(isteğe bağlı)",
      "common.cancel": "İptal",
      "common.close": "Kapat",
      "common.remove": "Kaldır",
      "nav.library": "Kütüphane",
      "nav.performance": "Performans",
      "nav.game_mode": "Oyun Modu",
      "nav.general": "Genel",
      "nav.feedback": "Geri Bildirim Gönder",
      "tab.library.title": "Kütüphane",
      "tab.library.subtitle": "Ekranlar, gölgelendiriciler, videolar ve web duvar kağıtları.",
      "tab.performance.title": "Performans",
      "tab.performance.subtitle": "Canlı telemetri, FPS sınırları, ölçekleme ve güç tasarrufu.",
      "tab.game-mode.title": "Oyun Modu",
      "tab.game-mode.subtitle": "Tam ekran uygulamalarda otomatik duraklat veya uygulamaya özel kural ekle.",
      "tab.general.title": "Genel",
      "tab.general.subtitle": "Başlangıç ayarları, sistem tepsisi, tanılama ve geri bildirim.",
      "topbar.connecting": "Bağlanıyor…",
      "topbar.paused_manually": "Elle Duraklatıldı",
      "topbar.playing_count": "{count} Oynatılıyor",
      "topbar.playing_paused": "{playing} Oynatılıyor · {paused} Duraklatıldı{reason}",
      "topbar.reason_manual": " · Elle",
      "topbar.engine_active": "Motor Etkin",
      "topbar.pause_all": "Tümünü Duraklat",
      "topbar.resume_all": "Tümünü Sürdür",
      "topbar.reattach_title": "Duvar kağıtlarını masaüstüne yeniden bağla",
      "topbar.reattach_aria": "Duvar kağıtlarını yeniden bağla",
      "kind.builtin": "Shader",
      "kind.video": "Video",
      "kind.animated_image": "GIF / Anim",
      "kind.image": "Görsel",
      "kind.html": "HTML",
      "kind.web_url": "Web URL",
      "state.playing": "Oynatılıyor",
      "state.paused": "Duraklatıldı",
      "state.hibernated": "Uyku Modu",
      "state.muted": "Sessiz",
      "state.reduced_fps": "Düşük FPS",
      "rule.pause": "Duraklat",
      "rule.hibernate": "Uyku Modu",
      "rule.mute": "Sessize Al",
      "rule.ignore": "Yok Say",
      "lib.layout_title": "Ekran Düzeni",
      "lib.layout_per_monitor": "Ekran Başına",
      "lib.layout_span": "Genişlet",
      "lib.layout_duplicate": "Yinele",
      "lib.waiting_topology": "Ekran düzeni bekleniyor…",
      "lib.no_displays": "Henüz ekran algılanmadı. Arka uç verisi bekleniyor…",
      "lib.span_hint": "Genişlet modu tek bir duvar kağıdını tüm sanal masaüstüne yayar.",
      "lib.span_title": "Genişletilmiş Tuval Seçenekleri",
      "lib.span_sub": "Tüm ekranlara yayılan ortak duvar kağıdına uygulanır.",
      "lib.span_badge": "Genişlet",
      "lib.dup_hint": "Yinele modu aynı duvar kağıdını bağlı tüm ekranlara yansıtır.",
      "lib.dup_title": "Tüm Ekran Seçenekleri",
      "lib.dup_sub": "Değişiklikler tüm ekranlara aynı anda uygulanır.",
      "lib.dup_badge": "Yinele",
      "lib.per_mon_hint": "Duvar kağıdı atamak ve ayarlarını değiştirmek için aşağıdan bir ekran seçin.",
      "lib.display_n": "Ekran {n}",
      "lib.display_title": "Ekran {n}: {name}",
      "lib.sel_default_title": "Seçili Ekran Seçenekleri",
      "lib.sel_default_sub": "Sığdırma, hız, ses ve Ken Burns hareketini yapılandırın.",
      "lib.mon_sub": "{w}×{h} · %{scale} ölçek{primary}",
      "lib.primary_suffix": " · Birincil",
      "lib.primary": "Birincil",
      "lib.pause_mon_title": "Yalnızca bu ekranı duraklat veya sürdür",
      "lib.pause_span": "Genişletmeyi Duraklat",
      "lib.resume_span": "Genişletmeyi Sürdür",
      "lib.pause_display": "Ekranı Duraklat",
      "lib.resume_display": "Ekranı Sürdür",
      "lib.pause_display_n": "Ekran {n}'i Duraklat",
      "lib.resume_display_n": "Ekran {n}'i Sürdür",
      "lib.test_audio": "Sesi Test Et",
      "lib.test_audio_title": "Windows Ses Düzeyi Karıştırıcısını doğrulamak için kısa bir uyarı sesi çal",
      "lib.fit_mode": "Sığdırma Modu",
      "lib.fit_cover": "Kapla (Doldur ve Kırp)",
      "lib.fit_contain": "Sığdır (İçine Yerleştir)",
      "lib.fit_fill": "Doldur (Uzat)",
      "lib.playback_speed": "Oynatma Hızı",
      "lib.display_volume": "Ekran Sesi",
      "lib.mute_audio": "Sesi Kapat",
      "lib.ken_burns": "Ken Burns (Görseller)",
      "lib.master_mute_warn": "Ana ses kapalı (veya Genel Ses %0) olduğu için videolardan ses gelmeyecek.",
      "lib.unmute_master": "Ana Sesi Aç",
      "lib.audio_muted_master": "Sessiz (Ana)",
      "lib.audio_vol_zero_master": "Ses %0 (Ana)",
      "lib.audio_muted_display": "Sessiz (Ekran)",
      "lib.audio_vol_zero": "Ses %0",
      "lib.audio_sound_pct": "Ses %{pct}",
      "lib.add_local": "Yerel Dosya Ekle",
      "lib.web_url_ph": "https://ornek.com/canli-sayfa",
      "lib.web_name_ph": "Ad (isteğe bağlı)",
      "lib.add_url": "Web URL Ekle",
      "lib.dropzone_tip": "İpucu: MP4, WebM, GIF, hareketli WebP, PNG/JPG, yerel HTML ve Web URL'lerini destekler. Bir URL bırakın veya göz atmak için <strong>Yerel Dosya Ekle</strong> düğmesini kullanın.",
      "lib.section_title": "Duvar Kağıdı Kütüphanesi",
      "lib.count_one": "{n} öğe",
      "lib.count_other": "{n} öğe",
      "lib.active": "Etkin",
      "lib.assigned": "Atandı",
      "lib.assign": "Ata",
      "lib.click_assign": "{name} duvar kağıdını atamak için tıkla",
      "lib.remove_title": "Kütüphaneden kaldır",
      "lib.remove_aria": "{name} öğesini kaldır",
      "yt.title": "YouTube'dan İçe Aktar",
      "yt.exp_badge": "Deneysel Kırpıcı",
      "yt.desc": "HD videoları, Shorts içeriklerini veya klipleri doğrudan yerel kütüphanenize indirin.",
      "yt.checking": "{tool}: Kontrol ediliyor…",
      "yt.ready": "{tool}: Hazır",
      "yt.missing": "{tool}: Eksik",
      "yt.storage_one": "İndirilenler: {size} · {n} dosya",
      "yt.storage_other": "İndirilenler: {size} · {n} dosya",
      "yt.install_tools": "Araçları Kur (winget)",
      "yt.installing": "Kuruluyor…",
      "yt.winget_unavail": "winget Kullanılamıyor",
      "yt.update_ytdlp": "yt-dlp Güncelle",
      "yt.working": "Çalışıyor…",
      "yt.open_folder": "Klasörü Aç",
      "yt.refresh": "Yenile",
      "yt.tool_output": "Araç çıktısı",
      "yt.tool_running": "Araç komutu çalıştırılıyor…",
      "yt.hide": "Gizle",
      "yt.url_ph": "https://www.youtube.com/watch?v=... veya /clip/... veya /shorts/...",
      "yt.fetch": "Önizleme Getir",
      "yt.fetching": "Getiriliyor…",
      "yt.clip": "Klip",
      "yt.long_warn": "Bu video 2 dakikadan uzun. Disk alanından tasarruf etmek ve döngüleri akıcı tutmak için aşağıdaki Klip Kırpıcıyı açabilirsiniz.",
      "yt.enable_trim": "Kırpıcıyı Aç",
      "yt.quality": "Kalite / Çözünürlük",
      "yt.quality_auto": "Otomatik (Ekrana Göre)",
      "yt.custom_title": "Özel Başlık",
      "yt.custom_title_ph": "Video başlığını kullanmak için boş bırakın",
      "yt.include_audio": "Sesi Dahil Et",
      "yt.auto_apply": "Seçili Ekrana Otomatik Uygula",
      "yt.trimmer_title": "Klip Kırpıcı",
      "yt.experimental": "Deneysel",
      "yt.trim_start": "Başlangıç (DD:SS)",
      "yt.trim_end": "Bitiş (DD:SS)",
      "yt.preset_15": "İlk 15 sn",
      "yt.preset_30": "İlk 30 sn",
      "yt.preset_mid": "Ortadaki 20 sn",
      "yt.trim_invalid": "Geçersiz aralık",
      "yt.trim_disabled": "Kapalı",
      "yt.trim_clip_len": "{n} sn klip",
      "yt.crossfade_title": "Kesintisiz Döngü Geçişi",
      "yt.crossfade_sub": "Daha yumuşak bir döngü için klibin sonunu başıyla harmanlar.",
      "yt.fade_duration": "Geçiş Süresi",
      "yt.crossfade_note": "Kesintisiz döngü geçişi için <code>ffmpeg</code> gerekir.",
      "yt.download_btn": "İndir ve Kütüphaneye Ekle",
      "yt.downloading_btn": "İndiriliyor…",
      "yt.stage.idle": "Beklemede",
      "yt.stage.fetching": "Video akış bilgileri alınıyor…",
      "yt.stage.downloading": "Video indiriliyor…",
      "yt.stage.merging": "Ses ve video birleştiriliyor…",
      "yt.stage.crossfading": "Kesintisiz döngü geçişi oluşturuluyor…",
      "yt.stage.done": "Tamamlandı!",
      "yt.stage.cancelled": "İptal edildi",
      "yt.stage.error": "Hata",
      "yt.up_to_res": "{h}p'ye kadar",
      "yt.eta": "Kalan {eta}",
      "yt.default_title": "Başlıksız YouTube Videosu",
      "yt.default_meta": "YouTube Videosu",
      "yt.starting_import": "YouTube içe aktarımı başlatılıyor…",
      "yt.starting_winget": "winget kurulumu başlatılıyor…",
      "yt.checking_updates": "yt-dlp güncellemeleri denetleniyor…",
      "yt.meta_failed": "YouTube video bilgileri alınamadı.",
      "yt.toast_imported": "\"{title}\" kütüphaneye eklendi.",
      "yt.toast_paste_url": "Önce bir YouTube URL'si yapıştırın.",
      "yt.toast_invalid_trim": "Geçerli bir kırpma aralığı girin (Bitiş, Başlangıçtan büyük olmalı, ör. 00:00 - 00:25).",
      "perf.tel_title": "Canlı Telemetri",
      "perf.trim_btn": "RAM'i Optimize Et",
      "perf.trim_title": "Boşta kalan WebView2 bellek sayfalarını ve önbelleği temizle",
      "perf.hw_decode": "Donanım Çözümleme",
      "perf.cpu_decode": "CPU Yazılım",
      "perf.ram_label": "Wallpaperio RAM (Özel)",
      "perf.ram_measuring": "İşlem ağacı ölçülüyor…",
      "perf.ram_detail_one": "Çekirdek {core} MB · WebView2 {wv} MB · {n} işlem",
      "perf.ram_detail_other": "Çekirdek {core} MB · WebView2 {wv} MB · {n} işlem",
      "perf.gpu_mode_label": "Aktif GPU Çözümleme Modu",
      "perf.mode_sub": "Pencere görünürken 1.5 sn'de bir güncellenir",
      "perf.waiting_fps": "Ekran başına FPS bekleniyor…",
      "perf.cap_n": "Sınır {n}",
      "perf.cap_native": "Doğal",
      "perf.presets_title": "Performans Ön Ayarları",
      "perf.presets_desc": "Görsel akıcılık ile GPU, CPU ve pil tüketimi arasında denge kurun.",
      "perf.preset_low": "Düşük",
      "perf.preset_low_badge": "Eko",
      "perf.preset_low_specs": "15 FPS · %50 ölçek · Boşta öncelik",
      "perf.preset_low_desc": "En düşük GPU kullanımı; pilde çalışan dizüstü bilgisayarlar için idealdir.",
      "perf.preset_balanced": "Dengeli",
      "perf.preset_balanced_badge": "Varsayılan",
      "perf.preset_balanced_specs": "30 FPS · %75 ölçek · Normal Altı",
      "perf.preset_balanced_desc": "Günlük kullanım için keskin görüntü ve sessiz CPU/GPU kullanımı.",
      "perf.preset_high": "Yüksek",
      "perf.preset_high_badge": "Akıcı",
      "perf.preset_high_specs": "60 FPS · %100 ölçek · Normal Altı",
      "perf.preset_high_desc": "Tam doğal çözünürlük ve akıcı 60 FPS hareket.",
      "perf.preset_ultra": "Ultra",
      "perf.preset_ultra_badge": "Sınırsız",
      "perf.preset_ultra_specs": "Doğal Hz · %100 ölçek · Normal",
      "perf.preset_ultra_desc": "Otomatik güç duraklatmaları kapalı, sınırsız yenileme hızı.",
      "perf.rendering_title": "Görüntü İşleme",
      "perf.reset_all": "Tümüyle Sıfırla",
      "perf.target_display": "Hedef Ekran",
      "perf.all_displays": "Tüm Ekranlar",
      "perf.custom_override_suffix": " (özel ayar)",
      "perf.scope_all": "Tüm ekranlara uygulanır.",
      "perf.scope_all_ov_one": "Genel varsayılanlar ({n} ekranda özel ayar var). Bir ayarı değiştirmek tüm ekranlara uygular.",
      "perf.scope_all_ov_other": "Genel varsayılanlar ({n} ekranda özel ayar var). Bir ayarı değiştirmek tüm ekranlara uygular.",
      "perf.scope_custom": "{name} için özel ayar etkin.",
      "perf.scope_default": "{name} için Tüm Ekranlar varsayılanı kullanılıyor. Özelleştirmek için aşağıdan değiştirin.",
      "perf.selected_display": "Seçili ekran",
      "perf.fps_cap": "FPS Sınırı",
      "perf.fps_native": "Doğal / Sınırsız",
      "perf.res_scale": "Çözünürlük Ölçeği",
      "perf.video_gpu_mode": "Video GPU Modu",
      "perf.video_direct": "Doğrudan Donanım Katmanı (En Düşük GPU)",
      "perf.video_throttled": "Sınırlı Tuval (Video FPS ve Ölçek Sınırı)",
      "perf.global_engine": "Genel Motor (Tüm Ekranlar)",
      "perf.priority": "İşlem Önceliği",
      "perf.prio_idle": "Boşta (En düşük etki)",
      "perf.prio_below": "Normal Altı (Önerilen)",
      "perf.prio_normal": "Normal",
      "perf.hw_accel": "Donanım Hızlandırma",
      "perf.hw_accel_sub": "WebView2 çizimi için GPU kullanır (yeniden başlatmada uygulanır).",
      "perf.power_title": "Güç, Oturum ve Ses",
      "perf.pause_battery": "Pilde Duraklat",
      "perf.pause_battery_sub": "Şarjdan çıkarıldığında çizimi otomatik duraklat.",
      "perf.pause_saver": "Pil Tasarrufunda Duraklat",
      "perf.pause_saver_sub": "Windows Pil/Enerji Tasarrufu etkinken duraklat.",
      "perf.pause_lock": "Kilit / RDP'de Duraklat",
      "perf.pause_lock_sub": "Oturum kilitliyken veya uzak bağlantıda çözümlemeyi uyut.",
      "perf.mute_all": "Tüm Sesi Kapat",
      "perf.mute_all_sub": "Tüm ekranlar için ana sessize alma anahtarı.",
      "perf.global_vol": "Genel Ses Düzeyi",
      "perf.tips_title": "GPU Optimizasyon İpuçları",
      "perf.tip1": "<strong>Donanım Hızlandırma AÇIK + Doğrudan Donanım Katmanı</strong> GPU'nun özel video çözücüsünü kullanır (~%1–3 3B yük).",
      "perf.tip2": "4K/60 FPS bir video hâlâ fazla GPU kullanıyorsa <strong>Sınırlı Tuval</strong> seçeneğini kullanın — FPS ve çözünürlük ölçeğini doğrudan videoya uygular.",
      "perf.tip3": "<strong>Doğrudan Donanım Katmanı</strong> açık kaldığında Windows 11'de sıfır kopyalamalı video çözümleme korunur.",
      "perf.tip4": "Masaüstü uygulamalarla kaplandığında GPU kullanımını ~%0'a indirmek için Oyun Modunda <strong>Tam Ekran Pencereyi Duraklat</strong> ayarını açın.",
      "perf.tip5": "Oyun veya yapay zeka için GPU'nun %100'üne ihtiyacınız varsa <strong>Donanım Hızlandırmayı KAPATIN</strong> (yeniden başlatma gerekir).",
      "gm.hero_title": "Akıllı Oyun Modu",
      "gm.hero_desc": "GPU ve CPU alanı açmak için tam ekran oyunları ve ağır uygulamaları otomatik algılar.",
      "gm.policy_title": "Çoklu Ekran Politikası",
      "gm.policy_desc": "Bir oyun tam ekran çalışırken diğer ekranlarınızda ne olacağını seçin.",
      "gm.policy_per_mon": "Ekran Başına",
      "gm.badge_recommended": "Önerilen",
      "gm.policy_per_mon_desc": "Yalnızca tam ekran oyunun olduğu ekranı duraklat. <strong>Diğer ekranlarınız akıcı şekilde oynamaya devam etsin!</strong>",
      "gm.policy_pause_all": "Tüm Ekranları Duraklat",
      "gm.badge_max_fps": "Maks FPS",
      "gm.policy_pause_all_desc": "En yüksek rekabetçi performans için tüm ekranlardaki duvar kağıtlarını duraklat.",
      "gm.policy_always_run": "Her Zaman Çalıştır",
      "gm.badge_never_pause": "Hiç Duraklatma",
      "gm.policy_always_run_desc": "Tam ekran oyunlarda ve videolarda bile tüm duvar kağıtlarını sürekli oynat.",
      "gm.action_title": "Eylem ve Zamanlama",
      "gm.action_label": "Oyun/Uygulama Algılandığında",
      "gm.act_pause": "Duraklat (Anında dondurma, en hızlı devam)",
      "gm.act_hibernate": "Uyku Modu (En düşük bellek ve GPU)",
      "gm.act_mute": "Yalnızca Sesi Kapat (Oynatmaya devam et)",
      "gm.act_reduce": "FPS Hedefini Düşür",
      "gm.reduced_fps": "Düşürülmüş FPS Hedefi",
      "gm.poll": "Algılama Kontrol Aralığı",
      "gm.resume_delay": "Devam Etme Gecikmesi",
      "gm.triggers_title": "Algılama Tetikleyicileri",
      "gm.trig_fs": "Özel Tam Ekran",
      "gm.trig_fs_sub": "DirectX/Vulkan tam ekran oyunlarını algıla.",
      "gm.trig_borderless": "Çerçevesiz Pencere",
      "gm.trig_borderless_sub": "Ekranın tamamını kaplayan çerçevesiz pencereleri algıla.",
      "gm.trig_any": "Tüm Ekranları İzle",
      "gm.trig_any_sub": "Birincil ekranın yanında ikincil ekranları da izle.",
      "gm.trig_max": "Ekranı Kaplayan Pencerede Duraklat",
      "gm.trig_max_sub": "Chrome veya VS Code gibi bir uygulama ekranı kapladığında duraklat.",
      "gm.rules_title": "Uygulama Bazlı Kurallar",
      "gm.rules_desc": "Belirli işlemler için Oyun Modu davranışını geçersiz kılın (ör. OBS'yi her zaman yok say veya Blender'da uyut).",
      "gm.refresh_procs": "İşlemleri Yenile",
      "gm.pick_proc": "Çalışan işlem seç…",
      "gm.proc_input_ph": "Veya yazın: oyun.exe",
      "gm.add_rule": "Kural Ekle",
      "gm.th_proc": "İşlem Adı",
      "gm.th_behavior": "Davranış",
      "gm.th_actions": "Eylemler",
      "gm.no_rules": "Henüz uygulama bazlı kural eklenmedi.",
      "gm.toast_enter_proc": "Önce bir işlem adı girin veya seçin.",
      "gen.startup_title": "Başlangıç ve Sistem Tepsisi",
      "gen.language": "Dil / Language",
      "gen.always_run": "Her Zaman Çalıştır (Tepside Açık Kal)",
      "gen.always_run_sub": "Duvar kağıtlarını arka planda sürekli etkin tut.",
      "gen.start_win": "Windows ile Başlat",
      "gen.start_win_sub": "Oturum açtığınızda Wallpaperio'yu otomatik başlat.",
      "gen.start_min": "Tepside Küçültülmüş Başlat",
      "gen.start_min_sub": "Açılışta bildirim alanında sessizce başlat.",
      "gen.min_close": "Kapatırken Sistem Tepsisine Küçült",
      "gen.min_close_sub": "Bu pencereyi kapatmak duvar kağıtlarını çalışır halde tutar.",
      "gen.delete_dl": "Kütüphaneden kaldırırken indirilen dosyayı sil",
      "gen.delete_dl_sub": "İçe aktarılan YouTube duvar kağıtlarını silerken disk alanını otomatik boşalt.",
      "gen.diag_title": "Sistem Tanılama",
      "gen.diag_desktop": "Masaüstü Modu",
      "gen.diag_server": "Yerel Medya Sunucusu",
      "gen.diag_power": "Güç Durumu",
      "gen.diag_session": "Oturum Durumu",
      "gen.diag_crash": "Çökme Günlükleri",
      "gen.last_error": "Son Hata:",
      "gen.power_battery": "Pilde",
      "gen.power_ac": "Prize Takılı",
      "gen.power_saver": "Pil Tasarrufu",
      "gen.session_locked": "Kilitli / RDP",
      "gen.session_active": "Etkin Masaüstü",
      "gen.crash_none": "Yok",
      "gen.crash_none_title": "Kayıtlı çökme günlüğü yok",
      "gen.crash_avail_title": "Çökme günlükleri mevcut",
      "gen.crash_one": "{n} günlük",
      "gen.crash_other": "{n} günlük",
      "gen.btn_reattach": "Duvar Kağıtlarını Yeniden Bağla",
      "gen.btn_appdata": "AppData Klasörünü Aç",
      "gen.btn_crash": "Çökme Günlüklerini Aç",
      "gen.btn_exit": "Wallpaperio'dan Tamamen Çık",
      "upd.title": "Güncellemeler ve GitHub",
      "upd.default_desc": "Yeni sürümler için GitHub Releases'i kontrol edin.",
      "upd.checking_desc": "Yeni sürümler için GitHub Releases kontrol ediliyor…",
      "upd.check_btn": "Güncellemeleri Denetle",
      "upd.checking_btn": "Denetleniyor…",
      "upd.install_btn": "Güncellemeyi İndir ve Kur",
      "upd.installing_btn": "Kuruluyor…",
      "upd.installing_desc": "Güncelleme indiriliyor ve kuruluyor…",
      "upd.starting_dl": "Güncelleme indirmesi başlatılıyor…",
      "upd.install_failed": "Güncelleme kurulumu başarısız oldu.",
      "upd.installed_default": "Güncelleme kuruldu.",
      "upd.view_github": "GitHub'da Görüntüle",
      "upd.available": "Yeni sürüm mevcut: {latest} (kurulu: {cur}).",
      "upd.available_manual": "Yeni sürüm mevcut: {latest} (kurulu: {cur}). GitHub Releases'ten indirin.",
      "upd.up_to_date": "Güncelsiniz ({cur}).",
      "fb.card_title": "Geri Bildirim",
      "fb.card_badge": "GitHub ve Formspree",
      "fb.card_desc": "GitHub Issues veya geri bildirim formuyla hata bildirin, özellik önerin veya performans notlarınızı paylaşın.",
      "fb.badge_github": "GitHub Issues",
      "fb.badge_email": "Formspree",
      "fb.mode_github": "GitHub Issue",
      "fb.mode_email": "Doğrudan geri bildirim",
      "fb.category": "Kategori",
      "fb.cat_bug": "Hata",
      "fb.cat_feature": "Özellik",
      "fb.cat_perf": "Performans",
      "fb.cat_other": "Diğer",
      "fb.title_label": "Başlık",
      "fb.title_ph": "Kısa özet (ör. İkinci ekranda video takılıyor)",
      "fb.email_label": "E-posta Adresiniz",
      "fb.email_opt": "(yanıt için isteğe bağlı)",
      "fb.email_ph": "siz@ornek.com",
      "fb.attachment": "Ek Dosya",
      "fb.attach_btn": "Dosya Ekle",
      "fb.attach_crash": "En son çökme günlüğünü ekle",
      "fb.attach_crash_default": "En son çökme günlüğünü ekle",
      "fb.message": "Mesaj",
      "fb.message_ph": "Bir hata, fikir veya iyileştirme önerinizi paylaşın…",
      "fb.include_diag": "Sistem tanılamalarını ekle (ekranlar, RAM, masaüstü modu)",
      "fb.include_crash": "En son çökme günlüğü kesitini ekle",
      "fb.copy_report": "Raporu Kopyala",
      "fb.submit_github": "GitHub Issue Aç",
      "fb.submit_email": "Geri bildirim gönder",
      "fb.sending": "Gönderiliyor…",
      "fb.unconfigured": "Bu derlemede doğrudan e-posta gönderimi henüz yapılandırılmadı. Bunun yerine GitHub Issue veya Raporu Kopyala seçeneğini kullanın.",
      "fb.sent_ok": "Geri bildirim gönderildi. Teşekkürler!",
      "fb.send_failed": "Geri bildirim gönderilemedi.",
      "fb.warn_empty_msg": "Lütfen göndermeden önce bir mesaj yazın.",
      "fb.warn_bad_email": "Lütfen geçerli bir e-posta adresi girin veya boş bırakın.",
      "fb.copied_report": "Geri bildirim raporu panoya kopyalandı.",
      "fb.copied": "Panoya kopyalandı.",
      "fb.copy_failed": "Otomatik kopyalanamadı.",
      "fb.drop_url_ok": "Bırakılan web URL'si eklendi.",
      "fb.drop_local_hint": "Yerel dosyalar için Windows'un tam disk erişimi vermesi adına 'Yerel Dosya Ekle' düğmesini kullanın.",
      "fb.master_unmuted": "Ana ve ekran sesi açıldı.",
      "exit.title": "Wallpaperio'dan çıkılsın mı?",
      "exit.desc": "Bu işlem tüm ekranlardaki hareketli duvar kağıtlarını durduracak ve masaüstünüzü geri yükleyecektir.",
      "exit.confirm": "Tamamen Çık",
    },
  };

  function currentLang() {
    const raw = (appState.config && appState.config.general && appState.config.general.language) || "en";
    return String(raw).toLowerCase().startsWith("tr") ? "tr" : "en";
  }

  function t(key, vars = null) {
    const lang = currentLang();
    let str = (I18N[lang] && I18N[lang][key] !== undefined)
      ? I18N[lang][key]
      : (I18N.en[key] !== undefined ? I18N.en[key] : key);
    if (vars) {
      Object.keys(vars).forEach((k) => {
        str = str.replace(new RegExp(`\\{${k}\\}`, "g"), String(vars[k] ?? ""));
      });
    }
    return str;
  }

  function applyI18n() {
    const lang = currentLang();
    document.documentElement.lang = lang;
    document.title = t("app.doc_title");

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      el.innerHTML = t(el.dataset.i18nHtml);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      el.setAttribute("placeholder", t(el.dataset.i18nPlaceholder));
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      el.setAttribute("title", t(el.dataset.i18nTitle));
    });
    document.querySelectorAll("[data-i18n-aria-label]").forEach((el) => {
      el.setAttribute("aria-label", t(el.dataset.i18nAriaLabel));
    });

    const active = appState.activeTab || "library";
    const titleEl = $("page-title");
    const subEl = $("page-subtitle");
    if (titleEl) titleEl.textContent = t(`tab.${active}.title`);
    if (subEl) subEl.textContent = t(`tab.${active}.subtitle`);
  }

  const TOAST_EXACT_TR = {
    "Built-in shaders cannot be removed.": "Yerleşik gölgelendiriciler kaldırılamaz.",
    "Wallpaper removed from library.": "Duvar kağıdı kütüphaneden kaldırıldı.",
    "Wallpaper applied.": "Duvar kağıdı uygulandı.",
    "Master audio enabled so video sound can play.": "Video sesinin çalabilmesi için ana ses etkinleştirildi.",
    "Monitor layout mode updated.": "Ekran düzeni modu güncellendi.",
    "General settings saved.": "Genel ayarlar kaydedildi.",
    "Performance preset applied.": "Performans ön ayarı uygulandı.",
    "Global volume restored to 100%.": "Genel ses düzeyi %100'e geri alındı.",
    "Game Mode app rule added.": "Oyun Modu uygulama kuralı eklendi.",
    "Windows accent colors updated.": "Windows vurgu renkleri güncellendi.",
    "No color sample extracted yet.": "Henüz renk örneği alınmadı.",
    "Original Windows colors restored.": "Orijinal Windows renkleri geri yüklendi.",
    "yt-dlp is not installed yet. Click Install Tools first.": "yt-dlp henüz kurulu değil. Önce Araçları Kur'a tıklayın.",
    "A YouTube download is already running.": "Zaten bir YouTube indirmesi devam ediyor.",
    "yt-dlp is not installed. Click Install Tools first.": "yt-dlp kurulu değil. Önce Araçları Kur'a tıklayın.",
    "Cancelling YouTube download…": "YouTube indirmesi iptal ediliyor…",
    "Wallpapers re-attached to desktop.": "Duvar kağıtları masaüstüne yeniden bağlandı.",
    "No ready wallpaper host found to test audio.": "Sesi test etmek için hazır ekran bulunamadı.",
    "Opened pre-filled GitHub Issue in browser.": "Önceden doldurulmuş GitHub Issue tarayıcıda açıldı.",
    "Selected file does not exist.": "Seçilen dosya bulunamadı.",
    "Wallpaper added to library.": "Duvar kağıdı kütüphaneye eklendi.",
    "Audio output verified via native Windows mixer.": "Ses çıkışı yerel Windows karıştırıcısı üzerinden doğrulandı.",
    "Native Windows audio chime could not play.": "Yerel Windows test sesi çalınamadı.",
  };

  function translateToast(message) {
    const raw = String(message || "");
    if (currentLang() !== "tr") return raw;
    if (TOAST_EXACT_TR[raw]) return TOAST_EXACT_TR[raw];
    if (raw.startsWith("Update available: ")) {
      return `Yeni güncelleme mevcut: ${raw.slice("Update available: ".length)}`;
    }
    if (raw.startsWith("Memory optimized: ")) {
      return `Bellek optimize edildi: ${raw.slice("Memory optimized: ".length)}`;
    }
    if (raw.startsWith("YouTube wallpaper ready: ")) {
      return `YouTube duvar kağıdı hazır: ${raw.slice("YouTube wallpaper ready: ".length)}`;
    }
    if (raw.startsWith("Using WebView2 compatibility renderer on ")) {
      return `${raw.slice("Using WebView2 compatibility renderer on ".length)} üzerinde WebView2 uyumluluk motoru kullanılıyor.`;
    }
    if (raw.startsWith("Media error on ")) {
      return `Medya hatası: ${raw.slice("Media error on ".length)}`;
    }
    if (raw.startsWith("YouTube import: ")) {
      return `YouTube içe aktarma: ${raw.slice("YouTube import: ".length)}`;
    }
    if (raw.startsWith("Could not open link: ")) {
      return `Bağlantı açılamadı: ${raw.slice("Could not open link: ".length)}`;
    }
    if (raw.startsWith("Could not open GitHub Issue: ")) {
      return `GitHub Issue açılamadı: ${raw.slice("Could not open GitHub Issue: ".length)}`;
    }
    return raw;
  }

  const TAB_IDS = ["library", "performance", "game-mode", "general"];

  const appState = {
    connected: false,
    activeTab: "library",
    selectedMonitorId: null,
    perfRenderTarget: ALL_KEY,
    config: null,
    monitors: [],
    telemetry: null,
    diagnostics: null,
    youtubeTools: null,
    youtubeToolsLog: [],
    youtubeToolsRunning: false,
    youtubeConsoleOpen: false,
    youtubeMetadata: null,
    youtubeFetching: false,
    youtubeFetchError: null,
    youtubeProgress: {
      running: false,
      stage: "idle",
      percent: 0,
      speed: "",
      eta: "",
      message: "",
      wallpaper_id: null,
    },
    feedbackMode: null,
    dismissedVersion: null,
    feedbackAttachment: null,
    feedbackSending: false,
    feedbackStatus: null,
    updateChecking: false,
    updateInstalling: false,
    updateResult: null,
    updateInstallMessage: "",
    updateInstallError: false,
  };

  const thumbQueue = [];
  const thumbInFlight = new Set();
  const thumbFailed = new Set();
  const thumbVersionMap = new Map();
  let thumbWorkerActive = false;

  function thumbUrlFor(id) {
    const v = thumbVersionMap.get(id) || 1;
    return `/thumb?token=${encodeURIComponent(AUTH_TOKEN)}&id=${encodeURIComponent(id)}&v=${v}`;
  }

  function mediaUrlFor(path) {
    return `/media?token=${encodeURIComponent(AUTH_TOKEN)}&path=${encodeURIComponent(path)}`;
  }

  function extractAccentFromCanvas(canvas) {
    try {
      const ctx = canvas.getContext("2d", { willReadFrequently: true });
      const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
      let bestScore = -1;
      let best = [181, 204, 217];
      for (let i = 0; i < data.length; i += 64) {
        const r = data[i], g = data[i + 1], b = data[i + 2];
        const max = Math.max(r, g, b);
        const min = Math.min(r, g, b);
        const sat = max === 0 ? 0 : (max - min) / max;
        const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
        if (lum < 0.12 || lum > 0.88) continue;
        const score = sat * (1 - Math.abs(lum - 0.5));
        if (score > bestScore) {
          bestScore = score;
          best = [r, g, b];
        }
      }
      const hex = (n) => Math.max(0, Math.min(255, n)).toString(16).padStart(2, "0");
      return `#${hex(best[0])}${hex(best[1])}${hex(best[2])}`;
    } catch (_err) {
      return null;
    }
  }

  function drawCoverToThumb(src, sw, sh) {
    const cw = 320;
    const ch = 180;
    const canvas = document.createElement("canvas");
    canvas.width = cw;
    canvas.height = ch;
    const ctx = canvas.getContext("2d");
    ctx.fillStyle = "#070a12";
    ctx.fillRect(0, 0, cw, ch);
    const sr = sw / Math.max(1, sh);
    const cr = cw / ch;
    let dx = 0, dy = 0, dw = cw, dh = ch;
    if (sr > cr) { dh = ch; dw = ch * sr; dx = (cw - dw) * 0.5; }
    else { dw = cw; dh = cw / sr; dy = (ch - dh) * 0.5; }
    ctx.drawImage(src, dx, dy, dw, dh);
    const dataUrl = canvas.toDataURL("image/jpeg", 0.82);
    const accentHint = extractAccentFromCanvas(canvas);
    canvas.width = 0;
    canvas.height = 0;
    return { dataUrl, accentHint };
  }

  function captureThumbnailForItem(item) {
    return new Promise((resolve) => {
      if (!AUTH_TOKEN || !item || !item.source) {
        resolve(null);
        return;
      }
      const url = mediaUrlFor(item.source);
      let settled = false;
      const done = (result) => {
        if (settled) return;
        settled = true;
        clearTimeout(timeoutId);
        resolve(result);
      };
      const timeoutId = setTimeout(() => done(null), 6000);

      if (item.kind === "image" || item.kind === "animated_image") {
        const img = new Image();
        img.crossOrigin = "anonymous";
        img.onload = () => {
          try {
            done(drawCoverToThumb(img, img.naturalWidth, img.naturalHeight));
          } catch (_err) {
            done(null);
          }
        };
        img.onerror = () => done(null);
        img.src = url;
        return;
      }

      if (item.kind === "video") {
        const video = document.createElement("video");
        video.muted = true;
        video.playsInline = true;
        video.preload = "metadata";
        const cleanup = () => {
          video.onloadedmetadata = null;
          video.onseeked = null;
          video.onloadeddata = null;
          video.onerror = null;
          try {
            video.pause();
            video.removeAttribute("src");
            video.load();
          } catch (_err) {}
        };
        const grab = () => {
          try {
            if (video.videoWidth > 0 && video.videoHeight > 0) {
              const res = drawCoverToThumb(video, video.videoWidth, video.videoHeight);
              cleanup();
              done(res);
              return;
            }
          } catch (_err) {}
          cleanup();
          done(null);
        };
        video.onloadedmetadata = () => {
          const dur = Number.isFinite(video.duration) && video.duration > 0 ? video.duration : 0;
          if (dur > 0.25) {
            try {
              video.currentTime = Math.min(1.5, Math.max(0.1, dur * 0.15));
            } catch (_err) {
              grab();
            }
          } else {
            video.onloadeddata = grab;
          }
        };
        video.onseeked = grab;
        video.onerror = () => { cleanup(); done(null); };
        video.src = url;
        return;
      }

      done(null);
    });
  }

  function enqueueThumbnailCapture(item) {
    if (!item || !["video", "image", "animated_image"].includes(item.kind)) return;
    if (item.has_thumbnail || thumbInFlight.has(item.id) || thumbFailed.has(item.id)) return;
    if (thumbQueue.some((q) => q.id === item.id)) return;
    thumbQueue.push(item);
    processThumbQueue();
  }

  async function processThumbQueue() {
    if (thumbWorkerActive || !thumbQueue.length) return;
    thumbWorkerActive = true;
    while (thumbQueue.length) {
      const item = thumbQueue.shift();
      if (!item || item.has_thumbnail || thumbInFlight.has(item.id)) continue;
      thumbInFlight.add(item.id);
      const res = await captureThumbnailForItem(item);
      thumbInFlight.delete(item.id);
      if (res && res.dataUrl) {
        sendCommand({
          cmd: "save_thumbnail",
          id: item.id,
          data_url: res.dataUrl,
          accent_hint: res.accentHint || null,
        });
      } else {
        thumbFailed.add(item.id);
      }
    }
    thumbWorkerActive = false;
  }

  const timers = new Map();

  function debounce(key, fn, delayMs = 150) {
    if (timers.has(key)) clearTimeout(timers.get(key));
    timers.set(
      key,
      setTimeout(() => {
        timers.delete(key);
        fn();
      }, delayMs)
    );
  }

  function escapeHtml(value) {
    return String(value ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function $(id) {
    return document.getElementById(id);
  }

  function sendCommand(payload) {
    try {
      if (
        window.chrome &&
        window.chrome.webview &&
        typeof window.chrome.webview.postMessage === "function"
      ) {
        window.chrome.webview.postMessage(JSON.stringify(payload));
        return true;
      }
    } catch (_err) {
      // Fall through silently outside WebView2.
    }
    return false;
  }

  function updateSliderFill(el) {
    if (!el) return;
    const min = Number(el.min) || 0;
    const max = Number(el.max) || 100;
    const val = Number(el.value);
    const pct = max > min ? ((val - min) / (max - min)) * 100 : 0;
    el.style.setProperty("--pct", `${Math.max(0, Math.min(100, pct))}%`);
  }

  function showToast(message, level = "info") {
    const container = $("toast-container");
    if (!container) return;

    const el = document.createElement("div");
    el.className = `toast toast-${level}`;
    const dot = document.createElement("span");
    dot.className = "toast-dot";
    dot.setAttribute("aria-hidden", "true");
    const txt = document.createElement("span");
    txt.textContent = translateToast(message);
    el.append(dot, txt);
    el.addEventListener("click", () => el.remove());
    container.appendChild(el);

    while (container.children.length > 4) {
      container.firstElementChild.remove();
    }
    setTimeout(() => {
      if (el.parentNode) el.remove();
    }, 4200);
  }

  async function copyText(text, successMsg = null) {
    const okMsg = successMsg || t("fb.copied");
    const str = String(text ?? "");
    try {
      if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
        await navigator.clipboard.writeText(str);
        showToast(okMsg, "success");
        return;
      }
    } catch (_err) {
      // Fallback below.
    }
    try {
      const ta = document.createElement("textarea");
      ta.value = str;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      ta.remove();
      showToast(okMsg, "success");
    } catch (_err) {
      showToast(t("fb.copy_failed"), "warning");
    }
  }

  function switchTab(tabId) {
    if (!TAB_IDS.includes(tabId)) return;
    appState.activeTab = tabId;

    document.querySelectorAll(".nav-item").forEach((btn) => {
      const active = btn.dataset.tab === tabId;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-selected", active ? "true" : "false");
    });

    document.querySelectorAll(".tab-panel").forEach((panel) => {
      panel.hidden = panel.id !== `tab-${tabId}`;
    });

    $("page-title").textContent = t(`tab.${tabId}.title`);
    $("page-subtitle").textContent = t(`tab.${tabId}.subtitle`);
    $("content-scroll").scrollTop = 0;
  }

  function ensureSelectedMonitor() {
    if (!appState.monitors.length) {
      appState.selectedMonitorId = null;
      return;
    }
    if (appState.monitors.some((m) => m.id === appState.selectedMonitorId)) {
      return;
    }
    const primary = appState.monitors.find((m) => m.is_primary);
    appState.selectedMonitorId = (primary || appState.monitors[0]).id;
  }

  function activeTargetMonitorId() {
    const mode = appState.config ? appState.config.monitor_layout_mode : "per_monitor";
    if (mode === "span") return SPAN_KEY;
    if (mode === "duplicate") return ALL_KEY;
    ensureSelectedMonitor();
    return appState.selectedMonitorId || ALL_KEY;
  }

  function currentAssignment() {
    const cfg = appState.config;
    if (!cfg) {
      return {
        wallpaper_id: "builtin-aurora",
        fit: "cover",
        speed: 1.0,
        volume: 0,
        muted: true,
        ken_burns: true,
      };
    }
    const target = activeTargetMonitorId();
    const map = cfg.monitor_assignments || {};
    if (map[target]) return { ...map[target] };
    if (cfg.monitor_layout_mode === "per_monitor") {
      const mon = appState.monitors.find((m) => m.id === target);
      if (mon && mon.assignment) return { ...mon.assignment };
    }
    if (map[ALL_KEY]) return { ...map[ALL_KEY] };
    return {
      wallpaper_id: "builtin-aurora",
      fit: "cover",
      speed: 1.0,
      volume: 0,
      muted: true,
      ken_burns: true,
    };
  }

  function findWallpaper(id) {
    const list = (appState.config && appState.config.library) || [];
    return list.find((w) => w.id === id) || null;
  }

  function builtinSlug(item) {
    if (!item || item.kind !== "builtin") return "";
    let s = String(item.source || item.id || "").toLowerCase();
    if (s.startsWith("builtin://")) s = s.slice("builtin://".length);
    if (s.startsWith("builtin-")) s = s.slice("builtin-".length);
    return s;
  }

  function iconForKind(kind) {
    switch (kind) {
      case "video":
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="3" y="5" width="18" height="14" rx="2.5"/><path d="M10 9.2l5 2.8-5 2.8V9.2Z" fill="currentColor"/></svg>`;
      case "animated_image":
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="3" y="5" width="18" height="14" rx="2.5"/><path d="M8 14l2.8-3.4 2.5 2.8 2.2-2.2L17.5 14"/><circle cx="8.5" cy="9.2" r="1.1" fill="currentColor"/></svg>`;
      case "image":
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="3" y="4.5" width="18" height="15" rx="2.5"/><path d="M5.5 16.5l4.2-4.8 3.6 3.8 2.5-2.6 2.8 3.6"/><circle cx="8.5" cy="9.2" r="1.4"/></svg>`;
      case "html":
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5.5l-3 13"/></svg>`;
      case "web_url":
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5a13 13 0 0 1 0 17M12 3.5a13 13 0 0 0 0 17"/></svg>`;
      default:
        return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M12 3l2.5 6.5L21 12l-6.5 2.5L12 21l-2.5-6.5L3 12l6.5-2.5L12 3Z"/></svg>`;
    }
  }

  function renderTopbarStatus() {
    const pill = $("global-status-pill");
    const txt = $("global-status-text");
    const btnPause = $("btn-pause-all");
    const pauseLbl = $("pause-all-label");
    const pauseIcon = $("pause-all-icon");

    const allManuallyPaused =
      Boolean(appState.diagnostics && appState.diagnostics.manual_pause_all) ||
      (appState.monitors.length > 0 && appState.monitors.every((m) => m.manually_paused));
    pill.classList.remove("is-paused", "is-offline");

    if (!appState.connected && !appState.config) {
      pill.classList.add("is-offline");
      txt.textContent = t("topbar.connecting");
    } else if (allManuallyPaused) {
      pill.classList.add("is-paused");
      txt.textContent = t("topbar.paused_manually");
    } else if (appState.monitors.length) {
      const playing = appState.monitors.filter((m) => !m.run_state || m.run_state.state === "playing").length;
      const paused = appState.monitors.filter((m) => m.run_state && (m.run_state.state === "paused" || m.run_state.state === "hibernated")).length;
      if (paused === 0) {
        txt.textContent = t("topbar.playing_count", { count: playing });
      } else {
        pill.classList.add("is-paused");
        const reasonMon = appState.monitors.find((m) => m.run_state && m.run_state.state !== "playing");
        let reason = "";
        if (reasonMon && reasonMon.run_state && reasonMon.run_state.active_process) {
          reason = ` · ${reasonMon.run_state.active_process}`;
        } else if (reasonMon && (reasonMon.manually_paused || (reasonMon.run_state && reasonMon.run_state.reason === "Paused by User"))) {
          reason = t("topbar.reason_manual");
        }
        txt.textContent = t("topbar.playing_paused", { playing, paused, reason });
      }
    } else {
      txt.textContent = t("topbar.engine_active");
    }

    if (allManuallyPaused) {
      pauseLbl.textContent = t("topbar.resume_all");
      pauseIcon.innerHTML = `<path d="M6.5 4.2l10 5.8-10 5.8V4.2Z"/>`;
      btnPause.dataset.paused = "true";
    } else {
      pauseLbl.textContent = t("topbar.pause_all");
      pauseIcon.innerHTML = `<rect x="5" y="4" width="3.5" height="12" rx="1"/><rect x="11.5" y="4" width="3.5" height="12" rx="1"/>`;
      btnPause.dataset.paused = "false";
    }
  }

  function renderMonitorMap() {
    const stage = $("monitor-map");
    const monitors = appState.monitors || [];
    const mode = appState.config ? appState.config.monitor_layout_mode : "per_monitor";

    document.querySelectorAll("#layout-mode-group .seg-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.layout === mode);
    });

    const targetHint = $("target-hint");
    const selTitle = $("selected-monitor-title");
    const selSub = $("selected-monitor-subtitle");
    const selBadge = $("selected-monitor-badge");

    if (mode === "span") {
      targetHint.textContent = t("lib.span_hint");
      selTitle.textContent = t("lib.span_title");
      selSub.textContent = t("lib.span_sub");
      selBadge.textContent = t("lib.span_badge");
    } else if (mode === "duplicate") {
      targetHint.textContent = t("lib.dup_hint");
      selTitle.textContent = t("lib.dup_title");
      selSub.textContent = t("lib.dup_sub");
      selBadge.textContent = t("lib.dup_badge");
    } else {
      targetHint.textContent = t("lib.per_mon_hint");
      ensureSelectedMonitor();
      const mon = monitors.find((m) => m.id === appState.selectedMonitorId);
      selTitle.textContent = mon
        ? t("lib.display_title", { n: mon.index + 1, name: mon.friendly_name })
        : t("lib.sel_default_title");
      selSub.textContent = mon
        ? t("lib.mon_sub", {
            w: mon.width,
            h: mon.height,
            scale: mon.scale_percent,
            primary: mon.is_primary ? t("lib.primary_suffix") : "",
          })
        : t("lib.sel_default_sub");
      selBadge.textContent = mon && mon.is_primary ? t("lib.primary") : t("lib.layout_per_monitor");
    }

    if (!monitors.length) {
      stage.innerHTML = `<div class="monitor-empty">${escapeHtml(t("lib.no_displays"))}</div>`;
      return;
    }

    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const m of monitors) {
      minX = Math.min(minX, m.x);
      minY = Math.min(minY, m.y);
      maxX = Math.max(maxX, m.x + Math.max(320, m.width));
      maxY = Math.max(maxY, m.y + Math.max(200, m.height));
    }

    const totalW = Math.max(1, maxX - minX);
    const totalH = Math.max(1, maxY - minY);
    const stageW = Math.max(320, stage.clientWidth || 780);
    const stageH = Math.max(160, stage.clientHeight || 196);
    const padX = 28;
    const padY = 20;
    const scale = Math.min((stageW - padX * 2) / totalW, (stageH - padY * 2) / totalH);

    const drawW = totalW * scale;
    const drawH = totalH * scale;
    const offsetX = (stageW - drawW) * 0.5;
    const offsetY = (stageH - drawH) * 0.5;

    stage.innerHTML = "";
    monitors.forEach((m) => {
      const w = Math.max(106, m.width * scale - 6);
      const h = Math.max(82, m.height * scale - 6);
      const x = offsetX + (m.x - minX) * scale + 3;
      const y = offsetY + (m.y - minY) * scale + 3;

      const assign = (mode === "per_monitor" ? m.assignment : currentAssignment()) || {};
      const wp = findWallpaper(assign.wallpaper_id);
      const runState = m.run_state || { state: "playing", reason: t("state.playing"), active_process: null };
      const stateKey = runState.state || "playing";
      const stateLabel = t(`state.${stateKey}`);
      const tooltip = runState.active_process
        ? `${runState.reason || stateLabel} (${runState.active_process})`
        : runState.reason || stateLabel;

      const isManuallyPaused = Boolean(
        m.manually_paused || (appState.diagnostics && appState.diagnostics.manual_pause_all)
      );
      const showPauseBtn = mode === "per_monitor" || mode === "duplicate";
      const pauseBtnTitle = t(isManuallyPaused ? "lib.resume_display_n" : "lib.pause_display_n", { n: m.index + 1 });
      const pauseBtnIcon = isManuallyPaused
        ? `<svg viewBox="0 0 20 20" fill="currentColor" aria-hidden="true"><path d="M6.5 4.2l10 5.8-10 5.8V4.2Z"/></svg>`
        : `<svg viewBox="0 0 20 20" fill="currentColor" aria-hidden="true"><rect x="5" y="4" width="3.5" height="12" rx="1"/><rect x="11.5" y="4" width="3.5" height="12" rx="1"/></svg>`;

      const node = document.createElement("div");
      node.setAttribute("role", "button");
      node.tabIndex = 0;
      node.className = "monitor-node";
      node.dataset.monitorId = m.id;
      const isSelected = mode !== "per_monitor" || m.id === appState.selectedMonitorId;
      if (isSelected) node.classList.add("selected");

      node.style.left = `${Math.max(8, Math.min(stageW - w - 8, x))}px`;
      node.style.top = `${Math.max(8, Math.min(stageH - h - 8, y))}px`;
      node.style.width = `${w}px`;
      node.style.height = `${h}px`;
      node.style.setProperty("--mon-tint", (wp && wp.accent_hint) || "var(--accent)");
      node.title = `${m.friendly_name} — ${tooltip}`;

      node.innerHTML = `
        <div class="monitor-node-top">
          <span class="monitor-idx">${m.index + 1}</span>
          <div class="monitor-node-top-right">
            ${m.is_primary ? `<span class="badge badge-accent">${escapeHtml(t("lib.primary"))}</span>` : ""}
            ${
              showPauseBtn
                ? `<button type="button" class="monitor-pause-btn${isManuallyPaused ? " is-paused" : ""}" title="${escapeHtml(pauseBtnTitle)}" aria-label="${escapeHtml(pauseBtnTitle)}">${pauseBtnIcon}</button>`
                : ""
            }
          </div>
        </div>
        <div class="monitor-node-mid">
          <div class="monitor-name">${escapeHtml(m.friendly_name)}</div>
          <div class="monitor-res">${m.width}×${m.height} · ${m.scale_percent}%</div>
        </div>
        <div class="monitor-node-bot">
          <span class="monitor-wp-label">${escapeHtml(wp ? wp.name : "Aurora Borealis")}</span>
          <span class="state-pill state-${escapeHtml(stateKey)}" title="${escapeHtml(tooltip)}">${escapeHtml(stateLabel)}</span>
        </div>
      `;

      const selectMonitor = () => {
        appState.selectedMonitorId = m.id;
        renderMonitorMap();
        renderSelectedMonitorOptions();
        renderLibraryGrid();
      };

      node.addEventListener("click", selectMonitor);
      node.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          selectMonitor();
        }
      });

      const pauseBtn = node.querySelector(".monitor-pause-btn");
      if (pauseBtn) {
        pauseBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          sendCommand({
            cmd: "set_manual_pause_monitor",
            monitor_id: m.id,
            paused: !isManuallyPaused,
          });
        });
      }

      stage.appendChild(node);
    });
  }

  function renderSelectedMonitorOptions() {
    const a = currentAssignment();
    $("opt-fit").value = a.fit || "cover";
    $("opt-speed").value = String(a.speed ?? 1.0);
    $("opt-speed-val").textContent = `${Number(a.speed ?? 1.0).toFixed(2)}×`;
    updateSliderFill($("opt-speed"));

    $("opt-volume").value = String(a.volume ?? 0);
    $("opt-volume-val").textContent = `${Number(a.volume ?? 0)}%`;
    updateSliderFill($("opt-volume"));

    $("opt-muted").checked = a.muted !== undefined ? Boolean(a.muted) : false;
    $("opt-ken-burns").checked = a.ken_burns !== undefined ? Boolean(a.ken_burns) : true;

    const btnPauseMon = $("btn-pause-monitor");
    const lblPauseMon = $("pause-monitor-label");
    const iconPauseMon = $("pause-monitor-icon");
    if (btnPauseMon && lblPauseMon && iconPauseMon) {
      const mode = appState.config ? appState.config.monitor_layout_mode : "per_monitor";
      const manualPauseAll = Boolean(appState.diagnostics && appState.diagnostics.manual_pause_all);
      const pauseIconHtml = `<rect x="5" y="4" width="3.5" height="12" rx="1"/><rect x="11.5" y="4" width="3.5" height="12" rx="1"/>`;
      const playIconHtml = `<path d="M6.5 4.2l10 5.8-10 5.8V4.2Z"/>`;

      if (mode === "span") {
        btnPauseMon.disabled = false;
        btnPauseMon.dataset.monitorId = SPAN_KEY;
        btnPauseMon.dataset.paused = manualPauseAll ? "true" : "false";
        btnPauseMon.classList.toggle("btn-accent", manualPauseAll);
        btnPauseMon.classList.toggle("btn-secondary", !manualPauseAll);
        lblPauseMon.textContent = manualPauseAll ? t("lib.resume_span") : t("lib.pause_span");
        iconPauseMon.innerHTML = manualPauseAll ? playIconHtml : pauseIconHtml;
      } else {
        ensureSelectedMonitor();
        const mon = appState.monitors.find((m) => m.id === appState.selectedMonitorId);
        const isPaused = Boolean(mon && (mon.manually_paused || manualPauseAll));
        btnPauseMon.disabled = !mon;
        btnPauseMon.dataset.monitorId = mon ? mon.id : "";
        btnPauseMon.dataset.paused = isPaused ? "true" : "false";
        btnPauseMon.classList.toggle("btn-accent", isPaused);
        btnPauseMon.classList.toggle("btn-secondary", !isPaused);
        if (mode === "duplicate" && mon) {
          lblPauseMon.textContent = t(
            isPaused ? "lib.resume_display_n" : "lib.pause_display_n",
            { n: mon.index + 1 }
          );
        } else {
          lblPauseMon.textContent = isPaused ? t("lib.resume_display") : t("lib.pause_display");
        }
        iconPauseMon.innerHTML = isPaused ? playIconHtml : pauseIconHtml;
      }
    }

    const perf = (appState.config && appState.config.performance) || {};
    const masterMuted = Boolean(perf.mute_all_audio);
    const globalVol = Number(perf.global_volume ?? 100);
    const monMuted = Boolean($("opt-muted").checked);
    const monVol = Number($("opt-volume").value ?? 0);
    const masterSilenced = masterMuted || globalVol <= 0;
    const warnEl = $("master-mute-warning");
    if (warnEl) warnEl.hidden = !masterSilenced;

    const statusBadge = $("opt-audio-status");
    if (statusBadge) {
      statusBadge.className = "badge";
      if (masterMuted) {
        statusBadge.textContent = t("lib.audio_muted_master");
        statusBadge.classList.add("badge-warning");
      } else if (globalVol <= 0) {
        statusBadge.textContent = t("lib.audio_vol_zero_master");
        statusBadge.classList.add("badge-warning");
      } else if (monMuted) {
        statusBadge.textContent = t("lib.audio_muted_display");
        statusBadge.classList.add("badge-subtle");
      } else if (monVol <= 0) {
        statusBadge.textContent = t("lib.audio_vol_zero");
        statusBadge.classList.add("badge-subtle");
      } else {
        const eff = Math.max(1, Math.round((monVol * globalVol) / 100));
        statusBadge.textContent = t("lib.audio_sound_pct", { pct: eff });
        statusBadge.classList.add("badge-success");
      }
    }
  }

  function renderPlaylist(targetId, library, activeId) {
    const queue = appState.config?.playlists?.[targetId] || { ids: [], enabled: false, interval_secs: 300 };
    const ids = [...queue.ids];
    const save = (changes) => sendCommand({
      cmd: "set_playlist", target_monitor_id: targetId, playlist: { ...queue, ...changes }
    });
    const picker = $("playlist-picker");
    const selected = picker.value;
    const remaining = library.filter(item => !ids.includes(item.id));
    picker.replaceChildren(...remaining.map(item => new Option(item.name, item.id)));
    if (remaining.some(item => item.id === selected)) picker.value = selected;
    if (!remaining.length) picker.add(new Option(t("pl.full"), ""));
    picker.disabled = $("playlist-add").disabled = !remaining.length;
    $("playlist-add").onclick = () => save({ ids: [...ids, picker.value] });
    $("playlist-summary").textContent = ids.length < 2 ? t("pl.empty") : t("pl.summary", { n: ids.length });
    const toggle = $("playlist-enabled");
    toggle.checked = queue.enabled;
    toggle.disabled = $("playlist-next").disabled = ids.length < 2;
    toggle.onchange = () => save({ enabled: toggle.checked });
    $("playlist-next").onclick = () => sendCommand({ cmd: "next_wallpaper", target_monitor_id: targetId });

    const interval = $("playlist-interval");
    const times = new Set([10, 30, 60, 300, 900, 1800, 3600, queue.interval_secs]);
    interval.replaceChildren(...[...times].sort((a, b) => a - b).map(seconds => new Option(
      seconds % 60 ? t("pl.sec", { n: seconds }) : t("pl.min", { n: seconds / 60 }), seconds
    )));
    interval.value = String(queue.interval_secs);
    interval.onchange = () => save({ interval_secs: Number(interval.value) });

    const list = $("playlist-items");
    const offset = list.scrollTop;
    list.replaceChildren();
    ids.forEach((id, i) => {
      const row = document.createElement("li");
      const name = library.find(item => item.id === id)?.name || id;
      if (id === activeId) row.setAttribute("aria-current", "true");
      const label = document.createElement("span");
      label.className = "truncate";
      label.textContent = (i + 1) + ". " + name;
      row.append(label);
      for (const [symbol, title, delta] of [["↑", "pl.up", -1], ["↓", "pl.down", 1], ["×", "pl.remove", 0]]) {
        const button = document.createElement("button");
        button.className = "btn btn-sm btn-secondary";
        button.textContent = symbol;
        button.title = t(title);
        button.setAttribute("aria-label", t(title) + " · " + name);
        button.disabled = i + delta < 0 || i + delta >= ids.length;
        button.onclick = () => {
          const next = [...ids];
          next.splice(i, 1);
          if (delta) next.splice(i + delta, 0, id);
          save({ ids: next });
        };
        row.append(button);
      }
      list.append(row);
    });
    list.scrollTop = offset;
  }

  function renderLibraryGrid() {
    const grid = $("wallpaper-grid");
    const items = (appState.config && appState.config.library) || [];
    const activeWpId = currentAssignment().wallpaper_id;
    const targetId = activeTargetMonitorId();

    renderPlaylist(targetId, items, activeWpId);
    $("library-count").textContent = t(
      items.length === 1 ? "lib.count_one" : "lib.count_other",
      { n: items.length }
    );
    grid.innerHTML = "";

    items.forEach((item) => {
      const isActive = item.id === activeWpId;
      const card = document.createElement("article");
      card.className = `wp-card${isActive ? " is-active" : ""}`;

      const isBuiltin = item.kind === "builtin";
      const slug = builtinSlug(item);
      const hasThumb = !isBuiltin && Boolean(item.has_thumbnail) && Boolean(AUTH_TOKEN);
      const previewClass = isBuiltin
        ? `wp-preview preview-${slug || "aurora"}`
        : `wp-preview preview-custom${hasThumb ? " has-thumb" : ""}`;

      const previewInner = isBuiltin
        ? ""
        : hasThumb
        ? `<img class="wp-thumb" src="${escapeHtml(thumbUrlFor(item.id))}" alt="" loading="lazy" />`
        : iconForKind(item.kind);
      const tint = item.accent_hint || "#b5ccd9";

      if (!isBuiltin && !hasThumb) {
        enqueueThumbnailCapture(item);
      }

      card.dataset.wpId = item.id;

      card.innerHTML = `
        <div class="${escapeHtml(previewClass)}" style="--wp-tint: ${escapeHtml(tint)}" title="${escapeHtml(t("lib.click_assign", { name: item.name }))}">
          <div class="wp-preview-badges">
            <span class="wp-kind-badge">${escapeHtml(I18N[currentLang()][`kind.${item.kind}`] || item.kind)}</span>
            ${isActive ? `<span class="wp-active-badge">${escapeHtml(t("lib.active"))}</span>` : ""}
          </div>
          ${previewInner}
        </div>
        <div class="wp-body">
          <div class="wp-meta">
            <div class="wp-name" title="${escapeHtml(item.name)}">${escapeHtml(item.name)}</div>
            <div class="wp-source" title="${escapeHtml(item.source)}">${escapeHtml(item.source)}</div>
          </div>
          <div class="wp-actions">
            <button type="button" class="btn btn-sm ${isActive ? "btn-accent" : "btn-primary"} btn-assign">
              ${escapeHtml(isActive ? t("lib.assigned") : t("lib.assign"))}
            </button>
            ${
              isBuiltin
                ? ""
                : `<button type="button" class="btn btn-sm btn-danger btn-remove" title="${escapeHtml(t("lib.remove_title"))}" aria-label="${escapeHtml(t("lib.remove_aria", { name: item.name }))}">
                    <svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><path d="M5 6h10M8 6V4.5h4V6M6.5 6l.7 9.5h5.6L13.5 6"/></svg>
                  </button>`
            }
          </div>
        </div>
      `;

      const assignFn = () => {
        sendCommand({
          cmd: "assign_wallpaper",
          target_monitor_id: targetId,
          wallpaper_id: item.id,
        });
      };

      card.querySelector(".wp-preview").addEventListener("click", assignFn);
      card.querySelector(".btn-assign").addEventListener("click", assignFn);

      const removeBtn = card.querySelector(".btn-remove");
      if (removeBtn) {
        removeBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          sendCommand({ cmd: "remove_wallpaper", id: item.id });
        });
      }

      const thumbImg = card.querySelector(".wp-thumb");
      if (thumbImg) {
        thumbImg.addEventListener("error", () => {
          const prevEl = card.querySelector(".wp-preview");
          if (prevEl) {
            prevEl.classList.remove("has-thumb");
            thumbImg.remove();
            prevEl.insertAdjacentHTML("beforeend", iconForKind(item.kind));
          }
        });
      }

      grid.appendChild(card);
    });
  }

  function cloneMonitorOverrides(perf) {
    const src = (perf && perf.monitor_overrides) || {};
    const out = {};
    Object.keys(src).forEach((k) => {
      const o = src[k];
      if (!o || typeof o !== "object") return;
      const copy = {};
      if (o.fps_cap !== undefined && o.fps_cap !== null) copy.fps_cap = Number(o.fps_cap);
      if (o.resolution_scale !== undefined && o.resolution_scale !== null) {
        copy.resolution_scale = Number(o.resolution_scale);
      }
      if (o.video_power_mode !== undefined && o.video_power_mode !== null) {
        copy.video_power_mode = String(o.video_power_mode);
      }
      if (Object.keys(copy).length > 0) out[k] = copy;
    });
    return out;
  }

  function renderPerformance() {
    const perf = appState.config && appState.config.performance;
    if (!perf) return;

    document.querySelectorAll("#preset-grid .preset-card").forEach((card) => {
      card.classList.toggle("active", card.dataset.preset === perf.preset);
    });

    const mode = appState.config ? appState.config.monitor_layout_mode : "per_monitor";
    const monitors = appState.monitors || [];
    const overrides = cloneMonitorOverrides(perf);

    if (
      appState.perfRenderTarget !== ALL_KEY &&
      (mode === "span" || !monitors.some((m) => m.id === appState.perfRenderTarget))
    ) {
      appState.perfRenderTarget = ALL_KEY;
    }

    const targetGroup = $("perf-render-target");
    if (targetGroup) {
      targetGroup.innerHTML = "";
      const allBtn = document.createElement("button");
      allBtn.type = "button";
      allBtn.className = `pill-btn${appState.perfRenderTarget === ALL_KEY ? " active" : ""}`;
      allBtn.dataset.target = ALL_KEY;
      allBtn.textContent = t("perf.all_displays");
      allBtn.addEventListener("click", () => {
        appState.perfRenderTarget = ALL_KEY;
        renderPerformance();
      });
      targetGroup.appendChild(allBtn);

      if (mode !== "span") {
        monitors.forEach((m) => {
          const hasOv = Boolean(overrides[m.id] && Object.keys(overrides[m.id]).length > 0);
          const btn = document.createElement("button");
          btn.type = "button";
          btn.className = `pill-btn${appState.perfRenderTarget === m.id ? " active" : ""}`;
          btn.dataset.target = m.id;
          btn.title = `${m.friendly_name}${hasOv ? t("perf.custom_override_suffix") : ""}`;
          btn.innerHTML = `${escapeHtml(t("lib.display_n", { n: m.index + 1 }))}${hasOv ? `<span class="override-dot" aria-hidden="true"></span>` : ""}`;
          btn.addEventListener("click", () => {
            appState.perfRenderTarget = m.id;
            renderPerformance();
          });
          targetGroup.appendChild(btn);
        });
      }
    }

    const isAll = appState.perfRenderTarget === ALL_KEY;
    const targetOv = isAll ? {} : overrides[appState.perfRenderTarget] || {};
    const targetHasOv = !isAll && Object.keys(targetOv).length > 0;
    const overrideCount = monitors.filter((m) => overrides[m.id]).length;

    const scopeDesc = $("perf-render-scope-desc");
    if (scopeDesc) {
      if (isAll) {
        scopeDesc.textContent =
          overrideCount > 0
            ? t(overrideCount === 1 ? "perf.scope_all_ov_one" : "perf.scope_all_ov_other", { n: overrideCount })
            : t("perf.scope_all");
      } else {
        const mon = monitors.find((m) => m.id === appState.perfRenderTarget);
        const name = mon
          ? t("lib.display_title", { n: mon.index + 1, name: mon.friendly_name })
          : t("perf.selected_display");
        scopeDesc.textContent = targetHasOv
          ? t("perf.scope_custom", { name })
          : t("perf.scope_default", { name });
      }
    }

    const resetBtn = $("btn-perf-reset-override");
    if (resetBtn) {
      resetBtn.hidden = isAll || !targetHasOv;
    }

    const effectiveFps = targetOv.fps_cap !== undefined ? targetOv.fps_cap : perf.fps_cap;
    const effectiveScale =
      targetOv.resolution_scale !== undefined ? targetOv.resolution_scale : perf.resolution_scale;
    const effectiveVideoMode =
      targetOv.video_power_mode !== undefined
        ? targetOv.video_power_mode
        : perf.video_power_mode || "direct_overlay";

    document.querySelectorAll("#perf-fps-group .pill-btn").forEach((btn) => {
      btn.classList.toggle("active", Number(btn.dataset.fps) === Number(effectiveFps));
    });

    document.querySelectorAll("#perf-scale-group .pill-btn").forEach((btn) => {
      btn.classList.toggle("active", Number(btn.dataset.scale) === Number(effectiveScale));
    });

    $("perf-video-mode").value = effectiveVideoMode;
    $("perf-priority").value = perf.process_priority || "below_normal";
    $("perf-hw-accel").checked = Boolean(perf.hardware_acceleration);
    $("perf-pause-battery").checked = Boolean(perf.pause_on_battery);
    $("perf-pause-saver").checked = Boolean(perf.pause_on_power_saver);
    $("perf-pause-lock").checked = Boolean(perf.pause_on_lock_or_rdp);
    $("perf-mute-all").checked = Boolean(perf.mute_all_audio);

    $("perf-global-vol").value = String(perf.global_volume ?? 0);
    $("perf-global-vol-val").textContent = `${Number(perf.global_volume ?? 0)}%`;
    updateSliderFill($("perf-global-vol"));
  }

  function renderGameMode() {
    const gm = appState.config && appState.config.game_mode;
    if (!gm) return;

    $("gm-enabled").checked = Boolean(gm.enabled);

    document.querySelectorAll("#gm-policy-grid .policy-card").forEach((card) => {
      card.classList.toggle("active", card.dataset.policy === gm.multi_monitor_policy);
    });

    const action = gm.action || "pause";
    $("gm-action").value = action;
    $("gm-reduced-fps-field").style.opacity = action === "reduce_fps" ? "1" : "0.52";

    $("gm-reduced-fps").value = String(gm.reduced_fps ?? 10);
    $("gm-reduced-fps-val").textContent = `${Number(gm.reduced_fps ?? 10)} FPS`;
    updateSliderFill($("gm-reduced-fps"));

    $("gm-poll").value = String(gm.poll_interval_ms ?? 350);
    $("gm-poll-val").textContent = `${Number(gm.poll_interval_ms ?? 350)} ms`;
    updateSliderFill($("gm-poll"));

    $("gm-resume-delay").value = String(gm.resume_delay_ms ?? 500);
    $("gm-resume-delay-val").textContent = `${Number(gm.resume_delay_ms ?? 500)} ms`;
    updateSliderFill($("gm-resume-delay"));

    $("gm-detect-fs").checked = Boolean(gm.detect_fullscreen);
    $("gm-detect-borderless").checked = Boolean(gm.detect_borderless_windowed);
    $("gm-detect-any").checked = Boolean(gm.detect_any_monitor);
    $("gm-pause-max").checked = Boolean(gm.pause_on_maximized);

    // Populate running processes dropdown without clearing selection mid-interaction.
    const procSelect = $("rule-proc-select");
    const prevProc = procSelect.value;
    const procs = (appState.diagnostics && appState.diagnostics.running_processes) || [];
    if (document.activeElement !== procSelect) {
      procSelect.innerHTML = `<option value="">${escapeHtml(t("gm.pick_proc"))}</option>`;
      procs.forEach((p) => {
        const opt = document.createElement("option");
        opt.value = p;
        opt.textContent = p;
        procSelect.appendChild(opt);
      });
      if (prevProc && procs.includes(prevProc)) {
        procSelect.value = prevProc;
      }
    }

    // Per-app rules table.
    const tbody = $("rules-tbody");
    const rules = Array.isArray(gm.app_rules) ? gm.app_rules : [];
    if (!rules.length) {
      tbody.innerHTML = `<tr><td colspan="3" class="table-empty">${escapeHtml(t("gm.no_rules"))}</td></tr>`;
      return;
    }

    tbody.innerHTML = "";
    rules.forEach((r) => {
      const tr = document.createElement("tr");
      const badgeClass =
        r.rule === "ignore"
          ? "badge-success"
          : r.rule === "mute"
          ? "badge-accent"
          : r.rule === "hibernate"
          ? "badge-subtle"
          : "badge-warning";
      tr.innerHTML = `
        <td class="mono">${escapeHtml(r.process_name)}</td>
        <td><span class="badge ${badgeClass}">${escapeHtml(I18N[currentLang()][`rule.${r.rule}`] || r.rule)}</span></td>
        <td class="col-actions">
          <button type="button" class="btn btn-sm btn-danger">${escapeHtml(t("common.remove"))}</button>
        </td>
      `;
      tr.querySelector("button").addEventListener("click", () => {
        sendCommand({ cmd: "remove_app_rule", process_name: r.process_name });
      });
      tbody.appendChild(tr);
    });
  }

  function renderTelemetry(tel) {
    if (!tel) return;
    const mem = tel.memory || {};
    $("tel-ram-total").textContent = `${Number(mem.total_ram_mb ?? 0).toFixed(1)} MB`;
    const procs = Number(mem.process_count ?? 1);
    $("tel-ram-detail").textContent = t(
      procs === 1 ? "perf.ram_detail_one" : "perf.ram_detail_other",
      {
        core: Number(mem.core_ram_mb ?? 0).toFixed(1),
        wv: Number(mem.webview_ram_mb ?? 0).toFixed(1),
        n: procs,
      }
    );
    $("tel-gpu-mode").textContent = tel.gpu_decode_mode || "—";
    const hwBadge = $("tel-hw-badge");
    hwBadge.textContent = tel.hardware_acceleration ? t("perf.hw_decode") : t("perf.cpu_decode");
    hwBadge.className = `badge ${tel.hardware_acceleration ? "badge-success" : "badge-warning"}`;

    const perf = (appState.config && appState.config.performance) || {};

    const list = $("tel-monitors-list");
    const mons = Array.isArray(tel.monitors) ? tel.monitors : [];
    if (!mons.length) {
      list.innerHTML = `<span class="telemetry-sub">${escapeHtml(t("perf.waiting_fps"))}</span>`;
      return;
    }
    list.innerHTML = "";
    mons.forEach((m, idx) => {
      const chip = document.createElement("div");
      chip.className = "tel-mon-chip";
      const stateKey = m.state || "playing";
      const stateLabel = I18N[currentLang()][`state.${stateKey}`] || stateKey;
      const cap = m.fps_cap !== undefined ? Number(m.fps_cap) : Number(perf.fps_cap ?? 0);
      const monCapText = cap > 0 ? t("perf.cap_n", { n: cap }) : t("perf.cap_native");
      chip.innerHTML = `
        <strong>${escapeHtml(t("lib.display_n", { n: idx + 1 }))}</strong>
        <span class="tel-mon-fps">${Number(m.fps ?? 0).toFixed(1)} FPS</span>
        <span class="tel-mon-cap">${escapeHtml(monCapText)}</span>
        <span class="state-pill state-${escapeHtml(stateKey)}">${escapeHtml(stateLabel)}</span>
        <span class="tel-mon-res">${escapeHtml(m.resolution || "")}</span>
      `;
      list.appendChild(chip);
    });
  }

  // --- YouTube Importer Helpers & Renderers ---

  function parseTimeToSecs(str) {
    const raw = String(str ?? "").trim();
    if (!raw) return null;
    if (/^\d+(\.\d+)?$/.test(raw)) {
      const val = Number(raw);
      return Number.isFinite(val) && val >= 0 ? val : null;
    }
    const parts = raw.split(":").map((p) => p.trim());
    if (parts.length < 2 || parts.length > 3) return null;
    if (parts.some((p) => !/^\d+(\.\d+)?$/.test(p))) return null;
    let total = 0;
    for (const part of parts) {
      total = total * 60 + Number(part);
    }
    return Number.isFinite(total) && total >= 0 ? total : null;
  }

  function formatSecs(secs) {
    if (!Number.isFinite(secs) || secs < 0) return "00:00";
    const whole = Math.floor(secs);
    const h = Math.floor(whole / 3600);
    const m = Math.floor((whole % 3600) / 60);
    const s = whole % 60;
    if (h > 0) {
      return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
    }
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }

  function formatBytesMb(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n <= 0) return "0.0 MB";
    if (n >= 1024 * 1024 * 1024) {
      return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    }
    return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  }

  function isSafeHttpUrl(url) {
    try {
      const parsed = new URL(String(url ?? ""));
      return parsed.protocol === "https:" || parsed.protocol === "http:";
    } catch (_err) {
      return false;
    }
  }

  function updateYoutubeTrimUi() {
    const enabled = Boolean($("yt-trim-enabled").checked);
    const wrap = $("yt-trim-controls");
    const startEl = $("yt-trim-start");
    const endEl = $("yt-trim-end");
    const durPill = $("yt-trim-duration");
    const presetIds = ["yt-preset-15", "yt-preset-30", "yt-preset-mid"];

    wrap.classList.toggle("is-disabled", !enabled);
    startEl.disabled = !enabled;
    endEl.disabled = !enabled;
    presetIds.forEach((id) => {
      $(id).disabled = !enabled;
    });

    const startSecs = parseTimeToSecs(startEl.value);
    const endSecs = parseTimeToSecs(endEl.value);
    if (startSecs === null || endSecs === null || endSecs <= startSecs) {
      durPill.textContent = enabled ? t("yt.trim_invalid") : t("yt.trim_disabled");
      durPill.style.color = enabled ? "var(--danger)" : "";
    } else {
      const clipLen = Math.round((endSecs - startSecs) * 10) / 10;
      durPill.textContent = t("yt.trim_clip_len", { n: clipLen });
      durPill.style.color = "";
    }

    const meta = appState.youtubeMetadata;
    const longWarn = $("yt-long-warn");
    const isLong = Boolean(meta && Number(meta.duration_secs) > 120);
    longWarn.hidden = !(isLong && !enabled);
  }

  function renderYoutubeTools() {
    const tools = appState.youtubeTools;
    const chipYtdlp = $("yt-chip-ytdlp");
    const chipFfmpeg = $("yt-chip-ffmpeg");
    const storagePill = $("yt-storage-pill");
    const btnInstall = $("btn-yt-install");
    const btnUpdate = $("btn-yt-update");
    const btnCheck = $("btn-yt-check");
    const consoleWrap = $("yt-tools-console");
    const consoleStatus = $("yt-tools-status");
    const consoleLog = $("yt-tools-log");
    const xfNote = $("yt-crossfade-note");
    const xfToggle = $("yt-crossfade-enabled");
    const xfSlider = $("yt-crossfade-secs");

    if (!tools) {
      chipYtdlp.className = "badge badge-subtle yt-tool-chip";
      chipYtdlp.textContent = t("yt.checking", { tool: "yt-dlp" });
      chipFfmpeg.className = "badge badge-subtle yt-tool-chip";
      chipFfmpeg.textContent = t("yt.checking", { tool: "ffmpeg" });
      storagePill.textContent = t("yt.storage_other", { size: "0.0 MB", n: 0 });
      btnInstall.hidden = true;
      btnUpdate.hidden = true;
      xfNote.hidden = true;
      return;
    }

    const ytdlpOk = Boolean(tools.yt_dlp_found);
    const ffmpegOk = Boolean(tools.ffmpeg_found);
    const busy = Boolean(tools.tools_busy || appState.youtubeToolsRunning);
    const wingetOk = Boolean(tools.winget_available);

    chipYtdlp.className = `badge yt-tool-chip ${ytdlpOk ? "badge-success" : "badge-danger"}`;
    chipYtdlp.textContent = t(ytdlpOk ? "yt.ready" : "yt.missing", { tool: "yt-dlp" });
    chipYtdlp.title = tools.yt_dlp_path || t(ytdlpOk ? "yt.ready" : "yt.missing", { tool: "yt-dlp" });

    chipFfmpeg.className = `badge yt-tool-chip ${ffmpegOk ? "badge-success" : "badge-warning"}`;
    chipFfmpeg.textContent = t(ffmpegOk ? "yt.ready" : "yt.missing", { tool: "ffmpeg" });
    chipFfmpeg.title = tools.ffmpeg_path || t(ffmpegOk ? "yt.ready" : "yt.missing", { tool: "ffmpeg" });

    const fileCount = Number(tools.downloads_count ?? 0);
    storagePill.textContent = t(
      fileCount === 1 ? "yt.storage_one" : "yt.storage_other",
      { size: formatBytesMb(tools.downloads_bytes), n: fileCount }
    );
    if (tools.downloads_dir) storagePill.title = tools.downloads_dir;

    const missingAny = !ytdlpOk || !ffmpegOk;
    btnInstall.hidden = !missingAny;
    btnInstall.disabled = busy || !wingetOk;
    btnInstall.textContent = busy
      ? t("yt.installing")
      : wingetOk
      ? t("yt.install_tools")
      : t("yt.winget_unavail");

    btnUpdate.hidden = !ytdlpOk;
    btnUpdate.disabled = busy;
    btnUpdate.textContent = busy ? t("yt.working") : t("yt.update_ytdlp");

    btnCheck.disabled = busy;

    xfNote.hidden = ffmpegOk;
    xfSlider.disabled = !xfToggle.checked || !ffmpegOk;

    if (busy) {
      appState.youtubeConsoleOpen = true;
    }
    consoleWrap.hidden = !appState.youtubeConsoleOpen;
    consoleStatus.textContent = busy ? t("yt.tool_running") : t("yt.tool_output");
    consoleLog.textContent = appState.youtubeToolsLog.join("\n");
    if (appState.youtubeConsoleOpen) {
      consoleLog.scrollTop = consoleLog.scrollHeight;
    }

    renderYoutubeProgress();
  }

  function renderYoutubeMetadata() {
    const fetchBtn = $("btn-yt-fetch");
    const errEl = $("yt-fetch-error");
    const card = $("yt-preview-card");
    const thumb = $("yt-prev-thumb");
    const clipBadge = $("yt-prev-clip-badge");
    const titleEl = $("yt-prev-title");
    const metaEl = $("yt-prev-meta");

    fetchBtn.disabled = Boolean(appState.youtubeFetching);
    fetchBtn.textContent = appState.youtubeFetching ? t("yt.fetching") : t("yt.fetch");

    if (appState.youtubeFetchError) {
      errEl.hidden = false;
      errEl.textContent = String(appState.youtubeFetchError);
    } else {
      errEl.hidden = true;
      errEl.textContent = "";
    }

    const meta = appState.youtubeMetadata;
    if (!meta) {
      card.hidden = true;
      updateYoutubeTrimUi();
      return;
    }

    card.hidden = false;
    titleEl.textContent = String(meta.title || t("yt.default_title"));
    const parts = [];
    if (meta.uploader) parts.push(String(meta.uploader));
    if (Number.isFinite(Number(meta.duration_secs)) && Number(meta.duration_secs) > 0) {
      parts.push(formatSecs(Number(meta.duration_secs)));
    }
    if (Array.isArray(meta.available_heights) && meta.available_heights.length) {
      const maxH = Math.max(...meta.available_heights.map(Number).filter(Number.isFinite));
      if (maxH > 0) parts.push(t("yt.up_to_res", { h: maxH }));
    }
    metaEl.textContent = parts.join(" · ") || t("yt.default_meta");
    clipBadge.hidden = !meta.is_clip;

    if (meta.thumbnail_url && isSafeHttpUrl(meta.thumbnail_url)) {
      thumb.src = meta.thumbnail_url;
      thumb.hidden = false;
    } else {
      thumb.removeAttribute("src");
      thumb.hidden = true;
    }

    updateYoutubeTrimUi();
  }

  function renderYoutubeProgress() {
    const p = appState.youtubeProgress || { running: false, stage: "idle", percent: 0, speed: "", eta: "", message: "" };
    const wrap = $("yt-progress-wrap");
    const stageEl = $("yt-progress-stage");
    const pctEl = $("yt-progress-pct");
    const fillEl = $("yt-progress-fill");
    const detailEl = $("yt-progress-detail");
    const btnDownload = $("btn-yt-download");
    const btnCancel = $("btn-yt-cancel");

    const running = Boolean(p.running);
    const stage = String(p.stage || "idle");
    const pct = Math.max(0, Math.min(100, Number(p.percent) || 0));
    const ytdlpReady = !appState.youtubeTools || Boolean(appState.youtubeTools.yt_dlp_found);

    btnDownload.disabled = running || !ytdlpReady;
    btnDownload.textContent = running ? t("yt.downloading_btn") : t("yt.download_btn");
    btnCancel.hidden = !running;

    if (stage === "idle" && !running && !p.message) {
      wrap.hidden = true;
      wrap.classList.remove("is-done", "is-error", "is-cancelled");
      return;
    }

    wrap.hidden = false;
    wrap.classList.toggle("is-done", stage === "done");
    wrap.classList.toggle("is-error", stage === "error");
    wrap.classList.toggle("is-cancelled", stage === "cancelled");

    stageEl.textContent = I18N[currentLang()][`yt.stage.${stage}`] || stage;
    pctEl.textContent = `${Math.round(pct)}%`;
    fillEl.style.width = `${pct}%`;

    const details = [];
    if (p.speed) details.push(String(p.speed));
    if (p.eta) details.push(t("yt.eta", { eta: p.eta }));
    if (p.message) details.push(String(p.message));
    detailEl.textContent = details.join(" · ");
  }

  function formatFileSize(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n <= 0) return "0 B";
    if (n < 1024) return `${Math.round(n)} B`;
    if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
    return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  }

  function formatVersionTag(version) {
    const raw = String(version || "0.2.2").trim();
    return raw.startsWith("v") || raw.startsWith("V") ? `v${raw.slice(1)}` : `v${raw}`;
  }

  function buildDiagnosticsText() {
    const d = appState.diagnostics || {};
    const t = appState.telemetry || {};
    const mem = t.memory || {};
    const version = formatVersionTag(d.app_version || "0.2.2");
    const pwr = d.power_on_battery ? "On Battery" : "AC Power";
    const powerStr = d.power_saver_active ? `${pwr} · Power Saver` : pwr;
    const sessionStr = d.session_locked ? "Locked / RDP" : "Active Desktop";
    const monLines = (appState.monitors || []).map(
      (m) => `  - Display ${m.index + 1}: ${m.friendly_name} (${m.width}x${m.height} @ ${m.scale_percent}%${m.is_primary ? ", Primary" : ""})`
    );
    const lines = [
      `### System Diagnostics`,
      `- **Version:** ${version}`,
      `- **Desktop Mode:** ${d.desktop_mode || "—"}`,
      `- **RAM Usage:** ${mem.total_ram_mb !== undefined ? `${Number(mem.total_ram_mb).toFixed(1)} MB` : "—"}`,
      `- **GPU Decode Mode:** ${t.gpu_decode_mode || "—"}`,
      `- **Power:** ${powerStr}`,
      `- **Session:** ${sessionStr}`,
      `- **Monitors:** ${appState.monitors.length}`,
      ...monLines,
    ];
    if (Number(d.crash_log_count || 0) > 0) {
      lines.push(`- **Crash Logs:** ${d.crash_log_count} (latest: ${d.latest_crash_log || "see crash_logs folder"})`);
    }
    return lines.join("\n");
  }

  function renderFeedbackMode() {
    if ((!appState.feedbackMode || !appState.diagnostics?.feedback_direct_configured) && appState.diagnostics) {
      appState.feedbackMode = appState.diagnostics.feedback_direct_configured ? "email" : "github";
    }
    const mode = appState.feedbackMode === "email" ? "email" : "github";
    const isGithub = mode === "github";
    const d = appState.diagnostics || {};
    const hasCrashLogs = Number(d.crash_log_count || 0) > 0;
    const directConfigured = Boolean(d.feedback_direct_configured);

    document.querySelectorAll("#fb-mode-group .seg-btn").forEach((btn) => {
      btn.hidden = btn.dataset.mode === "email" && !directConfigured;
      btn.disabled = appState.feedbackSending;
      btn.classList.toggle("active", btn.dataset.mode === mode);
    });

    const badge = $("fb-mode-badge");
    if (badge) {
      badge.textContent = isGithub ? t("fb.badge_github") : t("fb.badge_email");
      badge.className = `badge ${isGithub ? "badge-accent" : directConfigured ? "badge-success" : "badge-subtle"}`;
    }

    const githubFields = $("fb-github-fields");
    const emailFields = $("fb-email-fields");
    if (githubFields) githubFields.hidden = !isGithub;
    if (emailFields) emailFields.hidden = isGithub;

    const crashSnippetWrap = $("fb-include-crash-wrap");
    const crashSnippetChk = $("fb-include-crash");
    if (crashSnippetWrap) {
      crashSnippetWrap.hidden = !(isGithub && hasCrashLogs);
      if (crashSnippetChk && !hasCrashLogs) crashSnippetChk.checked = false;
    }

    $("fb-upload-fields").hidden = !d.feedback_uploads;
    $("fb-message").disabled = appState.feedbackSending;
    const attachCrashWrap = $("fb-attach-crash-wrap");
    attachCrashWrap.hidden = !d.feedback_uploads;
    const attachCrashChk = $("fb-attach-crash");
    if (attachCrashChk && attachCrashWrap) {
      attachCrashChk.disabled = !hasCrashLogs;
      attachCrashWrap.classList.toggle("is-disabled", !hasCrashLogs);
      if (!hasCrashLogs) attachCrashChk.checked = false;
      attachCrashWrap.title = hasCrashLogs
        ? d.latest_crash_log || t("fb.attach_crash_default")
        : t("gen.crash_none_title");
    }

    const attachPill = $("fb-attachment-pill");
    const attachName = $("fb-attachment-name");
    if (attachPill && attachName) {
      const att = appState.feedbackAttachment;
      if (att && att.path) {
        attachPill.hidden = false;
        const sizeLabel = att.size_bytes ? ` (${formatFileSize(att.size_bytes)})` : "";
        attachName.textContent = `${att.name || att.path}${sizeLabel}`;
        attachPill.title = att.path;
      } else {
        attachPill.hidden = true;
        attachName.textContent = "";
      }
    }

    const statusEl = $("fb-direct-status");
    if (statusEl) {
      const st = appState.feedbackStatus;
      if (isGithub) {
        statusEl.hidden = true;
        statusEl.textContent = "";
        statusEl.className = "fb-status-msg";
      } else if (st && st.text) {
        statusEl.hidden = false;
        statusEl.textContent = st.text;
        const lvl = st.level === "success" ? "is-success" : st.level === "error" ? "is-error" : st.level === "warning" ? "is-warning" : "";
        statusEl.className = `fb-status-msg${lvl ? ` ${lvl}` : ""}`;
      } else if (appState.diagnostics && !directConfigured) {
        statusEl.hidden = false;
        statusEl.textContent = t("fb.unconfigured");
        statusEl.className = "fb-status-msg is-warning";
      } else {
        statusEl.hidden = true;
        statusEl.textContent = "";
        statusEl.className = "fb-status-msg";
      }
    }

    const submitBtn = $("btn-fb-submit");
    if (submitBtn) {
      if (isGithub) {
        submitBtn.textContent = t("fb.submit_github");
        submitBtn.disabled = false;
      } else {
        submitBtn.textContent = appState.feedbackSending ? t("fb.sending") : t("fb.submit_email");
        submitBtn.disabled = Boolean(appState.feedbackSending);
      }
    }
  }

  function renderUpdates() {
    const d = appState.diagnostics || {};
    const curVer = formatVersionTag(d.app_version || "0.2.2");
    const sideVer = $("sidebar-version");
    const updVer = $("upd-current-version");
    if (sideVer) sideVer.textContent = curVer;
    if (updVer) updVer.textContent = curVer;

    const statusEl = $("upd-status-text");
    const notesEl = $("upd-notes");
    const btnCheck = $("btn-check-updates");
    const btnInstall = $("btn-install-update");
    const r = appState.updateResult;
    $("update-banner").hidden = !r?.update_available || appState.updateInstalling ||
      appState.dismissedVersion === r.latest_version;
    $("banner-version").textContent = r?.update_available
      ? t("upd.banner", { version: formatVersionTag(r.latest_version) }) : "";

    if (btnCheck) {
      btnCheck.disabled = Boolean(appState.updateChecking || appState.updateInstalling);
      btnCheck.textContent = appState.updateChecking ? t("upd.checking_btn") : t("upd.check_btn");
    }

    if (statusEl) statusEl.className = "card-desc";

    if (appState.updateInstalling) {
      if (statusEl) statusEl.textContent = appState.updateInstallMessage || t("upd.installing_desc");
      if (btnInstall) {
        btnInstall.hidden = false;
        btnInstall.disabled = true;
        btnInstall.textContent = t("upd.installing_btn");
      }
      return;
    }

    if (appState.updateChecking) {
      if (statusEl) statusEl.textContent = t("upd.checking_desc");
      if (notesEl) notesEl.hidden = true;
      if (btnInstall) btnInstall.hidden = true;
      return;
    }

    if (appState.updateInstallError && appState.updateInstallMessage) {
      if (statusEl) {
        statusEl.textContent = appState.updateInstallMessage;
        statusEl.classList.add("is-error");
      }
    } else if (!r) {
      if (statusEl) statusEl.textContent = t("upd.default_desc");
      if (notesEl) {
        notesEl.hidden = true;
        notesEl.textContent = "";
      }
      if (btnInstall) btnInstall.hidden = true;
      return;
    } else if (r.error) {
      if (statusEl) {
        statusEl.textContent = String(r.error);
        statusEl.classList.add("is-error");
      }
      if (notesEl) {
        notesEl.hidden = true;
        notesEl.textContent = "";
      }
      if (btnInstall) btnInstall.hidden = true;
      return;
    } else if (r.update_available) {
      const latestTag = formatVersionTag(r.latest_version || "");
      const displayCur = formatVersionTag(r.current_version || d.app_version || "0.2.2");
      if (statusEl) {
        statusEl.textContent = r.download_url
          ? t("upd.available", { latest: latestTag, cur: displayCur })
          : t("upd.available_manual", { latest: latestTag, cur: displayCur });
      }
      if (notesEl) {
        const notes = String(r.release_notes || "").trim();
        notesEl.hidden = !notes;
        notesEl.textContent = notes;
      }
      if (btnInstall) {
        btnInstall.hidden = !r.download_url;
        btnInstall.disabled = false;
        btnInstall.textContent = t("upd.install_btn");
      }
      return;
    } else {
      const displayCur = formatVersionTag(r.current_version || d.app_version || "0.2.2");
      if (statusEl) {
        statusEl.textContent = t("upd.up_to_date", { cur: displayCur });
        statusEl.classList.add("is-success");
      }
      if (notesEl) {
        notesEl.hidden = true;
        notesEl.textContent = "";
      }
      if (btnInstall) btnInstall.hidden = true;
      return;
    }

    if (r && r.update_available && r.download_url && btnInstall) {
      btnInstall.hidden = false;
      btnInstall.disabled = false;
      btnInstall.textContent = t("upd.install_btn");
    } else if (btnInstall) {
      btnInstall.hidden = true;
    }
  }

  function renderGeneral() {
    const gen = appState.config && appState.config.general;
    if (gen) {
      const langSel = $("gen-language");
      if (langSel) langSel.value = currentLang();
      $("gen-always-run").checked = Boolean(gen.always_run_mode);
      $("gen-start-win").checked = Boolean(gen.start_with_windows);
      $("gen-start-min").checked = Boolean(gen.start_minimized);
      $("gen-min-close").checked = Boolean(gen.minimize_to_tray_on_close);
      $("gen-delete-dl").checked = gen.delete_downloaded_file_on_remove !== undefined
        ? Boolean(gen.delete_downloaded_file_on_remove)
        : true;
    }

    const d = appState.diagnostics;
    if (d) {
      $("diag-desktop-mode").textContent = d.desktop_mode || "—";
      $("diag-server-port").textContent = d.server_port ? `127.0.0.1:${d.server_port}` : "—";
      const pwr = d.power_on_battery ? t("gen.power_battery") : t("gen.power_ac");
      $("diag-power").textContent = d.power_saver_active ? `${pwr} · ${t("gen.power_saver")}` : pwr;
      $("diag-session").textContent = d.session_locked ? t("gen.session_locked") : t("gen.session_active");

      const errWrap = $("diag-last-error");
      if (d.last_error) {
        errWrap.hidden = false;
        $("diag-last-error-text").textContent = d.last_error;
      } else {
        errWrap.hidden = true;
      }

      const crashEl = $("diag-crash-logs");
      if (crashEl) {
        const count = Number(d.crash_log_count || 0);
        if (count > 0) {
          const latest = d.latest_crash_log ? ` · ${d.latest_crash_log}` : "";
          crashEl.textContent = `${t(count === 1 ? "gen.crash_one" : "gen.crash_other", { n: count })}${latest}`;
          crashEl.title = d.latest_crash_log || t("gen.crash_avail_title");
        } else {
          crashEl.textContent = t("gen.crash_none");
          crashEl.title = t("gen.crash_none_title");
        }
      }
    }

    renderUpdates();
    renderFeedbackMode();
  }

  function renderAll() {
    applyI18n();
    renderTopbarStatus();
    renderMonitorMap();
    renderSelectedMonitorOptions();
    renderLibraryGrid();
    renderYoutubeTools();
    renderYoutubeMetadata();
    renderYoutubeProgress();
    renderPerformance();
    renderGameMode();
    renderTelemetry(appState.telemetry);
    renderGeneral();
  }

  // --- Command Builders ---
  function emitMonitorOptions() {
    const cur = currentAssignment();
    const options = {
      wallpaper_id: cur.wallpaper_id || "builtin-aurora",
      fit: $("opt-fit").value,
      speed: Number($("opt-speed").value),
      volume: Math.round(Number($("opt-volume").value)),
      muted: $("opt-muted").checked,
      ken_burns: $("opt-ken-burns").checked,
    };
    sendCommand({
      cmd: "update_monitor_options",
      monitor_id: activeTargetMonitorId(),
      options,
    });
  }

  function emitPerformance(changedField = null) {
    const perf = (appState.config && appState.config.performance) || {};
    const activeFpsBtn = document.querySelector("#perf-fps-group .pill-btn.active");
    const activeScaleBtn = document.querySelector("#perf-scale-group .pill-btn.active");
    const activePresetCard = document.querySelector("#preset-grid .preset-card.active");

    const uiFps = activeFpsBtn ? Number(activeFpsBtn.dataset.fps) : perf.fps_cap ?? 30;
    const uiScale = activeScaleBtn ? Number(activeScaleBtn.dataset.scale) : perf.resolution_scale ?? 75;
    const uiVideoMode = $("perf-video-mode").value || "direct_overlay";

    const target = appState.perfRenderTarget || ALL_KEY;
    const monitor_overrides = cloneMonitorOverrides(perf);
    let globalFps = perf.fps_cap ?? 30;
    let globalScale = perf.resolution_scale ?? 75;
    let globalVideoMode = perf.video_power_mode || "direct_overlay";

    if (target === ALL_KEY) {
      if (changedField === "fps_cap") {
        globalFps = uiFps;
        Object.keys(monitor_overrides).forEach((k) => {
          delete monitor_overrides[k].fps_cap;
          if (!Object.keys(monitor_overrides[k]).length) delete monitor_overrides[k];
        });
      } else if (changedField === "resolution_scale") {
        globalScale = uiScale;
        Object.keys(monitor_overrides).forEach((k) => {
          delete monitor_overrides[k].resolution_scale;
          if (!Object.keys(monitor_overrides[k]).length) delete monitor_overrides[k];
        });
      } else if (changedField === "video_power_mode") {
        globalVideoMode = uiVideoMode;
        Object.keys(monitor_overrides).forEach((k) => {
          delete monitor_overrides[k].video_power_mode;
          if (!Object.keys(monitor_overrides[k]).length) delete monitor_overrides[k];
        });
      } else if (changedField === null) {
        globalFps = uiFps;
        globalScale = uiScale;
        globalVideoMode = uiVideoMode;
      }
    } else if (
      changedField === "fps_cap" ||
      changedField === "resolution_scale" ||
      changedField === "video_power_mode"
    ) {
      const entry = monitor_overrides[target] ? { ...monitor_overrides[target] } : {};
      if (changedField === "fps_cap") entry.fps_cap = uiFps;
      if (changedField === "resolution_scale") entry.resolution_scale = uiScale;
      if (changedField === "video_power_mode") entry.video_power_mode = uiVideoMode;
      monitor_overrides[target] = entry;
    }

    const performance = {
      preset: activePresetCard ? activePresetCard.dataset.preset : perf.preset || "balanced",
      fps_cap: globalFps,
      resolution_scale: globalScale,
      video_power_mode: globalVideoMode,
      hardware_acceleration: $("perf-hw-accel").checked,
      process_priority: $("perf-priority").value,
      pause_on_battery: $("perf-pause-battery").checked,
      pause_on_power_saver: $("perf-pause-saver").checked,
      pause_on_lock_or_rdp: $("perf-pause-lock").checked,
      mute_all_audio: $("perf-mute-all").checked,
      global_volume: Math.round(Number($("perf-global-vol").value)),
      monitor_overrides,
    };

    if (appState.config) appState.config.performance = performance;
    sendCommand({ cmd: "update_performance", performance });
  }

  function emitGameMode() {
    const gm = (appState.config && appState.config.game_mode) || {};
    const activePolicy = document.querySelector("#gm-policy-grid .policy-card.active");
    const game_mode = {
      enabled: $("gm-enabled").checked,
      multi_monitor_policy: activePolicy ? activePolicy.dataset.policy : gm.multi_monitor_policy || "per_monitor",
      action: $("gm-action").value,
      detect_fullscreen: $("gm-detect-fs").checked,
      detect_borderless_windowed: $("gm-detect-borderless").checked,
      detect_any_monitor: $("gm-detect-any").checked,
      pause_on_maximized: $("gm-pause-max").checked,
      poll_interval_ms: Math.round(Number($("gm-poll").value)),
      resume_delay_ms: Math.round(Number($("gm-resume-delay").value)),
      reduced_fps: Math.round(Number($("gm-reduced-fps").value)),
      app_rules: Array.isArray(gm.app_rules) ? gm.app_rules : [],
    };
    if (appState.config) appState.config.game_mode = game_mode;
    sendCommand({ cmd: "update_game_mode", game_mode });
  }

  function emitGeneral() {
    const gen = (appState.config && appState.config.general) || {};
    const general = {
      start_with_windows: $("gen-start-win").checked,
      start_minimized: $("gen-start-min").checked,
      minimize_to_tray_on_close: $("gen-min-close").checked,
      always_run_mode: $("gen-always-run").checked,
      delete_downloaded_file_on_remove: $("gen-delete-dl").checked,
      language: $("gen-language") ? $("gen-language").value : (gen.language || "en"),
    };
    if (appState.config) appState.config.general = general;
    sendCommand({ cmd: "update_general", general });
  }

  // --- Event Binding ---
  function bindEvents() {
    // Navigation tabs.
    document.querySelectorAll(".nav-item").forEach((btn) => {
      btn.addEventListener("click", () => switchTab(btn.dataset.tab));
    });

    // Topbar actions.
    $("btn-pause-all").addEventListener("click", () => {
      const currentlyPaused = $("btn-pause-all").dataset.paused === "true";
      sendCommand({ cmd: "set_manual_pause_all", paused: !currentlyPaused });
    });

    $("btn-topbar-reattach").addEventListener("click", () => {
      sendCommand({ cmd: "reattach_wallpapers" });
    });

    // Layout mode switcher.
    document.querySelectorAll("#layout-mode-group .seg-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        sendCommand({ cmd: "set_layout_mode", mode: btn.dataset.layout });
      });
    });

    // Selected monitor options.
    $("opt-fit").addEventListener("change", emitMonitorOptions);
    $("opt-muted").addEventListener("change", () => {
      if (!$("opt-muted").checked && Number($("opt-volume").value) <= 0) {
        $("opt-volume").value = "70";
        $("opt-volume-val").textContent = "70%";
        updateSliderFill($("opt-volume"));
      }
      emitMonitorOptions();
    });
    $("opt-ken-burns").addEventListener("change", emitMonitorOptions);

    $("opt-speed").addEventListener("input", () => {
      $("opt-speed-val").textContent = `${Number($("opt-speed").value).toFixed(2)}×`;
      updateSliderFill($("opt-speed"));
      debounce("opt-speed", emitMonitorOptions, 140);
    });

    $("opt-volume").addEventListener("input", () => {
      const vol = Math.round(Number($("opt-volume").value));
      if (vol > 0 && $("opt-muted").checked) {
        $("opt-muted").checked = false;
      }
      $("opt-volume-val").textContent = `${vol}%`;
      updateSliderFill($("opt-volume"));
      debounce("opt-volume", emitMonitorOptions, 120);
    });

    $("btn-pause-monitor").addEventListener("click", () => {
      const btn = $("btn-pause-monitor");
      const monitorId = btn.dataset.monitorId;
      if (!monitorId) return;
      const currentlyPaused = btn.dataset.paused === "true";
      sendCommand({
        cmd: "set_manual_pause_monitor",
        monitor_id: monitorId,
        paused: !currentlyPaused,
      });
    });

    $("btn-test-audio").addEventListener("click", () => {
      sendCommand({ cmd: "test_audio", monitor_id: activeTargetMonitorId() });
    });

    // Library add sources.
    $("btn-pick-media").addEventListener("click", () => {
      sendCommand({ cmd: "pick_media_file" });
    });

    $("form-add-url").addEventListener("submit", (e) => {
      e.preventDefault();
      const source = $("input-web-url").value.trim();
      const name = $("input-web-name").value.trim();
      if (!source) return;
      sendCommand({
        cmd: "add_wallpaper_source",
        source,
        name: name || null,
        kind: null,
      });
      $("input-web-url").value = "";
      $("input-web-name").value = "";
    });

    // Drag & drop notice on Library dropzone (handles URL drops directly too).
    const dropzone = $("library-dropzone");
    ["dragenter", "dragover"].forEach((evtName) => {
      dropzone.addEventListener(evtName, (e) => {
        e.preventDefault();
        dropzone.classList.add("is-dragover");
      });
    });
    ["dragleave", "drop"].forEach((evtName) => {
      dropzone.addEventListener(evtName, () => dropzone.classList.remove("is-dragover"));
    });
    dropzone.addEventListener("drop", (e) => {
      e.preventDefault();
      const uri = e.dataTransfer ? (e.dataTransfer.getData("text/uri-list") || e.dataTransfer.getData("text/plain") || "").trim() : "";
      if (uri && (uri.startsWith("http://") || uri.startsWith("https://"))) {
        sendCommand({ cmd: "add_wallpaper_source", source: uri, name: null, kind: "web_url" });
        showToast(t("fb.drop_url_ok"), "success");
      } else {
        showToast(t("fb.drop_local_hint"), "info");
      }
    });

    // YouTube importer controls.
    $("btn-yt-install").addEventListener("click", () => {
      appState.youtubeConsoleOpen = true;
      appState.youtubeToolsRunning = true;
      appState.youtubeToolsLog = [t("yt.starting_winget")];
      renderYoutubeTools();
      sendCommand({ cmd: "youtube_install_tools" });
    });

    $("btn-yt-update").addEventListener("click", () => {
      appState.youtubeConsoleOpen = true;
      appState.youtubeToolsRunning = true;
      appState.youtubeToolsLog = [t("yt.checking_updates")];
      renderYoutubeTools();
      sendCommand({ cmd: "youtube_update_yt_dlp" });
    });

    $("btn-yt-open-downloads").addEventListener("click", () => {
      sendCommand({ cmd: "open_downloads_folder" });
    });

    $("btn-yt-check").addEventListener("click", () => {
      sendCommand({ cmd: "youtube_check_tools" });
    });

    $("btn-yt-console-close").addEventListener("click", () => {
      appState.youtubeConsoleOpen = false;
      renderYoutubeTools();
    });

    $("yt-prev-thumb").addEventListener("error", () => {
      $("yt-prev-thumb").hidden = true;
    });

    $("form-yt-fetch").addEventListener("submit", (e) => {
      e.preventDefault();
      const url = $("yt-url-input").value.trim();
      if (!url) return;
      appState.youtubeFetching = true;
      appState.youtubeFetchError = null;
      renderYoutubeMetadata();
      sendCommand({ cmd: "youtube_fetch_metadata", url });
    });

    $("btn-yt-enable-trim").addEventListener("click", () => {
      $("yt-trim-enabled").checked = true;
      updateYoutubeTrimUi();
    });

    $("yt-trim-enabled").addEventListener("change", updateYoutubeTrimUi);
    $("yt-trim-start").addEventListener("input", updateYoutubeTrimUi);
    $("yt-trim-end").addEventListener("input", updateYoutubeTrimUi);

    $("yt-preset-15").addEventListener("click", () => {
      const dur = appState.youtubeMetadata && Number(appState.youtubeMetadata.duration_secs);
      const end = dur && dur > 0 ? Math.min(15, dur) : 15;
      $("yt-trim-start").value = formatSecs(0);
      $("yt-trim-end").value = formatSecs(end);
      updateYoutubeTrimUi();
    });

    $("yt-preset-30").addEventListener("click", () => {
      const dur = appState.youtubeMetadata && Number(appState.youtubeMetadata.duration_secs);
      const end = dur && dur > 0 ? Math.min(30, dur) : 30;
      $("yt-trim-start").value = formatSecs(0);
      $("yt-trim-end").value = formatSecs(end);
      updateYoutubeTrimUi();
    });

    $("yt-preset-mid").addEventListener("click", () => {
      const dur = appState.youtubeMetadata && Number(appState.youtubeMetadata.duration_secs);
      if (dur && dur > 20) {
        const start = Math.max(0, Math.floor((dur - 20) / 2));
        $("yt-trim-start").value = formatSecs(start);
        $("yt-trim-end").value = formatSecs(start + 20);
      } else if (dur && dur > 0) {
        $("yt-trim-start").value = formatSecs(0);
        $("yt-trim-end").value = formatSecs(dur);
      } else {
        $("yt-trim-start").value = formatSecs(10);
        $("yt-trim-end").value = formatSecs(30);
      }
      updateYoutubeTrimUi();
    });

    $("yt-crossfade-enabled").addEventListener("change", () => {
      const ffmpegOk = !appState.youtubeTools || Boolean(appState.youtubeTools.ffmpeg_found);
      $("yt-crossfade-secs").disabled = !$("yt-crossfade-enabled").checked || !ffmpegOk;
    });

    $("yt-crossfade-secs").addEventListener("input", () => {
      $("yt-crossfade-val").textContent = `${Number($("yt-crossfade-secs").value).toFixed(1)} s`;
      updateSliderFill($("yt-crossfade-secs"));
    });

    $("btn-yt-download").addEventListener("click", () => {
      const url = $("yt-url-input").value.trim() || (appState.youtubeMetadata && appState.youtubeMetadata.url) || "";
      if (!url) {
        showToast(t("yt.toast_paste_url"), "warning");
        $("yt-url-input").focus();
        return;
      }

      const trimEnabled = $("yt-trim-enabled").checked;
      let startSecs = null;
      let endSecs = null;
      if (trimEnabled) {
        startSecs = parseTimeToSecs($("yt-trim-start").value);
        endSecs = parseTimeToSecs($("yt-trim-end").value);
        if (startSecs === null || endSecs === null || endSecs <= startSecs) {
          showToast(t("yt.toast_invalid_trim"), "warning");
          return;
        }
      }

      const ffmpegOk = !appState.youtubeTools || Boolean(appState.youtubeTools.ffmpeg_found);
      const customName = $("yt-custom-name").value.trim();

      const request = {
        url,
        max_height: Number($("yt-quality").value) || 0,
        include_audio: $("yt-include-audio").checked,
        trim_enabled: trimEnabled,
        start_secs: startSecs,
        end_secs: endSecs,
        loop_crossfade: $("yt-crossfade-enabled").checked && ffmpegOk,
        crossfade_secs: Number($("yt-crossfade-secs").value) || 1.0,
        auto_assign_monitor_id: $("yt-auto-apply").checked ? activeTargetMonitorId() : null,
        custom_name: customName || null,
      };

      appState.youtubeProgress = {
        running: true,
        stage: "fetching",
        percent: 2,
        speed: "",
        eta: "",
        message: t("yt.starting_import"),
        wallpaper_id: null,
      };
      renderYoutubeProgress();
      sendCommand({ cmd: "youtube_start_download", request });
    });

    $("btn-yt-cancel").addEventListener("click", () => {
      sendCommand({ cmd: "youtube_cancel_download" });
    });

    // Performance tab.
    $("btn-trim-memory").addEventListener("click", () => {
      sendCommand({ cmd: "trim_memory" });
    });

    document.querySelectorAll("#preset-grid .preset-card").forEach((card) => {
      card.addEventListener("click", () => {
        sendCommand({ cmd: "apply_performance_preset", preset: card.dataset.preset });
      });
    });

    $("btn-perf-reset-override").addEventListener("click", () => {
      const target = appState.perfRenderTarget;
      if (!target || target === ALL_KEY || !appState.config) return;
      const perf = appState.config.performance || {};
      const monitor_overrides = cloneMonitorOverrides(perf);
      delete monitor_overrides[target];
      const performance = {
        ...perf,
        monitor_overrides,
      };
      appState.config.performance = performance;
      sendCommand({ cmd: "update_performance", performance });
    });

    document.querySelectorAll("#perf-fps-group .pill-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("#perf-fps-group .pill-btn").forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        emitPerformance("fps_cap");
      });
    });

    document.querySelectorAll("#perf-scale-group .pill-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("#perf-scale-group .pill-btn").forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
        emitPerformance("resolution_scale");
      });
    });

    $("btn-unmute-master").addEventListener("click", () => {
      const perf = (appState.config && appState.config.performance) || {};
      $("perf-mute-all").checked = false;
      if (Number(perf.global_volume ?? 0) <= 0) {
        $("perf-global-vol").value = "100";
        $("perf-global-vol-val").textContent = "100%";
        updateSliderFill($("perf-global-vol"));
      }
      emitPerformance("audio");

      $("opt-muted").checked = false;
      if (Number($("opt-volume").value) <= 0) {
        $("opt-volume").value = "70";
        $("opt-volume-val").textContent = "70%";
        updateSliderFill($("opt-volume"));
      }
      emitMonitorOptions();
      showToast(t("fb.master_unmuted"), "success");
    });

    ["perf-video-mode", "perf-priority", "perf-hw-accel", "perf-pause-battery", "perf-pause-saver", "perf-pause-lock", "perf-mute-all"].forEach((id) => {
      $(id).addEventListener("change", () => {
        if (id === "perf-mute-all" && !$("perf-mute-all").checked && Number($("perf-global-vol").value) <= 0) {
          $("perf-global-vol").value = "100";
          $("perf-global-vol-val").textContent = "100%";
          updateSliderFill($("perf-global-vol"));
        }
        emitPerformance(id === "perf-video-mode" ? "video_power_mode" : "global");
      });
    });

    $("perf-global-vol").addEventListener("input", () => {
      const vol = Math.round(Number($("perf-global-vol").value));
      if (vol > 0 && $("perf-mute-all").checked) {
        $("perf-mute-all").checked = false;
      }
      $("perf-global-vol-val").textContent = `${vol}%`;
      updateSliderFill($("perf-global-vol"));
      debounce("perf-global-vol", () => emitPerformance("audio"), 140);
    });

    // Game Mode tab.
    $("gm-enabled").addEventListener("change", () => {
      emitGameMode();
    });

    document.querySelectorAll("#gm-policy-grid .policy-card").forEach((card) => {
      card.addEventListener("click", () => {
        document.querySelectorAll("#gm-policy-grid .policy-card").forEach((c) => c.classList.remove("active"));
        card.classList.add("active");
        emitGameMode();
      });
    });

    $("gm-action").addEventListener("change", () => {
      $("gm-reduced-fps-field").style.opacity = $("gm-action").value === "reduce_fps" ? "1" : "0.52";
      emitGameMode();
    });

    ["gm-detect-fs", "gm-detect-borderless", "gm-detect-any", "gm-pause-max"].forEach((id) => {
      $(id).addEventListener("change", emitGameMode);
    });

    $("gm-reduced-fps").addEventListener("input", () => {
      $("gm-reduced-fps-val").textContent = `${Math.round(Number($("gm-reduced-fps").value))} FPS`;
      updateSliderFill($("gm-reduced-fps"));
      debounce("gm-reduced-fps", emitGameMode, 150);
    });

    $("gm-poll").addEventListener("input", () => {
      $("gm-poll-val").textContent = `${Math.round(Number($("gm-poll").value))} ms`;
      updateSliderFill($("gm-poll"));
      debounce("gm-poll", emitGameMode, 150);
    });

    $("gm-resume-delay").addEventListener("input", () => {
      $("gm-resume-delay-val").textContent = `${Math.round(Number($("gm-resume-delay").value))} ms`;
      updateSliderFill($("gm-resume-delay"));
      debounce("gm-resume-delay", emitGameMode, 150);
    });

    $("btn-refresh-procs").addEventListener("click", () => {
      sendCommand({ cmd: "refresh_processes" });
    });

    $("rule-proc-select").addEventListener("change", () => {
      if ($("rule-proc-select").value) {
        $("rule-proc-input").value = $("rule-proc-select").value;
      }
    });

    $("form-add-rule").addEventListener("submit", (e) => {
      e.preventDefault();
      const proc = ($("rule-proc-input").value || $("rule-proc-select").value || "").trim();
      if (!proc) {
        showToast(t("gm.toast_enter_proc"), "warning");
        return;
      }
      sendCommand({
        cmd: "add_app_rule",
        rule: {
          process_name: proc,
          rule: $("rule-action-select").value,
        },
      });
      $("rule-proc-input").value = "";
      $("rule-proc-select").value = "";
    });

    // General tab.
    const langSel = $("gen-language");
    if (langSel) {
      langSel.addEventListener("change", () => {
        if (appState.config && appState.config.general) {
          appState.config.general.language = langSel.value;
        }
        applyI18n();
        renderAll();
        emitGeneral();
      });
    }
    ["gen-always-run", "gen-start-win", "gen-start-min", "gen-min-close", "gen-delete-dl"].forEach((id) => {
      $(id).addEventListener("change", emitGeneral);
    });
    $("btn-gen-reattach").addEventListener("click", () => sendCommand({ cmd: "reattach_wallpapers" }));
    $("btn-gen-appdata").addEventListener("click", () => sendCommand({ cmd: "open_app_data_folder" }));
    $("btn-gen-crash-logs").addEventListener("click", () => sendCommand({ cmd: "open_crash_logs_folder" }));

    $("banner-review").addEventListener("click", () => {
      switchTab("general");
      $("upd-current-version").closest(".card").scrollIntoView({ block: "center" });
    });
    $("banner-dismiss").addEventListener("click", () => {
      appState.dismissedVersion = appState.updateResult?.latest_version;
      renderUpdates();
    });

    // Updates & GitHub card.
    $("btn-check-updates").addEventListener("click", () => {
      appState.updateChecking = true;
      appState.updateInstallError = false;
      appState.updateInstallMessage = "";
      renderUpdates();
      sendCommand({ cmd: "check_for_updates" });
    });

    $("btn-install-update").addEventListener("click", () => {
      const r = appState.updateResult;
      if (!r || !r.download_url) return;
      appState.updateInstalling = true;
      appState.updateInstallError = false;
      appState.updateInstallMessage = t("upd.starting_dl");
      renderUpdates();
      sendCommand({
        cmd: "install_update",
        download_url: r.download_url,
        tag_name: r.latest_version || "",
      });
    });

    $("btn-open-github").addEventListener("click", () => {
      const d = appState.diagnostics || {};
      const r = appState.updateResult;
      const url = (r && r.update_available && r.release_url)
        ? r.release_url
        : d.github_repo_url || "https://github.com/ralyx/wallpaperio";
      sendCommand({ cmd: "open_external_url", url });
    });

    // Feedback dialog.
    const feedbackDialog = $("feedback-dialog");
    const openFeedback = () => {
      appState.feedbackStatus = null;
      renderFeedbackMode();
      if (feedbackDialog && typeof feedbackDialog.showModal === "function") {
        feedbackDialog.showModal();
      }
    };
    $("btn-open-feedback").addEventListener("click", openFeedback);
    $("btn-gen-feedback").addEventListener("click", openFeedback);
    $("btn-fb-close").addEventListener("click", () => feedbackDialog.close());
    feedbackDialog.addEventListener("click", (e) => {
      if (e.target === feedbackDialog) feedbackDialog.close();
    });

    document.querySelectorAll("#fb-mode-group .seg-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        appState.feedbackMode = btn.dataset.mode === "email" ? "email" : "github";
        appState.feedbackStatus = null;
        renderFeedbackMode();
      });
    });

    document.querySelectorAll("#fb-category-group .pill-btn").forEach((btn) => {
      btn.addEventListener("click", () => {
        document.querySelectorAll("#fb-category-group .pill-btn").forEach((b) => b.classList.remove("active"));
        btn.classList.add("active");
      });
    });

    $("btn-fb-pick-file").addEventListener("click", () => {
      sendCommand({ cmd: "pick_feedback_attachment" });
    });

    $("btn-fb-clear-file").addEventListener("click", () => {
      appState.feedbackAttachment = null;
      renderFeedbackMode();
    });

    $("btn-fb-submit").addEventListener("click", () => {
      const activeCatBtn = document.querySelector("#fb-category-group .pill-btn.active");
      const category = activeCatBtn ? activeCatBtn.dataset.category : "Bug";
      const message = $("fb-message").value.trim();
      const includeDiag = $("fb-include-diag").checked;
      const diagnosticsText = includeDiag ? buildDiagnosticsText() : "";
      const hasCrashLogs = Number((appState.diagnostics && appState.diagnostics.crash_log_count) || 0) > 0;

      if (appState.feedbackMode === "email") {
        if (appState.feedbackSending) return;
        const email = $("fb-email").value.trim();
        if (!message) {
          appState.feedbackStatus = { level: "warning", text: t("fb.warn_empty_msg") };
          renderFeedbackMode();
          $("fb-message").focus();
          return;
        }
        if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
          appState.feedbackStatus = { level: "warning", text: t("fb.warn_bad_email") };
          renderFeedbackMode();
          $("fb-email").focus();
          return;
        }
        appState.feedbackSending = true;
        appState.feedbackStatus = { level: "info", text: t("fb.sending") };
        renderFeedbackMode();
        sendCommand({
          cmd: "send_direct_feedback",
          email,
          category,
          message,
          include_diag: includeDiag,
          diagnostics_text: diagnosticsText,
          attachment_path: appState.feedbackAttachment ? appState.feedbackAttachment.path : null,
          attach_latest_crash: Boolean(hasCrashLogs && $("fb-attach-crash").checked),
        });
      } else {
        const title = $("fb-title").value.trim();
        sendCommand({
          cmd: "open_github_issue",
          category,
          title,
          message,
          include_diag: includeDiag,
          include_crash_log: Boolean(hasCrashLogs && $("fb-include-crash").checked),
          diagnostics_text: diagnosticsText,
        });
      }
    });

    $("btn-fb-copy").addEventListener("click", () => {
      const activeCatBtn = document.querySelector("#fb-category-group .pill-btn.active");
      const category = activeCatBtn ? activeCatBtn.dataset.category : "Bug";
      const message = $("fb-message").value.trim();
      const includeDiag = $("fb-include-diag").checked;
      const version = formatVersionTag((appState.diagnostics && appState.diagnostics.app_version) || "0.2.2");

      const lines = [
        `## Wallpaperio Feedback`,
        `- **Version:** ${version}`,
        `- **Category:** ${category}`,
        ``,
        message || "(No message entered.)",
      ];

      if (includeDiag) {
        lines.push(``, buildDiagnosticsText());
      }

      copyText(lines.join("\n"), t("fb.copied_report"));
    });

    const exitDialog = $("exit-dialog");
    $("btn-gen-exit").addEventListener("click", () => {
      if (exitDialog && typeof exitDialog.showModal === "function") {
        exitDialog.showModal();
      } else {
        sendCommand({ cmd: "exit_app" });
      }
    });
    $("btn-cancel-exit").addEventListener("click", () => exitDialog.close());
    $("btn-confirm-exit").addEventListener("click", () => {
      exitDialog.close();
      sendCommand({ cmd: "exit_app" });
    });
    exitDialog.addEventListener("click", (e) => {
      if (e.target === exitDialog) exitDialog.close();
    });

    // Reposition monitor map accurately on window resize.
    window.addEventListener("resize", () => {
      debounce("resize-map", () => renderMonitorMap(), 80);
    });
  }

  // --- Incoming Host Events ---
  function handleHostEvent(raw) {
    let msg = raw;
    if (typeof msg === "string") {
      try {
        msg = JSON.parse(msg);
      } catch (_err) {
        return;
      }
    }
    if (!msg || typeof msg !== "object") return;

    switch (msg.event) {
      case "playlist_advanced":
        if (appState.config) {
          appState.config.monitor_assignments[msg.key] = msg.assignment;
          for (const monitor of appState.monitors) {
            if (msg.key === ALL_KEY || msg.key === SPAN_KEY || msg.key === monitor.id) {
              monitor.assignment = msg.assignment;
            }
          }
          renderMonitorMap();
          renderSelectedMonitorOptions();
          renderLibraryGrid();
        }
        break;

      case "state_snapshot":
        appState.connected = true;
        if (msg.config) appState.config = msg.config;
        if (Array.isArray(msg.monitors)) appState.monitors = msg.monitors;
        if (msg.telemetry) appState.telemetry = msg.telemetry;
        if (msg.diagnostics) appState.diagnostics = msg.diagnostics;
        if (msg.youtube_tools) {
          appState.youtubeTools = msg.youtube_tools;
          appState.youtubeToolsRunning = Boolean(msg.youtube_tools.tools_busy);
          if (Array.isArray(msg.youtube_tools.tools_log) && msg.youtube_tools.tools_log.length) {
            appState.youtubeToolsLog = msg.youtube_tools.tools_log.slice(-250);
          }
        }
        if (msg.youtube_progress) {
          appState.youtubeProgress = msg.youtube_progress;
        }
        ensureSelectedMonitor();
        renderAll();
        break;

      case "youtube_tools_updated":
        if (msg.youtube_tools) {
          appState.youtubeTools = msg.youtube_tools;
          appState.youtubeToolsRunning = Boolean(msg.youtube_tools.tools_busy);
          if (Array.isArray(msg.youtube_tools.tools_log) && msg.youtube_tools.tools_log.length) {
            appState.youtubeToolsLog = msg.youtube_tools.tools_log.slice(-250);
          }
          renderYoutubeTools();
        }
        break;

      case "youtube_tools_log":
        if (typeof msg.line === "string" && msg.line.length) {
          appState.youtubeToolsLog.push(msg.line);
          if (appState.youtubeToolsLog.length > 250) {
            appState.youtubeToolsLog = appState.youtubeToolsLog.slice(-250);
          }
        }
        appState.youtubeToolsRunning = Boolean(msg.running);
        appState.youtubeConsoleOpen = true;
        renderYoutubeTools();
        break;

      case "youtube_metadata":
        appState.youtubeFetching = false;
        if (msg.ok && msg.metadata) {
          appState.youtubeMetadata = msg.metadata;
          appState.youtubeFetchError = null;
          if (msg.metadata.is_clip) {
            $("yt-trim-enabled").checked = false;
          }
          if (Number.isFinite(Number(msg.metadata.duration_secs)) && Number(msg.metadata.duration_secs) > 0) {
            const dur = Number(msg.metadata.duration_secs);
            const curStart = parseTimeToSecs($("yt-trim-start").value);
            let curEnd = parseTimeToSecs($("yt-trim-end").value);
            if (curEnd === null || curEnd > dur) {
              curEnd = Math.min(25, dur);
              $("yt-trim-end").value = formatSecs(curEnd);
            }
            if (curStart === null || curStart >= curEnd) {
              $("yt-trim-start").value = formatSecs(0);
            }
          }
        } else {
          appState.youtubeFetchError = msg.error || t("yt.meta_failed");
        }
        renderYoutubeMetadata();
        break;

      case "youtube_progress":
        if (msg.progress) {
          appState.youtubeProgress = msg.progress;
          renderYoutubeProgress();
        }
        break;

      case "youtube_download_complete":
        showToast(t("yt.toast_imported", { title: msg.title || t("yt.default_meta") }), "success");
        sendCommand({ cmd: "youtube_check_tools" });
        break;

      case "feedback_attachment_picked":
        if (msg.path) {
          appState.feedbackAttachment = {
            path: String(msg.path),
            name: String(msg.name || msg.path),
            size_bytes: Number(msg.size_bytes || 0),
          };
          renderFeedbackMode();
        }
        break;

      case "feedback_send_result":
        appState.feedbackSending = false;
        if (msg.ok) {
          const okText = t("fb.sent_ok");
          appState.feedbackStatus = { level: "success", text: okText };
          $("fb-message").value = "";
          $("fb-email").value = "";
          $("fb-include-diag").checked = false;
          $("fb-attach-crash").checked = false;
          appState.feedbackAttachment = null;
          showToast(okText, "success");
        } else if (msg.needs_setup) {
          appState.feedbackStatus = {
            level: "warning",
            text: msg.message || t("fb.unconfigured"),
          };
        } else {
          appState.feedbackStatus = {
            level: "error",
            text: currentLang() === "tr" ? t("fb.send_failed") : msg.message || t("fb.send_failed"),
          };
        }
        renderFeedbackMode();
        break;

      case "update_check_result":
        appState.updateChecking = false;
        appState.updateInstallError = false;
        appState.updateInstallMessage = "";
        appState.updateResult = msg.result || null;
        renderUpdates();
        break;

      case "update_install_status":
        if (msg.stage === "downloading" || msg.stage === "installing") {
          appState.updateInstalling = true;
          appState.updateInstallError = false;
          appState.updateInstallMessage = msg.message || (msg.stage === "installing" ? t("upd.installing_btn") : t("upd.installing_desc"));
        } else if (msg.stage === "error" || msg.ok === false) {
          appState.updateInstalling = false;
          appState.updateInstallError = true;
          appState.updateInstallMessage = msg.message || t("upd.install_failed");
          showToast(appState.updateInstallMessage, "error");
        } else {
          appState.updateInstalling = false;
          appState.updateInstallError = false;
          appState.updateInstallMessage = msg.message || t("upd.installed_default");
        }
        renderUpdates();
        break;

      case "toast":
        showToast(msg.message, msg.level || "info");
        break;

      case "telemetry_updated":
        if (msg.telemetry) {
          appState.telemetry = msg.telemetry;
          renderTelemetry(msg.telemetry);
        }
        break;

      case "thumbnail_saved": {
        const items = (appState.config && appState.config.library) || [];
        const target = items.find((w) => w.id === msg.id);
        if (target) {
          target.has_thumbnail = true;
          if (msg.accent_hint) target.accent_hint = msg.accent_hint;
        }
        thumbVersionMap.set(msg.id, (thumbVersionMap.get(msg.id) || 0) + 1);
        renderLibraryGrid();
        break;
      }

      case "monitor_states_updated": {
        const states = msg.states || {};
        appState.monitors.forEach((m) => {
          if (states[m.id]) {
            m.run_state = states[m.id];
          }
        });
        if (appState.diagnostics) {
          appState.diagnostics.active_monitor_states = states;
        }
        renderTopbarStatus();
        renderMonitorMap();
        renderSelectedMonitorOptions();
        break;
      }

      default:
        break;
    }
  }

  function init() {
    document.querySelectorAll("input.slider").forEach(updateSliderFill);
    bindEvents();

    document.addEventListener("visibilitychange", () => {
      document.body.classList.toggle("ui-hidden", document.hidden);
    });

    if (window.chrome && window.chrome.webview && typeof window.chrome.webview.addEventListener === "function") {
      window.chrome.webview.addEventListener("message", (event) => {
        handleHostEvent(event.data);
      });
    }

    sendCommand({ cmd: "request_state" });
  }

  init();
})();
