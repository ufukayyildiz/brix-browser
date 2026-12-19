use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const LIMIT: usize = 500;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Favorite {
    pub url: String,
    pub title: String,
    pub added_at: u64,
}

pub fn normalize(items: &mut Vec<Favorite>) {
    let mut seen = HashSet::new();
    items.retain_mut(|item| {
        let Some(url) = crate::privacy::saved_url(&item.url) else { return false };
        if !seen.insert(url.clone()) { return false; }
        item.url = url;
        item.title = item.title.chars().take(240).collect();
        true
    });
    items.truncate(LIMIT);
}

pub fn toggle(items: &mut Vec<Favorite>, input: &str, title: &str, time: u64) -> Result<(), String> {
    let url = crate::privacy::saved_url(input).ok_or("error.favoriteUrl")?;
    if let Some(index) = items.iter().position(|item| item.url == url) {
        items.remove(index);
    } else {
        if items.len() >= LIMIT { return Err("error.favoriteLimit".into()); }
        let title = if title.trim().is_empty() {
            url::Url::parse(&url).unwrap().host_str().unwrap().to_owned()
        } else { title.chars().take(240).collect() };
        items.push(Favorite { url, title, added_at: time });
    }
    Ok(())
}

pub fn edit(items: &mut [Favorite], original: &str, input: &str, title: &str) -> Result<(), String> {
    let original = crate::privacy::saved_url(original).ok_or("error.favoriteUrl")?;
    let url = crate::privacy::saved_url(input.trim()).ok_or("error.favoriteUrl")?;
    let index = items.iter().position(|item| item.url == original).ok_or("error.favoriteMissing")?;
    if items.iter().enumerate().any(|(i, item)| i != index && item.url == url) {
        return Err("error.favoriteDuplicate".into());
    }
    let title = if title.trim().is_empty() {
        url::Url::parse(&url).unwrap().host_str().unwrap().to_owned()
    } else { title.trim().chars().take(240).collect() };
    items[index].url = url;
    items[index].title = title;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_preserves_order_and_date_and_rejects_invalid_or_duplicate_addresses() {
        let mut items = vec![];
        toggle(&mut items, "https://example.com/first", "First", 1).unwrap();
        toggle(&mut items, "https://example.com/second", "Second", 2).unwrap();
        for input in ["http://example.com/new", "https://me:secret@example.com/", "javascript:alert(1)", "https://example.com/second?token=hidden"] {
            assert!(edit(&mut items, "https://example.com/first", input, "Changed").is_err());
            assert_eq!(items[0].title, "First");
        }
        edit(&mut items, "https://example.com/first", " https://other.example/new?token=secret#fragment ", "  Yeni ad  ").unwrap();
        let restored: Vec<Favorite> = serde_json::from_str(&serde_json::to_string(&items).unwrap()).unwrap();
        assert_eq!(restored[0].url, "https://other.example/new");
        assert_eq!(restored[0].title, "Yeni ad");
        assert_eq!(restored[0].added_at, 1);
        assert_eq!(restored[1].title, "Second");
        assert!(edit(&mut items, "https://missing.example/", "https://new.example/", "").is_err());
        edit(&mut items, "https://other.example/new", "https://other.example/new", " ").unwrap();
        assert_eq!(items[0].title, "other.example");
    }

    #[test]
    fn favorites_toggle_without_duplicates_or_authentication_parameters() {
        let mut items = vec![];
        toggle(&mut items, "https://example.com/page?token=secret#private", "Türkçe sayfa", 1).unwrap();
        assert_eq!(items[0].url, "https://example.com/page");
        assert_eq!(items[0].title, "Türkçe sayfa");
        toggle(&mut items, "https://example.com/page?other=value", "Same page", 2).unwrap();
        assert!(items.is_empty());
        for url in ["", "http://example.com", "file:///tmp/page", "javascript:alert(1)", "https://name:secret@example.com"] {
            assert!(toggle(&mut items, url, "Page", 3).is_err());
        }
        assert!(items.is_empty());
    }

    #[test]
    fn loaded_favorites_are_validated_deduplicated_and_bounded() {
        let mut items = vec![
            Favorite { url: "https://example.com/?secret=one".into(), title: "a".repeat(400), added_at: 1 },
            Favorite { url: "https://example.com/#two".into(), title: "duplicate".into(), added_at: 2 },
            Favorite { url: "http://example.com/".into(), title: "insecure".into(), added_at: 3 },
        ];
        normalize(&mut items);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].url, "https://example.com/");
        assert_eq!(items[0].title.len(), 240);
        for n in 1..LIMIT { toggle(&mut items, &format!("https://example.com/{n}"), "", n as u64).unwrap(); }
        assert!(toggle(&mut items, "https://example.com/extra", "extra", 999).is_err());
        toggle(&mut items, "https://example.com/", "remove at limit", 1000).unwrap();
        assert_eq!(items.len(), LIMIT - 1);
    }
}
