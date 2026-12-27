use serde::{Deserialize, Serialize};

const SYSTEM_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Tr,
}

impl Language {
    pub const CHOICES: [Language; 2] = [Language::Tr, Language::En];

    pub fn name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Tr => "Türkçe",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Tr => "tr",
        }
    }

    pub fn of_system() -> Self {
        Self::from_variables(|name| std::env::var(name).ok())
    }

    fn from_variables(read: impl Fn(&str) -> Option<String>) -> Self {
        let value = SYSTEM_VARIABLES.iter().filter_map(|name| read(name)).find(|value| !value.is_empty());
        if value.is_some_and(|value| value.starts_with("tr")) { Language::Tr } else { Language::En }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_first_filled_variable() {
        let read = |name: &str| match name {
            "LC_ALL" => Some(String::new()),
            "LANG" => Some("tr_TR.UTF-8".to_string()),
            _ => None,
        };
        assert_eq!(Language::from_variables(read), Language::Tr);
        assert_eq!(Language::from_variables(|_| Some("de_DE".into())), Language::En);
        assert_eq!(Language::from_variables(|_| None), Language::En);
    }
}
