use crate::config::app_data_dir;
use anyhow::{anyhow, Result};
use std::rc::Rc;
use std::sync::mpsc;
use tracing::{debug, warn};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Controller2, ICoreWebView2Environment, ICoreWebView2EnvironmentOptions,
    ICoreWebView2_19, ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_COLOR,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use webview2_com::{
    wait_with_pump, CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, TrySuspendCompletedHandler,
    WebMessageReceivedEventHandler,
};
use windows::core::{Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

pub fn create_shared_environment(hardware_acceleration: bool) -> Result<ICoreWebView2Environment> {
    let user_data_dir = app_data_dir().join("WebView2Data");
    let _ = std::fs::create_dir_all(&user_data_dir);
    let user_data_h = HSTRING::from(user_data_dir.to_string_lossy().as_ref());

    let mut args = String::from(
        "--autoplay-policy=no-user-gesture-required \
         --disable-background-timer-throttling \
         --disable-renderer-backgrounding \
         --disable-backgrounding-occluded-windows \
         --renderer-process-limit=1 \
         --disk-cache-size=1 \
         --media-cache-size=1 \
         --js-flags=--max-old-space-size=96 \
         --disable-extensions \
         --disable-component-update \
         --disable-sync \
         --disable-translate \
         --disable-speech-api \
         --disable-crash-reporter \
         --disable-breakpad \
         --disable-domain-reliability \
         --disable-client-side-phishing-detection \
         --no-first-run \
         --disable-default-apps \
         --disable-features=CalculateNativeWinOcclusion,BackForwardCache,SpareRendererForSitePerProcess,MediaRouter,DialMediaRouteProvider,OptimizationHints,Translate,InterestFeedContentSuggestions,msSmartScreenProtection,msEdgeOnDeviceSearch,msWebOOUI",
    );
    if hardware_acceleration {
        args.push_str(" --enable-features=DirectCompositionVideoOverlays,UseD3D11VideoDecoder");
    } else {
        args.push_str(" --disable-gpu --disable-gpu-compositing");
    }

    let options_struct = CoreWebView2EnvironmentOptions::default();
    unsafe {
        options_struct.set_additional_browser_arguments(args);
    }
    let options: ICoreWebView2EnvironmentOptions = options_struct.into();

    let (tx, rx) = mpsc::channel();
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |res, env| {
            let result = res.and_then(|_| env.ok_or_else(windows::core::Error::from_thread));
            let _ = tx.send(result);
            Ok(())
        },
    ));

    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(user_data_h.as_ptr()),
            &options,
            &handler,
        )
        .map_err(|e| anyhow!("CreateCoreWebView2EnvironmentWithOptions failed: {e}"))?;
    }

    let env = wait_with_pump(rx)
        .map_err(|e| anyhow!("WebView2 environment wait failed: {e}"))?
        .map_err(|e| anyhow!("WebView2 environment creation error: {e}"))?;

    Ok(env)
}

pub struct WebViewPanel {
    pub hwnd: HWND,
    pub controller: ICoreWebView2Controller,
    pub webview: ICoreWebView2,
    suspended: bool,
}

