//! Embedded i18n wrapper over upstream `craft-i18n` using stable `@id` keys.

use craft_i18n::{Embedded, I18n, Lang};
use std::collections::HashMap;
use std::sync::LazyLock;

const EN_TSV: &str = include_str!("../../../i18n/en.tsv");

const EMBEDDED: &Embedded = &[
    ("de", "", include_str!("../../../i18n/de.tsv")),
    ("en-XA", "", include_str!("../../../i18n/en-XA.tsv")),
    ("ar-XB", "", include_str!("../../../i18n/ar-XB.tsv")),
];

const OFFERED: &[&str] = &["en", "de"];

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

/// Resolve a locale code (`"en"`, `"de"`, etc.) with English fallback.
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
    fn catalogs_resolve_english_and_german_keys() {
        let en = lang_for_code("en");
        let de = lang_for_code("de");
        assert!(tr(en, "ui.app.title").contains("p(utopia)"));
        assert!(tr(de, "ui.nav.simulator").contains("15-Jahres"));
        assert!(tr(de, "ui.sim.heading").contains("Übergangssimulator"));
    }
}
