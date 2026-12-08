#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod demo;
mod icons;
mod model;
mod player;
mod store;
mod theme;
mod ui_home;
mod ui_library;
mod ui_login;
mod ui_player;
mod ui_playlists;
mod ui_search;
mod ui_settings;
mod ui_stats;
mod updater;
mod widgets;

use api::SynologyApi;
use model::*;
use player::{Player, PlayerCmd, PlayerEvent};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use store::Store;
use theme::Palette;

pub enum Msg {
    LoginOk { api: Arc<SynologyApi>, session: Session },
    DemoShowcase(Vec<demo::OnlineAlbum>),
    DemoAlbumTracks { album_key: String, songs: Vec<Song> },
    LoginErr(String),
    DemoMode,
    SongsLoaded { offset: i64, items: Vec<Song>, total: i64 },
    AlbumsLoaded(Vec<Album>),
    ArtistsLoaded(Vec<Artist>),
    AlbumSongs { album: Album, songs: Vec<Song> },
    ArtistSongs { artist: String, songs: Vec<Song> },
    SearchResults { query: String, result: SearchResult },
    CoverLoaded { key: String, img: egui::ColorImage },
    CoverFailed { key: String },
    UpdateFound(Option<updater::UpdateInfo>),
    UpdateProgress(f32),
    UpdateDone(Result<std::path::PathBuf, String>),
    DeleteResult(Result<(), String>),
    Error(String),
}

pub enum Screen {
    Home,
    Search,
    Library,
    Playlists,
    Stats,
    Settings,
}

#[derive(Clone)]
pub enum Detail {
    Album(Album),
    Artist(String),
    Playlist(String),
}

pub enum CoverState {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

pub struct Covers {
    pub map: HashMap<String, CoverState>,
}

impl Covers {
    fn new() -> Self {
        Covers { map: HashMap::new() }
    }
}

pub struct UpdateState {
    pub info: Option<updater::UpdateInfo>,
    pub checking: bool,
    pub downloading: bool,
    pub progress: f32,
    pub done_path: Option<std::path::PathBuf>,
    pub error: Option<String>,
    pub dismissed: bool,
}

impl Default for UpdateState {
    fn default() -> Self {
        UpdateState {
            info: None,
            checking: false,
            downloading: false,
            progress: 0.0,
            done_path: None,
            error: None,
            dismissed: false,
        }
    }
}

pub struct App {
    store: Arc<Store>,
    player: Player,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    api: Option<Arc<SynologyApi>>,
    mode_demo: bool,
    logged_in: bool,
    login_error: String,
    login_busy: bool,

    screen: Screen,
    detail_stack: Vec<Detail>,

    songs: Vec<Song>,
    songs_total: i64,
    songs_loading: bool,
    albums: Vec<Album>,
    artists: Vec<Artist>,
    library_loaded: bool,
    library_loading: bool,
    search_query: String,
    search_result: Option<SearchResult>,
    search_loading: bool,

    covers: Covers,
    accent: egui::Color32,
    accent_target: egui::Color32,
    accent_anim: f32,

    update: UpdateState,
    updater_started: bool,
    pal_dark: bool,
    playlist_dialog_open: bool,
    playlist_dialog_song: Option<Song>,
    new_playlist_name: String,
    rename_playlist: Option<(String, String)>,
    delete_song: Option<Song>,
    detail_data: HashMap<String, Vec<Song>>,
    detail_loading: bool,
    demo_map: HashMap<String, demo::OnlineAlbum>,
    now_playing_open: bool,
    queue_open: bool,
    volume_popup: bool,
    sleep_dialog: bool,
    stats_period_anim: f32,
    library_tab: usize,
    search_focus: bool,
    last_error: String,
    last_error_at: f64,
    shimmer_t: f32,
    quit_confirm: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> App {
        let store = Store::load();
        let settings = store.settings();
        let dark = match settings.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => true, // в egui нет системной темы — тёмная по умолчанию
        };
        theme::apply_style(&cc.egui_ctx, dark);

        let cache_dir = store.cache_dir.clone();
        let player = Player::new(cache_dir, settings.volume, settings.crossfade_sec);

        let (tx, rx) = channel::<Msg>();

