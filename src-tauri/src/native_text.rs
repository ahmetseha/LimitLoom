//! Texts outside the web view. Values are complete sentences with named placeholders,
//! so no grammar has to be rebuilt here. `npm run check` compares the catalogs.

use std::collections::HashMap;
use std::sync::OnceLock;

use limitloom_core::adapters::claude::LineTemplates;
use limitloom_core::application::contract::Language;
use limitloom_core::application::ports::AlertItem;
use limitloom_core::domain::quota::{Risk, WindowSlot};

type Catalog = HashMap<String, String>;

fn catalog(language: Language) -> &'static Catalog {
    static CATALOGS: OnceLock<HashMap<Language, Catalog>> = OnceLock::new();
    let catalogs = CATALOGS.get_or_init(|| {
        [
            (Language::Tr, include_str!("../../src/i18n/native/tr.json")),
            (Language::En, include_str!("../../src/i18n/native/en.json")),
            (Language::De, include_str!("../../src/i18n/native/de.json")),
        ]
        .map(|(language, json)| {
            let catalog = serde_json::from_str(json).expect("bundled catalogs are valid JSON");
            (language, catalog)
        })
        .into()
    });
    &catalogs[&language]
}

/// Falls back to English and then to nothing. A key is never shown to the user.
pub fn text(language: Language, key: &str) -> &'static str {
    catalog(language)
        .get(key)
        .or_else(|| catalog(Language::En).get(key))
        .map_or("", String::as_str)
}

pub fn alert(language: Language, item: &AlertItem) -> String {
    let sentence = match item.risk {
        Risk::Exhausted => "alerts.exhausted",
        Risk::Critical => "alerts.critical",
        Risk::Low | Risk::Normal => "alerts.low",
    };
    let known = item
        .duration_seconds
        .map(|seconds| text(language, &format!("limit.{seconds}")))
        .unwrap_or_default();
    let limit = match (known, item.slot) {
        ("", WindowSlot::Primary) => text(language, "limit.primary"),
        ("", WindowSlot::Secondary) => text(language, "limit.secondary"),
        (label, _) => label,
    };
    let provider = text(language, &format!("provider.{}", item.provider_id));
    let provider = match &item.bucket_title {
        Some(title) => format!("{provider} ({title})"),
        None => provider.to_owned(),
    };
    text(language, sentence)
        .replace("{limit}", limit)
        .replace("{provider}", &provider)
}

pub fn terminal_lines(language: Language) -> LineTemplates {
    LineTemplates {
        five_hour: text(language, "terminal.fiveHour").into(),
        seven_day: text(language, "terminal.sevenDay").into(),
    }
}
