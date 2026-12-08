use crate::model::*;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

/// Хранилище настроек, избранного, статистики и плейлистов в JSON.
/// Совместимо по расположению с Kotlin-версией: тот же sonora.json.
pub struct Store {
    pub data: RwLock<StoreData>,
    file: PathBuf,
    pub cache_dir: PathBuf,
    dirty: RwLock<bool>,
}

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(p) = dirs::data_dir() {
            return p.join("Sonora");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(p) = dirs::data_dir() {
            return p.join("Sonora");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(p) = dirs::data_dir() {
            return p.join("sonora");
        }
    }
    std::env::temp_dir().join("sonora")
}

impl Store {
    pub fn load() -> Arc<Store> {
        let dir = data_dir();
        std::fs::create_dir_all(&dir).ok();
        let file = dir.join("sonora.json");
        let data: StoreData = std::fs::read_to_string(&file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cache_dir = dir.join("cache");
        std::fs::create_dir_all(&cache_dir).ok();
        Arc::new(Store {
            data: RwLock::new(data),
            file,
            cache_dir,
            dirty: RwLock::new(false),
        })
    }

    pub fn mark_dirty(&self) {
        *self.dirty.write().unwrap() = true;
    }

    /// Вызывается из UI-потока раз в ~500 мс: пишет на диск только при изменениях.
    pub fn flush_if_dirty(&self) {
        let dirty = {
            let mut d = self.dirty.write().unwrap();
            if *d {
                *d = false;
                true
            } else {
                false
            }
        };
        if dirty {
            self.write_now();
        }
    }

    pub fn write_now(&self) {
        let data = self.data.read().unwrap();
        if let Ok(s) = serde_json::to_string_pretty(&*data) {
            let tmp = self.file.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                std::fs::rename(&tmp, &self.file).ok();
            }
        }
    }

    pub fn update<R>(&self, f: impl FnOnce(&mut StoreData) -> R) -> R {
        let mut d = self.data.write().unwrap();
        let r = f(&mut d);
        drop(d);
        self.mark_dirty();
        r
    }

    pub fn settings(&self) -> Settings {
        self.data.read().unwrap().settings.clone()
    }

    pub fn record_play(&self, song: &Song) {
        self.update(|d| {
            if let Some(st) = d.stats.iter_mut().find(|s| s.song.id == song.id) {
                st.count += 1;
                st.last_played = now_unix();
                st.total_ms += song.duration_ms;
                st.song = song.clone();
            } else {
                d.stats.push(PlayStat {
                    song: song.clone(),
                    count: 1,
                    last_played: now_unix(),
                    total_ms: song.duration_ms,
                });
            }
        });
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.data.read().unwrap().favorites.iter().any(|s| s.id == id)
    }

    pub fn toggle_favorite(&self, song: &Song) -> bool {
        self.update(|d| {
            if let Some(pos) = d.favorites.iter().position(|s| s.id == song.id) {
                d.favorites.remove(pos);
                false
            } else {
                d.favorites.push(song.clone());
                true
            }
        })
    }
}