        let mut app = App {
            store,
            player,
            tx,
            rx,
            api: None,
            mode_demo: false,
            logged_in: false,
            login_error: String::new(),
            login_busy: false,
            screen: Screen::Home,
            detail_stack: Vec::new(),
            songs: Vec::new(),
            songs_total: 0,
            songs_loading: false,
            albums: Vec::new(),
            artists: Vec::new(),
            library_loaded: false,
            library_loading: false,
            search_query: String::new(),
            search_result: None,
            search_loading: false,
            covers: Covers::new(),
            accent: theme::DEFAULT_ACCENT,
            accent_target: theme::DEFAULT_ACCENT,
            accent_anim: 1.0,
            update: UpdateState::default(),
            updater_started: false,
            pal_dark: dark,
            playlist_dialog_open: false,
            playlist_dialog_song: None,
            new_playlist_name: String::new(),
            rename_playlist: None,
            delete_song: None,
            detail_data: HashMap::new(),
            detail_loading: false,
            demo_map: HashMap::new(),
            now_playing_open: false,
            queue_open: false,
            volume_popup: false,
            sleep_dialog: false,
            stats_period_anim: 0.0,
            library_tab: 0,
            search_focus: false,
            last_error: String::new(),
            last_error_at: 0.0,
            shimmer_t: 0.0,
            quit_confirm: false,
        };

        if std::env::var("SONORA_DEMO").is_ok() {
            app.enter_demo();
            if let Ok(scr) = std::env::var("SONORA_SCREEN") {
                app.screen = match scr.as_str() {
                    "search" => Screen::Search,
                    "library" => Screen::Library,
                    "playlists" => Screen::Playlists,
                    "stats" => Screen::Stats,
                    "settings" => Screen::Settings,
                    _ => Screen::Home,
                };
            }
        }
        // автовход по сохранённой сессии
        let session = app.store.data.read().unwrap().session.clone();
        if let Some(sess) = session {
            if sess.mode == Session::DEMO {
                app.enter_demo();
            } else if !sess.password.is_empty() {
                app.login_busy = true;
                let tx = app.tx.clone();
                std::thread::spawn(move || {
                    let base = sess.base_url.clone();
                    let api = SynologyApi::new(&base, sess.trust_all);
                    let r = api.query_info().and_then(|_| api.login(&sess.account, &sess.password, None));
                    match r {
                        Ok(()) => {
                            let mut s2 = sess.clone();
                            s2.sid = api.sid();
                            tx.send(Msg::LoginOk { api, session: s2 }).ok();
                            return;
                        }
                        Err(e) => { tx.send(Msg::LoginErr(e.to_string())).ok(); },
                    }
                });
            }
        }
        app
    }

    fn palette(&self) -> Palette {
        if self.pal_dark {
            Palette::dark(self.accent)
        } else {
            Palette::light(self.accent)
        }
    }

