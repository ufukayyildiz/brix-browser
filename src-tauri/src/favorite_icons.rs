//! Small, cookie-free first-party favicon requests. No website HTML or scripts
//! enter the privileged shell; only bounded PNG/ICO bytes are returned as data.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{collections::VecDeque, time::Duration};
use tauri::{AppHandle, Manager, Webview};

const MAX_BYTES: usize = 64 * 1024;
const CACHE_LIMIT: usize = 64;

pub struct Icons {
    client: Option<reqwest::Client>,
    cache: tokio::sync::Mutex<VecDeque<(String, Option<String>)>>,
    slots: tokio::sync::Semaphore,
}

impl Default for Icons {
    fn default() -> Self {
        Self {
            client: reqwest::Client::builder().https_only(true)
                .redirect(reqwest::redirect::Policy::none()).referer(false)
                .timeout(Duration::from_secs(5)).pool_max_idle_per_host(0)
                .build().ok(),
            cache: tokio::sync::Mutex::new(VecDeque::new()),
            slots: tokio::sync::Semaphore::new(4),
        }
    }
}

fn icon_url(input: &str) -> Option<url::Url> {
    let saved = crate::privacy::saved_url(input)?;
    let mut url = url::Url::parse(&saved).ok()?;
    url.set_path("/favicon.ico");
    Some(url)
}

fn image_data(bytes: &[u8]) -> Option<String> {
    if bytes.len() > MAX_BYTES { return None; }
    let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() >= 24 && &bytes[12..16] == b"IHDR" {
        let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        if width == 0 || height == 0 || width > 512 || height > 512 { return None; }
        "image/png"
    } else if bytes.starts_with(&[0, 0, 1, 0]) && bytes.len() >= 22 {
        let count = u16::from_le_bytes(bytes[4..6].try_into().ok()?) as usize;
        if count == 0 || count > 64 || 6 + count * 16 > bytes.len() { return None; }
        for entry in bytes[6..6 + count * 16].chunks_exact(16) {
            let size = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
            let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
            if size == 0 || offset < 6 + count * 16 || offset.checked_add(size)? > bytes.len() { return None; }
        }
        "image/x-icon"
    } else { return None; };
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

async fn fetch(client: &reqwest::Client, url: url::Url) -> Option<String> {
    let mut response = client.get(url).header(reqwest::header::ACCEPT, "image/png,image/x-icon").send().await.ok()?;
    if !response.status().is_success() || response.content_length().is_some_and(|n| n > MAX_BYTES as u64) { return None; }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len().checked_add(chunk.len())? > MAX_BYTES { return None; }
        bytes.extend_from_slice(&chunk);
    }
    image_data(&bytes)
}

#[tauri::command]
pub async fn favorite_icon(app: AppHandle, webview: Webview, url: String) -> Result<Option<String>, String> {
    if !crate::trusted_chrome(&webview) { return Err("error.commandDenied".into()); }
    let saved = crate::privacy::saved_url(&url).ok_or("error.favoriteUrl")?;
    if !app.state::<crate::Store>().browser.lock().unwrap().favorites.iter().any(|item| item.url == saved) {
        return Ok(None);
    }
    let url = icon_url(&saved).ok_or("error.favoriteUrl")?;
    let key = url.to_string();
    let icons = app.state::<Icons>();
    let _slot = icons.slots.acquire().await.map_err(|_| "error.commandDenied")?;
    {
        let mut cache = icons.cache.lock().await;
        if let Some(index) = cache.iter().position(|(origin, _)| origin == &key) {
            let entry = cache.remove(index).unwrap();
            let result = entry.1.clone();
            cache.push_back(entry);
            return Ok(result);
        }
    }
    let data = match &icons.client { Some(client) => fetch(client, url).await, None => None };
    let mut cache = icons.cache.lock().await;
    cache.retain(|(origin, _)| origin != &key);
    if cache.len() >= CACHE_LIMIT { cache.pop_front(); }
    cache.push_back((key, data.clone()));
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    #[ignore = "Explicit functional check against an owned HTTPS favicon"]
    async fn owned_https_favicon_is_returned_as_raster_data() {
        let url = icon_url(&std::env::var("BRIX_FAVICON_TEST_URL").expect("Set an owned HTTPS site URL")).unwrap();
        let icons = Icons::default();
        assert!(fetch(icons.client.as_ref().unwrap(), url).await.is_some());
    }
    #[test]
    fn requests_use_only_the_saved_https_origin_without_page_paths_or_tokens() {
        assert_eq!(icon_url("https://example.com:8443/private/path?token=secret#x").unwrap().as_str(), "https://example.com:8443/favicon.ico");
        for url in ["http://example.com", "file:///tmp/icon", "data:image/png;base64,", "https://me:secret@example.com/"] {
            assert!(icon_url(url).is_none());
        }
    }
    #[test]
    fn only_bounded_raster_icons_reach_the_shell() {
        let png = STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aZioAAAAASUVORK5CYII=").unwrap();
        assert!(image_data(&png).unwrap().starts_with("data:image/png;base64,"));
        assert!(image_data(b"<svg xmlns='http://www.w3.org/2000/svg'/>").is_none());
        assert!(image_data(b"<html>login</html>").is_none());
        let mut huge = png.clone(); huge[16..20].copy_from_slice(&99999_u32.to_be_bytes());
        assert!(image_data(&huge).is_none());
        assert!(image_data(&vec![0; MAX_BYTES + 1]).is_none());
        assert!(image_data(&[0, 0, 1, 0, 255, 255, 0, 0]).is_none());
    }
}
