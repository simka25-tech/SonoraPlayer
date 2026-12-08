use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Song {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default, alias = "albumArtist")]
    pub album_artist: String,
    #[serde(default, alias = "durationMs")]
    pub duration_ms: i64,
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub track: i32,
    #[serde(default)]
    pub bitrate: i32,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub url: String,
    #[serde(default, alias = "coverUrl")]
    pub cover_url: String,
    #[serde(default)]
    pub license: String,
    #[serde(default, alias = "pageUrl")]
    pub page_url: String,
}

impl Song {
    pub fn is_online(&self) -> bool {
        self.id.starts_with("net:") || self.id.starts_with("demo:")
    }
    pub fn display_artist(&self) -> &str {
        if self.artist.is_empty() { &self.album_artist } else { &self.artist }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Album {
    pub name: String,
    pub artist: String,
    #[serde(default)]
    pub year: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Artist {
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct SearchResult {
    pub songs: Vec<Song>,
    pub albums: Vec<Album>,
    pub artists: Vec<Artist>,
}

impl SearchResult {
    pub fn is_empty(&self) -> bool {
        self.songs.is_empty() && self.albums.is_empty() && self.artists.is_empty()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Session {
    pub mode: String,
    #[serde(default, alias = "baseUrl")]
    pub base_url: String,
    #[serde(default)]
    pub server: String,
    #[serde(default)]
    pub https: bool,
    #[serde(default)]
    pub account: String,
    #[serde(default)]
    pub sid: String,
    #[serde(default, alias = "trustAll")]
    pub trust_all: bool,
    #[serde(default)]
    pub port: String,
    #[serde(default)]
    pub password: String,
}

impl Session {
    pub const DEMO: &'static str = "demo";
    pub const NAS: &'static str = "nas";
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayStat {
    pub song: Song,
    pub count: u32,
    #[serde(alias = "lastPlayed")]
    pub last_played: i64,
    /// Суммарное время прослушивания в миллисекундах
    #[serde(default, alias = "totalMs")]
    pub total_ms: i64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self { ThemeMode::System }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "def_true", alias = "dynamicColors")]
    pub dynamic_colors: bool,
    #[serde(default)]
    pub transcode: bool,
    #[serde(default, alias = "themeMode")]
    pub theme_mode: ThemeMode,
    #[serde(default = "def_vol")]
    pub volume: f32,
    #[serde(default, alias = "profileName")]
    pub profile_name: String,
    #[serde(default, alias = "profileEmoji")]
    pub profile_emoji: String,
    #[serde(default, alias = "crossfadeSec")]
    pub crossfade_sec: u32,
}

fn def_true() -> bool { true }
fn def_vol() -> f32 { 0.8 }

impl Default for Settings {
    fn default() -> Self {
        Settings {
            dynamic_colors: true,
            transcode: false,
            theme_mode: ThemeMode::System,
            volume: 0.8,
            profile_name: String::new(),
            profile_emoji: String::new(),
            crossfade_sec: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub songs: Vec<Song>,
    #[serde(default, alias = "createdAt")]
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StoreData {
    pub session: Option<Session>,
    #[serde(default)]
    pub favorites: Vec<Song>,
    #[serde(default)]
    pub stats: Vec<PlayStat>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub playlists: Vec<Playlist>,
}

pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn fmt_duration(ms: i64) -> String {
    let s = (ms / 1000).max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, sec)
    } else {
        format!("{}:{:02}", m, sec)
    }
}

pub fn fmt_duration_long(ms: i64) -> String {
    let s = (ms / 1000).max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    if h > 0 {
        format!("{} ч {} мин", h, m)
    } else {
        format!("{} мин", m)
    }
}
