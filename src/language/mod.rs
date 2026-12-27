mod choice;

pub use choice::Language;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

type Texts = HashMap<String, String>;

static IS_TURKISH: AtomicBool = AtomicBool::new(false);

pub fn set(language: Language) {
    IS_TURKISH.store(language == Language::Tr, Ordering::Relaxed);
    gpui_kit::component::set_locale(language.code());
}

pub fn t(key: &str) -> String {
    let language = if IS_TURKISH.load(Ordering::Relaxed) { Language::Tr } else { Language::En };
    texts(language).get(key).cloned().unwrap_or_else(|| key.to_string())
}

pub fn t_with(key: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(t(key), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

fn texts(language: Language) -> &'static Texts {
    static ENGLISH: OnceLock<Texts> = OnceLock::new();
    static TURKISH: OnceLock<Texts> = OnceLock::new();
    match language {
        Language::En => ENGLISH.get_or_init(|| read(include_str!("en.toml"))),
        Language::Tr => TURKISH.get_or_init(|| read(include_str!("tr.toml"))),
    }
}

fn read(text: &str) -> Texts {
    toml::from_str(text).unwrap_or_else(|error| {
        tracing::error!("dil dosyası okunamadı: {error}");
        Texts::new()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn values_in(text: &str) -> BTreeSet<&str> {
        text.split('{').skip(1).filter_map(|part| part.split_once('}')).map(|(name, _)| name).collect()
    }

    #[test]
    fn both_languages_have_the_same_texts() {
        let (english, turkish) = (texts(Language::En), texts(Language::Tr));
        assert!(!english.is_empty());
        assert_eq!(english.keys().collect::<BTreeSet<_>>(), turkish.keys().collect::<BTreeSet<_>>());
        for (key, text) in english {
            assert_eq!(values_in(text), values_in(&turkish[key]), "{key}");
        }
    }

    #[test]
    fn puts_values_into_the_text() {
        assert_eq!(t_with("delete_question", &[("name", "Garage")]), "Delete Garage?");
    }
}
