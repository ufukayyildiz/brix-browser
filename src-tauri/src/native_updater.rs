#[cfg(all(target_os = "macos", not(brix_app_store)))]
unsafe extern "C" {
    fn brix_updater_start() -> i32;
    fn brix_updater_check() -> i32;
}

pub fn start() {
    #[cfg(all(target_os = "macos", not(brix_app_store)))]
    unsafe {
        AVAILABLE.store(brix_updater_start() == 1, Ordering::Relaxed);
    }
}

pub fn available() -> bool {
    AVAILABLE.load(Ordering::Relaxed)
}

#[cfg(all(target_os = "macos", not(brix_app_store)))]
pub fn check() -> bool {
    unsafe {
        brix_updater_check() == 1
    }
}
use std::sync::atomic::{AtomicBool, Ordering};
static AVAILABLE: AtomicBool = AtomicBool::new(false);
