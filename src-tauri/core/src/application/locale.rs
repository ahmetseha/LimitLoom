use super::contract::{EffectiveLocale, Language};
use crate::domain::preferences::LanguagePreference;

impl Language {
    pub const ALL: [Self; 3] = [Self::Tr, Self::En, Self::De];

    pub fn tag(self) -> &'static str {
        match self {
            Self::Tr => "tr",
            Self::En => "en",
            Self::De => "de",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?;
        Self::ALL
            .into_iter()
            .find(|language| primary.eq_ignore_ascii_case(language.tag()))
    }
}

/// Explicit preference, then the system language, then English. The system tag keeps
/// its region so that dates follow, for example, `de-AT` or `en-GB`.
pub fn resolve(preference: LanguagePreference, system_tag: &str) -> EffectiveLocale {
    let system = Language::from_tag(system_tag);
    let language = match preference {
        LanguagePreference::System => system.unwrap_or(Language::En),
        LanguagePreference::Tr => Language::Tr,
        LanguagePreference::En => Language::En,
        LanguagePreference::De => Language::De,
    };
    let locale = if system == Some(language) {
        system_tag.replace('_', "-")
    } else {
        language.tag().to_owned()
    };
    EffectiveLocale { language, locale }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_wins_and_the_region_is_kept() {
        let cases = [
            (LanguagePreference::System, "de-AT", Language::De, "de-AT"),
            (LanguagePreference::System, "fr-FR", Language::En, "en"),
            (LanguagePreference::Tr, "de-DE", Language::Tr, "tr"),
            (LanguagePreference::En, "en-GB", Language::En, "en-GB"),
            (LanguagePreference::System, "", Language::En, "en"),
        ];
        for (preference, system, language, locale) in cases {
            let resolved = resolve(preference, system);
            assert_eq!(
                (resolved.language, resolved.locale.as_str()),
                (language, locale)
            );
        }
    }
}
