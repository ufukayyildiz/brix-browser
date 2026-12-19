use tauri::Webview;

// This is a network-resource rule, not a page JavaScript check. It is installed
// while the view is still an internal blank document, before remote navigation.
#[cfg(target_os = "macos")]
pub async fn enforce(view: &Webview) -> Result<(), String> {
    use block2::RcBlock;
    use objc2::MainThreadMarker;
    use objc2_foundation::{NSError, NSString};
    use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKWebView};
    use std::sync::{Arc, Mutex};
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let sender = Arc::new(Mutex::new(Some(sender)));
    view.with_webview(move |native| {
        let sender = sender.clone();
        // Tauri runs with_webview on the UI thread. Its pointer is a live WKWebView.
        unsafe {
            let Some(mtm) = MainThreadMarker::new() else {
                if let Some(tx) = sender.lock().unwrap().take() {
                    let _ = tx.send(Err(
                        "error.filterThread".to_string()
                    ));
                }
                return;
            };
            let Some(store) = WKContentRuleListStore::defaultStore(mtm) else {
                if let Some(tx) = sender.lock().unwrap().take() {
                    let _ = tx.send(Err("error.filterStore".to_string()));
                }
                return;
            };
            let webview = &*native.inner().cast::<WKWebView>();
            let controller = webview.configuration().userContentController();
            let completion =
                RcBlock::new(move |rule: *mut WKContentRuleList, error: *mut NSError| {
                    let result = if !error.is_null() || rule.is_null() {
                        if !error.is_null() {
                            eprintln!("WebKit HTTPS filter: {}", (&*error).localizedDescription());
                        }
                        Err("error.filterLoad".to_string())
                    } else {
                        controller.addContentRuleList(&*rule);
                        Ok(())
                    };
                    if let Some(tx) = sender.lock().unwrap().take() {
                        let _ = tx.send(result);
                    }
                });
            // WebKit's restricted regex syntax does not support alternation.
            let rules = NSString::from_str(
                r#"[
                {"trigger":{"url-filter":"^http://"},"action":{"type":"block"}},
                {"trigger":{"url-filter":"^ws://"},"action":{"type":"block"}},
                {"trigger":{"url-filter":"^ftp://"},"action":{"type":"block"}},
                {"trigger":{"url-filter":"^file://"},"action":{"type":"block"}}
            ]"#,
            );
            let identifier = NSString::from_str("brix-https-only-v2");
            store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
                Some(&identifier),
                Some(&rules),
                Some(&completion),
            );
        }
    })
    .map_err(|e| e.to_string())?;
    tokio::time::timeout(std::time::Duration::from_secs(8), receiver)
        .await
        .map_err(|_| "error.filterTimeout".to_string())?
        .map_err(|_| "error.filterSetup".to_string())?
}

#[cfg(not(target_os = "macos"))]
pub async fn enforce(_view: &Webview) -> Result<(), String> {
    // Fail closed until an equivalent engine-level resource filter is provided.
    Err("error.unsupportedPlatform".into())
}
