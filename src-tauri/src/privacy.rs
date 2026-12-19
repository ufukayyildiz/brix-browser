use serde::{Deserialize, Serialize};

pub const HISTORY_LIMIT: usize = 500;
const MAX_AGE: u64 = 30 * 24 * 60 * 60;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

pub fn saved_url(input: &str) -> Option<String> {
    let mut url = url::Url::parse(input).ok()?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    Some(url.to_string())
}

pub fn record(history: &mut Vec<Visit>, url: &str, title: &str, time: u64) {
    let Some(url) = saved_url(url) else {
        return;
    };
    history.retain(|visit| time.saturating_sub(visit.visited_at) <= MAX_AGE);
    if let Some(last) = history.last_mut() {
        if last.url == url && time.saturating_sub(last.visited_at) < 30 {
            last.title = title.chars().take(240).collect();
            last.visited_at = time;
            return;
        }
    }
    history.push(Visit {
        url,
        title: title.chars().take(240).collect(),
        visited_at: time,
    });
    if history.len() > HISTORY_LIMIT {
        history.drain(..history.len() - HISTORY_LIMIT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removes_authentication_parameters_and_rejects_insecure_urls() {
        assert_eq!(
            saved_url("https://example.com/account?token=secret#access_token=hidden").unwrap(),
            "https://example.com/account"
        );
        for input in [
            "http://example.com",
            "http://localhost",
            "file:///etc/passwd",
            "https://user:pass@example.com",
        ] {
            assert!(saved_url(input).is_none());
        }
    }
    #[test]
    fn limits_retention_and_coalesces_page_refreshes() {
        let mut h = vec![];
        record(&mut h, "https://example.com/?secret=one", "first", 1);
        record(&mut h, "https://example.com/?secret=two", "updated", 2);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].title, "updated");
        for n in 0..600 {
            record(&mut h, &format!("https://example.com/{n}"), "page", 50 + n);
        }
        assert_eq!(h.len(), HISTORY_LIMIT);
        record(&mut h, "https://example.com/new", "new", MAX_AGE + 1000);
        assert_eq!(h.len(), 1);
    }
}
