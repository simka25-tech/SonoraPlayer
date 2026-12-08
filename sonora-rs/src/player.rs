use crate::model::Song;
use std::collections::HashMap;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

#[derive(Clone, Debug)]
pub enum PlayerCmd {
    PlayQueue { list: Vec<Song>, start: usize, shuffled: bool },
    Toggle,
    Play,
    Pause,
    Next,
    Prev,
    SeekTo(i64),
    SetVolume(f32),
    ToggleMute,
    ToggleShuffle,
    CycleRepeat,
    PlayAt(usize),
    Enqueue(Vec<Song>),
    PlayNext(Song),
    RemoveAt(usize),
    ClearQueue,
    SetCrossfade(u32),
    SleepTimer(Option<i64>, bool),
    Shutdown,
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub current: Option<Song>,
    pub is_playing: bool,
    pub buffering: bool,
    pub duration_ms: i64,
    pub position_ms: i64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub queue: Vec<Song>,
    pub index: usize,
    pub volume: f32,
    pub muted: bool,
    pub error: Option<String>,
    pub generation: u64,
    pub sleep_ends_at: Option<i64>,
    pub sleep_end_of_track: bool,
}

impl Default for PlayerState {
    fn default() -> Self {
        PlayerState {
            current: None,
            is_playing: false,
            buffering: false,
            duration_ms: 0,
            position_ms: 0,
            shuffle: false,
            repeat: RepeatMode::Off,
            queue: Vec::new(),
            index: 0,
            volume: 0.8,
            muted: false,
            error: None,
            generation: 0,
            sleep_ends_at: None,
            sleep_end_of_track: false,
        }
    }
}

pub type UrlResolver = Arc<dyn Fn(&Song) -> Option<String> + Send + Sync>;
pub type ResolverSlot = Arc<RwLock<Option<UrlResolver>>>;

#[derive(Clone, Debug)]
pub enum PlayerEvent {
    SongStarted(Song),
    QueueEnded,
}

pub struct Player {
    pub cmd: Sender<PlayerCmd>,
    pub state: Arc<RwLock<PlayerState>>,
    pub events: Receiver<PlayerEvent>,
    pub resolver_slot: ResolverSlot,
    shutdown: Arc<AtomicBool>,
}

pub fn cache_file_for(cache_dir: &std::path::Path, song: &Song) -> PathBuf {
    let ext = if song.format.is_empty() {
        "mp3".to_string()
    } else {
        song.format.chars().filter(|c| c.is_ascii_alphanumeric()).take(5).collect()
    };
    let mut h: u64 = 5381;
    for b in song.id.bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    cache_dir.join(format!("{:x}.{}", h, ext))
}

/// Скачивает трек в кэш (если ещё не скачан).
pub fn ensure_cached(cache_dir: &std::path::Path, song: &Song, url: &str) -> Result<PathBuf, String> {
    let target = cache_file_for(cache_dir, song);
    if target.exists() && std::fs::metadata(&target).map(|m| m.len() > 100_000).unwrap_or(false) {
        return Ok(target);
    }
    let tmp = target.with_extension("part");
    std::fs::remove_file(&tmp).ok();
    let resp = crate::api::http_get(url, 130)
        .map_err(|e| format!("Ошибка загрузки: {}", e))?;
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("Обрыв загрузки: {}", e))?;
    drop(file);
    let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if size < 10_000 {
        std::fs::remove_file(&tmp).ok();
        return Err("Сервер вернул пустой поток".into());
    }
    std::fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    Ok(target)
}

enum Deck {
    Empty,
    Ready(rodio::Sink),
}

struct DownloadSlot {
    path: Option<PathBuf>,
    error: Option<String>,
}

