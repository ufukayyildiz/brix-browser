//! Opt-in installation statistics. This module cannot access Browser, tabs,
//! history, forms or cookies. Only this fixed payload is sent to a fixed HTTPS URL.
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager};
use tokio::sync::{Mutex, Notify};

const ENDPOINT: &str = "https://brix-browser-updates.devfox.workers.dev/v1/usage";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Local {
    enabled: bool,
    installation_id: Option<String>,
    last_day: Option<u64>,
    last_version: String,
    #[serde(skip)]
    last_attempt: Option<Instant>,
}
impl Local {
    fn configure(&mut self, enabled: bool) {
        if self.enabled == enabled { return; }
        self.enabled = enabled;
        // Opting out discards the local identity. Re-enabling starts a new one.
        self.installation_id = enabled.then(|| uuid::Uuid::new_v4().to_string());
        self.last_day = None;
        self.last_version.clear();
        self.last_attempt = None;
    }
    fn due(&self, day: u64, version: &str) -> bool {
        self.enabled && self.installation_id.is_some()
            && (self.last_day != Some(day) || self.last_version != version)
            && self.last_attempt.is_none_or(|attempt| attempt.elapsed() >= Duration::from_secs(3600))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Payload<'a> {
    installation_id: &'a str,
    version: &'a str,
    platform: &'static str,
    arch: &'static str,
    channel: &'static str,
}
fn payload<'a>(id: &'a str, version: &'a str) -> Payload<'a> {
    Payload { installation_id: id, version, platform: std::env::consts::OS,
        arch: std::env::consts::ARCH, channel: if cfg!(brix_app_store) { "appstore" } else { "direct" } }
}

pub struct Usage {
    local: Mutex<Local>,
    enabled: AtomicBool,
    wake: Notify,
    cancel: Notify,
}
fn save(app: &AppHandle, local: &Local) -> Result<(), String> {
    let directory = crate::storage::root(app)?;
    fs::create_dir_all(&directory).map_err(|_| "error.usageSettings")?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let temp = directory.join("usage.tmp");
    let mut file = options.open(&temp).map_err(|_| "error.usageSettings")?;
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600)).map_err(|_| "error.usageSettings")?;
    }
    let bytes = serde_json::to_vec(local).map_err(|_| "error.usageSettings")?;
    file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|_| "error.usageSettings")?;
    drop(file);
    #[cfg(target_os = "windows")]
    if directory.join("usage.json").exists() { fs::remove_file(directory.join("usage.json")).map_err(|_| "error.usageSettings")?; }
    fs::rename(temp, directory.join("usage.json")).map_err(|_| "error.usageSettings".into())
}

pub fn init(app: &AppHandle) {
    let mut local = crate::storage::root(app).ok()
        .and_then(|root| fs::read(root.join("usage.json")).ok())
        .and_then(|bytes| serde_json::from_slice::<Local>(&bytes).ok()).unwrap_or_default();
    // Corrupt identity never causes a request or an implicit fresh identity.
    if !local.installation_id.as_deref().is_some_and(|id| uuid::Uuid::parse_str(id).is_ok_and(|id| id.get_version_num() == 4)) {
        local = Local::default();
    }
    app.manage(Usage { enabled: AtomicBool::new(local.enabled), local: Mutex::new(local), wake: Notify::new(), cancel: Notify::new() });
}
pub fn enabled(app: &AppHandle) -> bool { app.state::<Usage>().enabled.load(Ordering::Acquire) }

pub async fn configure(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let usage = app.state::<Usage>();
    // Cancel an in-flight report before waiting for its lock. No future report
    // can be made after an opt-out has returned successfully.
    usage.cancel.notify_waiters();
    let mut local = usage.local.lock().await;
    let mut next = local.clone();
    next.configure(enabled);
    save(app, &next)?;
    *local = next;
    usage.enabled.store(enabled, Ordering::Release);
    usage.wake.notify_one();
    Ok(())
}

pub fn start(app: AppHandle) {
    // Development/test launches never create production usage reports.
    if cfg!(debug_assertions) { return; }
    tauri::async_runtime::spawn(async move {
        let Ok(client) = reqwest::Client::builder().https_only(true)
            .redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(8))
            .user_agent("Brix-Installation-Statistics/1").build() else { return };
        tokio::time::sleep(Duration::from_secs(30)).await;
        loop {
            let usage = app.state::<Usage>();
            // Report only when the browser is being used in the foreground.
            let focused = app.get_window("browser").is_some_and(|window| window.is_focused().unwrap_or(false));
            if focused {
                let mut local = usage.local.lock().await;
                let day = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() / 86400;
                let version = app.package_info().version.to_string();
                if local.due(day, &version) {
                    local.last_attempt = Some(Instant::now());
                    let report = payload(local.installation_id.as_deref().unwrap(), &version);
                    let success = tokio::select! {
                        response = client.post(ENDPOINT).json(&report).send() => response.is_ok_and(|r| r.status() == reqwest::StatusCode::NO_CONTENT),
                        _ = usage.cancel.notified() => false,
                    };
                    if success {
                        local.last_day = Some(day);
                        local.last_version = version;
                        let _ = save(&app, &local);
                    }
                }
            }
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(60)) => {},
                _ = usage.wake.notified() => {},
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consent_is_off_by_default_and_opt_out_discards_identity() {
        let mut local = Local::default();
        assert!(!local.due(10, "0.2.2"));
        local.configure(true);
        let original = local.installation_id.clone().unwrap();
        assert!(local.due(10, "0.2.2"));
        local.last_day = Some(10); local.last_version = "0.2.2".into();
        assert!(!local.due(10, "0.2.2"));
        assert!(local.due(11, "0.2.2"));
        assert!(local.due(10, "0.2.3"));
        local.configure(false);
        assert!(local.installation_id.is_none());
        assert!(!local.due(11, "0.2.3"));
        local.configure(true);
        assert_ne!(original, local.installation_id.unwrap());
    }
    #[test]
    fn network_payload_contains_only_the_five_allowed_fields() {
        let value = serde_json::to_value(payload("e8f274a4-7fc0-44a6-8d31-6622c0e928b0", "0.2.2")).unwrap();
        let keys: Vec<_> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["arch", "channel", "installationId", "platform", "version"]);
        assert!(ENDPOINT.starts_with("https://"));
        let local = Local::default();
        assert!(!serde_json::to_string(&local).unwrap().contains("lastAttempt"));
    }
}