    fn enter_demo(&mut self) {
        self.mode_demo = true;
        self.logged_in = true;
        self.login_busy = false;
        let resolver: player::UrlResolver = Arc::new(|song: &Song| {
            if song.url.is_empty() { None } else { Some(song.url.clone()) }
        });
        self.player.set_resolver(Some(resolver));
        self.library_loading = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let albums = demo::default_showcase();
            tx.send(Msg::DemoShowcase(albums)).ok();
        });
    }

    fn login_nas(&mut self, server: &str, port: &str, https: bool, trust_all: bool, account: &str, password: &str, otp: &str) {
        self.login_busy = true;
        self.login_error = String::new();
        let base = match SynologyApi::normalize_base(server, https, port) {
            Ok(b) => b,
            Err(e) => {
                self.login_error = e;
                self.login_busy = false;
                return;
            }
        };
        let tx = self.tx.clone();
        let account = account.to_string();
        let password = password.to_string();
        let otp = otp.to_string();
        std::thread::spawn(move || {
            let api = SynologyApi::new(&base, trust_all);
            let r = api
                .query_info()
                .and_then(|_| api.login(&account, &password, if otp.is_empty() { None } else { Some(&otp) }));
            match r {
                Ok(()) => {
                    let session = Session {
                        mode: Session::NAS.to_string(),
                        base_url: base.clone(),
                        server: server_clean(&base),
                        https,
                        account,
                        sid: api.sid(),
                        trust_all,
                        port: port_extract(&base),
                        password,
                    };
                    tx.send(Msg::LoginOk { api, session }).ok();
                        return;
                }
                Err(e) => { tx.send(Msg::LoginErr(e.to_string())).ok(); },
            }
        });
    }

    fn setup_resolver(&self) {
        if let Some(api) = &self.api {
            let api = api.clone();
            let transcode = self.store.settings().transcode;
            let resolver: player::UrlResolver = Arc::new(move |song: &Song| {
                if !song.url.is_empty() {
                    return Some(song.url.clone());
                }
                api.stream_url(song, transcode)
            });
            self.player.set_resolver(Some(resolver));
        }
    }

    fn load_library(&mut self) {
        if self.library_loading {
            return;
        }
        self.library_loading = true;
        if self.mode_demo {
            return;
        }
        let Some(api) = self.api.clone() else { return };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            // треки грузим порциями
            let mut offset = 0i64;
            let limit = 500i64;
            let mut first = true;
            loop {
                match api.songs(offset, limit, &[]) {
                    Ok((items, total)) => {
                        let count = items.len() as i64;
                        tx.send(Msg::SongsLoaded { offset, items, total }).ok();
                        offset += count;
                        if count < limit || offset >= total {
                            break;
                        }
                        first = false;
                        let _ = first;
                    }
                    Err(e) => {
                        tx.send(Msg::Error(e.to_string())).ok();
                        break;
                    }
                }
            }
            match api.albums() {
                Ok(a) => tx.send(Msg::AlbumsLoaded(a)).ok(),
                Err(e) => tx.send(Msg::Error(e.to_string())).ok(),
            };
            match api.artists() {
                Ok(a) => tx.send(Msg::ArtistsLoaded(a)).ok(),
                Err(e) => tx.send(Msg::Error(e.to_string())).ok(),
            }
        });
    }

    pub fn cover_key_song(&self, song: &Song) -> Option<String> {
        if !song.cover_url.is_empty() {
            return Some(song.cover_url.clone());
        }
        if self.mode_demo || song.album.is_empty() {
            return None;
        }
        self.api.as_ref().and_then(|api| api.song_cover(song))
    }

    pub fn cover_key_album(&self, album: &Album) -> Option<String> {
        if self.mode_demo {
            return self.demo_map.get(&album.name).map(|oa| oa.cover());
        }
        self.api.as_ref().and_then(|api| api.album_cover(album))
    }

    /// Запрашивает обложку: возвращает состояние, при необходимости запускает загрузку.
    fn cover(&mut self, key: &str) -> Option<&CoverState> {
        if self.covers.map.contains_key(key) {
            return self.covers.map.get(key);
        }
        self.covers.map.insert(key.to_string(), CoverState::Loading);
        let tx = self.tx.clone();
        let url = key.to_string();
        let key2 = key.to_string();
        std::thread::spawn(move || {
            use std::io::Read as _;
            let result = crate::api::http_get(&url, 25)
                .map_err(|e| e.to_string())
                .and_then(|resp| {
                    let mut bytes = Vec::new();
                    resp.into_reader().take(8_000_000).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                    Ok(bytes)
                })
                .and_then(|bytes| image::load_from_memory(&bytes).map_err(|e| e.to_string()))
                .map(|img| {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
                });
            match result {
                Ok(img) => tx.send(Msg::CoverLoaded { key: key2, img }).ok(),
                Err(_) => tx.send(Msg::CoverFailed { key: key2 }).ok(),
            }
        });
        self.covers.map.get(key)
    }

    fn play(&self, list: Vec<Song>, start: usize, shuffled: bool) {
        self.player.send(PlayerCmd::PlayQueue { list, start, shuffled });
    }

    fn create_playlist(&mut self, name: &str) -> String {
        let id = format!("pl-{}", now_unix());
        self.store.update(|d| {
            d.playlists.push(Playlist {
                id: id.clone(),
                name: name.to_string(),
                songs: Vec::new(),
                created_at: now_unix(),
            });
        });
        id
    }

    fn handle_msgs(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::LoginOk { api, session } => {
                    self.api = Some(api);
                    self.mode_demo = false;
                    self.logged_in = true;
                    self.login_busy = false;
                    self.login_error.clear();
                    self.store.update(|d| d.session = Some(session));
                    self.setup_resolver();
                    self.load_library();
                    self.check_updates(false);
                }
                Msg::LoginErr(e) => {
                    self.login_busy = false;
                    self.login_error = e;
                }
                Msg::DemoShowcase(albums) => {
                    self.library_loading = false;
                    self.library_loaded = true;
                    self.demo_map.clear();
                    self.albums = albums.iter().map(|oa| oa.to_album()).collect();
                    self.artists = {
                        let mut seen = std::collections::HashSet::new();
                        let mut v = Vec::new();
                        for a in albums.iter() {
                            if !a.artist.is_empty() && seen.insert(a.artist.clone()) {
                                v.push(Artist { name: a.artist.clone() });
                            }
                        }
                        v
                    };
                    for oa in &albums {
                        self.demo_map.insert(oa.title.clone(), oa.clone());
                    }
                    self.songs_total = 0;
                    // грузим треки первых трёх релизов для витрины
                    let tx2 = self.tx.clone();
                    let first: Vec<demo::OnlineAlbum> = albums.iter().take(3).cloned().collect();
                    std::thread::spawn(move || {
                        for oa in first {
                            if let Ok(songs) = demo::archive_tracks(&oa) {
                                tx2.send(Msg::DemoAlbumTracks { album_key: oa.title.clone(), songs }).ok();
                            }
                        }
                    });
                }
                Msg::DemoAlbumTracks { album_key, songs } => {
                    self.detail_data.entry(format!("albumdemo:{}", album_key)).or_insert_with(|| songs.clone());
                    self.songs.extend(songs);
                    self.songs.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
                    self.songs_total = self.songs.len() as i64;
                }
                Msg::DemoMode => {
                    self.enter_demo();
                }
                Msg::SongsLoaded { offset, items, total } => {
                    if offset == 0 {
                        self.songs = items;
                    } else {
                        self.songs.extend(items);
                    }
                    self.songs_total = total;
                    if self.songs.len() as i64 >= total || items_complete(total, self.songs.len()) {
                        self.library_loaded = true;
                        self.library_loading = false;
                    }
                }
                Msg::AlbumsLoaded(a) => self.albums = a,
                Msg::ArtistsLoaded(a) => self.artists = a,
                Msg::AlbumSongs { album, songs } => {
                    if album.artist.is_empty() && album.name.starts_with("album:") {
                        self.detail_data.insert(album.name, songs);
                    } else {
                        self.detail_data.insert(format!("album:{}:{}", album.artist, album.name), songs);
                    }
                    self.detail_loading = false;
                }
                Msg::ArtistSongs { artist, songs } => {
                    self.detail_data.insert(format!("artist:{}", artist), songs);
                    self.detail_loading = false;
                }
                Msg::SearchResults { query, result } => {
                    if query == self.search_query {
                        self.search_result = Some(result);
                        self.search_loading = false;
                    }
                }
                Msg::CoverLoaded { key, img } => {
                    // динамический акцент от обложки текущего трека
                    let cur_key = self
                        .player
                        .state
                        .read()
                        .unwrap()
                        .current
                        .as_ref()
                        .and_then(|s| self.cover_key_song(s));
                    if Some(&key) == cur_key.as_ref() && self.store.settings().dynamic_colors {
                        self.accent_target = theme::accent_from_image(&img);
                        self.accent_anim = 0.0;
                    }
                    let tex = ctx.load_texture(&key, img, egui::TextureOptions::LINEAR);
                    self.covers.map.insert(key, CoverState::Ready(tex));
                }
                Msg::CoverFailed { key } => {
                    self.covers.map.insert(key, CoverState::Failed);
                }
                Msg::UpdateFound(info) => {
                    self.update.checking = false;
                    if info.is_some() {
                        self.update.info = info;
                    }
                }
                Msg::UpdateProgress(p) => self.update.progress = p,
                Msg::UpdateDone(r) => {
                    self.update.downloading = false;
                    match r {
                        Ok(p) => self.update.done_path = Some(p),
                        Err(e) => self.update.error = Some(e),
                    }
                }
                Msg::DeleteResult(r) => {
                    if let Err(e) = r {
                        self.error(&format!("Не удалось удалить: {}", e));
                    } else {
                        if let Some(song) = &self.delete_song {
                            let id = song.id.clone();
                            self.songs.retain(|s| s.id != id);
                            self.store.update(|d| {
                                d.favorites.retain(|s| s.id != id);
                                for p in d.playlists.iter_mut() {
                                    p.songs.retain(|s| s.id != id);
                                }
                            });
                        }
                        self.error("Трек удалён с NAS");
                    }
                    self.delete_song = None;
                }
                Msg::Error(e) => {
                    self.library_loading = false;
                    self.error(&e);
                }
            }
        }

        // события плеера
        while let Ok(ev) = self.player.events.try_recv() {
            match ev {
                PlayerEvent::SongStarted(song) => {
                    self.store.record_play(&song);
                    // сброс акцента, если у трека нет обложки
                    if self.cover_key_song(&song).is_none() {
                        self.accent_target = theme::DEFAULT_ACCENT;
                        self.accent_anim = 0.0;
                    }
                }
                PlayerEvent::QueueEnded => {}
            }
        }
    }

    fn error(&mut self, msg: impl Into<String>) {
        self.last_error = msg.into();
        self.last_error_at = now_unix() as f64 / 1000.0;
    }

    fn check_updates(&mut self, manual: bool) {
        if self.update.checking {
            return;
        }
        self.update.checking = true;
        if manual {
            self.update.dismissed = false;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let info = updater::check(updater::CURRENT_VERSION);
            tx.send(Msg::UpdateFound(info)).ok();
        });
    }

    fn start_update_download(&mut self) {
        let Some(info) = self.update.info.clone() else { return };
        self.update.downloading = true;
        self.update.progress = 0.0;
        self.update.error = None;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let target = std::env::temp_dir().join(&info.asset_name);
            let txp = tx.clone();
            let r = updater::download(&info.asset_url, &target, move |p| {
                txp.send(Msg::UpdateProgress(p)).ok();
            })
            .map(|_| target);
            tx.send(Msg::UpdateDone(r)).ok();
        });
    }

    fn load_detail(&mut self, detail: &Detail) {
        if self.mode_demo {
            let key = detail_key(detail);
            if self.detail_data.contains_key(&key) || self.detail_loading {
                return;
            }
            match detail {
                Detail::Album(a) => {
                    // если треки уже подгружены витриной — используем их
                    let pre = format!("albumdemo:{}", a.name);
                    if let Some(songs) = self.detail_data.get(&pre).cloned() {
                        self.detail_data.insert(key, songs);
                        return;
                    }
                    if let Some(oa) = self.demo_map.get(&a.name).cloned() {
                        self.detail_loading = true;
                        let tx = self.tx.clone();
                        let key2 = key.clone();
                        std::thread::spawn(move || {
                            let songs = demo::archive_tracks(&oa).unwrap_or_default();
                            tx.send(Msg::AlbumSongs {
                                album: crate::model::Album { name: key2, artist: String::new(), year: 0 },
                                songs,
                            })
                            .ok();
                        });
                    } else {
                        self.detail_data.insert(key, Vec::new());
                    }
                }
                Detail::Artist(name) => {
                    let filtered: Vec<Song> = self
                        .songs
                        .iter()
                        .filter(|s| s.artist == *name || s.album_artist == *name)
                        .cloned()
                        .collect();
                    self.detail_data.insert(key, filtered);
                }
                Detail::Playlist(_) => {}
            }
            return;
        }
        let key = detail_key(detail);
        if self.detail_data.contains_key(&key) || self.detail_loading {
            return;
        }
        let Some(api) = self.api.clone() else { return };
        self.detail_loading = true;
        let tx = self.tx.clone();
        let d = detail.clone();
        std::thread::spawn(move || match d {
            Detail::Album(album) => {
                let filter = [
                    ("album", album.name.clone()),
                    ("album_artist", album.artist.clone()),
                ];
                let r = api.songs(0, 1000, &filter);
                if let Ok((songs, _)) = r {
                    tx.send(Msg::AlbumSongs { album, songs }).ok();
                }
            }
            Detail::Artist(name) => {
                let filter = [("artist", name.clone())];
                let r = api.songs(0, 2000, &filter);
                let mut songs = r.map(|(s, _)| s).unwrap_or_default();
                if songs.is_empty() {
                    let filter2 = [("album_artist", name.clone())];
                    songs = api.songs(0, 2000, &filter2).map(|(s, _)| s).unwrap_or_default();
                }
                tx.send(Msg::ArtistSongs { artist: name, songs }).ok();
            }
            Detail::Playlist(_) => {}
        });
    }
}

