use crate::model::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

pub const AUTH: &str = "SYNO.API.Auth";
pub const SONG: &str = "SYNO.AudioStation.Song";
pub const ALBUM: &str = "SYNO.AudioStation.Album";
pub const ARTIST: &str = "SYNO.AudioStation.Artist";
pub const SEARCH: &str = "SYNO.AudioStation.Search";
pub const STREAM: &str = "SYNO.AudioStation.Stream";
pub const COVER: &str = "SYNO.AudioStation.Cover";
pub const FILE_DELETE: &str = "SYNO.FileStation.Delete";

#[derive(Debug)]
pub struct SynoError {
    pub code: Option<i64>,
    pub message: String,
}

impl SynoError {
    pub fn io(msg: impl Into<String>) -> Self {
        SynoError { code: None, message: msg.into() }
    }
    pub fn is_session_error(&self) -> bool {
        matches!(self.code, Some(106) | Some(107) | Some(119))
    }
}

impl std::fmt::Display for SynoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for SynoError {}

pub fn message_for(code: Option<i64>) -> String {
    match code {
        Some(400) => "Неверное имя пользователя или пароль".into(),
        Some(401) => "Учётная запись отключена".into(),
        Some(402) => "У пользователя нет доступа к Audio Station".into(),
        Some(403) => "Введите код двухфакторной аутентификации".into(),
        Some(404) => "Неверный код двухфакторной аутентификации".into(),
        Some(105) => "Недостаточно прав".into(),
        Some(106) | Some(107) | Some(119) => "Сессия истекла, войдите снова".into(),
        Some(c) => format!("Ошибка Synology ({})", c),
        None => "Неизвестная ошибка сервера".into(),
    }
}

type ApiMap = HashMap<String, (String, i64)>;

static TRUST_ALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Запоминает режим доверия сертификатам — используется для обложек и аудио-потоков.
pub fn set_trust_all(v: bool) {
    TRUST_ALL.store(v, std::sync::atomic::Ordering::SeqCst);
}

pub fn trust_all() -> bool {
    TRUST_ALL.load(std::sync::atomic::Ordering::SeqCst)
}

/// GET-запрос с учётом trust_all (для обложек и скачивания треков).
pub fn http_get(url: &str, timeout_secs: u64) -> Result<ureq::Response, ureq::Error> {
    if trust_all() {
        let agent = build_agent(true);
        agent.get(url).timeout(std::time::Duration::from_secs(timeout_secs)).call()
    } else {
        ureq::get(url).timeout(std::time::Duration::from_secs(timeout_secs)).call()
    }
}

fn needed() -> Vec<(&'static str, i64)> {
    vec![
        (AUTH, 3), (SONG, 1), (ALBUM, 1), (ARTIST, 1), (SEARCH, 1),
        (STREAM, 2), (COVER, 3), (FILE_DELETE, 2),
    ]
}

fn build_agent(trust_all: bool) -> ureq::Agent {
    let mut builder = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(10))
        .timeout_read(std::time::Duration::from_secs(30));
    if trust_all {
        if let Some(tls) = insecure_tls_config() {
            builder = builder.tls_config(tls);
        }
    }
    builder.build()
}

fn insecure_tls_config() -> Option<Arc<rustls::ClientConfig>> {
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::{DigitallySignedStruct, SignatureScheme};

    #[derive(Debug)]
    struct NoVerifier;
    impl ServerCertVerifier for NoVerifier {
        fn verify_server_cert(
            &self,
            _end_entity: &CertificateDer<'_>,
            _intermediates: &[CertificateDer<'_>],
            _server_name: &ServerName<'_>,
            _ocsp_response: &[u8],
            _now: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            Ok(ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn verify_tls13_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            Ok(HandshakeSignatureValid::assertion())
        }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            vec![
                SignatureScheme::RSA_PKCS1_SHA256,
                SignatureScheme::RSA_PKCS1_SHA384,
                SignatureScheme::RSA_PKCS1_SHA512,
                SignatureScheme::ECDSA_NISTP256_SHA256,
                SignatureScheme::ECDSA_NISTP384_SHA384,
                SignatureScheme::ECDSA_NISTP521_SHA512,
                SignatureScheme::RSA_PSS_SHA256,
                SignatureScheme::RSA_PSS_SHA384,
                SignatureScheme::RSA_PSS_SHA512,
                SignatureScheme::ED25519,
            ]
        }
    }

    let config = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(NoVerifier))
        .with_no_client_auth();
    Some(Arc::new(config))
}


/// Клиент Synology Web API. Потокобезопасный: разделяется между рабочими потоками.
pub struct SynologyApi {
    pub base_url: String,
    agent: ureq::Agent,
    sid: Mutex<String>,
    apis: RwLock<ApiMap>,
}