fn start_download(
    pending: &Arc<Mutex<HashMap<String, Arc<Mutex<DownloadSlot>>>>>,
    cache_dir: PathBuf,
    song: Song,
    url: String,
) -> Arc<Mutex<DownloadSlot>> {
    {
        let map = pending.lock().unwrap();
        if let Some(existing) = map.get(&song.id) {
            return existing.clone();
        }
    }
    let slot = Arc::new(Mutex::new(DownloadSlot { path: None, error: None }));
    pending.lock().unwrap().insert(song.id.clone(), slot.clone());
    let map_ref = pending.clone();
    let id = song.id.clone();
    let slot2 = slot.clone();
    std::thread::Builder::new()
        .name("sonora-dl".into())
        .spawn(move || {
            let target = cache_file_for(&cache_dir, &song);
            let result = if target.exists() && std::fs::metadata(&target).map(|m| m.len() > 100_000).unwrap_or(false) {
                Ok(target)
            } else {
                ensure_cached(&cache_dir, &song, &url)
            };
            match result {
                Ok(p) => slot2.lock().unwrap().path = Some(p),
                Err(e) => slot2.lock().unwrap().error = Some(e),
            }
            map_ref.lock().unwrap().remove(&id);
        })
        .ok();
    slot
}

impl Player {
    pub fn new(cache_dir: PathBuf, initial_volume: f32, initial_crossfade: u32) -> Player {
        let (cmd_tx, cmd_rx) = channel::<PlayerCmd>();
        let (ev_tx, ev_rx) = channel::<PlayerEvent>();
        let state = Arc::new(RwLock::new(PlayerState {
            volume: initial_volume,
            ..Default::default()
        }));
        let shutdown = Arc::new(AtomicBool::new(false));
        let resolver_slot: ResolverSlot = Arc::new(RwLock::new(None));

        let st = state.clone();
        let sd = shutdown.clone();
        let rs = resolver_slot.clone();
        std::thread::Builder::new()
            .name("sonora-player".into())
            .spawn(move || engine_loop(cmd_rx, ev_tx, st, cache_dir, sd, rs, initial_crossfade))
            .ok();

        Player { cmd: cmd_tx, state, events: ev_rx, resolver_slot, shutdown }
    }

    pub fn send(&self, c: PlayerCmd) {
        self.cmd.send(c).ok();
    }

    pub fn read(&self) -> PlayerState {
        self.state.read().unwrap().clone()
    }

    pub fn set_resolver(&self, r: Option<UrlResolver>) {
        *self.resolver_slot.write().unwrap() = r;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        self.cmd.send(PlayerCmd::Shutdown).ok();
    }
}

struct Eng {
    queue: Vec<Song>,
    original: Vec<Song>,
    index: usize,
    shuffle: bool,
    repeat: RepeatMode,
    crossfade_ms: i64,
    volume: f32,
    muted: bool,
    cur_song: Option<Song>,
    cur_slot: Option<Arc<Mutex<DownloadSlot>>>,
    next_preload: Option<(String, Arc<Mutex<DownloadSlot>>)>,
    preload_requested: bool,
    crossfade_started: bool,
    want_play: bool,
    failures: u32,
    sleep_ends_at: Option<i64>,
    sleep_end_of_track: bool,
}

impl Eng {
    fn new(vol: f32, crossfade: u32) -> Eng {
        Eng {
            queue: Vec::new(),
            original: Vec::new(),
            index: 0,
            shuffle: false,
            repeat: RepeatMode::Off,
            crossfade_ms: crossfade.min(12) as i64 * 1000,
            volume: vol,
            muted: false,
            cur_song: None,
            cur_slot: None,
            next_preload: None,
            preload_requested: false,
            crossfade_started: false,
            want_play: false,
            failures: 0,
            sleep_ends_at: None,
            sleep_end_of_track: false,
        }
    }

    fn next_index(&self) -> Option<usize> {
        if self.queue.is_empty() {
            return None;
        }
        if self.index + 1 < self.queue.len() {
            Some(self.index + 1)
        } else if self.repeat == RepeatMode::All {
            Some(0)
        } else {
            None
        }
    }

    fn peek_next(&self) -> Option<Song> {
        self.next_index().and_then(|i| self.queue.get(i).cloned())
    }

