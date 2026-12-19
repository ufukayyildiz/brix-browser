// macOS's application registry avoids a globally writable /tmp socket.
#[cfg(target_os = "macos")]
pub fn activate_existing(identifier: &str) -> bool {
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
    use objc2_foundation::NSString;
    let id = NSString::from_str(identifier);
    let current = std::process::id() as i32;
    for app in NSRunningApplication::runningApplicationsWithBundleIdentifier(&id).iter() {
        if app.processIdentifier() != current && !app.isTerminated() {
            let _ = app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows);
            return true;
        }
    }
    false
}