impl SynologyApi {
    pub fn new(base_url: &str, trust_all: bool) -> Arc<Self> {
        set_trust_all(trust_all);
        Arc::new(SynologyApi {
            base_url: base_url.trim_end_matches('/').to_string(),
            agent: build_agent(trust_all),
            sid: Mutex::new(String::new()),
            apis: RwLock::new(HashMap::new()),
        })
    }

    pub fn set_sid(&self, sid: &str) {
        *self.sid.lock().unwrap() = sid.to_string();
    }

    pub fn sid(&self) -> String {
        self.sid.lock().unwrap().clone()
    }

    /// "192.168.1.10" → "http://192.168.1.10:5000"
    pub fn normalize_base(input: &str, https: bool, port: &str) -> Result<String, String> {
        let mut s = input.trim().trim_end_matches('/').to_string();
        if s.is_empty() {
            return Err("Укажите адрес NAS".into());
        }
        s = s.trim_start_matches("http://").trim_start_matches("https://").to_string();
        let has_port = s.rsplit(':').next().map(|p| p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() && s.contains(':')).unwrap_or(false);
        if !has_port {
            let p = if port.trim().is_empty() {
                if https { "5001".to_string() } else { "5000".to_string() }
            } else {
                port.trim().to_string()
            };
            match p.parse::<u32>() {
                Ok(n) if (1..=65535).contains(&n) => {}
                _ => return Err("Некорректный порт".into()),
            }
            s = format!("{}:{}", s, p);
        }
        Ok(format!("{}://{}", if https { "https" } else { "http" }, s))
    }

    pub fn query_info(&self) -> Result<(), SynoError> {
        let query_list = needed().iter().map(|(n, _)| *n).collect::<Vec<_>>().join(",");
        let data = self.request(
            "query.cgi",
            &[
                ("api", "SYNO.API.Info".to_string()),
                ("version", "1".to_string()),
                ("method", "query".to_string()),
                ("query", query_list),
            ],
            false,
            false,
        )?;
        let mut map = self.apis.write().unwrap();
        for (name, preferred) in needed() {
            if let Some(obj) = data.get(name) {
                let min = obj.get("minVersion").and_then(|v| v.as_i64()).unwrap_or(1).max(1);
                let max = obj.get("maxVersion").and_then(|v| v.as_i64()).unwrap_or(min).max(min);
                let path = obj.get("path").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if !path.is_empty() {
                    map.insert(name.to_string(), (path, preferred.clamp(min, max)));
                }
            }
        }
        if !map.contains_key(AUTH) {
            return Err(SynoError::io("По этому адресу не найден Synology DSM"));
        }
        if !map.contains_key(SONG) {
            return Err(SynoError::io("На NAS не установлен пакет Audio Station"));
        }
        Ok(())
    }

    pub fn login(&self, account: &str, password: &str, otp: Option<&str>) -> Result<(), SynoError> {
        let mut params = vec![
            ("account", account.to_string()),
            ("passwd", password.to_string()),
            ("session", "AudioStation".to_string()),
            ("format", "sid".to_string()),
        ];
        if let Some(code) = otp.filter(|c| !c.trim().is_empty()) {
            params.push(("otp_code", code.trim().to_string()));
        }
        let data = self.call(AUTH, "login", &params, true)?;
        let sid = data.get("sid").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if sid.is_empty() {
            return Err(SynoError { code: None, message: message_for(None) });
        }
        self.set_sid(&sid);
        Ok(())
    }

    pub fn ping(&self) -> Result<(), SynoError> {
        self.call(ARTIST, "list", &[("library", "all".to_string()), ("limit", "1".to_string()), ("offset", "0".to_string())], false)?;
        Ok(())
    }

    pub fn can_delete(&self) -> bool {
        self.apis.read().unwrap().contains_key(FILE_DELETE)
    }

    pub fn delete_file(&self, path: &str) -> Result<(), SynoError> {
        if path.is_empty() {
            return Err(SynoError::io("Неизвестный путь к файлу"));
        }
        self.call(FILE_DELETE, "delete", &[("path", path.to_string())], true)?;
        Ok(())
    }

