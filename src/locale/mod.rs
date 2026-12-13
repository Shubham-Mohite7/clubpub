//! Bundled locales (spec §5.14, ADR 0017): one module per language (`en`,
//! `de`), selected by `[instance] language`. A locale holds every
//! server-generated text: weekday/month names, the date/place line patterns
//! and status prefixes of §5.4.3, category labels (§5.9.6), the RSS title
//! date (§5.9.5) and the built-in self-declaration (§5.11.1). Locales format
//! dates themselves (no system locale), so output is deterministic. Adding a
//! language means adding a locale module and its tests.
//!
//! Spec: §5.14, §5.4.3, §5.9.5, §5.9.6, §5.11.1

pub mod de;
pub mod en;

/// A bundled locale, selected by `[instance] language` (default `en`).
/// An unknown value is a configuration error (§5.14).
///
/// Spec: §5.14, §5.7.2
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    /// English (default).
    #[default]
    En,
    /// German (Saarland pilot).
    De,
}

impl Locale {
    /// BCP 47 tag of the locale: `en` or `de` (used for `contentMap` keys,
    /// `inLanguage`, RSS `language`, the iCal `PRODID`).
    ///
    /// Spec: §5.14, §5.4.3, §5.9.4, §5.9.5
    pub fn tag(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::De => "de",
        }
    }

    /// Parses a language tag; `None` for an unknown language (§5.14:
    /// configuration error).
    ///
    /// Spec: §5.14, §5.7.2
    pub fn from_tag(tag: &str) -> Option<Locale> {
        match tag {
            "en" => Some(Locale::En),
            "de" => Some(Locale::De),
            _ => None,
        }
    }

    /// All bundled locales.
    ///
    /// Spec: §5.14
    pub const ALL: [Locale; 2] = [Locale::En, Locale::De];
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.tag())
    }
}

impl<'de> serde::Deserialize<'de> for Locale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let tag = String::deserialize(deserializer)?;
        Locale::from_tag(&tag).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "unknown [instance] language {tag:?}: bundled locales are en, de (§5.14)"
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_roundtrip() {
        for locale in Locale::ALL {
            assert_eq!(Locale::from_tag(locale.tag()), Some(locale));
        }
        assert_eq!(Locale::from_tag("fr"), None);
        assert_eq!(Locale::default(), Locale::En);
    }
}