fn items_complete(total: i64, got: usize) -> bool {
    total > 0 && got as i64 >= total
}

fn server_clean(base: &str) -> String {
    base.trim_start_matches("http://")
        .trim_start_matches("https://")
        .split(':')
        .next()
        .unwrap_or("")
        .to_string()
}

fn port_extract(base: &str) -> String {
    base.rsplit(':').next().unwrap_or("5000").trim_end_matches('/').to_string()
}

pub fn detail_key(d: &Detail) -> String {
    match d {
        Detail::Album(a) => format!("album:{}:{}", a.artist, a.name),
        Detail::Artist(a) => format!("artist:{}", a),
        Detail::Playlist(id) => format!("playlist:{}", id),
    }
}

thread_local! {
    static START_TS: std::cell::Cell<u128> = std::cell::Cell::new(0);
    static SHOT_SENT: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

fn main() -> eframe::Result<()> {
    START_TS.with(|s| s.set(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Sonora")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([760.0, 520.0]);
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/icon.png")) {
        let rgba = img.to_rgba8();
        viewport = viewport.with_icon(egui::IconData {
            rgba: rgba.as_raw().clone(),
            width: rgba.width(),
            height: rgba.height(),
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native("Sonora", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_msgs(ctx);
        self.store.flush_if_dirty();

        // анимация акцентного цвета
        if self.accent_anim < 1.0 {
            self.accent_anim = (self.accent_anim + 0.04).min(1.0);
            let t = ease_in_out(self.accent_anim);
            self.accent = lerp_color(self.accent, self.accent_target, t);
            if self.accent_anim >= 1.0 {
                self.accent = self.accent_target;
            }
        }
        self.shimmer_t += 0.016;

        let pal = self.palette();

        if !self.logged_in {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(pal.bg))
                .show(ctx, |ui| self.login_screen(ui, &pal));
        } else {
            self.main_ui(ctx, &pal);
        }

        // всплывающая ошибка/уведомление
        if !self.last_error.is_empty() {
            let age = now_unix() as f64 / 1000.0 - self.last_error_at;
            if age < 4.0 {
                let alpha = if age > 3.0 { (4.0 - age) as f32 } else { 1.0 };
                egui::Area::new(egui::Id::new("toast"))
                    .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -90.0))
                    .show(ctx, |ui| {
                        ui.scope_builder(egui::UiBuilder::new().max_rect(ui.max_rect()), |ui| {
                            ui.set_opacity(alpha);
                            egui::Frame::new()
                                .fill(pal.bg_card)
                                .stroke(egui::Stroke::new(1.0, pal.border))
                                .corner_radius(egui::CornerRadius::same(12))
                                .inner_margin(egui::Margin::symmetric(18, 10))
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new(&self.last_error).color(pal.fg).size(13.0));
                                });
                        });
                    });
                ctx.request_repaint();
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        if std::env::var("SONORA_AUTOSHOT").is_ok() {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
            let start = START_TS.with(|s| s.get());
            let delay_ms: u128 = std::env::var("SONORA_SHOT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
            if t > start + delay_ms && !SHOT_SENT.with(|s| s.get()) {
                SHOT_SENT.with(|s| s.set(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
        }
        if let Some(img) = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        }) {
            let img = img.clone();
            let out = std::env::var("SONORA_AUTOSHOT").unwrap_or_else(|_| "/tmp/sonora-shot.png".to_string());
            std::thread::spawn(move || {
                let w = img.width() as u32;
                let h = img.height() as u32;
                let mut bytes = Vec::with_capacity((w * h * 4) as usize);
                for px in img.pixels.iter() {
                    bytes.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
                }
                if let Some(rgba) = image::RgbaImage::from_raw(w, h, bytes) {
                    rgba.save(&out).ok();
                }
            });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.store.write_now();
    }
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    egui::Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

pub struct Arc2;
pub type Shared<T> = Arc<Mutex<T>>;