    pub fn songs(&self, offset: i64, limit: i64, extra: &[(&str, String)]) -> Result<(Vec<Song>, i64), SynoError> {
        let mut params: Vec<(&str, String)> = vec![
            ("library", "all".into()),
            ("offset", offset.to_string()),
            ("limit", limit.to_string()),
            ("additional", "song_tag,song_audio".into()),
            ("sort_by", "title".into()),
            ("sort_direction", "ASC".into()),
        ];
        params.extend_from_slice(extra);
        let data = self.call(SONG, "list", &params, false)?;
        let songs = data
            .get("songs")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|o| parse_song(o)).collect())
            .unwrap_or_default();
        let total = data.get("total").and_then(|v| v.as_i64()).unwrap_or(0);
        Ok((songs, total))
    }

    pub fn albums(&self) -> Result<Vec<Album>, SynoError> {
        let data = self.call(
            ALBUM,
            "list",
            &[
                ("library", "all".into()),
                ("offset", "0".into()),
                ("limit", "5000".into()),
                ("sort_by", "name".into()),
                ("sort_direction", "ASC".into()),
            ],
            false,
        )?;
        Ok(data
            .get("albums")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|o| parse_album(o)).collect())
            .unwrap_or_default())
    }

    pub fn artists(&self) -> Result<Vec<Artist>, SynoError> {
        let data = self.call(
            ARTIST,
            "list",
            &[
                ("library", "all".into()),
                ("offset", "0".into()),
                ("limit", "5000".into()),
                ("sort_by", "name".into()),
                ("sort_direction", "ASC".into()),
            ],
            false,
        )?;
        Ok(data
            .get("artists")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|o| o.get("name").and_then(|n| n.as_str()))
                    .filter(|n| !n.is_empty())
                    .map(|n| Artist { name: n.to_string() })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn search(&self, keyword: &str) -> Result<SearchResult, SynoError> {
        let data = self.call(
            SEARCH,
            "list",
            &[
                ("library", "all".into()),
                ("keyword", keyword.to_string()),
                ("offset", "0".into()),
                ("limit", "100".into()),
                ("additional", "song_tag,song_audio".into()),
                ("sort_by", "title".into()),
                ("sort_direction", "ASC".into()),
            ],
            false,
        )?;
        let songs = data.get("songs").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|o| parse_song(o)).collect()).unwrap_or_default();
        let albums = data.get("albums").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|o| parse_album(o)).collect()).unwrap_or_default();
        let artists = data
            .get("artists")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|o| o.get("name").and_then(|n| n.as_str()))
                    .filter(|n| !n.is_empty())
                    .map(|n| Artist { name: n.to_string() })
                    .collect()
            })
            .unwrap_or_default();
        Ok(SearchResult { songs, albums, artists })
    }

    /// URL потока или обложки с подставленной сессией.
    pub fn url(&self, api: &str, method: &str, params: &[(&str, String)], path_suffix: &str) -> Option<String> {
        let apis = self.apis.read().unwrap();
        let (path, version) = apis.get(api)?;
        let mut u = format!("{}/webapi/{}{}?api={}&version={}&method={}", self.base_url, path, path_suffix, api, version, method);
        for (k, v) in params {
            u.push_str(&format!("&{}={}", k, url_encode(v)));
        }
        let sid = self.sid();
        if !sid.is_empty() {
            u.push_str(&format!("&_sid={}", url_encode(&sid)));
        }
        Some(u)
    }

    pub fn stream_url(&self, song: &Song, transcode: bool) -> Option<String> {
        if !song.url.is_empty() {
            return Some(song.url.clone());
        }
        let method = if transcode { "transcode" } else { "stream" };
        self.url(STREAM, method, &[("id", song.id.clone())], if transcode { "/0.mp3" } else { "" })
    }

    pub fn song_cover(&self, song: &Song) -> Option<String> {
        if !song.cover_url.is_empty() {
            return Some(song.cover_url.clone());
        }
        if song.album.is_empty() {
            return None;
        }
        self.url(
            COVER,
            "getcover",
            &[
                ("album_name", song.album.clone()),
                ("album_artist_name", song.album_artist.clone()),
                ("size", "large".into()),
            ],
            "",
        )
    }

    pub fn album_cover(&self, album: &Album) -> Option<String> {
        self.url(
            COVER,
            "getcover",
            &[
                ("album_name", album.name.clone()),
                ("album_artist_name", album.artist.clone()),
                ("size", "large".into()),
            ],
            "",
        )
    }

    fn call(&self, api: &str, method: &str, params: &[(&str, String)], post: bool) -> Result<Map<String, Value>, SynoError> {
        let apis = self.apis.read().unwrap();
        let (path, version) = apis
            .get(api)
            .cloned()
            .ok_or_else(|| SynoError::io(format!("API {} недоступно на этом NAS", api)))?;
        drop(apis);
        let mut all: Vec<(&str, String)> = vec![
            ("api", api.to_string()),
            ("version", version.to_string()),
            ("method", method.to_string()),
        ];
        all.extend_from_slice(params);
        self.request(&path, &all, true, post)
    }

    fn request(&self, path: &str, params: &[(&str, String)], with_sid: bool, post: bool) -> Result<Map<String, Value>, SynoError> {
        let url = format!("{}/webapi/{}", self.base_url, path);
        let mut all: Vec<(String, String)> = params.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        let sid = self.sid();
        if with_sid && !sid.is_empty() {
            all.push(("_sid".into(), sid));
        }
        let body_str = if post {
            let form: String = all.iter().map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v))).collect::<Vec<_>>().join("&");
            match self.agent.post(&url).set("Content-Type", "application/x-www-form-urlencoded").send_string(&form) {
                Ok(resp) => resp.into_string().map_err(|e| SynoError::io(format!("Ошибка чтения ответа: {}", e)))?,
                Err(e) => return Err(map_http_err(e)),
            }
        } else {
            let qs: String = all.iter().map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v))).collect::<Vec<_>>().join("&");
            let full = format!("{}?{}", url, qs);
            match self.agent.get(&full).call() {
                Ok(resp) => resp.into_string().map_err(|e| SynoError::io(format!("Ошибка чтения ответа: {}", e)))?,
                Err(e) => return Err(map_http_err(e)),
            }
        };
        let parsed: Value = serde_json::from_str(&body_str).map_err(|_| SynoError::io("Сервер вернул неожиданный ответ"))?;
        let obj = parsed.as_object().ok_or_else(|| SynoError::io("Сервер вернул неожиданный ответ"))?;
        if obj.get("success").and_then(|v| v.as_bool()) != Some(true) {
            let code = obj
                .get("error")
                .and_then(|e| e.get("code"))
                .and_then(|c| c.as_i64())
                .filter(|c| *c != 0);
            return Err(SynoError { code, message: message_for(code) });
        }
        Ok(obj.get("data").and_then(|d| d.as_object()).cloned().unwrap_or_default())
    }
}

