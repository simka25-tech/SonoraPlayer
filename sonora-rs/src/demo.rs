use crate::api::url_encode;
use crate::model::*;
use serde_json::Value;

/// Демо-режим: открытый каталог Internet Archive (netlabels, CC-музыка).
/// Портировано с Kotlin-версии: поиск релизов + треки внутри них.

#[derive(Clone, Debug)]
pub struct OnlineAlbum {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: i32,
    pub license: String,
}

impl OnlineAlbum {
    pub fn cover(&self) -> String {
        format!("https://archive.org/services/img/{}", self.id)
    }
    pub fn to_album(&self) -> Album {
        Album { name: self.title.clone(), artist: self.artist.clone(), year: self.year }
    }
}

const LEGAL: &str = "mediatype:audio AND -collection:librivoxaudio AND -collection:audio_bookspoetry AND (collection:netlabels OR collection:etree OR licenseurl:*creativecommons* OR licenseurl:*publicdomain*)";

fn get_json(url: &str) -> Result<Value, String> {
    let body = ureq::get(url)
        .set("User-Agent", "Sonora/1.4 (desktop music player)")
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| format!("Каталог ответил ошибкой: {}", e))?
        .into_string()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| format!("Неверный ответ каталога: {}", e))
}

pub fn license_name(url: &str) -> String {
    if url.contains("publicdomain") {
        "Public Domain".into()
    } else if url.contains("by-nc-sa") {
        "CC BY-NC-SA".into()
    } else if url.contains("by-nc-nd") {
        "CC BY-NC-ND".into()
    } else if url.contains("by-nc") {
        "CC BY-NC".into()
    } else if url.contains("by-sa") {
        "CC BY-SA".into()
    } else if url.contains("by-nd") {
        "CC BY-ND".into()
    } else if url.contains("by/") || url.contains("licenses/by") {
        "CC BY".into()
    } else {
        String::new()
    }
}

