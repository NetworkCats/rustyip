//! Parse the singular msgid/msgstr subset used by the bundled PO files.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::Locale;

type Catalog = HashMap<String, String>;

fn catalog(locale: Locale) -> &'static Catalog {
    // Each expansion has its own static. The first page only parses one language.
    macro_rules! load {
        ($tag:literal) => {{
            static CATALOG: LazyLock<Catalog> =
                LazyLock::new(|| parse_po(include_str!(concat!("../../locales/", $tag, ".po"))));
            &*CATALOG
        }};
    }

    match locale {
        Locale::En => load!("en"),
        Locale::Es => load!("es"),
        Locale::De => load!("de"),
        Locale::Ja => load!("ja"),
        Locale::Ko => load!("ko"),
        Locale::Id => load!("id"),
        Locale::Fr => load!("fr"),
        Locale::Ru => load!("ru"),
        Locale::Pt => load!("pt"),
        Locale::It => load!("it"),
        Locale::ZhHant => load!("zh-Hant"),
        Locale::ZhHans => load!("zh-Hans"),
        Locale::Nl => load!("nl"),
        Locale::Ar => load!("ar"),
    }
}

pub fn translate(locale: Locale, msgid: &str) -> &str {
    catalog(locale)
        .get(msgid)
        .map(String::as_str)
        .unwrap_or(msgid)
}

fn parse_po(source: &str) -> Catalog {
    let mut catalog = Catalog::new();
    let mut id = String::new();
    let mut translation = String::new();
    let mut reading_translation = false;

    // A final empty line flushes the last entry even without a trailing newline.
    for line in source.lines().map(str::trim).chain([""]) {
        if line.is_empty() || line.starts_with("msgid ") {
            if !id.is_empty() && !translation.is_empty() {
                catalog.insert(std::mem::take(&mut id), std::mem::take(&mut translation));
            }
            id.clear();
            translation.clear();
            reading_translation = false;
        }

        if let Some(value) = line.strip_prefix("msgid ") {
            append_quoted(&mut id, value);
        } else if let Some(value) = line.strip_prefix("msgstr ") {
            reading_translation = true;
            append_quoted(&mut translation, value);
        } else if line.starts_with('"') {
            let target = if reading_translation {
                &mut translation
            } else {
                &mut id
            };
            append_quoted(target, line);
        }
    }
    catalog
}

fn append_quoted(target: &mut String, quoted: &str) {
    let quoted = quoted.trim();
    if let Some(inner) = quoted.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        if inner.contains('\\') {
            // The catalogs use the same quote, backslash and newline escapes as JSON.
            let value: String = serde_json::from_str(quoted).expect("invalid PO string escape");
            target.push_str(&value);
        } else {
            target.push_str(inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiline_entries_escapes_and_fallbacks() {
        let catalog = parse_po(
            r#"msgid ""
msgstr "Header\n"

msgid "no translation"
msgstr ""
msgid "first "
"line"
msgstr "a \"quote\""
"\nsecond \\ line""#,
        );
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog["first line"], "a \"quote\"\nsecond \\ line");
    }

    #[test]
    fn all_locales_have_title_translations() {
        for &locale in Locale::ALL {
            assert!(
                catalog(locale)
                    .contains_key("Accurate IP proxy information and geographic location"),
                "missing title for {locale:?}"
            );
        }
    }
}
