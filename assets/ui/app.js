(() => {
  "use strict";

  const ALL_KEY = "__all__";
  const SPAN_KEY = "__span__";
  const AUTH_TOKEN = new URLSearchParams(window.location.search).get("token") || "";

  const TAB_META = {
    "library": {
      title: "Library",
      subtitle: "Displays, shaders, videos, and web wallpapers.",
    },
    "performance": {
      title: "Performance",
      subtitle: "Live telemetry, frame caps, scaling, and power pausing.",
    },
    "game-mode": {
      title: "Game Mode",
      subtitle: "Pause automatically for fullscreen apps, or set per-app rules.",
    },
    "general": {
      title: "General",
      subtitle: "Startup behavior, tray persistence, diagnostics, and feedback.",
    },
  };

  const KIND_LABELS = {
    builtin: "Shader",
    video: "Video",
    animated_image: "GIF / Anim",
    image: "Image",
    html: "HTML",
    web_url: "Web URL",
  };

  const STATE_LABELS = {
    playing: "Playing",
    paused: "Paused",
    hibernated: "Hibernated",
    muted: "Muted",
    reduced_fps: "Low FPS",
  };

  const RULE_LABELS = {
    pause: "Pause",
    hibernate: "Hibernate",
    mute: "Mute",
    ignore: "Ignore",
  };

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
    feedbackMode: "github",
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
    txt.textContent = String(message || "");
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

  async function copyText(text, successMsg = "Copied to clipboard.") {
    const str = String(text ?? "");
    try {
      if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
        await navigator.clipboard.writeText(str);
        showToast(successMsg, "success");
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
      showToast(successMsg, "success");
    } catch (_err) {
      showToast("Unable to copy automatically.", "warning");
    }
  }

  function switchTab(tabId) {
    if (!TAB_META[tabId]) return;
    appState.activeTab = tabId;

    document.querySelectorAll(".nav-item").forEach((btn) => {
      const active = btn.dataset.tab === tabId;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-selected", active ? "true" : "false");
    });

    document.querySelectorAll(".tab-panel").forEach((panel) => {
      panel.hidden = panel.id !== `tab-${tabId}`;
    });

    $("page-title").textContent = TAB_META[tabId].title;
    $("page-subtitle").textContent = TAB_META[tabId].subtitle;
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
      txt.textContent = "Connecting…";
    } else if (allManuallyPaused) {
      pill.classList.add("is-paused");
      txt.textContent = "Paused Manually";
    } else if (appState.monitors.length) {
      const playing = appState.monitors.filter((m) => !m.run_state || m.run_state.state === "playing").length;
      const paused = appState.monitors.filter((m) => m.run_state && (m.run_state.state === "paused" || m.run_state.state === "hibernated")).length;
      if (paused === 0) {
        txt.textContent = `${playing} Playing`;
      } else {
        pill.classList.add("is-paused");
        const reasonMon = appState.monitors.find((m) => m.run_state && m.run_state.state !== "playing");
        let reason = "";
        if (reasonMon && reasonMon.run_state && reasonMon.run_state.active_process) {
          reason = ` · ${reasonMon.run_state.active_process}`;
        } else if (reasonMon && (reasonMon.manually_paused || (reasonMon.run_state && reasonMon.run_state.reason === "Paused by User"))) {
          reason = " · Manual";
        }
        txt.textContent = `${playing} Playing · ${paused} Paused${reason}`;
      }
    } else {
      txt.textContent = "Engine Active";
    }

    if (allManuallyPaused) {
      pauseLbl.textContent = "Resume All";
      pauseIcon.innerHTML = `<path d="M6.5 4.2l10 5.8-10 5.8V4.2Z"/>`;
      btnPause.dataset.paused = "true";
    } else {
      pauseLbl.textContent = "Pause All";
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
      targetHint.textContent = "Span mode stretches one wallpaper across your entire virtual desktop.";
      selTitle.textContent = "Span Canvas Options";
      selSub.textContent = "Applies to the shared spanned wallpaper across all screens.";
      selBadge.textContent = "Span Mode";
    } else if (mode === "duplicate") {
      targetHint.textContent = "Duplicate mode mirrors the same wallpaper onto every connected display.";
      selTitle.textContent = "All Displays Options";
      selSub.textContent = "Changes apply simultaneously to every monitor.";
      selBadge.textContent = "Duplicate";
    } else {
      targetHint.textContent = "Click any monitor below to target it for wallpaper assignment and options.";
      ensureSelectedMonitor();
      const mon = monitors.find((m) => m.id === appState.selectedMonitorId);
      selTitle.textContent = mon
        ? `Display ${mon.index + 1}: ${mon.friendly_name}`
        : "Selected Display Options";
      selSub.textContent = mon
        ? `${mon.width}×${mon.height} · ${mon.scale_percent}% scale${mon.is_primary ? " · Primary" : ""}`
        : "Configure fit, speed, audio, and Ken Burns motion.";
      selBadge.textContent = mon && mon.is_primary ? "Primary" : "Per-Monitor";
    }

    if (!monitors.length) {
      stage.innerHTML = `<div class="monitor-empty">No displays detected yet. Waiting for backend snapshot…</div>`;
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
      const runState = m.run_state || { state: "playing", reason: "Playing", active_process: null };
      const stateKey = runState.state || "playing";
      const stateLabel = STATE_LABELS[stateKey] || "Playing";
      const tooltip = runState.active_process
        ? `${runState.reason || stateLabel} (${runState.active_process})`
        : runState.reason || stateLabel;

      const isManuallyPaused = Boolean(
        m.manually_paused || (appState.diagnostics && appState.diagnostics.manual_pause_all)
      );
      const showPauseBtn = mode === "per_monitor" || mode === "duplicate";
      const pauseBtnTitle = `${isManuallyPaused ? "Resume" : "Pause"} Display ${m.index + 1}`;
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
            ${m.is_primary ? `<span class="badge badge-accent">Primary</span>` : ""}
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
        lblPauseMon.textContent = manualPauseAll ? "Resume Span" : "Pause Span";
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
          lblPauseMon.textContent = isPaused
            ? `Resume Display ${mon.index + 1}`
            : `Pause Display ${mon.index + 1}`;
        } else {
          lblPauseMon.textContent = isPaused ? "Resume Display" : "Pause Display";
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
        statusBadge.textContent = "Muted (Master)";
        statusBadge.classList.add("badge-warning");
      } else if (globalVol <= 0) {
        statusBadge.textContent = "Volume 0% (Master)";
        statusBadge.classList.add("badge-warning");
      } else if (monMuted) {
        statusBadge.textContent = "Muted (Display)";
        statusBadge.classList.add("badge-subtle");
      } else if (monVol <= 0) {
        statusBadge.textContent = "Volume 0%";
        statusBadge.classList.add("badge-subtle");
      } else {
        const eff = Math.max(1, Math.round((monVol * globalVol) / 100));
        statusBadge.textContent = `Sound ${eff}%`;
        statusBadge.classList.add("badge-success");
      }
    }
  }

  function renderLibraryGrid() {
    const grid = $("wallpaper-grid");
    const items = (appState.config && appState.config.library) || [];
    const activeWpId = currentAssignment().wallpaper_id;
    const targetId = activeTargetMonitorId();

    $("library-count").textContent = `${items.length} ${items.length === 1 ? "item" : "items"}`;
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
        <div class="${escapeHtml(previewClass)}" style="--wp-tint: ${escapeHtml(tint)}" title="Click to assign ${escapeHtml(item.name)}">
          <div class="wp-preview-badges">
            <span class="wp-kind-badge">${escapeHtml(KIND_LABELS[item.kind] || item.kind)}</span>
            ${isActive ? `<span class="wp-active-badge">Active</span>` : ""}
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
              ${isActive ? "Assigned" : "Assign"}
            </button>
            ${
              isBuiltin
                ? ""
                : `<button type="button" class="btn btn-sm btn-danger btn-remove" title="Remove from library" aria-label="Remove ${escapeHtml(item.name)}">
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
      allBtn.textContent = "All Displays";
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
          btn.title = `${m.friendly_name}${hasOv ? " (custom override)" : ""}`;
          btn.innerHTML = `Display ${m.index + 1}${hasOv ? `<span class="override-dot" aria-hidden="true"></span>` : ""}`;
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
            ? `Global defaults (${overrideCount} ${overrideCount === 1 ? "display has" : "displays have"} custom settings). Changing a setting applies it to all displays.`
            : "Applies to all displays.";
      } else {
        const mon = monitors.find((m) => m.id === appState.perfRenderTarget);
        const name = mon ? `Display ${mon.index + 1}: ${mon.friendly_name}` : "Selected display";
        scopeDesc.textContent = targetHasOv
          ? `Custom override active for ${name}.`
          : `Using All Displays defaults for ${name}. Change any setting below to customize.`;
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
      procSelect.innerHTML = `<option value="">Pick running process…</option>`;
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
      tbody.innerHTML = `<tr><td colspan="3" class="table-empty">No per-app rules configured yet.</td></tr>`;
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
        <td><span class="badge ${badgeClass}">${escapeHtml(RULE_LABELS[r.rule] || r.rule)}</span></td>
        <td class="col-actions">
          <button type="button" class="btn btn-sm btn-danger">Remove</button>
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
    $("tel-ram-detail").textContent = `Core ${Number(mem.core_ram_mb ?? 0).toFixed(1)} MB · WebView2 ${Number(mem.webview_ram_mb ?? 0).toFixed(1)} MB · ${procs} ${procs === 1 ? "proc" : "procs"}`;
    $("tel-gpu-mode").textContent = tel.gpu_decode_mode || "—";
    const hwBadge = $("tel-hw-badge");
    hwBadge.textContent = tel.hardware_acceleration ? "Hardware Decode" : "CPU Software";
    hwBadge.className = `badge ${tel.hardware_acceleration ? "badge-success" : "badge-warning"}`;

    const perf = (appState.config && appState.config.performance) || {};
    const cap = Number(perf.fps_cap ?? 0);
    const capText = cap > 0 ? `Cap ${cap}` : "Native";

    const list = $("tel-monitors-list");
    const mons = Array.isArray(tel.monitors) ? tel.monitors : [];
    if (!mons.length) {
      list.innerHTML = `<span class="telemetry-sub">Waiting for per-monitor FPS…</span>`;
      return;
    }
    list.innerHTML = "";
    mons.forEach((m, idx) => {
      const chip = document.createElement("div");
      chip.className = "tel-mon-chip";
      const stateKey = m.state || "playing";
      const stateLabel = STATE_LABELS[stateKey] || stateKey;
      const cap = m.fps_cap !== undefined ? Number(m.fps_cap) : Number(perf.fps_cap ?? 0);
      const monCapText = cap > 0 ? `Cap ${cap}` : "Native";
      chip.innerHTML = `
        <strong>Display ${idx + 1}</strong>
        <span class="tel-mon-fps">${Number(m.fps ?? 0).toFixed(1)} FPS</span>
        <span class="tel-mon-cap">${escapeHtml(monCapText)}</span>
        <span class="state-pill state-${escapeHtml(stateKey)}">${escapeHtml(stateLabel)}</span>
        <span class="tel-mon-res">${escapeHtml(m.resolution || "")}</span>
      `;
      list.appendChild(chip);
    });
  }

  // --- YouTube Importer Helpers & Renderers ---
  const YT_STAGE_LABELS = {
    idle: "Idle",
    fetching: "Fetching stream info…",
    downloading: "Downloading video…",
    merging: "Merging audio & video…",
    crossfading: "Building seamless loop crossfade…",
    done: "Complete!",
    cancelled: "Cancelled",
    error: "Error",
  };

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
      durPill.textContent = enabled ? "Invalid range" : "Disabled";
      durPill.style.color = enabled ? "var(--danger)" : "";
    } else {
      const clipLen = Math.round((endSecs - startSecs) * 10) / 10;
      durPill.textContent = `${clipLen}s clip`;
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
      chipYtdlp.textContent = "yt-dlp: Checking…";
      chipFfmpeg.className = "badge badge-subtle yt-tool-chip";
      chipFfmpeg.textContent = "ffmpeg: Checking…";
      storagePill.textContent = "Downloads: 0.0 MB · 0 files";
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
    chipYtdlp.textContent = ytdlpOk ? "yt-dlp: Ready" : "yt-dlp: Missing";
    chipYtdlp.title = tools.yt_dlp_path || (ytdlpOk ? "yt-dlp found" : "yt-dlp not installed");

    chipFfmpeg.className = `badge yt-tool-chip ${ffmpegOk ? "badge-success" : "badge-warning"}`;
    chipFfmpeg.textContent = ffmpegOk ? "ffmpeg: Ready" : "ffmpeg: Missing";
    chipFfmpeg.title = tools.ffmpeg_path || (ffmpegOk ? "ffmpeg found" : "ffmpeg not installed");

    const fileCount = Number(tools.downloads_count ?? 0);
    storagePill.textContent = `Downloads: ${formatBytesMb(tools.downloads_bytes)} · ${fileCount} ${fileCount === 1 ? "file" : "files"}`;
    if (tools.downloads_dir) storagePill.title = tools.downloads_dir;

    const missingAny = !ytdlpOk || !ffmpegOk;
    btnInstall.hidden = !missingAny;
    btnInstall.disabled = busy || !wingetOk;
    btnInstall.textContent = busy ? "Installing…" : wingetOk ? "Install Tools (winget)" : "winget Unavailable";

    btnUpdate.hidden = !ytdlpOk;
    btnUpdate.disabled = busy;
    btnUpdate.textContent = busy ? "Working…" : "Update yt-dlp";

    btnCheck.disabled = busy;

    xfNote.hidden = ffmpegOk;
    xfSlider.disabled = !xfToggle.checked || !ffmpegOk;

    if (busy) {
      appState.youtubeConsoleOpen = true;
    }
    consoleWrap.hidden = !appState.youtubeConsoleOpen;
    consoleStatus.textContent = busy ? "Running tool command…" : "Tool output";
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
    fetchBtn.textContent = appState.youtubeFetching ? "Fetching…" : "Fetch Preview";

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
    titleEl.textContent = String(meta.title || "Untitled YouTube Video");
    const parts = [];
    if (meta.uploader) parts.push(String(meta.uploader));
    if (Number.isFinite(Number(meta.duration_secs)) && Number(meta.duration_secs) > 0) {
      parts.push(formatSecs(Number(meta.duration_secs)));
    }
    if (Array.isArray(meta.available_heights) && meta.available_heights.length) {
      const maxH = Math.max(...meta.available_heights.map(Number).filter(Number.isFinite));
      if (maxH > 0) parts.push(`up to ${maxH}p`);
    }
    metaEl.textContent = parts.join(" · ") || "YouTube Video";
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
    btnDownload.textContent = running ? "Downloading…" : "Download & Add to Library";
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

    stageEl.textContent = YT_STAGE_LABELS[stage] || stage;
    pctEl.textContent = `${Math.round(pct)}%`;
    fillEl.style.width = `${pct}%`;

    const details = [];
    if (p.speed) details.push(String(p.speed));
    if (p.eta) details.push(`ETA ${p.eta}`);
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
    const raw = String(version || "0.1.0").trim();
    return raw.startsWith("v") || raw.startsWith("V") ? `v${raw.slice(1)}` : `v${raw}`;
  }

  function buildDiagnosticsText() {
    const d = appState.diagnostics || {};
    const t = appState.telemetry || {};
    const mem = t.memory || {};
    const version = formatVersionTag(d.app_version || "0.1.0");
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
    const mode = appState.feedbackMode === "email" ? "email" : "github";
    const isGithub = mode === "github";
    const d = appState.diagnostics || {};
    const hasCrashLogs = Number(d.crash_log_count || 0) > 0;
    const directConfigured = Boolean(d.feedback_direct_configured);

    document.querySelectorAll("#fb-mode-group .seg-btn").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.mode === mode);
    });

    const badge = $("fb-mode-badge");
    if (badge) {
      badge.textContent = isGithub ? "GitHub Issues" : "Direct Email";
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

    const attachCrashWrap = $("fb-attach-crash-wrap");
    const attachCrashChk = $("fb-attach-crash");
    if (attachCrashChk && attachCrashWrap) {
      attachCrashChk.disabled = !hasCrashLogs;
      attachCrashWrap.classList.toggle("is-disabled", !hasCrashLogs);
      if (!hasCrashLogs) attachCrashChk.checked = false;
      attachCrashWrap.title = hasCrashLogs
        ? d.latest_crash_log || "Attach latest crash log"
        : "No crash logs recorded";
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
        statusEl.textContent = "Direct email submission isn't configured on this build yet. Use GitHub Issue or Copy Report instead.";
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
        submitBtn.textContent = "Open GitHub Issue";
        submitBtn.disabled = false;
      } else {
        submitBtn.textContent = appState.feedbackSending ? "Sending…" : "Send Email";
        submitBtn.disabled = Boolean(appState.feedbackSending);
      }
    }
  }

  function renderUpdates() {
    const d = appState.diagnostics || {};
    const curVer = formatVersionTag(d.app_version || "0.1.0");
    const sideVer = $("sidebar-version");
    const updVer = $("upd-current-version");
    if (sideVer) sideVer.textContent = curVer;
    if (updVer) updVer.textContent = curVer;

    const statusEl = $("upd-status-text");
    const notesEl = $("upd-notes");
    const btnCheck = $("btn-check-updates");
    const btnInstall = $("btn-install-update");
    const r = appState.updateResult;

    if (btnCheck) {
      btnCheck.disabled = Boolean(appState.updateChecking || appState.updateInstalling);
      btnCheck.textContent = appState.updateChecking ? "Checking…" : "Check for Updates";
    }

    if (statusEl) statusEl.className = "card-desc";

    if (appState.updateInstalling) {
      if (statusEl) statusEl.textContent = appState.updateInstallMessage || "Downloading & installing update…";
      if (btnInstall) {
        btnInstall.hidden = false;
        btnInstall.disabled = true;
        btnInstall.textContent = "Installing…";
      }
      return;
    }

    if (appState.updateChecking) {
      if (statusEl) statusEl.textContent = "Checking GitHub Releases for newer versions…";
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
      if (statusEl) statusEl.textContent = "Check GitHub Releases for newer versions.";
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
      const displayCur = formatVersionTag(r.current_version || d.app_version || "0.1.0");
      if (statusEl) {
        statusEl.textContent = r.download_url
          ? `Update available: ${latestTag} (installed: ${displayCur}).`
          : `Update available: ${latestTag} (installed: ${displayCur}). Download from GitHub Releases.`;
      }
      if (notesEl) {
        const notes = String(r.release_notes || "").trim();
        notesEl.hidden = !notes;
        notesEl.textContent = notes;
      }
      if (btnInstall) {
        btnInstall.hidden = !r.download_url;
        btnInstall.disabled = false;
        btnInstall.textContent = "Download & Install Update";
      }
      return;
    } else {
      const displayCur = formatVersionTag(r.current_version || d.app_version || "0.1.0");
      if (statusEl) {
        statusEl.textContent = `You're up to date (${displayCur}).`;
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
      btnInstall.textContent = "Download & Install Update";
    } else if (btnInstall) {
      btnInstall.hidden = true;
    }
  }

  function renderGeneral() {
    const gen = appState.config && appState.config.general;
    if (gen) {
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
      const pwr = d.power_on_battery ? "On Battery" : "AC Power";
      $("diag-power").textContent = d.power_saver_active ? `${pwr} · Power Saver` : pwr;
      $("diag-session").textContent = d.session_locked ? "Locked / RDP" : "Active Desktop";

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
          crashEl.textContent = `${count} ${count === 1 ? "log" : "logs"}${latest}`;
          crashEl.title = d.latest_crash_log || "Crash logs available";
        } else {
          crashEl.textContent = "None";
          crashEl.title = "No crash logs recorded";
        }
      }
    }

    renderUpdates();
    renderFeedbackMode();
  }

  function renderAll() {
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
      language: gen.language || "en",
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
        showToast("Added dropped web URL.", "success");
      } else {
        showToast("For local files, click 'Add Local File' so Windows provides full disk access.", "info");
      }
    });

    // YouTube importer controls.
    $("btn-yt-install").addEventListener("click", () => {
      appState.youtubeConsoleOpen = true;
      appState.youtubeToolsRunning = true;
      appState.youtubeToolsLog = ["Starting winget installation…"];
      renderYoutubeTools();
      sendCommand({ cmd: "youtube_install_tools" });
    });

    $("btn-yt-update").addEventListener("click", () => {
      appState.youtubeConsoleOpen = true;
      appState.youtubeToolsRunning = true;
      appState.youtubeToolsLog = ["Checking for yt-dlp updates…"];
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
        showToast("Paste a YouTube URL first.", "warning");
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
          showToast("Enter a valid trim range (End must be after Start, e.g. 00:00 to 00:25).", "warning");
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
        message: "Starting YouTube import…",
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
      showToast("Master & display audio unmuted.", "success");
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
        showToast("Enter or select a process name first.", "warning");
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
    ["gen-always-run", "gen-start-win", "gen-start-min", "gen-min-close", "gen-delete-dl"].forEach((id) => {
      $(id).addEventListener("change", emitGeneral);
    });
    $("btn-gen-reattach").addEventListener("click", () => sendCommand({ cmd: "reattach_wallpapers" }));
    $("btn-gen-appdata").addEventListener("click", () => sendCommand({ cmd: "open_app_data_folder" }));
    $("btn-gen-crash-logs").addEventListener("click", () => sendCommand({ cmd: "open_crash_logs_folder" }));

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
      appState.updateInstallMessage = "Starting update download…";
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
          appState.feedbackStatus = { level: "warning", text: "Please enter a message before sending." };
          renderFeedbackMode();
          $("fb-message").focus();
          return;
        }
        if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
          appState.feedbackStatus = { level: "warning", text: "Please enter a valid email address or leave it blank." };
          renderFeedbackMode();
          $("fb-email").focus();
          return;
        }
        appState.feedbackSending = true;
        appState.feedbackStatus = { level: "info", text: "Sending feedback…" };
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
      const version = formatVersionTag((appState.diagnostics && appState.diagnostics.app_version) || "0.1.0");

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

      copyText(lines.join("\n"), "Feedback report copied to clipboard.");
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
          appState.youtubeFetchError = msg.error || "Failed to fetch YouTube video metadata.";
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
        showToast(`Imported "${msg.title || "YouTube video"}" to Library.`, "success");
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
          const okText = msg.message || "Feedback sent. Thank you!";
          appState.feedbackStatus = { level: "success", text: okText };
          $("fb-message").value = "";
          appState.feedbackAttachment = null;
          showToast(okText, "success");
        } else if (msg.needs_setup) {
          appState.feedbackStatus = {
            level: "warning",
            text: msg.message || "Direct email submission isn't configured yet. Use GitHub Issue or Copy Report instead.",
          };
        } else {
          appState.feedbackStatus = {
            level: "error",
            text: msg.message || "Failed to send feedback.",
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
          appState.updateInstallMessage = msg.message || (msg.stage === "installing" ? "Installing update…" : "Downloading update…");
        } else if (msg.stage === "error" || msg.ok === false) {
          appState.updateInstalling = false;
          appState.updateInstallError = true;
          appState.updateInstallMessage = msg.message || "Update installation failed.";
          showToast(appState.updateInstallMessage, "error");
        } else {
          appState.updateInstalling = false;
          appState.updateInstallError = false;
          appState.updateInstallMessage = msg.message || "Update installed.";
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
