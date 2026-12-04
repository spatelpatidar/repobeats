//! The words on the pin card's badge, in the languages of github-readme-stats.
//!
//! A template repository gets a `Template` badge and an archived one an
//! `Archived` badge. `locale=` picks the language of that word, from the
//! 46 that the original has (`repoCardLocales` in its `translations.js`, MIT, see
//! `THIRD_PARTY_NOTICES.md`).

/// `(locale, template, archived)`. Locales are lowercase, as in the original
/// (`pt-br`, `zh-tw`, `uk-ua`).
const LOCALES: &[(&str, &str, &str)] = &[
    ("en", "Template", "Archived"),
    ("ar", "قالب", "مُؤرشف"),
    ("az", "Şablon", "Arxiv"),
    ("bg", "Шаблон", "Архивирани"),
    ("bn", "টেমপ্লেট", "আর্কাইভড"),
    ("ca", "Plantilla", "Arxivats"),
    ("cn", "模板", "已归档"),
    ("zh-tw", "模板", "已封存"),
    ("cs", "Šablona", "Archivováno"),
    ("de", "Vorlage", "Archiviert"),
    ("sw", "Kigezo", "Hifadhiwa kwenye kumbukumbu"),
    ("ur", "سانچہ", "محفوظ شدہ"),
    ("es", "Plantilla", "Archivados"),
    ("fa", "الگو", "بایگانی‌شده"),
    ("fi", "Malli", "Arkistoitu"),
    ("fr", "Modèle", "Archivé"),
    ("hi", "खाका", "संग्रहीत"),
    ("sa", "प्रारूपम्", "संगृहीतम्"),
    ("hu", "Sablon", "Archivált"),
    ("it", "Template", "Archiviata"),
    ("ja", "テンプレート", "アーカイブ済み"),
    ("kr", "템플릿", "보관됨"),
    ("nl", "Sjabloon", "Gearchiveerd"),
    ("pt-pt", "Modelo", "Arquivados"),
    ("pt-br", "Modelo", "Arquivados"),
    ("np", "टेम्पलेट", "अभिलेख राखियो"),
    ("el", "Πρότυπο", "Αρχειοθετημένα"),
    ("ro", "Șablon", "Arhivat"),
    ("ru", "Шаблон", "Архивирован"),
    ("uk-ua", "Шаблон", "Архивований"),
    ("id", "Pola", "Arsip"),
    ("ml", "ടെംപ്ലേറ്റ്", "ശേഖരിച്ചത്"),
    ("my", "ပုံစံ", "သိုလှောင်ပြီး"),
    ("ta", "டெம்ப்ளேட்", "காப்பகப்படுத்தப்பட்டது"),
    ("sk", "Šablóna", "Archivované"),
    ("tr", "Şablon", "Arşiv"),
    ("pl", "Szablony", "Zarchiwizowano"),
    ("uz", "Shablon", "Arxivlangan"),
    ("vi", "Mẫu", "Đã Lưu Trữ"),
    ("se", "Mall", "Arkiverade"),
    ("he", "תבנית", "גנוז"),
    ("fil", "Suleras", "Naka-arkibo"),
    ("th", "เทมเพลต", "เก็บถาวร"),
    ("sr", "Шаблон", "Архивирано"),
    ("sr-latn", "Šablon", "Arhivirano"),
    ("no", "Mal", "Arkivert"),
];

/// The badge words of `locale` (any case), or `None` when the original has no
/// such locale.
fn find(locale: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let wanted = locale.trim().to_lowercase();
    LOCALES.iter().find(|(name, ..)| *name == wanted)
}

/// The id of `locale` as the card keeps it (lowercase), or `None` when it is
/// not one of the locales.
pub fn parse_locale(locale: &str) -> Option<&'static str> {
    find(locale).map(|(name, ..)| *name)
}

/// All the locale ids, for error messages.
pub fn locale_list() -> String {
    LOCALES
        .iter()
        .map(|(name, ..)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The word of the `Template` badge in `locale`.
pub fn template_label(locale: &str) -> &'static str {
    find(locale).map_or("Template", |(_, template, _)| template)
}

/// The word of the `Archived` badge in `locale`.
pub fn archived_label(locale: &str) -> &'static str {
    find(locale).map_or("Archived", |(_, _, archived)| archived)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_original_has_these_locales() {
        assert_eq!(LOCALES.len(), 46);
        assert!(LOCALES.windows(2).all(|pair| pair[0].0 != pair[1].0));
        assert!(
            LOCALES
                .iter()
                .all(|(name, ..)| *name == name.to_lowercase())
        );
    }

    #[test]
    fn a_locale_is_found_in_any_case() {
        assert_eq!(parse_locale("PT-BR"), Some("pt-br"));
        assert_eq!(parse_locale(" en "), Some("en"));
        assert_eq!(parse_locale("xx"), None);
    }

    #[test]
    fn badges_are_translated() {
        assert_eq!(template_label("en"), "Template");
        assert_eq!(archived_label("en"), "Archived");
        assert_eq!(template_label("de"), "Vorlage");
        assert_eq!(template_label("ja"), "テンプレート");
        assert_eq!(archived_label("nope"), "Archived");
    }
}
