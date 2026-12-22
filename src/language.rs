//! Texts shown outside the pages, whose own translations are in `assets/locales`.

use std::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    French,
}

impl Language {
    /// Reads the code of a file of `assets/locales`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::English),
            "fr" => Some(Self::French),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
        }
    }

    /// Language of Windows, used until the main page sends the chosen one.
    pub fn system() -> Self {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
            // SAFETY: call without arguments, which cannot fail.
            Self::from_windows_id(unsafe { GetUserDefaultUILanguage() })
        }
        #[cfg(not(windows))]
        Self::English
    }

    /// The low 10 bits are the language, the others the country.
    #[cfg(any(windows, test))]
    fn from_windows_id(id: u16) -> Self {
        const FRENCH: u16 = 0x0c;
        if id & 0x3ff == FRENCH {
            Self::French
        } else {
            Self::English
        }
    }

    pub fn app_name(self) -> &'static str {
        match self {
            Self::English => "Vocal Variometer",
            Self::French => "Variomètre vocal",
        }
    }

    pub fn startup_error(self, error: &dyn Error) -> String {
        match self {
            Self::English => format!(
                "Could not start: {error}\n\nCheck that “Microsoft Edge WebView2 Runtime” is installed."
            ),
            Self::French => format!(
                "Impossible de démarrer : {error}\n\nVérifiez que « Microsoft Edge WebView2 Runtime » est installé."
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn every_language_has_a_locale_file() {
        for language in [Language::English, Language::French] {
            let code = language.code();
            assert_eq!(Language::from_code(code), Some(language));
            let file = format!("{}/assets/locales/{code}.js", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(file).unwrap();
            assert!(text.contains(&format!("\"app.name\": \"{}\"", language.app_name())));
        }
    }

    #[test]
    fn reads_windows_language() {
        for (id, expected) in [
            (0x040c, Language::French),  // France
            (0x0c0c, Language::French),  // Canada
            (0x0409, Language::English), // United States
            (0x0407, Language::English), // German: not translated
        ] {
            assert_eq!(Language::from_windows_id(id), expected, "{id:#x}");
        }
    }
}
