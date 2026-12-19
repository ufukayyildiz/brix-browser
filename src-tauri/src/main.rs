#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod diagnostics;
mod favorites;
mod favorite_icons;
mod language;
mod native_instance;
mod native_updater;
mod privacy;
mod storage;
mod transport;
mod updates;
mod usage;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder},
    AppHandle, Emitter, Manager, Webview, WebviewUrl,
};

const CHROME_HEIGHT: f64 = 88.0;
const FAVORITES_BAR_HEIGHT: f64 = 26.0;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tab {
    id: String,
    title: String,
    url: String,
    keep_awake: bool,
    #[serde(skip)]
    live: bool,
    #[serde(skip)]
    loading: bool,
    #[serde(skip)]
    label: Option<String>,
    #[serde(skip)]
    last_active: u64,
    #[serde(skip)]
    popup: Option<String>,
    #[serde(skip)]
    pending_since: Option<u64>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    max_live: usize,
    sleep_minutes: u64,
    restore_tabs: bool,
    record_history: bool,
    show_favorites_bar: bool,
    language: language::Preference,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            max_live: 2,
            sleep_minutes: 5,
            restore_tabs: false,
            record_history: true,
            show_favorites_bar: true,
            language: language::Preference::System,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Browser {
    tabs: Vec<Tab>,
    active: String,
    settings: Settings,
    #[serde(default)]
    history: Vec<privacy::Visit>,
    #[serde(default)]
    favorites: Vec<favorites::Favorite>,
    #[serde(skip)]
    sequence: u64,
    #[serde(skip)]
    overlay: bool,
}
impl Default for Browser {
    fn default() -> Self {
        Self {
            tabs: vec![blank_tab("1".into())],
            active: "1".into(),
            settings: Settings::default(),
            history: Vec::new(),
            favorites: Vec::new(),
            sequence: 1,
            overlay: false,
        }
    }
}
struct Store {
    browser: Mutex<Browser>,
    gate: tokio::sync::Mutex<()>,
    system_language: language::Language,
}

impl Tab {
    fn request_navigation(&mut self, target: &url::Url, existing_document: bool) {
        if !existing_document {
            self.url = target.to_string();
            self.title = target.host_str().unwrap_or_default().to_string();
        }
        self.loading = true;
        self.pending_since = Some(now());
        self.popup = None;
    }

    fn observe_load(&mut self, current: Option<url::Url>, committed: bool) {
        if committed {
            self.loading = true;
            self.pending_since = None;
            if let Some(url) = current {
                if self.url != url.as_str() { self.popup = None; }
                self.url = url.to_string();
            }
        } else if self.pending_since.is_none() {
            // A late finish from an older document must not commit the next
            // request's provisional URL or clear that request's pending state.
            self.loading = false;
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn blank_tab(id: String) -> Tab {
    Tab {
        id,
        title: String::new(),
        url: String::new(),
        live: false,
        loading: false,
        keep_awake: false,
        label: None,
        last_active: now(),
        popup: None,
        pending_since: None,
    }
}
fn snapshot(app: &AppHandle) -> Browser {
    app.state::<Store>().browser.lock().unwrap().clone()
}
fn notify(app: &AppHandle) {
    let _ = app.emit_to("main", "browser-state", public_snapshot(snapshot(app), app.state::<Store>().system_language));
}
fn emit_error(app: &AppHandle, error: &str) {
    diagnostics::capture(app, diagnostics::classify(error), diagnostics::Source::Native);
    let _ = app.emit_to("main", "browser-error", error);
}
fn persist(app: &AppHandle) -> Result<(), String> {
    let path = storage::root(app)?;
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    let disk = disk_state(&snapshot(app));
    let bytes = serde_json::to_vec(&disk).map_err(|e| e.to_string())?;
    let temp = path.join("session.tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temp).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    // Windows cannot replace an existing destination with rename.
    #[cfg(target_os = "windows")]
    {
        if path.join("session.json").exists() {
            fs::remove_file(path.join("session.json")).map_err(|e| e.to_string())?;
        }
    }
    fs::rename(temp, path.join("session.json")).map_err(|e| e.to_string())
}
fn disk_state(browser: &Browser) -> Browser {
    let mut disk = browser.clone();
    if !disk.settings.restore_tabs {
        disk.tabs.clear();
        disk.active.clear();
    } else {
        for tab in &mut disk.tabs {
            tab.url = privacy::saved_url(&tab.url).unwrap_or_default();
        }
    }
    disk
}

fn load(app: &AppHandle) -> Browser {
    let restored = storage::root(app)
        .ok()
        .and_then(|p| fs::read(p.join("session.json")).ok())
        .and_then(|bytes| serde_json::from_slice::<Browser>(&bytes).ok());
    normalize_loaded(restored.unwrap_or_default())
}

fn normalize_loaded(mut browser: Browser) -> Browser {
    favorites::normalize(&mut browser.favorites);
    browser
        .tabs
        .retain(|tab| tab.url.is_empty() || valid_web_url(&tab.url));
    if !browser.settings.restore_tabs || browser.tabs.is_empty() {
        browser.tabs = vec![blank_tab("1".into())];
        browser.active = "1".into();
    }
    browser.history.retain(|visit| {
        privacy::saved_url(&visit.url).is_some()
            && now().saturating_sub(visit.visited_at) <= 30 * 24 * 60 * 60
    });
    for visit in &mut browser.history {
        visit.url = privacy::saved_url(&visit.url).unwrap();
    }
    if browser.history.len() > privacy::HISTORY_LIMIT {
        browser
            .history
            .drain(..browser.history.len() - privacy::HISTORY_LIMIT);
    }
    if !browser.tabs.iter().any(|tab| tab.id == browser.active) {
        browser.active = browser.tabs[0].id.clone();
    }
    browser.sequence = browser
        .tabs
        .iter()
        .filter_map(|t| t.id.parse::<u64>().ok())
        .max()
        .unwrap_or(1);
    browser.settings.max_live = browser.settings.max_live.clamp(1, 8);
    browser.settings.sleep_minutes = browser.settings.sleep_minutes.clamp(1, 30);
    for tab in &mut browser.tabs {
        tab.url = privacy::saved_url(&tab.url).unwrap_or_default();
        tab.last_active = now();
    }
    browser
}

fn valid_web_url(input: &str) -> bool {
    url::Url::parse(input).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn shell_url(url: &url::Url) -> bool {
    if !url.username().is_empty() || url.password().is_some() {
        return false;
    }
    (url.scheme() == "tauri" && url.host_str() == Some("localhost") && url.port().is_none())
        || (matches!(url.scheme(), "http" | "https")
            && url.host_str() == Some("tauri.localhost")
            && url.port().is_none())
        || (cfg!(debug_assertions) && url.origin().ascii_serialization() == "http://127.0.0.1:1420")
}

fn trusted_chrome(view: &Webview) -> bool {
    view.label() == "main" && view.url().is_ok_and(|url| shell_url(&url))
}
fn address(input: &str) -> Result<url::Url, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("error.emptyAddress".into());
    }
    if input.contains("://") || input.starts_with("http:") || input.starts_with("https:") {
        if !valid_web_url(input) {
            return Err(
                "error.httpsOnly"
                    .into(),
            );
        }
        return url::Url::parse(input).map_err(|e| e.to_string());
    }
    if [
        "javascript:",
        "data:",
        "file:",
        "tauri:",
        "about:",
        "mailto:",
    ]
    .iter()
    .any(|prefix| input.to_ascii_lowercase().starts_with(prefix))
    {
        return Err("error.scheme".into());
    }
    let host = input.split('/').next().unwrap_or_default();
    let looks_like_host = !input.contains(char::is_whitespace)
        && (host.contains('.')
            || host == "localhost"
            || host.starts_with("localhost:")
            || host.starts_with('['));
    if looks_like_host {
        let candidate = format!("https://{input}");
        if valid_web_url(&candidate) {
            return url::Url::parse(&candidate).map_err(|e| e.to_string());
        }
    }
    let mut search = url::Url::parse("https://duckduckgo.com/").unwrap();
    search.query_pairs_mut().append_pair("q", input);
    Ok(search)
}

fn tab_changed(app: &AppHandle, id: &str, label: &str, change: impl FnOnce(&mut Tab)) {
    {
        let store = app.state::<Store>();
        let mut browser = store.browser.lock().unwrap();
        if let Some(tab) = browser
            .tabs
            .iter_mut()
            .find(|t| t.id == id && t.label.as_deref() == Some(label))
        {
            change(tab);
        }
    }
    notify(app);
}

async fn settle_navigation(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    for tab in snapshot(app).tabs {
        let Some(started) = tab.pending_since else { continue };
        if now().saturating_sub(started) < 2 { continue; }
        let Some(label) = tab.label else { continue };
        let Some(view) = app.get_webview(&label) else { continue };
        let (send, receive) = tokio::sync::oneshot::channel();
        if view.with_webview(move |native| {
            // Only inspect loading state. A provisional URL must never become
            // the displayed committed document address through this poll.
            let loading = unsafe { (&*native.inner().cast::<objc2_web_kit::WKWebView>()).isLoading() };
            let _ = send.send(loading);
        }).is_err() { continue; }
        if matches!(tokio::time::timeout(Duration::from_secs(1), receive).await, Ok(Ok(false))) {
            let mut failed = false;
            tab_changed(app, &tab.id, &label, |current| {
                if current.pending_since == Some(started) {
                    current.pending_since = None;
                    current.loading = false;
                    failed = true;
                }
            });
            if failed { emit_error(app, "error.navigationFailed"); }
        }
    }
}

fn record_visit(app: &AppHandle, id: &str, label: &str) {
    {
        let store = app.state::<Store>();
        let mut b = store.browser.lock().unwrap();
        if !b.settings.record_history {
            return;
        }
        let visit = b
            .tabs
            .iter()
            .find(|t| t.id == id && t.label.as_deref() == Some(label) && t.pending_since.is_none())
            .map(|t| (t.url.clone(), t.title.clone()));
        if let Some((url, title)) = visit {
            privacy::record(&mut b.history, &url, &title, now());
        }
    }
    notify(app);
}

fn chrome_height(settings: &Settings) -> f64 {
    CHROME_HEIGHT + if settings.show_favorites_bar { FAVORITES_BAR_HEIGHT } else { 0.0 }
}

fn page_bounds(window: &tauri::Window) -> Result<tauri::Rect, String> {
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let size = window
        .inner_size()
        .map_err(|e| e.to_string())?
        .to_logical::<f64>(scale);
    let top = chrome_height(&snapshot(window.app_handle()).settings);
    Ok(tauri::Rect {
        position: tauri::LogicalPosition::new(0.0, top).into(),
        size: tauri::LogicalSize::new(size.width, (size.height - top).max(1.0)).into(),
    })
}

fn resize(app: &AppHandle) -> Result<(), String> {
    let window = app.get_window("browser").ok_or("error.window")?;
    let bounds = page_bounds(&window)?;
    for tab in snapshot(app).tabs {
        if let Some(view) = tab.label.and_then(|label| app.get_webview(&label)) {
            view.set_bounds(bounds).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

async fn wake(app: &AppHandle, id: &str) -> Result<(), String> {
    let tab = snapshot(app)
        .tabs
        .into_iter()
        .find(|t| t.id == id)
        .ok_or("error.tab")?;
    if tab.url.is_empty() || tab.live {
        return Ok(());
    }
    let url = address(&tab.url)?;
    let label = {
        let store = app.state::<Store>();
        let mut browser = store.browser.lock().unwrap();
        browser.sequence += 1;
        let label = format!("page-{}-{}", id, browser.sequence);
        let tab = browser.tabs.iter_mut().find(|t| t.id == id).unwrap();
        tab.label = Some(label.clone());
        tab.live = true;
        tab.loading = true;
        label
    };
    let title_app = app.clone();
    let title_id = id.to_string();
    let title_label = label.clone();
    let load_app = app.clone();
    let load_id = id.to_string();
    let load_label = label.clone();
    let download_id = id.to_string();
    let download_label = label.clone();
    let popup_app = app.clone();
    let popup_id = id.to_string();
    let popup_label = label.clone();
    let builder = WebviewBuilder::new(&label, WebviewUrl::External("about:blank".parse().unwrap()))
        // Navigation callbacks also run for embedded frames. Their URLs must
        // never replace the top-level address saved for a sleeping tab.
        .initialization_script(include_str!("link-target.js"))
        .on_navigation(|url| valid_web_url(url.as_str()) || url.as_str() == "about:blank")
        .on_document_title_changed(move |_, title| {
            tab_changed(&title_app, &title_id, &title_label, |t| {
                t.title = title;
            });
        })
        .on_page_load(move |view, payload| {
            let current_url = view.url().ok().filter(|url| valid_web_url(url.as_str()));
            let loaded_https = current_url.is_some();
            tab_changed(&load_app, &load_id, &load_label, |t| {
                t.observe_load(current_url, matches!(payload.event(), PageLoadEvent::Started));
            });
            if loaded_https && matches!(payload.event(), PageLoadEvent::Finished) {
                record_visit(&load_app, &load_id, &load_label);
            }
        })
        .on_download(move |view, event| match event {
            tauri::webview::DownloadEvent::Requested { url, destination } => {
                tab_changed(view.app_handle(), &download_id, &download_label, |tab| {
                    tab.loading = false;
                    tab.pending_since = None;
                });
                downloads::requested(&view, &url, destination)
            }
            tauri::webview::DownloadEvent::Finished { url, success, .. } => {
                downloads::finished(&view, &url, success);
                true
            }
            _ => true,
        })
        .on_new_window(move |url, _| {
            if valid_web_url(url.as_str()) {
                // Page popups must never create or focus a tab automatically.
                tab_changed(&popup_app, &popup_id, &popup_label, |tab| {
                    tab.popup = Some(url.to_string())
                });
            }
            NewWindowResponse::Deny
        });
    let window = app.get_window("browser").ok_or("error.window")?;
    let bounds = page_bounds(&window)?;
    match window.add_child(builder, bounds.position, bounds.size) {
        Ok(view) => {
            if let Err(error) = transport::enforce(&view).await {
                let _ = view.close();
                tab_changed(app, id, &label, |t| {
                    t.live = false;
                    t.loading = false;
                    t.label = None;
                });
                return Err(error);
            }
            if let Err(error) = downloads::install_guard(&view).await {
                let _ = view.close();
                tab_changed(app, id, &label, |tab| { tab.live = false; tab.loading = false; tab.label = None; });
                return Err(error);
            }
            view.navigate(url).map_err(|e| e.to_string())?;
            let browser = snapshot(app);
            if browser.overlay || browser.active != id {
                view.hide().map_err(|e| e.to_string())?;
            } else {
                view.set_focus().map_err(|e| e.to_string())?;
            }
        }
        Err(error) => {
            tab_changed(app, id, &label, |t| {
                t.live = false;
                t.loading = false;
                t.label = None;
            });
            return Err(error.to_string());
        }
    }
    Ok(())
}

async fn suspend(app: &AppHandle, id: &str, force: bool) -> Result<(), String> {
    let tab = snapshot(app)
        .tabs
        .into_iter()
        .find(|t| t.id == id)
        .ok_or("error.tab")?;
    if let Some(label) = tab.label {
        if !force && downloads::active_in(app, &label) {
            return Ok(());
        }
        if let Some(view) = app.get_webview(&label) {
            // Freeze native admission even if no transfer was visible when
            // the background/close decision was made.
            downloads::cancel_native(&view).await?;
            view.close().map_err(|e| e.to_string())?;
            downloads::cancel_view(app, &label);
            let store = app.state::<Store>();
            let mut browser = store.browser.lock().unwrap();
            if let Some(tab) = browser.tabs.iter_mut().find(|t| t.id == id) {
                // Keep the URL captured by the committed page-load callback;
                // view.url() can describe an unfinished navigation here.
                tab.live = false;
                tab.loading = false;
                tab.pending_since = None;
                tab.label = None;
            }
        }
    }
    Ok(())
}

fn sleep_candidates(browser: &Browser, current_time: u64, all: bool) -> Vec<String> {
    let mut live: Vec<_> = browser
        .tabs
        .iter()
        .filter(|t| t.live && !t.keep_awake)
        .collect();
    live.sort_by_key(|t| t.last_active);
    let mut count = live.len();
    live.into_iter()
        .filter_map(|tab| {
            if tab.id == browser.active {
                return None;
            }
            if all
                || count > browser.settings.max_live
                || current_time.saturating_sub(tab.last_active)
                    >= browser.settings.sleep_minutes * 60
            {
                count -= 1;
                Some(tab.id.clone())
            } else {
                None
            }
        })
        .collect()
}
async fn enforce(app: &AppHandle, all: bool) -> Result<(), String> {
    for id in sleep_candidates(&snapshot(app), now(), all) {
        suspend(app, &id, false).await?;
    }
    Ok(())
}
async fn activate(app: &AppHandle, id: &str) -> Result<(), String> {
    {
        let store = app.state::<Store>();
        let mut browser = store.browser.lock().unwrap();
        if !browser.tabs.iter().any(|t| t.id == id) {
            return Err("error.tab".into());
        }
        let previous = browser.active.clone();
        if let Some(tab) = browser.tabs.iter_mut().find(|t| t.id == previous) {
            tab.last_active = now();
        }
        browser.active = id.into();
        browser
            .tabs
            .iter_mut()
            .find(|t| t.id == id)
            .unwrap()
            .last_active = now();
    }
    // Evict before creating another webview, avoiding a transient extra loaded page.
    let target = snapshot(app).tabs.into_iter().find(|t| t.id == id).unwrap();
    if !target.live && !target.url.is_empty() && !target.keep_awake {
        let mut prospective = snapshot(app);
        prospective
            .tabs
            .iter_mut()
            .find(|t| t.id == id)
            .unwrap()
            .live = true;
        for victim in sleep_candidates(&prospective, now(), false) {
            suspend(app, &victim, false).await?;
        }
    }
    for tab in snapshot(app).tabs {
        if let Some(view) = tab.label.and_then(|label| app.get_webview(&label)) {
            if tab.id == id && !snapshot(app).overlay {
                view.show().map_err(|e| e.to_string())?;
                view.set_focus().map_err(|e| e.to_string())?;
            } else {
                view.hide().map_err(|e| e.to_string())?;
            }
        }
    }
    wake(app, id).await?;
    enforce(app, false).await?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Action {
    GetState,
    NewTab {
        url: Option<String>,
    },
    ActivateTab {
        id: String,
    },
    CloseTab {
        id: String,
    },
    Navigate {
        input: String,
    },
    History {
        direction: i32,
    },
    Reload,
    OpenPopup,
    ClearHistory,
    ToggleFavorite,
    RemoveFavorite { url: String },
    EditFavorite { original: String, url: String, title: String },
    ToggleKeepAwake,
    SleepBackground,
    SetOverlay {
        open: bool,
    },
    SetLanguage {
        language: language::Preference,
    },
    SetFavoritesBar { visible: bool },
    UpdateSettings {
        #[serde(rename = "maxLive")]
        max_live: usize,
        #[serde(rename = "sleepMinutes")]
        sleep_minutes: u64,
        #[serde(rename = "restoreTabs")]
        restore_tabs: bool,
        #[serde(rename = "recordHistory")]
        record_history: bool,
    },
}

async fn new_tab(app: &AppHandle, url: Option<String>) -> Result<(), String> {
    let url = url
        .map(|url| address(&url).map(|u| u.to_string()))
        .transpose()?
        .unwrap_or_default();
    let id = {
        let store = app.state::<Store>();
        let mut browser = store.browser.lock().unwrap();
        browser.sequence += 1;
        let id = browser.sequence.to_string();
        let mut tab = blank_tab(id.clone());
        tab.url = url;
        browser.tabs.push(tab);
        id
    };
    activate(app, &id).await
}

async fn perform(app: &AppHandle, action: Action) -> Result<Browser, String> {
    if diagnostics::required(app) && !matches!(&action, Action::SetLanguage { .. }) { return Err("error.setupRequired".into()); }
    let store = app.state::<Store>();
    let _gate = store.gate.lock().await;
    let active = snapshot(app).active;
    let active_view = || {
        snapshot(app)
            .tabs
            .into_iter()
            .find(|t| t.id == active)
            .and_then(|t| t.label)
            .and_then(|label| app.get_webview(&label))
    };
    match action {
        Action::GetState => {
            activate(app, &active).await?;
        }
        Action::NewTab { url } => {
            new_tab(app, url).await?;
        }
        Action::ClearHistory => {
            store.browser.lock().unwrap().history.clear();
        }
        Action::ToggleFavorite => {
            let mut browser = store.browser.lock().unwrap();
            let tab = browser.tabs.iter().find(|tab| tab.id == active).ok_or("error.tab")?.clone();
            favorites::toggle(&mut browser.favorites, &tab.url, &tab.title, now())?;
        }
        Action::RemoveFavorite { url } => {
            let url = privacy::saved_url(&url).ok_or("error.favoriteUrl")?;
            store.browser.lock().unwrap().favorites.retain(|item| item.url != url);
        }
        Action::EditFavorite { original, url, title } => {
            favorites::edit(&mut store.browser.lock().unwrap().favorites, &original, &url, &title)?;
        }
        Action::OpenPopup => {
            let popup = store
                .browser
                .lock()
                .unwrap()
                .tabs
                .iter_mut()
                .find(|t| t.id == active)
                .and_then(|t| t.popup.take());
            if let Some(url) = popup {
                new_tab(app, Some(url)).await?;
            }
        }
        Action::ActivateTab { id } => {
            activate(app, &id).await?;
        }
        Action::CloseTab { id } => {
            let before = snapshot(app);
            let index = before
                .tabs
                .iter()
                .position(|t| t.id == id)
                .ok_or("error.tab")?;
            suspend(app, &id, true).await?;
            let next = {
                let mut b = store.browser.lock().unwrap();
                b.tabs.remove(index);
                if b.tabs.is_empty() {
                    b.sequence += 1;
                    let id = b.sequence.to_string();
                    b.tabs.push(blank_tab(id));
                }
                if before.active == id {
                    b.active = b.tabs[index.min(b.tabs.len() - 1)].id.clone();
                }
                b.active.clone()
            };
            activate(app, &next).await?;
        }
        Action::Navigate { input } => {
            let url = address(&input)?;
            let view = active_view();
            {
                let mut b = store.browser.lock().unwrap();
                let tab = b.tabs.iter_mut().find(|t| t.id == active).unwrap();
                // Existing documents retain their committed URL until WebKit
                // reports didCommitNavigation (PageLoadEvent::Started).
                tab.request_navigation(&url, view.is_some());
            }
            if let Some(view) = view {
                if let Err(error) = view.navigate(url) {
                    tab_changed(app, &active, view.label(), |tab| {
                        tab.loading = false;
                        tab.pending_since = None;
                    });
                    return Err(error.to_string());
                }
            } else {
                activate(app, &active).await?;
            }
        }
        Action::History { direction } => {
            if let Some(view) = active_view() {
                view.eval(if direction < 0 {
                    "window.history.back()"
                } else {
                    "window.history.forward()"
                })
                .map_err(|e| e.to_string())?;
            }
        }
        Action::Reload => {
            if let Some(view) = active_view() {
                view.reload().map_err(|e| e.to_string())?;
            }
        }
        Action::ToggleKeepAwake => {
            {
                let mut b = store.browser.lock().unwrap();
                let tab = b.tabs.iter_mut().find(|t| t.id == active).unwrap();
                tab.keep_awake = !tab.keep_awake;
            }
            enforce(app, false).await?;
        }
        Action::SleepBackground => {
            enforce(app, true).await?;
        }
        Action::SetOverlay { open } => {
            store.browser.lock().unwrap().overlay = open;
            if let Some(view) = active_view() {
                if open { view.hide() } else { view.show() }.map_err(|e| e.to_string())?;
            }
        }
        Action::SetLanguage { language } => {
            let direction = language.resolve(store.system_language);
            let handle = app.clone();
            let (send, receive) = tokio::sync::oneshot::channel();
            app.run_on_main_thread(move || {
                let _ = send.send(menu(&handle, direction));
            }).map_err(|error| error.to_string())?;
            receive.await.map_err(|error| error.to_string())?
                .map_err(|error| error.to_string())?;
            store.browser.lock().unwrap().settings.language = language;
            for tab in snapshot(app).tabs {
                if let Some(view) = tab.label.and_then(|label| app.get_webview(&label)) {
                    downloads::install_guard(&view).await?;
                }
            }
        }
        Action::SetFavoritesBar { visible } => {
            store.browser.lock().unwrap().settings.show_favorites_bar = visible;
            resize(app)?;
        }
        Action::UpdateSettings {
            max_live,
            sleep_minutes,
            restore_tabs,
            record_history,
        } => {
            if !(1..=8).contains(&max_live) || ![1, 5, 15, 30].contains(&sleep_minutes) {
                return Err("error.settings".into());
            }
            {
                let mut browser = store.browser.lock().unwrap();
                browser.settings.max_live = max_live;
                browser.settings.sleep_minutes = sleep_minutes;
                browser.settings.restore_tabs = restore_tabs;
                browser.settings.record_history = record_history;
            }
            enforce(app, false).await?;
        }
    }
    notify(app);
    persist(app)?;
    Ok(snapshot(app))
}

#[tauri::command]
async fn browser_command(
    app: AppHandle,
    webview: Webview,
    request: Action,
) -> Result<serde_json::Value, String> {
    // App commands are never exposed to arbitrary websites, even without command ACLs.
    if !trusted_chrome(&webview) {
        return Err("error.commandDenied".into());
    }
    let result = perform(&app, request).await.map_err(|error| { diagnostics::capture(&app, diagnostics::classify(&error), diagnostics::Source::Native); error })?;
    // Runtime fields must be sent to the chrome, but never restored from disk.
    Ok(public_snapshot(result, app.state::<Store>().system_language))
}
fn public_snapshot(browser: Browser, system_language: language::Language) -> serde_json::Value {
    let mut value = serde_json::to_value(&browser).unwrap();
    value["uiLanguage"] = serde_json::to_value(browser.settings.language.resolve(system_language)).unwrap();
    for (value, tab) in value["tabs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .zip(&browser.tabs)
    {
        value["live"] = tab.live.into();
        value["loading"] = tab.loading.into();
        value["popupUrl"] = serde_json::to_value(&tab.popup).unwrap();
    }
    value
}

fn menu(app: &AppHandle, language: language::Language) -> tauri::Result<()> {
    let text = |tr, en| language.text(tr, en);
    let application = Submenu::with_items(
        app,
        "Brix Browser",
        true,
        &[
            &PredefinedMenuItem::about(app, Some(text("Brix Browser Hakkında", "About Brix Browser")), None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some(text("Brix Browser’ı Gizle", "Hide Brix Browser")))?,
            &PredefinedMenuItem::quit(app, Some(text("Brix Browser’dan Çık", "Quit Brix Browser")))?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        text("Dosya", "File"),
        true,
        &[
            &MenuItem::with_id(app, "new", text("Yeni sekme", "New Tab"), true, Some("CmdOrCtrl+T"))?,
            &MenuItem::with_id(app, "close", text("Sekmeyi kapat", "Close Tab"), true, Some("CmdOrCtrl+W"))?,
            &MenuItem::with_id(app, "address", text("Adres çubuğu", "Address Bar"), true, Some("CmdOrCtrl+L"))?,
            &MenuItem::with_id(app, "favorite", text("Sık kullanılanı değiştir", "Toggle Favorite"), true, Some("CmdOrCtrl+D"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        text("Düzen", "Edit"),
        true,
        &[
            &PredefinedMenuItem::undo(app, Some(text("Geri Al", "Undo")))?,
            &PredefinedMenuItem::redo(app, Some(text("Yinele", "Redo")))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some(text("Kes", "Cut")))?,
            &PredefinedMenuItem::copy(app, Some(text("Kopyala", "Copy")))?,
            &PredefinedMenuItem::paste(app, Some(text("Yapıştır", "Paste")))?,
            &PredefinedMenuItem::select_all(app, Some(text("Tümünü Seç", "Select All")))?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        text("Gezinme", "Navigate"),
        true,
        &[
            &MenuItem::with_id(app, "back", text("Geri", "Back"), true, Some("Alt+Left"))?,
            &MenuItem::with_id(app, "forward", text("İleri", "Forward"), true, Some("Alt+Right"))?,
            &MenuItem::with_id(app, "reload", text("Yenile", "Reload"), true, Some("CmdOrCtrl+R"))?,
            &MenuItem::with_id(app, "next", text("Sonraki sekme", "Next Tab"), true, Some("Ctrl+Tab"))?,
            &MenuItem::with_id(
                app,
                "previous",
                text("Önceki sekme", "Previous Tab"),
                true,
                Some("Ctrl+Shift+Tab"),
            )?,
        ],
    )?;
    let window_menu = Submenu::with_items(
        app,
        text("Pencere", "Window"),
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some(text("Simge durumuna küçült", "Minimize")))?,
            &PredefinedMenuItem::zoom(app, Some(text("Pencereyi büyüt / küçült", "Zoom")))?,
            &PredefinedMenuItem::close_window(app, Some(text("Pencereyi kapat", "Close Window")))?,
        ],
    )?;
    app.set_menu(Menu::with_items(
        app,
        &[&application, &file, &edit, &view, &window_menu],
    )?)?;
    Ok(())
}

#[tauri::command]
fn focus_chrome(app: AppHandle, webview: Webview) -> Result<(), String> {
    if !trusted_chrome(&webview) {
        return Err("error.denied".into());
    }
    app.get_webview("main")
        .ok_or("error.addressBar")?
        .set_focus()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn app_info(app: AppHandle, webview: Webview) -> Result<serde_json::Value, String> {
    if !trusted_chrome(&webview) {
        return Err("error.denied".into());
    }
    Ok(
        serde_json::json!({ "version": app.package_info().version.to_string(), "platform": std::env::consts::OS, "arch": std::env::consts::ARCH, "automaticUpdates": native_updater::available(), "usageEnabled": usage::enabled(&app), "diagnosticsEnabled": diagnostics::enabled(&app), "setupRequired": diagnostics::required(&app), "termsVersion": diagnostics::TERMS_VERSION, "distribution": if cfg!(brix_app_store) { "appstore" } else { "direct" } }),
    )
}

#[tauri::command]
async fn set_usage(app: AppHandle, webview: Webview, enabled: bool) -> Result<bool, String> {
    if !trusted_chrome(&webview) { return Err("error.denied".into()); }
    usage::configure(&app, enabled).await?;
    Ok(usage::enabled(&app))
}

#[tauri::command]
async fn check_for_updates(
    _app: AppHandle,
    webview: Webview,
) -> Result<updates::UpdateStatus, String> {
    if !trusted_chrome(&webview) {
        return Err("error.denied".into());
    }
    #[cfg(brix_app_store)]
    return Ok(updates::UpdateStatus {
        status: "store",
        version: None,
    });
    #[cfg(all(target_os = "macos", not(brix_app_store)))]
    if native_updater::available() {
        let (send, receive) = tokio::sync::oneshot::channel();
        _app.run_on_main_thread(move || {
            let _ = send.send(native_updater::check());
        })
        .map_err(|_| "error.updateClient")?;
        let started = receive.await.map_err(|_| "error.updateClient")?;
        return Ok(updates::UpdateStatus {
            status: if started { "native" } else { "inProgress" },
            version: None,
        });
    }
    #[cfg(not(brix_app_store))]
    updates::check(&_app.package_info().version.to_string()).await
}

// Installed releases always use the canonical copy. Launching a DMG/build copy
// cannot start a second installed browser or write to its session concurrently.
#[cfg(all(target_os = "macos", not(debug_assertions)))]
fn open_installed_copy() -> bool {
    let installed = std::path::Path::new("/Applications/Brix Browser.app");
    let executable = installed.join("Contents/MacOS/brix-browser");
    let current = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok());
    let canonical = executable.canonicalize().ok();
    if canonical.is_some() && current != canonical {
        return std::process::Command::new("/usr/bin/open")
            .arg(installed)
            .status()
            .is_ok_and(|status| status.success());
    }
    false
}

fn main() {
    #[cfg(all(target_os = "macos", not(debug_assertions)))]
    if open_installed_copy() {
        return;
    }
    let context = tauri::generate_context!();
    #[cfg(target_os = "macos")]
    if native_instance::activate_existing(&context.config().identifier) {
        return;
    }
    let builder = tauri::Builder::default();
    #[cfg(not(target_os = "macos"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
        if let Some(window) = app.get_window("browser") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }));
    builder
        .invoke_handler(tauri::generate_handler![
            browser_command,
            diagnostics::report_error,
            diagnostics::set_diagnostics,
            diagnostics::complete_setup,
            favorite_icons::favorite_icon,
            downloads::download_state,
            downloads::set_download_folder,
            app_info,
            set_usage,
            check_for_updates,
            focus_chrome
        ])
        .setup(|app| {
            // Refuse production file operations when the signed macOS container
            // is missing; no fallback to the user's real home directory.
            storage::root(app.handle()).map_err(std::io::Error::other)?;
            usage::init(app.handle());
            diagnostics::init(app.handle());
            let browser = load(app.handle());
            let system_language = language::system_language();
            let display_language = browser.settings.language.resolve(system_language);
            app.manage(downloads::Downloads::default());
            app.manage(favorite_icons::Icons::default());
            app.manage(Store {
                browser: Mutex::new(browser),
                gate: tokio::sync::Mutex::new(()),
                system_language,
            });
            let window_builder = tauri::window::WindowBuilder::new(app, "browser")
                .title("Brix Browser")
                .inner_size(
                    if cfg!(brix_app_store) { 1280.0 } else { 1180.0 },
                    if cfg!(brix_app_store) { 768.0 } else { 800.0 },
                )
                .min_inner_size(640.0, 480.0);
            // Visible/Overlay use a full-size NSWindow content view in Tauri.
            // Transparent keeps the native title bar but excludes it from the
            // content view, so HTML and child WebViews share the same origin.
            #[cfg(target_os = "macos")]
            let window_builder = window_builder.title_bar_style(tauri::TitleBarStyle::Transparent);
            let window = window_builder.build()?;
            let main = WebviewBuilder::new("main", WebviewUrl::App("index.html".into()))
                .auto_resize()
                .on_navigation(shell_url);

            let size = window
                .inner_size()?
                .to_logical::<f64>(window.scale_factor()?);
            window.add_child(main, tauri::LogicalPosition::new(0.0, 0.0), size)?;
            menu(app.handle(), display_language)?;
            let handle = app.handle().clone();
            window.on_window_event(move |event| {
                if matches!(
                    event,
                    tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
                ) {
                    let app = handle.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = resize(&app);
                    });
                }
            });
            let app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut ticks = 0;
                loop {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    let store = app.state::<Store>();
                    let _gate = store.gate.lock().await;
                    settle_navigation(&app).await;
                    for label in downloads::oversized_views(&app) {
                        if let Some(tab) = snapshot(&app).tabs.iter().find(|tab| tab.label.as_deref() == Some(&label)) {
                            match suspend(&app, &tab.id, true).await {
                                Ok(()) => { emit_error(&app, "error.downloadSize"); },
                                Err(error) => { emit_error(&app, &error); },
                            }
                        }
                    }
                    ticks += 1;
                    if ticks == 15 {
                        ticks = 0;
                        if let Err(error) = enforce(&app, false).await.and_then(|_| persist(&app)) {
                            emit_error(&app, &error);
                        }
                        notify(&app);
                    }
                }
            });
            Ok(())
        })
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "address" {
                if let Some(view) = app.get_webview("main") {
                    let _ = view.set_focus();
                }
                let _ = app.emit_to("main", "focus-address", ());
                return;
            }
            let current = snapshot(app);
            let action = match event.id().as_ref() {
                "new" => Action::NewTab { url: None },
                "close" => Action::CloseTab {
                    id: current.active.clone(),
                },
                "reload" => Action::Reload,
                "favorite" => Action::ToggleFavorite,
                "back" => Action::History { direction: -1 },
                "forward" => Action::History { direction: 1 },
                "next" | "previous" => {
                    let index = current
                        .tabs
                        .iter()
                        .position(|t| t.id == current.active)
                        .unwrap_or(0);
                    let next = if event.id().as_ref() == "next" {
                        (index + 1) % current.tabs.len()
                    } else {
                        (index + current.tabs.len() - 1) % current.tabs.len()
                    };
                    Action::ActivateTab {
                        id: current.tabs[next].id.clone(),
                    }
                }
                _ => return,
            };
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(error) = perform(&app, action).await {
                    emit_error(&app, &error);
                }
            });
        })
        .build(context)
        .expect("Brix Browser başlatılamadı")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Ready) {
                native_updater::start();
                usage::start(app.clone());
                diagnostics::start(app.clone());
            }
            if matches!(event, tauri::RunEvent::ExitRequested { .. }) {
                let _ = persist(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_bar_preference_survives_restart_and_controls_native_page_bounds() {
        let legacy: Settings = serde_json::from_str("{}").unwrap();
        assert!(legacy.show_favorites_bar);
        assert_eq!(chrome_height(&legacy), 114.0);
        let mut browser = Browser::default();
        browser.settings.show_favorites_bar = false;
        let saved = serde_json::to_vec(&disk_state(&browser)).unwrap();
        let loaded = normalize_loaded(serde_json::from_slice(&saved).unwrap());
        assert!(!loaded.settings.show_favorites_bar);
        assert_eq!(chrome_height(&loaded.settings), 88.0);
    }

    #[test]
    fn requested_navigation_does_not_replace_an_existing_document_address() {
        let mut tab = blank_tab("1".into());
        tab.url = "https://example.com/current".into();
        tab.title = "Current document".into();
        tab.request_navigation(&"https://unavailable.invalid/".parse().unwrap(), true);
        assert_eq!(tab.url, "https://example.com/current");
        assert_eq!(tab.title, "Current document");
        assert!(tab.pending_since.is_some());
        tab.request_navigation(&"https://example.com/new".parse().unwrap(), false);
        assert_eq!(tab.url, "https://example.com/new");
    }

    #[test]
    fn only_a_committed_load_can_replace_the_document_address() {
        let mut tab = blank_tab("1".into());
        tab.url = "https://example.com/current".into();
        tab.request_navigation(&"https://example.com/next".parse().unwrap(), true);
        tab.observe_load(Some("https://example.com/next".parse().unwrap()), false);
        assert_eq!(tab.url, "https://example.com/current");
        assert!(tab.pending_since.is_some());
        tab.observe_load(Some("https://example.com/redirected".parse().unwrap()), true);
        assert_eq!(tab.url, "https://example.com/redirected");
        assert!(tab.pending_since.is_none());
        tab.observe_load(Some("https://example.com/other".parse().unwrap()), false);
        assert_eq!(tab.url, "https://example.com/redirected");
        assert!(!tab.loading);
    }
    #[test]
    fn https_is_mandatory_for_every_external_address() {
        for input in [
            "http://example.com",
            "http://127.0.0.1",
            "http://localhost",
            "HTTP://example.com",
            "ftp://example.com",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,hi",
            "wss://example.com",
        ] {
            assert!(address(input).is_err(), "{input}");
        }
        for host in [
            "localhost.example.com",
            "localhost-example.com",
            "127.example.com",
            "127.0.0.1.example.com",
            "localhost:1431",
            "[::1]:1431",
        ] {
            assert_eq!(address(host).unwrap().scheme(), "https", "{host}");
        }
    }
    #[test]
    fn fresh_launch_does_not_restore_old_tabs_without_opt_in() {
        let mut old = Browser::default();
        old.tabs[0].url = "https://example.com/old?token=secret".into();
        let loaded = normalize_loaded(old.clone());
        assert_eq!(loaded.tabs.len(), 1);
        assert!(loaded.tabs[0].url.is_empty());
        assert!(disk_state(&old).tabs.is_empty());
        old.settings.restore_tabs = true;
        assert_eq!(
            normalize_loaded(old.clone()).tabs[0].url,
            "https://example.com/old"
        );
        assert_eq!(disk_state(&old).tabs[0].url, "https://example.com/old");
    }
    #[test]
    fn favorites_survive_restart_with_tab_restore_and_history_disabled() {
        let mut browser = Browser::default();
        browser.settings.restore_tabs = false;
        browser.settings.record_history = false;
        favorites::toggle(&mut browser.favorites, "https://example.com/favorite?token=secret", "Saved page", 1).unwrap();
        let bytes = serde_json::to_vec(&disk_state(&browser)).unwrap();
        let restored = normalize_loaded(serde_json::from_slice(&bytes).unwrap());
        assert!(restored.tabs[0].url.is_empty());
        assert_eq!(restored.favorites.len(), 1);
        assert_eq!(restored.favorites[0].url, "https://example.com/favorite");
        let mut old_format = serde_json::to_value(&browser).unwrap();
        old_format.as_object_mut().unwrap().remove("favorites");
        let migrated: Browser = serde_json::from_value(old_format).unwrap();
        assert!(migrated.favorites.is_empty());
    }
    #[test]
    fn production_shell_origins_are_exact() {
        assert!(shell_url(&"tauri://localhost/".parse().unwrap()));
        for url in [
            "tauri://evil/",
            "https://localhost:9999/",
            "http://127.0.0.1:9999/",
            "https://example.com/",
            "https://tauri.localhost:42/",
        ] {
            assert!(!shell_url(&url.parse().unwrap()), "{url}");
        }
    }
    #[test]
    fn address_or_search() {
        assert_eq!(
            address("example.com/path").unwrap().as_str(),
            "https://example.com/path"
        );
        assert_eq!(
            address("localhost:8080/test").unwrap().as_str(),
            "https://localhost:8080/test"
        );
        assert_eq!(address("127.0.0.1:1234").unwrap().scheme(), "https");
        assert_eq!(address("[::1]:8000").unwrap().scheme(), "https");
        assert_eq!(
            address("Türkçe arama & kahve")
                .unwrap()
                .query_pairs()
                .next()
                .unwrap()
                .1,
            "Türkçe arama & kahve"
        );
        for input in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,hi",
            "https://user:password@example.com",
            "http://",
        ] {
            assert!(address(input).is_err(), "{input}");
        }
    }
    #[test]
    fn sleeping_is_lru_and_protects_active_and_kept_tabs() {
        let mut b = Browser::default();
        b.settings.max_live = 2;
        b.tabs = (1..=5)
            .map(|id| {
                let mut t = blank_tab(id.to_string());
                t.live = true;
                t.last_active = id * 10;
                t
            })
            .collect();
        b.active = "5".into();
        b.tabs[1].keep_awake = true;
        assert_eq!(sleep_candidates(&b, 60, false), vec!["1", "3"]);
        assert_eq!(sleep_candidates(&b, 600, false), vec!["1", "3", "4"]);
        assert_eq!(sleep_candidates(&b, 60, true), vec!["1", "3", "4"]);
    }
    #[test]
    fn session_restores_without_loading_background_pages() {
        let mut b = Browser::default();
        b.tabs[0].live = true;
        b.tabs[0].loading = true;
        let restored: Browser = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
        assert!(!restored.tabs[0].live);
        assert!(!restored.tabs[0].loading);
        assert_eq!(public_snapshot(b, language::Language::En)["tabs"][0]["live"], true);
    }
}
