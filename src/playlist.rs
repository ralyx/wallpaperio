use crate::config::{AppConfig, WallpaperKind};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub ids: Vec<String>,
    pub interval_secs: u32,
    pub enabled: bool,
    // Count active seconds only. Never rewrite config just to persist a timer.
    #[serde(skip)]
    elapsed: u32,
}

impl Default for Playlist {
    fn default() -> Self {
        Self {
            ids: Vec::new(),
            interval_secs: 300,
            enabled: false,
            elapsed: 0,
        }
    }
}

impl Playlist {
    pub fn sanitize(&mut self, valid: &HashSet<&str>) {
        let mut seen = HashSet::new();
        self.ids
            .retain(|id| valid.contains(id.as_str()) && seen.insert(id.clone()));
        self.interval_secs = self.interval_secs.clamp(10, 86400);
        self.enabled &= self.ids.len() >= 2;
    }

    pub fn tick(&mut self, paused: bool) -> bool {
        if paused || !self.enabled {
            return false;
        }
        self.elapsed += 1;
        if self.elapsed < self.interval_secs {
            return false;
        }
        self.elapsed = 0;
        true
    }

    pub fn reset(&mut self) {
        self.elapsed = 0;
    }
}

impl AppConfig {
    // Starting outside the queue selects its first item. A disconnected drive
    // should not replace a working wallpaper with an error screen.
    pub fn next_wallpaper(&self, key: &str) -> Option<String> {
        let queue = &self.playlists.get(key)?.ids;
        let current = self.assignment_for_monitor(key).wallpaper_id;
        let start = queue
            .iter()
            .position(|id| *id == current)
            .map_or(0, |i| i + 1);
        queue
            .iter()
            .cycle()
            .skip(start)
            .take(queue.len())
            .find(|id| {
                **id != current
                    && self.find_wallpaper(id).is_some_and(|item| {
                        matches!(item.kind, WallpaperKind::Builtin | WallpaperKind::WebUrl)
                            || Path::new(&item.source).is_file()
                    })
            })
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{MonitorLayoutMode, ALL_KEY, SPAN_KEY};

    #[test]
    fn queue_survives_restart_and_pauses_without_losing_time() {
        let mut cfg = AppConfig::default();
        let ids: Vec<_> = cfg.library.iter().map(|w| w.id.clone()).collect();
        cfg.playlists.insert(
            "display".into(),
            Playlist {
                ids: vec![
                    ids[1].clone(),
                    "deleted".into(),
                    ids[1].clone(),
                    ids[0].clone(),
                ],
                interval_secs: 0,
                enabled: true,
                elapsed: 0,
            },
        );
        cfg.sanitize();
        let p = cfg.playlists.get_mut("display").unwrap();
        assert_eq!(p.ids.len(), 2);
        for _ in 0..9 {
            assert!(!p.tick(false));
        }
        for _ in 0..60 {
            assert!(!p.tick(true));
        }
        assert!(p.tick(false));
        let mut restored: AppConfig =
            serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(restored.next_wallpaper("display"), Some(ids[1].clone()));
        restored.library[1].kind = WallpaperKind::Video;
        restored.library[1].source = String::new();
        assert_eq!(restored.next_wallpaper("display"), None);
    }

    #[test]
    fn layouts_have_independent_queues_and_wrap() {
        let mut cfg: AppConfig = serde_json::from_str("{}").unwrap();
        cfg.sanitize();
        let ids: Vec<_> = cfg.library.iter().map(|w| w.id.clone()).collect();
        for (mode, key, i) in [
            (MonitorLayoutMode::Duplicate, ALL_KEY, 2),
            (MonitorLayoutMode::Span, SPAN_KEY, 3),
        ] {
            cfg.monitor_layout_mode = mode;
            cfg.playlists.insert(
                key.into(),
                Playlist {
                    ids: vec![ids[i].clone(), ids[0].clone()],
                    enabled: true,
                    ..Default::default()
                },
            );
            assert_eq!(cfg.next_wallpaper(key), Some(ids[i].clone()));
            cfg.monitor_assignments.get_mut(key).unwrap().wallpaper_id = ids[i].clone();
            assert_eq!(cfg.next_wallpaper(key), Some(ids[0].clone()));
        }
    }
}