fn map_http_err(e: ureq::Error) -> SynoError {
    match e {
        ureq::Error::Status(code, _) => SynoError::io(format!("HTTP {}", code)),
        ureq::Error::Transport(t) => {
            let msg = t.to_string();
            if msg.contains("dns") || msg.contains("DNS") || msg.contains("resolve") {
                SynoError::io("Сервер не найден — проверьте адрес")
            } else if msg.contains("timed out") || msg.contains("timeout") {
                SynoError::io("Сервер не отвечает — проверьте адрес и порт")
            } else if msg.contains("certificate") || msg.contains("Certificate") || msg.contains("tls") || msg.contains("TLS") {
                SynoError::io("Ошибка сертификата — включите «Доверять самоподписанным»")
            } else {
                SynoError::io(format!("Нет соединения: {}", msg))
            }
        }
    }
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn parse_song(o: &Value) -> Option<Song> {
    let id = o.get("id")?.as_str()?.to_string();
    let add = o.get("additional");
    let tag = add.and_then(|a| a.get("song_tag"));
    let audio = add.and_then(|a| a.get("song_audio"));
    let g = |v: Option<&Value>, k: &str| v.and_then(|x| x.get(k)).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let gi = |v: Option<&Value>, k: &str| v.and_then(|x| x.get(k)).and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64))).unwrap_or(0);
    let album_artist = g(tag, "album_artist");
    let title_raw = g(Some(o), "title");
    let path = g(Some(o), "path");
    let title = if title_raw.is_empty() {
        path.rsplit('/').next().unwrap_or("").to_string()
    } else {
        title_raw
    };
    let artist = {
        let a = g(tag, "artist");
        if a.is_empty() { album_artist.clone() } else { a }
    };
    let duration_ms = audio
        .and_then(|a| a.get("duration"))
        .and_then(|d| d.as_f64())
        .map(|d| (d * 1000.0) as i64)
        .unwrap_or(0);
    let codec = g(audio, "codec");
    let typ = g(Some(o), "type");
    Some(Song {
        id,
        title,
        artist,
        album: g(tag, "album"),
        album_artist,
        duration_ms,
        year: gi(tag, "year") as i32,
        genre: g(tag, "genre"),
        track: gi(tag, "track") as i32,
        bitrate: (gi(audio, "bitrate") / 1000) as i32,
        format: if codec.is_empty() { typ } else { codec },
        path,
        url: String::new(),
        cover_url: String::new(),
        license: String::new(),
        page_url: String::new(),
    })
}

fn parse_album(o: &Value) -> Option<Album> {
    let name = o.get("name")?.as_str()?.to_string();
    let artist = {
        let aa = o.get("album_artist").and_then(|v| v.as_str()).unwrap_or("");
        let da = o.get("display_artist").and_then(|v| v.as_str()).unwrap_or("");
        let ar = o.get("artist").and_then(|v| v.as_str()).unwrap_or("");
        if !aa.is_empty() { aa } else if !da.is_empty() { da } else { ar }.to_string()
    };
    let year = o.get("year").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    Some(Album { name, artist, year })
}

// json! не используется напрямую в некоторых конфигурациях — заглушка для warning
#[allow(dead_code)]
fn _unused() {
    let _ = json!(null);
}
