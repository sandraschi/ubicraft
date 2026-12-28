//! Embedded 7-locale i18n wrapper over upstream `craft-i18n` using both stable `@id` keys
//! and frame-scoped source-text lookup (`t(text)`).
//! Supports all 7 fleet locales (`en`, `de`, `fr`, `es`, `ja`, `ko`, `zh`) plus `en-XA` and `ar-XB`.

use craft_i18n::{Embedded, I18n, Lang};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

const EN_TSV: &str = include_str!("../../../i18n/en.tsv");
const DE_TSV: &str = include_str!("../../../i18n/de.tsv");
const FR_TSV: &str = include_str!("../../../i18n/fr.tsv");
const ES_TSV: &str = include_str!("../../../i18n/es.tsv");
const JA_TSV: &str = include_str!("../../../i18n/ja.tsv");
const KO_TSV: &str = include_str!("../../../i18n/ko.tsv");
const ZH_TSV: &str = include_str!("../../../i18n/zh.tsv");
const EN_XA_TSV: &str = include_str!("../../../i18n/en-XA.tsv");
const AR_XB_TSV: &str = include_str!("../../../i18n/ar-XB.tsv");

const ALL_CATALOGS: [(&str, &str); 9] = [
    ("en", EN_TSV),
    ("de", DE_TSV),
    ("fr", FR_TSV),
    ("es", ES_TSV),
    ("ja", JA_TSV),
    ("ko", KO_TSV),
    ("zh", ZH_TSV),
    ("en-XA", EN_XA_TSV),
    ("ar-XB", AR_XB_TSV),
];

const LOCALE_CODES: [&str; 9] = ["en", "de", "fr", "es", "ja", "ko", "zh", "en-XA", "ar-XB"];
static ACTIVE_LOCALE_IDX: AtomicUsize = AtomicUsize::new(0);

const EMBEDDED: &Embedded = &[
    ("de", "", DE_TSV),
    ("fr", "", FR_TSV),
    ("es", "", ES_TSV),
    ("ja", "", JA_TSV),
    ("ko", "", KO_TSV),
    ("zh", "", ZH_TSV),
    ("en-XA", "", EN_XA_TSV),
    ("ar-XB", "", AR_XB_TSV),
];

const OFFERED: &[&str] = &["en", "de", "fr", "es", "ja", "ko", "zh"];

/// Global catalog instance initialized once from compile-time embedded TSVs.
pub static CATALOG: LazyLock<I18n> = LazyLock::new(|| {
    let (i18n, _problems) = I18n::new(EMBEDDED, OFFERED);
    i18n
});

/// English source `@id` map loaded once from `i18n/en.tsv`.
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

/// Per-locale source-text lookup tables loaded from empty-context (`\t<source>\t<translation>`) rows.
static SOURCE_TABLES: LazyLock<HashMap<&'static str, HashMap<&'static str, &'static str>>> =
    LazyLock::new(|| {
        let mut tables = HashMap::new();
        for (code, raw) in ALL_CATALOGS {
            let mut map = HashMap::new();
            for line in raw.lines() {
                let mut parts = line.splitn(3, '\t');
                if let (Some(""), Some(src), Some(dst)) = (parts.next(), parts.next(), parts.next())
                {
                    map.insert(src, dst);
                }
            }
            tables.insert(code, map);
        }
        tables
    });

/// Set the active UI locale for frame-scoped `t(...)` lookups.
pub fn set_active(code: &str) {
    let idx = LOCALE_CODES
        .iter()
        .position(|c| c.eq_ignore_ascii_case(code))
        .unwrap_or(0);
    ACTIVE_LOCALE_IDX.store(idx, Ordering::Relaxed);
}

/// Return the currently active UI locale code (`"en"`, `"de"`, `"fr"`, `"es"`, `"ja"`, `"ko"`, `"zh"`, `"en-XA"`, `"ar-XB"`).
#[must_use]
pub fn active_code() -> &'static str {
    let idx = ACTIVE_LOCALE_IDX.load(Ordering::Relaxed);
    LOCALE_CODES.get(idx).copied().unwrap_or("en")
}

