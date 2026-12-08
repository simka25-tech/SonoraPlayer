use serde_json::Value;

pub const CURRENT_VERSION: &str = "1.4.3";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub asset_url: String,
    pub asset_name: String,
    pub size_bytes: i64,
}

pub fn asset_suffix() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "-windows-setup.exe"
    }
    #[cfg(target_os = "macos")]
    {
        "-macos-aarch64.tar.gz"
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "-linux-x86_64.tar.gz"
    }
}

/// true, если remote новее current (версии вида 1.4.3).
pub fn is_newer(remote: &str, current: &str) -> bool {
    fn parts(v: &str) -> Vec<i64> {
        v.trim_start_matches('v')
            .split('.')
            .map(|p| p.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
            .collect()
    }
    let r = parts(remote);
    let c = parts(current);
    for i in 0..3 {
        let rv = r.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        if rv != cv {
            return rv > cv;
        }
    }
    false
}

pub fn check(current_version: &str) -> Option<UpdateInfo> {
    let body = ureq::get("https://api.github.com/repos/simka25-tech/SonoraPlayer/releases/latest")
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", "sonora-updater")
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .ok()?
        .into_string()
        .ok()?;
    let v: Value = serde_json::from_str(&body).ok()?;
    let tag = v.get("tag_name")?.as_str()?.trim_start_matches('v').to_string();
    if !is_newer(&tag, current_version) {
        return None;
    }
    let notes = v.get("body").and_then(|b| b.as_str()).unwrap_or("").to_string();
    let assets = v.get("assets")?.as_array()?;
    let suffix = asset_suffix();
    let asset = assets.iter().find(|a| {
        a.get("name").and_then(|n| n.as_str()).map(|n| n.ends_with(suffix)).unwrap_or(false)
    })?;
    Some(UpdateInfo {
        version: tag,
        notes,
        asset_url: asset.get("browser_download_url")?.as_str()?.to_string(),
        asset_name: asset.get("name")?.as_str()?.to_string(),
        size_bytes: asset.get("size").and_then(|s| s.as_i64()).unwrap_or(0),
    })
}

/// Скачивает файл с прогрессом 0..1 в callback.
pub fn download(url: &str, target: &std::path::Path, progress: impl Fn(f32)) -> Result<(), String> {
    let resp = ureq::get(url)
        .set("User-Agent", "sonora-updater")
        .timeout(std::time::Duration::from_secs(300))
        .call()
        .map_err(|e| format!("Ошибка загрузки: {}", e))?;
    let total = resp
        .header("content-length")
        .and_then(|h| h.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(target).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 65536];
    let mut done: u64 = 0;
    loop {
        use std::io::Read;
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                use std::io::Write;
                file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                done += n as u64;
                if total > 0 {
                    progress((done as f32 / total as f32).min(1.0));
                }
            }
            Err(e) => return Err(format!("Обрыв загрузки: {}", e)),
        }
    }
    progress(1.0);
    Ok(())
}
