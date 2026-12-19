use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Preference {
    #[default]
    System,
    Tr,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Tr,
    En,
}

impl Preference {
    pub fn resolve(self, system: Language) -> Language {
        match self {
            Self::System => system,
            Self::Tr => Language::Tr,
            Self::En => Language::En,
        }
    }
}

impl Language {
    pub fn text(self, turkish: &'static str, english: &'static str) -> &'static str {
        match self {
            Self::Tr => turkish,
            Self::En => english,
        }
    }
}

fn preferred(tags: impl IntoIterator<Item = impl AsRef<str>>) -> Language {
    tags.into_iter()
        .find_map(|tag| {
            let subtag = tag.as_ref().split(['-', '_', '.']).next()?;
            if subtag.eq_ignore_ascii_case("tr") {
                Some(Language::Tr)
            } else if subtag.eq_ignore_ascii_case("en") {
                Some(Language::En)
            } else {
                None
            }
        })
        .unwrap_or(Language::En)
}

pub fn system_language() -> Language {
    #[cfg(target_os = "macos")]
    {
        let bundle = objc2_foundation::NSBundle::mainBundle();
        let languages = bundle.preferredLocalizations();
        preferred(languages.iter().map(|language| language.to_string()))
    }
    #[cfg(not(target_os = "macos"))]
    {
        preferred(["LC_ALL", "LC_MESSAGES", "LANG"].map(std::env::var).into_iter().flatten())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_first_supported_language_and_keeps_explicit_preference() {
        assert_eq!(preferred(["de-DE", "tr-TR", "en-US"]), Language::Tr);
        assert_eq!(preferred(["en-GB", "tr-TR"]), Language::En);
        assert_eq!(preferred(["de-DE"]), Language::En);
        assert_eq!(Preference::En.resolve(Language::Tr), Language::En);
        assert_eq!(Preference::System.resolve(Language::Tr), Language::Tr);
    }
}
