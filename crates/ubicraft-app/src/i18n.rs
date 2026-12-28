//! Embedded 7-locale i18n wrapper over upstream `craft-i18n` using stable `@id` keys.
//! Supports all 7 fleet locales (`en`, `de`, `fr`, `es`, `ja`, `ko`, `zh`) plus `en-XA` and `ar-XB`.

use craft_i18n::{Embedded, I18n, Lang};
use std::collections::HashMap;
use std::sync::LazyLock;

const EN_TSV: &str = include_str!("../../../i18n/en.tsv");

const EMBEDDED: &Embedded = &[
    ("de", "", include_str!("../../../i18n/de.tsv")),
    ("fr", "", include_str!("../../../i18n/fr.tsv")),
    ("es", "", include_str!("../../../i18n/es.tsv")),
    ("ja", "", include_str!("../../../i18n/ja.tsv")),
    ("ko", "", include_str!("../../../i18n/ko.tsv")),
    ("zh", "", include_str!("../../../i18n/zh.tsv")),
    ("en-XA", "", include_str!("../../../i18n/en-XA.tsv")),
    ("ar-XB", "", include_str!("../../../i18n/ar-XB.tsv")),
];

const OFFERED: &[&str] = &["en", "de", "fr", "es", "ja", "ko", "zh"];

/// Global catalog instance initialized once from compile-time embedded TSVs.
pub static CATALOG: LazyLock<I18n> = LazyLock::new(|| {
    let (i18n, _problems) = I18n::new(EMBEDDED, OFFERED);
    i18n
});

/// English source `@id` map loaded once from `i18n/en.tsv` so UI code carries zero inline literals.
static EN_SOURCE: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    for line in EN_TSV.lines() {
        let mut parts = line.splitn(3, '\t');
        if let (Some("@id"), Some(id), Some(val)) = (parts.next(), parts.next(), parts.next()) {
            map.insert(id, val);
        }
    }
    map
});

/// Look up a stable `@id` string for `lang`, resolving through `craft-i18n` with `en.tsv` source.
#[must_use]
pub fn tr(lang: Lang, id: &str) -> String {
    let en_label = EN_SOURCE.get(id).copied().unwrap_or(id);
    CATALOG.tid(lang, id, en_label).to_string()
}

/// Resolve a locale code (`"en"`, `"de"`, `"fr"`, `"es"`, `"ja"`, `"ko"`, `"zh"`) with English fallback.
#[must_use]
pub fn lang_for_code(code: &str) -> Lang {
    CATALOG
        .from_code(code)
        .or_else(|| CATALOG.from_code("en"))
        .unwrap_or_else(|| CATALOG.system_lang())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_resolve_all_seven_fleet_locales() {
        for (code, expected_substr) in [
            ("en", "p(utopia)"),
            ("de", "p(utopia)"),
            ("fr", "Atelier"),
            ("es", "Mesa"),
            ("ja", "ワークベンチ"),
            ("ko", "워크벤치"),
            ("zh", "工作台"),
        ] {
            let lang = lang_for_code(code);
            let title = tr(lang, "ui.app.title");
            assert!(
                title.contains(expected_substr),
                "locale {code} title '{title}' missing '{expected_substr}'"
            );
        }
    }
}