impl WebViewPanel {
    pub fn create<F>(
        env: &ICoreWebView2Environment,
        hwnd: HWND,
        initial_url: &str,
        transparent_or_dark_bg: (u8, u8, u8, u8),
        disable_context_menu: bool,
        on_message: F,
    ) -> Result<Self>
    where
        F: Fn(String) + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |res, controller| {
                let result =
                    res.and_then(|_| controller.ok_or_else(windows::core::Error::from_thread));
                let _ = tx.send(result);
                Ok(())
            },
        ));

        unsafe {
            env.CreateCoreWebView2Controller(hwnd, &handler)
                .map_err(|e| anyhow!("CreateCoreWebView2Controller failed: {e}"))?;
        }

        let controller = wait_with_pump(rx)
            .map_err(|e| anyhow!("WebView2 controller wait failed: {e}"))?
            .map_err(|e| anyhow!("WebView2 controller creation error: {e}"))?;

        let webview = unsafe { controller.CoreWebView2()? };

        unsafe {
            // Set dark/custom background color to eliminate white flash on load.
            if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
                let (a, r, g, b) = transparent_or_dark_bg;
                let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: a, R: r, G: g, B: b });
            }

            if let Ok(settings) = webview.Settings() {
                let _ = settings.SetAreDefaultContextMenusEnabled(!disable_context_menu);
                let _ = settings.SetAreDevToolsEnabled(cfg!(debug_assertions));
                let _ = settings.SetIsStatusBarEnabled(false);
                let _ = settings.SetIsZoomControlEnabled(false);
                let _ = settings.SetIsScriptEnabled(true);
                let _ = settings.SetIsWebMessageEnabled(true);
            }

            // Wire WebMessageReceived handler.
            let cb = Rc::new(on_message);
            let mut token: i64 = 0;
            let msg_handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut raw = PWSTR::null();
                    if args.TryGetWebMessageAsString(&mut raw).is_ok() && !raw.is_null() {
                        let s = raw.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(raw.0 as *const _));
                        cb(s);
                    } else {
                        let mut json_raw = PWSTR::null();
                        if args.WebMessageAsJson(&mut json_raw).is_ok() && !json_raw.is_null() {
                            let s = json_raw.to_string().unwrap_or_default();
                            CoTaskMemFree(Some(json_raw.0 as *const _));
                            cb(s);
                        }
                    }
                }
                Ok(())
            }));
            let _ = webview.add_WebMessageReceived(&msg_handler, &mut token);

            let _ = controller.SetIsVisible(true);
        }

        let panel = Self {
            hwnd,
            controller,
            webview,
            suspended: false,
        };
        panel.resize_to_parent();
        panel.navigate(initial_url)?;
        Ok(panel)
    }

    pub fn navigate(&self, url: &str) -> Result<()> {
        let url_h = HSTRING::from(url);
        unsafe {
            self.webview
                .Navigate(PCWSTR(url_h.as_ptr()))
                .map_err(|e| anyhow!("WebView2 Navigate failed: {e}"))?;
        }
        Ok(())
    }

    pub fn resize_to_parent(&self) {
        unsafe {
            let mut rect = RECT::default();
            if GetClientRect(self.hwnd, &mut rect).is_ok() {
                let _ = self.controller.SetBounds(rect);
            }
        }
    }

    pub fn post_json<T: serde::Serialize>(&self, payload: &T) {
        if let Ok(json) = serde_json::to_string(payload) {
            self.post_json_raw(&json);
        }
    }

    pub fn post_json_raw(&self, json: &str) {
        let h = HSTRING::from(json);
        unsafe {
            if let Err(e) = self.webview.PostWebMessageAsJson(PCWSTR(h.as_ptr())) {
                debug!("PostWebMessageAsJson failed: {e}");
            }
        }
    }

    pub fn set_low_memory_mode(&self, low: bool) {
        unsafe {
            if let Ok(wv19) = self.webview.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                if let Err(e) = wv19.SetMemoryUsageTargetLevel(level) {
                    debug!("SetMemoryUsageTargetLevel({low}) failed: {e}");
                }
            }
        }
    }

    pub fn set_suspended(&mut self, suspend: bool) {
        if suspend == self.suspended {
            return;
        }
        unsafe {
            if suspend {
                self.set_low_memory_mode(true);
                let _ = self.controller.SetIsVisible(false);
                if let Ok(wv3) = self.webview.cast::<ICoreWebView2_3>() {
                    let handler = TrySuspendCompletedHandler::create(Box::new(|res, ok| {
                        debug!(?res, ok, "WebView2 TrySuspend completed");
                        Ok(())
                    }));
                    if let Err(e) = wv3.TrySuspend(&handler) {
                        warn!("TrySuspend failed: {e}");
                    }
                }
                self.suspended = true;
            } else {
                if let Ok(wv3) = self.webview.cast::<ICoreWebView2_3>() {
                    let _ = wv3.Resume();
                }
                let _ = self.controller.SetIsVisible(true);
                self.set_low_memory_mode(false);
                self.suspended = false;
            }
        }
    }

    pub fn set_muted(&self, muted: bool) {
        unsafe {
            if let Ok(wv8) = self.webview.cast::<ICoreWebView2_8>() {
                if let Err(e) = wv8.SetIsMuted(muted) {
                    debug!("SetIsMuted({muted}) failed: {e}");
                }
            }
        }
    }

    pub fn notify_parent_window_moved(&self) {
        unsafe {
            let _ = self.controller.NotifyParentWindowPositionChanged();
        }
    }
}

impl Drop for WebViewPanel {
    fn drop(&mut self) {
        unsafe {
            let _ = self.controller.Close();
        }
    }
}