/// Look up an English source string in the active locale catalog, falling back to `text`.
#[must_use]
pub fn t(text: &str) -> String {
    let code = active_code();
    if let Some(table) = SOURCE_TABLES.get(code) {
        if let Some(translated) = table.get(text) {
            return (*translated).to_string();
        }
    }
    text.to_string()
}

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
    use std::collections::BTreeMap;

    fn parse_tsv(raw: &str) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
        let mut ids = BTreeMap::new();
        let mut sources = BTreeMap::new();
        for line in raw.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            match (parts.next(), parts.next(), parts.next()) {
                (Some("@id"), Some(k), Some(v)) => {
                    ids.insert(k.to_string(), v.to_string());
                }
                (Some(""), Some(src), Some(dst)) => {
                    sources.insert(src.to_string(), dst.to_string());
                }
                _ => {}
            }
        }
        (ids, sources)
    }

    fn extract_placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if let Some(rel_end) = s[i + 1..].find('}') {
                    let inner = &s[i + 1..i + 1 + rel_end];
                    if !inner.is_empty()
                        && inner
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    {
                        out.push(inner.to_string());
                    }
                    i += rel_end + 2;
                    continue;
                }
            }
            i += 1;
        }
        out.sort();
        out
    }

    fn has_cjk(s: &str) -> bool {
        s.chars().any(|c| {
            ('\u{3040}'..='\u{30FF}').contains(&c)
                || ('\u{4E00}'..='\u{9FFF}').contains(&c)
                || ('\u{3400}'..='\u{4DBF}').contains(&c)
        })
    }

    fn has_hangul(s: &str) -> bool {
        s.chars().any(|c| {
            ('\u{AC00}'..='\u{D7AF}').contains(&c) || ('\u{1100}'..='\u{11FF}').contains(&c)
        })
    }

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

    #[test]
    fn every_en_key_exists_in_all_eight_other_catalogs() {
        let (en_ids, en_sources) = parse_tsv(EN_TSV);
        assert!(!en_ids.is_empty(), "en.tsv must contain @id rows");
        assert!(
            en_sources.len() >= 100,
            "en.tsv must contain extracted prose rows, found {}",
            en_sources.len()
        );

        for (code, raw) in ALL_CATALOGS {
            if code == "en" {
                continue;
            }
            let (ids, sources) = parse_tsv(raw);
            for key in en_ids.keys() {
                assert!(
                    ids.contains_key(key),
                    "locale {code} missing @id key '{key}'"
                );
            }
            for src in en_sources.keys() {
                assert!(
                    sources.contains_key(src),
                    "locale {code} missing source key '{src}'"
                );
            }
        }
    }

    #[test]
    fn cjk_and_hangul_catalogs_use_native_scripts() {
        let (_, en_sources) = parse_tsv(EN_TSV);
        let prose_keys: Vec<&String> = en_sources.keys().filter(|k| k.len() >= 25).collect();
        assert!(!prose_keys.is_empty());

        for (code, raw) in [("ja", JA_TSV), ("zh", ZH_TSV)] {
            let (_, sources) = parse_tsv(raw);
            for key in &prose_keys {
                let val = sources.get(*key).map(String::as_str).unwrap_or("");
                assert!(
                    has_cjk(val),
                    "locale {code} prose for '{key}' lacks CJK script: '{val}'"
                );
            }
        }

        let (_, ko_sources) = parse_tsv(KO_TSV);
        for key in &prose_keys {
            let val = ko_sources.get(*key).map(String::as_str).unwrap_or("");
            assert!(
                has_hangul(val),
                "locale ko prose for '{key}' lacks Hangul script: '{val}'"
            );
        }
    }

    #[test]
    fn european_locales_differ_from_english_on_prose() {
        let (_, en_sources) = parse_tsv(EN_TSV);
        let prose_keys: Vec<&String> = en_sources
            .keys()
            .filter(|k| k.len() >= 25 && !k.starts_with("http"))
            .collect();
        assert!(!prose_keys.is_empty());

        for (code, raw) in [("de", DE_TSV), ("fr", FR_TSV), ("es", ES_TSV)] {
            let (_, sources) = parse_tsv(raw);
            let mut identical = 0usize;
            for key in &prose_keys {
                let val = sources.get(*key).map(String::as_str).unwrap_or("");
                if val == key.as_str() {
                    identical += 1;
                }
            }
            assert_eq!(
                identical, 0,
                "locale {code} has {identical} untranslated prose strings identical to English"
            );
        }
    }

    #[test]
    fn no_em_dashes_in_any_catalog() {
        for (code, raw) in ALL_CATALOGS {
            assert!(
                !raw.contains('\u{2014}'),
                "locale {code} contains forbidden em dash (U+2014)"
            );
        }
    }

    #[test]
    fn placeholders_match_across_all_catalogs() {
        let (en_ids, en_sources) = parse_tsv(EN_TSV);
        for (code, raw) in ALL_CATALOGS {
            if code == "en" {
                continue;
            }
            let (ids, sources) = parse_tsv(raw);
            for (k, en_val) in &en_ids {
                if let Some(other_val) = ids.get(k) {
                    assert_eq!(
                        extract_placeholders(en_val),
                        extract_placeholders(other_val),
                        "placeholder mismatch in {code} @id '{k}'"
                    );
                }
            }
            for (src, en_val) in &en_sources {
                if let Some(other_val) = sources.get(src) {
                    assert_eq!(
                        extract_placeholders(en_val),
                        extract_placeholders(other_val),
                        "placeholder mismatch in {code} source '{src}'"
                    );
                }
            }
        }
    }

    #[test]
    fn active_locale_lookup_translates_prose() {
        set_active("ja");
        assert_eq!(active_code(), "ja");
        let translated = t("Stealth NIT (West)");
        assert!(
            has_cjk(&translated),
            "expected Japanese translation for preset label, got '{translated}'"
        );
        set_active("en");
        assert_eq!(active_code(), "en");
    }
}