    /// Переход вперёд. manual — по кнопке: тогда всегда зацикливаем.
    fn advance(&mut self, manual: bool) -> bool {
        if self.queue.is_empty() {
            return false;
        }
        if self.index + 1 < self.queue.len() {
            self.index += 1;
            true
        } else if self.repeat == RepeatMode::All || manual {
            self.index = 0;
            true
        } else {
            false
        }
    }

    /// Перемешать/размешать остаток очереди, текущий трек остаётся первым.
    fn reshuffle(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        let cur = self.queue[self.index.min(self.queue.len() - 1)].clone();
        let base: Vec<Song> = if !self.original.is_empty() { self.original.clone() } else { self.queue.clone() };
        let mut rest: Vec<Song> = base.iter().filter(|s| s.id != cur.id).cloned().collect();
        if self.shuffle {
            use rand::seq::SliceRandom;
            rest.shuffle(&mut rand::thread_rng());
        }
        let mut newq = vec![cur];
        newq.extend(rest);
        self.queue = newq;
        self.index = 0;
    }
}

fn engine_loop(
    cmd_rx: Receiver<PlayerCmd>,
    events: Sender<PlayerEvent>,
    state: Arc<RwLock<PlayerState>>,
    cache_dir: PathBuf,
    shutdown: Arc<AtomicBool>,
    resolver_slot: ResolverSlot,
    initial_crossfade: u32,
) {
    let stream = match rodio::OutputStream::try_default() {
        Ok((s, h)) => Some((s, h)),
        Err(e) => {
            state.write().unwrap().error = Some(format!("Нет аудио-устройства: {}", e));
            None
        }
    };
    let initial_volume = state.read().unwrap().volume;
    let mut eng = Eng::new(initial_volume, initial_crossfade);

    let mut deck_a = Deck::Empty;
    let mut deck_b = Deck::Empty;
    let pending_dl: Arc<Mutex<HashMap<String, Arc<Mutex<DownloadSlot>>>>> = Arc::new(Mutex::new(HashMap::new()));

    macro_rules! set_state {
        ($f:expr) => {{
            let mut s = state.write().unwrap();
            #[allow(clippy::redundant_closure_call)]
            ($f)(&mut s);
        }};
    }

    // Старт загрузки и подготовки текущего трека
    macro_rules! start_current {
        () => {{
            let song = eng.queue.get(eng.index).cloned();
            if let Some(song) = song {
                let resolver = resolver_slot.read().unwrap().clone();
                let url = resolver.as_ref().and_then(|r| r(&song));
                if let Some(url) = url {
                    eng.cur_slot = Some(start_download(&pending_dl, cache_dir.clone(), song.clone(), url));
                    eng.cur_song = Some(song.clone());
                    eng.crossfade_started = false;
                    set_state!(|s: &mut PlayerState| {
                        s.current = Some(song.clone());
                        s.buffering = true;
                        s.generation = s.generation.wrapping_add(1);
                        s.position_ms = 0;
                        s.duration_ms = song.duration_ms;
                    });
                } else {
                    set_state!(|s: &mut PlayerState| s.error = Some("Нет ссылки на поток".into()));
                }
            }
        }};
    }

    macro_rules! hard_reset_decks {
        () => {{
            stop_deck(&mut deck_a);
            stop_deck(&mut deck_b);
            eng.cur_slot = None;
            eng.next_preload = None;
            eng.preload_requested = false;
            eng.crossfade_started = false;
        }};
    }

    loop {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                PlayerCmd::Shutdown => return,
                PlayerCmd::PlayQueue { list, start, shuffled } => {
                    if list.is_empty() {
                        continue;
                    }
                    eng.original = list.clone();
                    eng.shuffle = shuffled;
                    eng.failures = 0;
                    if shuffled {
                        use rand::seq::SliceRandom;
                        let mut rng = rand::thread_rng();
                        let first = rand::Rng::gen_range(&mut rng, 0..list.len());
                        let mut rest: Vec<Song> = list.iter().filter(|s| s.id != list[first].id).cloned().collect();
                        rest.shuffle(&mut rng);
                        eng.queue = vec![list[first].clone()].into_iter().chain(rest).collect();
                        eng.index = 0;
                        eng.repeat = RepeatMode::All;
                    } else {
                        eng.queue = list;
                        eng.index = start.min(eng.queue.len().saturating_sub(1));
                    }
                    hard_reset_decks!();
                    eng.want_play = true;
                    start_current!();
                    set_state!(|s: &mut PlayerState| {
                        s.queue = eng.queue.clone();
                        s.index = eng.index;
                        s.shuffle = eng.shuffle;
                        s.repeat = eng.repeat;
                        s.error = None;
                    });
                }
                PlayerCmd::Toggle => {
                    if let Deck::Ready(sink) = &deck_a {
                        if sink.is_paused() {
                            sink.play();
                            eng.want_play = true;
                        } else {
                            sink.pause();
                            eng.want_play = false;
                        }
                    } else if eng.cur_song.is_some() {
                        eng.want_play = !eng.want_play;
                        if eng.want_play {
                            eng.want_play = true;
                        }
                    } else if !eng.queue.is_empty() {
                        eng.want_play = true;
                        start_current!();
                    }
                }
                PlayerCmd::Play => {
                    if let Deck::Ready(sink) = &deck_a {
                        sink.play();
                    }
                    eng.want_play = true;
                }
                PlayerCmd::Pause => {
                    if let Deck::Ready(sink) = &deck_a {
                        sink.pause();
                    }
                    eng.want_play = false;
                }
                PlayerCmd::Next => {
                    eng.failures = 0;
                    eng.advance(true);
                    hard_reset_decks!();
                    eng.want_play = true;
                    start_current!();
                    set_state!(|s: &mut PlayerState| {
                        s.index = eng.index;
                        s.queue = eng.queue.clone();
                    });
                }
                PlayerCmd::Prev => {
                    let pos = if let Deck::Ready(sink) = &deck_a { sink.get_pos().as_millis() as i64 } else { 0 };
                    if pos > 3000 {
                        if let Deck::Ready(sink) = &deck_a {
                            sink.try_seek(Duration::ZERO).ok();
                        }
                        eng.crossfade_started = false;
                    } else {
                        if eng.index > 0 {
                            eng.index -= 1;
                        } else {
                            eng.index = eng.queue.len().saturating_sub(1);
                        }
                        hard_reset_decks!();
                        eng.want_play = true;
                        start_current!();
                        set_state!(|s: &mut PlayerState| s.index = eng.index);
                    }
                }
                PlayerCmd::SeekTo(ms) => {
                    if let Deck::Ready(sink) = &deck_a {
                        sink.try_seek(Duration::from_millis(ms.max(0) as u64)).ok();
                        eng.crossfade_started = false;
                        stop_deck(&mut deck_b);
                    }
                }
                PlayerCmd::SetVolume(v) => {
                    eng.volume = v.clamp(0.0, 1.0);
                    set_state!(|s: &mut PlayerState| s.volume = eng.volume);
                }
                PlayerCmd::ToggleMute => {
                    eng.muted = !eng.muted;
                    set_state!(|s: &mut PlayerState| s.muted = eng.muted);
                }
                PlayerCmd::ToggleShuffle => {
                    eng.shuffle = !eng.shuffle;
                    eng.reshuffle();
                    eng.preload_requested = false;
                    eng.next_preload = None;
                    set_state!(|s: &mut PlayerState| {
                        s.shuffle = eng.shuffle;
                        s.queue = eng.queue.clone();
                        s.index = eng.index;
                    });
                }
                PlayerCmd::CycleRepeat => {
                    eng.repeat = match eng.repeat {
                        RepeatMode::Off => RepeatMode::All,
                        RepeatMode::All => RepeatMode::One,
                        RepeatMode::One => RepeatMode::Off,
                    };
                    set_state!(|s: &mut PlayerState| s.repeat = eng.repeat);
                }
                PlayerCmd::PlayAt(i) => {
                    if i < eng.queue.len() {
                        eng.index = i;
                        hard_reset_decks!();
                        eng.failures = 0;
                        eng.want_play = true;
                        start_current!();
                        set_state!(|s: &mut PlayerState| s.index = eng.index);
                    }
                }
                PlayerCmd::Enqueue(songs) => {
                    let was_empty = eng.queue.is_empty();
                    eng.queue.extend(songs);
                    eng.original = eng.queue.clone();
                    if was_empty {
                        eng.index = 0;
                        eng.want_play = true;
                        start_current!();
                    }
                    set_state!(|s: &mut PlayerState| s.queue = eng.queue.clone());
                }
                PlayerCmd::PlayNext(song) => {
                    if eng.queue.is_empty() {
                        eng.queue.push(song);
                        eng.original = eng.queue.clone();
                        eng.index = 0;
                        eng.want_play = true;
                        start_current!();
                    } else {
                        let pos = (eng.index + 1).min(eng.queue.len());
                        eng.queue.insert(pos, song);
                        eng.original = eng.queue.clone();
                    }
                    set_state!(|s: &mut PlayerState| s.queue = eng.queue.clone());
                }
                PlayerCmd::RemoveAt(i) => {
                    if i < eng.queue.len() && i != eng.index {
                        eng.queue.remove(i);
                        if i < eng.index && eng.index > 0 {
                            eng.index -= 1;
                        }
                        eng.original = eng.queue.clone();
                        set_state!(|s: &mut PlayerState| {
                            s.queue = eng.queue.clone();
                            s.index = eng.index;
                        });
                    }
                }
                PlayerCmd::ClearQueue => {
                    hard_reset_decks!();
                    eng.queue.clear();
                    eng.original.clear();
                    eng.cur_song = None;
                    eng.index = 0;
                    set_state!(|s: &mut PlayerState| {
                        s.queue.clear();
                        s.current = None;
                        s.is_playing = false;
                        s.position_ms = 0;
                        s.duration_ms = 0;
                    });
                }
                PlayerCmd::SetCrossfade(sec) => {
                    eng.crossfade_ms = (sec as i64).clamp(0, 12) * 1000;
                }
                PlayerCmd::SleepTimer(end, eot) => {
                    eng.sleep_ends_at = end;
                    eng.sleep_end_of_track = eot;
                    set_state!(|s: &mut PlayerState| {
                        s.sleep_ends_at = end;
                        s.sleep_end_of_track = eot;
                    });
                }
            }
        }

        if shutdown.load(Ordering::SeqCst) {
            return;
        }

        // --- Загрузка текущего трека завершена? ---
        if matches!(deck_a, Deck::Empty) {
            if let Some(slot) = eng.cur_slot.clone() {
                let (path, err) = {
                    let l = slot.lock().unwrap();
                    (l.path.clone(), l.error.clone())
                };
                if let Some(p) = path {
                    match load_into_sink(&stream, &p) {
                        Some(sink) => {
                            if eng.want_play {
                                sink.play();
                            } else {
                                sink.pause();
                            }
                            sink.set_volume(0.0);
                            deck_a = Deck::Ready(sink);
                            eng.failures = 0;
                            if let Some(song) = &eng.cur_song {
                                events.send(PlayerEvent::SongStarted(song.clone())).ok();
                            }
                            set_state!(|s: &mut PlayerState| {
                                s.is_playing = eng.want_play;
                                s.buffering = false;
                            });
                        }
                        None => {
                            eng.cur_slot = None;
                            handle_failure(&mut eng, &state);
                            if eng.failures < 5 && !eng.queue.is_empty() {
                                start_current!();
                            }
                        }
                    }
                } else if err.is_some() {
                    eng.cur_slot = None;
                    handle_failure(&mut eng, &state);
                    if eng.failures < 5 && !eng.queue.is_empty() {
                        start_current!();
                    }
                }
            }
        }

        // --- Тик воспроизведения ---
        let mut track_ended = false;
        if let Deck::Ready(sink) = &deck_a {
            let pos = sink.get_pos().as_millis() as i64;
            let dur = eng.cur_song.as_ref().map(|s| s.duration_ms).unwrap_or(0);
            let ended = sink.empty();
            let remaining = if dur > 0 { dur - pos } else { i64::MAX };

            // предзагрузка следующего
            if !eng.preload_requested && pos > 400 {
                eng.preload_requested = true;
                if let Some(next) = eng.peek_next() {
                    let resolver = resolver_slot.read().unwrap().clone();
                    if let Some(res) = resolver.as_ref() {
                        if let Some(url) = res(&next) {
                            let slot = start_download(&pending_dl, cache_dir.clone(), next.clone(), url);
                            eng.next_preload = Some((next.id.clone(), slot));
                        }
                    }
                }
            }

            // старт кроссфейда
            if eng.crossfade_ms > 0
                && !eng.crossfade_started
                && remaining <= eng.crossfade_ms
                && remaining > 0
                && eng.want_play
                && eng.repeat != RepeatMode::One
            {
                if let Some(next_song) = eng.peek_next() {
                    let mut launched = false;
                    if let Some((id, slot)) = &eng.next_preload {
                        if *id == next_song.id {
                            let path = slot.lock().unwrap().path.clone();
                            if let Some(p) = path {
                                if let Some(nsink) = load_into_sink(&stream, &p) {
                                    nsink.set_volume(0.0);
                                    nsink.play();
                                    deck_b = Deck::Ready(nsink);
                                    launched = true;
                                }
                            }
                        }
                    }
                    if launched {
                        eng.crossfade_started = true;
                    }
                }
            }

            // громкости фейдов
            let fade_in_ms: i64 = if eng.crossfade_ms > 0 { 300 } else { 700 };
            let fade_out_ms: i64 = if eng.crossfade_ms > 0 { eng.crossfade_ms.min(4000) } else { 1500 };
            let mut fv = 1.0f32;
            if pos < fade_in_ms {
                fv *= (pos as f32 / fade_in_ms as f32).clamp(0.05, 1.0);
            }
            if dur > 0 && remaining < fade_out_ms && remaining >= 0 && eng.repeat != RepeatMode::One {
                if eng.crossfade_started {
                    let total = eng.crossfade_ms.max(1) as f32;
                    let done = ((eng.crossfade_ms - remaining.max(0)) as f32 / total).clamp(0.0, 1.0);
                    fv = (1.0 - done).max(0.0);
                    if let Deck::Ready(nsink) = &deck_b {
                        let target = if eng.muted { 0.0 } else { eng.volume };
                        nsink.set_volume(target * done.min(1.0));
                    }
                } else {
                    fv *= (remaining as f32 / fade_out_ms as f32).clamp(0.0, 1.0);
                }
            }
            let base = if eng.muted { 0.0 } else { eng.volume };
            sink.set_volume(base * fv);

            set_state!(|s: &mut PlayerState| {
                s.position_ms = pos;
                s.duration_ms = if dur > 0 { dur } else { pos.max(1) };
                s.is_playing = !sink.is_paused() && !ended;
            });

            if ended {
                track_ended = true;
            }
        }

        if track_ended {
            if eng.crossfade_started {
                // следующий уже звучит на деке B — переносим
                if let Some(ni) = eng.next_index() {
                    eng.index = ni;
                    let nsong = eng.queue.get(ni).cloned();
                    eng.cur_song = nsong.clone();
                    eng.crossfade_started = false;
                    eng.preload_requested = false;
                    eng.next_preload = None;
                    let b = std::mem::replace(&mut deck_b, Deck::Empty);
                    stop_deck(&mut deck_a);
                    deck_a = b;
                    if matches!(deck_a, Deck::Empty) {
                        // кроссфейд не успел стартовать — грузим обычно
                        eng.cur_slot = None;
                        eng.want_play = true;
                        start_current!();
                    } else {
                        if let Some(song) = &nsong {
                            events.send(PlayerEvent::SongStarted(song.clone())).ok();
                        }
                        set_state!(|s: &mut PlayerState| {
                            if let Some(song) = &nsong {
                                s.current = Some(song.clone());
                                s.duration_ms = song.duration_ms;
                            }
                            s.index = eng.index;
                            s.generation = s.generation.wrapping_add(1);
                            s.position_ms = 0;
                        });
                    }
                } else {
                    stop_deck(&mut deck_b);
                    stop_deck(&mut deck_a);
                    eng.crossfade_started = false;
                    eng.cur_song = None;
                    set_state!(|s: &mut PlayerState| {
                        s.is_playing = false;
                        s.position_ms = 0;
                        s.current = None;
                    });
                    events.send(PlayerEvent::QueueEnded).ok();
                }
            } else if eng.repeat == RepeatMode::One {
                if let Deck::Ready(sink) = &deck_a {
                    sink.try_seek(Duration::ZERO).ok();
                    sink.play();
                }
                if let Some(song) = &eng.cur_song {
                    events.send(PlayerEvent::SongStarted(song.clone())).ok();
                }
            } else {
                let has_next = eng.advance(false);
                hard_reset_decks!();
                if has_next {
                    eng.want_play = true;
                    start_current!();
                    set_state!(|s: &mut PlayerState| {
                        s.index = eng.index;
                        s.queue = eng.queue.clone();
                    });
                } else {
                    eng.cur_song = None;
                    eng.want_play = false;
                    set_state!(|s: &mut PlayerState| {
                        s.is_playing = false;
                        s.position_ms = 0;
                        s.current = None;
                    });
                    events.send(PlayerEvent::QueueEnded).ok();
                }
                // таймер сна «в конце трека»
                if eng.sleep_end_of_track {
                    eng.sleep_end_of_track = false;
                    eng.sleep_ends_at = None;
                    eng.want_play = false;
                    eng.cur_slot = None;
                    stop_deck(&mut deck_a);
                    set_state!(|s: &mut PlayerState| {
                        s.sleep_ends_at = None;
                        s.sleep_end_of_track = false;
                        s.is_playing = false;
                    });
                }
            }
        }

        // таймер сна по времени
        if let Some(end) = eng.sleep_ends_at {
            if crate::model::now_unix() >= end && !eng.sleep_end_of_track {
                eng.sleep_ends_at = None;
                if let Deck::Ready(s) = &deck_a {
                    s.pause();
                }
                eng.want_play = false;
                set_state!(|s: &mut PlayerState| {
                    s.sleep_ends_at = None;
                    s.is_playing = false;
                });
            }
        }

        std::thread::sleep(Duration::from_millis(80));
    }
}

fn handle_failure(eng: &mut Eng, state: &Arc<RwLock<PlayerState>>) {
    eng.failures += 1;
    if eng.failures >= 5 {
        let mut s = state.write().unwrap();
        s.error = Some("Не удалось воспроизвести трек".into());
        s.buffering = false;
        s.is_playing = false;
        return;
    }
    eng.advance(false);
    let mut s = state.write().unwrap();
    s.index = eng.index;
}

fn stop_deck(deck: &mut Deck) {
    if let Deck::Ready(sink) = std::mem::replace(deck, Deck::Empty) {
        sink.stop();
    }
}

fn load_into_sink(stream: &Option<(rodio::OutputStream, rodio::OutputStreamHandle)>, path: &std::path::Path) -> Option<rodio::Sink> {
    let (_, handle) = stream.as_ref()?;
    let file = std::fs::File::open(path).ok()?;
    let decoder = rodio::Decoder::new(BufReader::new(file)).ok()?;
    let sink = rodio::Sink::try_new(handle).ok()?;
    sink.append(decoder);
    Some(sink)
}