pub fn search_archive(query: &str) -> Result<Vec<OnlineAlbum>, String> {
    let q = query.trim();
    let full = if q.is_empty() {
        format!("{} AND collection:netlabels", LEGAL)
    } else {
        format!("({}) AND {}", q, LEGAL)
    };
    let url = format!(
        "https://archive.org/advancedsearch.php?q={}&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=year&fl[]=licenseurl&sort[]=downloads+desc&rows=60&output=json",
        url_encode(&full)
    );
    let root = get_json(&url)?;
    let docs = root
        .get("response")
        .and_then(|r| r.get("docs"))
        .and_then(|d| d.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(docs
        .iter()
        .filter_map(|d| {
            let id = d.get("identifier")?.as_str()?.to_string();
            let title = d.get("title").and_then(|t| t.as_str()).unwrap_or(&id).to_string();
            let creator = d.get("creator").and_then(|c| c.as_str()).unwrap_or("").to_string();
            let year = d
                .get("year")
                .and_then(|y| y.as_str().map(|s| s.to_string()).or_else(|| y.as_i64().map(|n| n.to_string())))
                .and_then(|s| s.chars().take(4).collect::<String>().parse().ok())
                .unwrap_or(0);
            let license = license_name(d.get("licenseurl").and_then(|l| l.as_str()).unwrap_or(""));
            Some(OnlineAlbum { id, title, artist: creator, year, license })
        })
        .collect())
}

/// Треки внутри релиза Internet Archive.
pub fn archive_tracks(album: &OnlineAlbum) -> Result<Vec<Song>, String> {
    let url = format!("https://archive.org/metadata/{}", album.id);
    let root = get_json(&url)?;
    let meta = root.get("metadata").cloned().unwrap_or(Value::Null);
    let creator = meta.get("creator").and_then(|c| c.as_str()).unwrap_or(&album.artist).to_string();
    let license = {
        let l = license_name(meta.get("licenseurl").and_then(|x| x.as_str()).unwrap_or(""));
        if l.is_empty() { album.license.clone() } else { l }
    };
    let files = root.get("files").and_then(|f| f.as_array()).cloned().unwrap_or_default();
    let mp3s: Vec<&Value> = files
        .iter()
        .filter(|f| {
            f.get("format").and_then(|x| x.as_str()).map(|x| x.to_lowercase().contains("mp3")).unwrap_or(false)
                && f.get("name").and_then(|n| n.as_str()).is_some()
        })
        .collect();

    // Группируем копии одного трека (оригинал, _vbr, _64kb) — берём лучшую.
    let mut groups: std::collections::HashMap<String, Vec<&Value>> = std::collections::HashMap::new();
    for f in mp3s {
        let name = f.get("name").unwrap().as_str().unwrap();
        let base = name
            .rsplit_once('.')
            .map(|(b, _)| b)
            .unwrap_or(name)
            .to_lowercase();
        let base = strip_copy_suffix(&base);
        groups.entry(base).or_default().push(f);
    }

    let mut out: Vec<(String, Song)> = Vec::new();
    for (base, group) in groups {
        // предпочитаем source=original, затем самый большой
        let best = group
            .iter()
            .max_by_key(|f| {
                let orig = if f.get("source").and_then(|s| s.as_str()) == Some("original") { 1i64 } else { 0 };
                (orig, f.get("size").and_then(|s| s.as_str()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0))
            })
            .copied();
        if let Some(f) = best {
            let name = f.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if name.is_empty() {
                continue;
            }
            let file_url = format!(
                "https://archive.org/download/{}/{}",
                album.id,
                name.split('/').map(url_encode).collect::<Vec<_>>().join("/")
            );
            let title = f
                .get("title")
                .and_then(|t| t.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    base.rsplit('/').next().unwrap_or(&base).replace('_', " ")
                });
            let artist = {
                let a = f.get("artist").and_then(|t| t.as_str()).unwrap_or("");
                if a.is_empty() { creator.clone() } else { a.to_string() }
            };
            let dur = f
                .get("length")
                .and_then(|l| l.as_str().map(|s| s.to_string()).or_else(|| l.as_f64().map(|n| n.to_string())))
                .and_then(|s| parse_len(&s))
                .unwrap_or(0);
            let track_no = f
                .get("track")
                .and_then(|t| t.as_str())
                .and_then(|s| s.split('/').next().unwrap_or("0").parse().ok())
                .unwrap_or(0);
            out.push((
                format!("{:03}-{}", track_no, base.clone()),
                Song {
                    id: format!("net:{}:{}", album.id, name),
                    title,
                    artist,
                    album: album.title.clone(),
                    album_artist: creator.clone(),
                    duration_ms: dur,
                    year: album.year,
                    genre: String::new(),
                    track: track_no,
                    bitrate: 0,
                    format: "mp3".into(),
                    path: String::new(),
                    url: file_url,
                    cover_url: album.cover(),
                    license: license.clone(),
                    page_url: format!("https://archive.org/details/{}", album.id),
                },
            ));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out.into_iter().map(|(_, s)| s).collect())
}

fn strip_copy_suffix(base: &str) -> String {
    let mut s = base.to_string();
    for suf in ["_vbr"] {
        if let Some(stripped) = s.strip_suffix(suf) {
            return stripped.to_string();
        }
    }
    // _64kb, _128kbps и т.п.
    if let Some(pos) = s.rfind('_') {
        let tail = &s[pos + 1..];
        if tail.ends_with("kb") || tail.ends_with("kbps") {
            let digits: String = tail.trim_end_matches("kbps").trim_end_matches("kb").to_string();
            if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                s = s[..pos].to_string();
            }
        }
    }
    s
}

fn parse_len(s: &str) -> Option<i64> {
    // форматы: "243.5" секунд или "4:03"
    if s.contains(':') {
        let parts: Vec<&str> = s.split(':').collect();
        let mut sec = 0i64;
        for p in parts {
            sec = sec * 60 + p.parse::<i64>().ok()?;
        }
        Some(sec * 1000)
    } else {
        s.parse::<f64>().ok().map(|f| (f * 1000.0) as i64)
    }
}

/// Демо-витрина по умолчанию: несколько популярных netlabel-релизов.
pub fn default_showcase() -> Vec<OnlineAlbum> {
    search_archive("").unwrap_or_default()
}
