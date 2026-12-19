use std::path::{Path, PathBuf};
use tauri::AppHandle;
#[cfg(not(target_os = "macos"))]
use tauri::Manager;

fn container_path(home: &Path, identifier: &str) -> Result<PathBuf, String> {
    let suffix = PathBuf::from("Library/Containers")
        .join(identifier)
        .join("Data");
    if !home.ends_with(suffix) {
        return Err("error.sandbox".into());
    }
    Ok(home.join("Library/Application Support").join(identifier))
}

pub fn root(app: &AppHandle) -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        let home = objc2_foundation::NSHomeDirectory().to_string();
        container_path(Path::new(&home), &app.config().identifier)
    }
    #[cfg(not(target_os = "macos"))]
    app.path().app_data_dir().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refuses_unsandboxed_or_other_application_storage() {
        let id = "com.brix.browser";
        for path in [
            "/Users/alice",
            "/tmp",
            "/Users/alice/Library/Containers/other.app/Data",
        ] {
            assert!(container_path(Path::new(path), id).is_err());
        }
        assert_eq!(container_path(Path::new("/Users/alice/Library/Containers/com.brix.browser/Data"), id).unwrap(), PathBuf::from("/Users/alice/Library/Containers/com.brix.browser/Data/Library/Application Support/com.brix.browser"));
    }
}
