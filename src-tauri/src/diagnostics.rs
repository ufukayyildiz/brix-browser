//! Optional, bounded error reports. No raw error messages or browser state.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, Webview};
pub const TERMS_VERSION: &str = "2026-12-19.1";
const ENDPOINT: &str = "https://brix-browser-updates.devfox.workers.dev/v1/errors";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    NavigationFailed,
    DownloadFolder,
    DownloadFailed,
    UpdateFailed,
    StorageFailed,
    InterfaceFailed,
    Unexpected,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Native,
    Interface,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Event {
    event_id: String,
    code: Code,
    source: Source,
    version: String,
    count: u32,
    occurred_at: u64,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Local {
    pub terms_version: Option<String>,
    accepted_at: Option<u64>,
    pub enabled: bool,
    queue: Vec<Event>,
}
pub struct Diagnostics(Mutex<Local>, tokio::sync::Mutex<()>);
fn path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(crate::storage::root(app)?.join("diagnostics.json"))
}
fn save(app: &AppHandle, value: &Local) -> Result<(), String> {
    let path = path(app)?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|_| "error.diagnosticsSettings")?;
    let tmp = path.with_extension("tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&tmp)
        .map_err(|_| "error.diagnosticsSettings")?;
    file.write_all(&serde_json::to_vec(value).map_err(|_| "error.diagnosticsSettings")?)
        .and_then(|_| file.sync_all())
        .map_err(|_| "error.diagnosticsSettings")?;
    drop(file);
    #[cfg(target_os = "windows")]
    if path.exists() {
        fs::remove_file(&path).map_err(|_| "error.diagnosticsSettings")?;
    }
    fs::rename(tmp, path).map_err(|_| "error.diagnosticsSettings".into())
}
pub fn init(app: &AppHandle) {
    let mut local = path(app)
        .ok()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Local>(&b).ok())
        .unwrap_or_default();
    local.queue.retain(|e| {
        e.version.len() <= 32
            && e.version.split('.').count() == 3
            && e.version.split('.').all(|part| {
                !part.is_empty() && part.len() <= 5 && part.bytes().all(|c| c.is_ascii_digit())
            })
            && uuid::Uuid::parse_str(&e.event_id).is_ok_and(|id| id.get_version_num() == 4)
            && e.count > 0
            && e.count <= 10000
            && e.occurred_at % 60 == 0
    });
    local.queue.truncate(100);
    if !local.enabled {
        local.queue.clear();
    }
    app.manage(Diagnostics(Mutex::new(local), tokio::sync::Mutex::new(())));
}
pub fn required(app: &AppHandle) -> bool {
    app.state::<Diagnostics>()
        .0
        .lock()
        .unwrap()
        .terms_version
        .as_deref()
        != Some(TERMS_VERSION)
}
pub fn enabled(app: &AppHandle) -> bool {
    app.state::<Diagnostics>().0.lock().unwrap().enabled
}
pub fn classify(error: &str) -> Code {
    match error {
        "error.navigationFailed" | "error.httpsOnly" | "error.transport" => Code::NavigationFailed,
        "error.downloadFolder" => Code::DownloadFolder,
        "error.downloadSize" | "error.downloadCancel" => Code::DownloadFailed,
        "error.updateClient"
        | "error.updateConnection"
        | "error.updateOrigin"
        | "error.updateReleaseVersion" => Code::UpdateFailed,
        "error.sandbox" | "error.usageSettings" => Code::StorageFailed,
        _ => Code::Unexpected,
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn enqueue(local: &mut Local, code: Code, source: Source, version: &str, timestamp: u64) {
    if !local.enabled || local.terms_version.as_deref() != Some(TERMS_VERSION) {
        return;
    }
    let minute = timestamp / 60 * 60;
    local
        .queue
        .retain(|e| timestamp.saturating_sub(e.occurred_at) < 7 * 86400);
    if let Some(event) = local.queue.iter_mut().find(|e| {
        e.code == code && e.source == source && e.version == version && e.occurred_at == minute
    }) {
        event.count = event.count.saturating_add(1).min(10000);
        return;
    }
    if local.queue.len() >= 100 {
        local.queue.remove(0);
    }
    local.queue.push(Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        code,
        source,
        version: version.into(),
        count: 1,
        occurred_at: minute,
    });
}
pub fn capture(app: &AppHandle, code: Code, source: Source) {
    let state = app.state::<Diagnostics>();
    let mut local = state.0.lock().unwrap();
    if !local.enabled {
        return;
    }
    enqueue(
        &mut local,
        code,
        source,
        &app.package_info().version.to_string(),
        now(),
    );
    let _ = save(app, &local);
}
#[tauri::command]
pub fn report_error(app: AppHandle, webview: Webview, code: Code) -> Result<(), String> {
    if !crate::trusted_chrome(&webview) {
        return Err("error.commandDenied".into());
    }
    capture(&app, code, Source::Interface);
    Ok(())
}
#[tauri::command]
pub async fn set_diagnostics(
    app: AppHandle,
    webview: Webview,
    enabled: bool,
) -> Result<bool, String> {
    if !crate::trusted_chrome(&webview) {
        return Err("error.commandDenied".into());
    }
    let state = app.state::<Diagnostics>();
    let _gate = state.1.lock().await;
    let mut local = state.0.lock().unwrap();
    let mut next = local.clone();
    next.enabled = enabled;
    if !enabled {
        next.queue.clear();
    }
    save(&app, &next)?;
    *local = next;
    Ok(enabled)
}
#[tauri::command]
pub async fn complete_setup(
    app: AppHandle,
    webview: Webview,
    language: String,
    accepted: bool,
    diagnostics: bool,
    terms_version: String,
) -> Result<(), String> {
    if !crate::trusted_chrome(&webview) {
        return Err("error.commandDenied".into());
    }
    if !accepted || terms_version != TERMS_VERSION {
        return Err("error.setupRequired".into());
    }
    let language = match language.as_str() {
        "tr" => crate::language::Preference::Tr,
        "en" => crate::language::Preference::En,
        _ => return Err("error.setupRequired".into()),
    };
    crate::perform(&app, crate::Action::SetLanguage { language }).await?;
    {
        let state = app.state::<Diagnostics>();
        let mut local = state.0.lock().unwrap();
        let mut next = local.clone();
        next.terms_version = Some(TERMS_VERSION.into());
        next.accepted_at = Some(now());
        next.enabled = diagnostics;
        if !diagnostics {
            next.queue.clear();
        }
        save(&app, &next)?;
        *local = next;
    }
    Ok(())
}
pub fn start(app: AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        let Ok(client) = reqwest::Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
        else {
            return;
        };
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let state = app.state::<Diagnostics>();
            for _ in 0..10 {
                // Opt-out waits for at most this request's timeout, then clears the outbox.
                let _gate = state.1.lock().await;
                let event = {
                    let mut local = state.0.lock().unwrap();
                    local
                        .queue
                        .retain(|e| now().saturating_sub(e.occurred_at) < 7 * 86400);
                    if !local.enabled || local.terms_version.as_deref() != Some(TERMS_VERSION) {
                        None
                    } else {
                        local.queue.first().cloned()
                    }
                };
                let Some(event) = event else {
                    break;
                };
                let mut payload = serde_json::to_value(&event).unwrap();
                payload["platform"] = if cfg!(target_os = "macos") {
                    "macos"
                } else {
                    std::env::consts::OS
                }
                .into();
                payload["arch"] = std::env::consts::ARCH.into();
                payload["channel"] = if cfg!(brix_app_store) {
                    "appstore"
                } else {
                    "direct"
                }
                .into();
                let success = client
                    .post(ENDPOINT)
                    .json(&payload)
                    .send()
                    .await
                    .is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT);
                if !success {
                    break;
                }
                let mut local = state.0.lock().unwrap();
                if let Some(current) = local
                    .queue
                    .iter_mut()
                    .find(|e| e.event_id == event.event_id)
                {
                    if current.count > event.count {
                        current.count -= event.count;
                        current.event_id = uuid::Uuid::new_v4().to_string();
                    } else {
                        local.queue.retain(|e| e.event_id != event.event_id);
                    }
                }
                let _ = save(&app, &local);
            }
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reporting_requires_separate_consent_and_never_serializes_raw_errors() {
        let mut local = Local::default();
        enqueue(&mut local, Code::Unexpected, Source::Native, "0.2.5", 120);
        assert!(local.queue.is_empty());
        local.terms_version = Some(TERMS_VERSION.into());
        local.enabled = true;
        let secret = "https://user:password@example.com/?token=secret";
        enqueue(&mut local, classify(secret), Source::Native, "0.2.5", 120);
        enqueue(&mut local, Code::Unexpected, Source::Native, "0.2.5", 121);
        assert_eq!(local.queue.len(), 1);
        assert_eq!(local.queue[0].count, 2);
        let json = serde_json::to_string(&local).unwrap();
        assert!(
            !json.contains("password") && !json.contains("example.com") && !json.contains("secret")
        );
        for i in 1..120 {
            enqueue(
                &mut local,
                Code::InterfaceFailed,
                Source::Interface,
                "0.2.5",
                120 + i * 60,
            );
        }
        assert_eq!(local.queue.len(), 100);
    }
}
