//! Internationalization support with PO-file-based translations and locale negotiation.

mod catalog;

pub use catalog::translate;

use axum::http::HeaderMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    En,
    Es,
    De,
    Ja,
    Ko,
    Id,
    Fr,
    Ru,
    Pt,
    It,
    ZhHant,
    ZhHans,
    Nl,
    Ar,
}

impl Locale {
    pub const ALL: &[Locale] = &[
        Locale::En,
        Locale::Es,
        Locale::De,
        Locale::Ja,
        Locale::Ko,
        Locale::Id,
        Locale::Fr,
        Locale::Ru,
        Locale::Pt,
        Locale::It,
        Locale::ZhHant,
        Locale::ZhHans,
        Locale::Nl,
        Locale::Ar,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Es => "es",
            Locale::De => "de",
            Locale::Ja => "ja",
            Locale::Ko => "ko",
            Locale::Id => "id",
            Locale::Fr => "fr",
            Locale::Ru => "ru",
            Locale::Pt => "pt",
            Locale::It => "it",
            Locale::ZhHant => "zh-Hant",
            Locale::ZhHans => "zh-Hans",
            Locale::Nl => "nl",
            Locale::Ar => "ar",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Es => "Espa\u{00f1}ol",
            Locale::De => "Deutsch",
            Locale::Ja => "\u{65e5}\u{672c}\u{8a9e}",
            Locale::Ko => "\u{d55c}\u{ad6d}\u{c5b4}",
            Locale::Id => "Bahasa Indonesia",
            Locale::Fr => "Fran\u{00e7}ais",
            Locale::Ru => "\u{0420}\u{0443}\u{0441}\u{0441}\u{043a}\u{0438}\u{0439}",
            Locale::Pt => "Portugu\u{00ea}s",
            Locale::It => "Italiano",
            Locale::ZhHant => "\u{7e41}\u{9ad4}\u{4e2d}\u{6587}",
            Locale::ZhHans => "\u{7b80}\u{4f53}\u{4e2d}\u{6587}",
            Locale::Nl => "Nederlands",
            Locale::Ar => "\u{0627}\u{0644}\u{0639}\u{0631}\u{0628}\u{064a}\u{0629}",
        }
    }

    pub fn html_dir(self) -> &'static str {
        match self {
            Locale::Ar => "rtl",
            _ => "ltr",
        }
    }

    pub fn mmdb_key(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Es => "es",
            Locale::De => "de",
            Locale::Ja => "ja",
            Locale::Fr => "fr",
            Locale::Ru => "ru",
            Locale::Pt => "pt-BR",
            Locale::ZhHans => "zh-CN",
            // These languages are not in the MMDB; fall back to English.
            Locale::Ko | Locale::Id | Locale::It | Locale::ZhHant | Locale::Nl | Locale::Ar => "en",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Locale> {
        match tag {
            "en" => Some(Locale::En),
            "es" => Some(Locale::Es),
            "de" => Some(Locale::De),
            "ja" => Some(Locale::Ja),
            "ko" => Some(Locale::Ko),
            "id" => Some(Locale::Id),
            "fr" => Some(Locale::Fr),
            "ru" => Some(Locale::Ru),
            "pt" => Some(Locale::Pt),
            "it" => Some(Locale::It),
            "zh-Hant" => Some(Locale::ZhHant),
            "zh-Hans" => Some(Locale::ZhHans),
            "nl" => Some(Locale::Nl),
            "ar" => Some(Locale::Ar),
            _ => None,
        }
    }
}

pub fn negotiate_locale(headers: &HeaderMap) -> Locale {
    let accept = match headers.get("Accept-Language").and_then(|v| v.to_str().ok()) {
        Some(v) => v,
        None => return Locale::En,
    };

    let mut best_locale = None;
    let mut best_quality = 0.0_f32;

    for part in accept.split(',') {
        let (tag, quality) = parse_accept_language_part(part);
        if quality <= 0.0 || quality <= best_quality {
            continue;
        }
        if let Some(locale) = match_language_tag(tag) {
            best_locale = Some(locale);
            best_quality = quality;
        }
    }

    best_locale.unwrap_or(Locale::En)
}

fn parse_accept_language_part(part: &str) -> (&str, f32) {
    let mut pieces = part.split(';');
    let tag = pieces.next().unwrap_or_default().trim();
    let mut quality = 1.0;

    for param in pieces {
        let param = param.trim();
        if let Some((name, value)) = param.split_once('=')
            && name.trim().eq_ignore_ascii_case("q")
        {
            quality = value
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|q| (0.0..=1.0).contains(q))
                .unwrap_or(0.0);
        }
    }

    (tag, quality)
}

fn match_language_tag(tag: &str) -> Option<Locale> {
    let tag_lower = tag.to_ascii_lowercase();
    let mut subtags = tag_lower.split('-');
    let primary = subtags.next()?;
    match primary {
        "en" => Some(Locale::En),
        "es" => Some(Locale::Es),
        "de" => Some(Locale::De),
        "ja" => Some(Locale::Ja),
        "ko" => Some(Locale::Ko),
        "id" | "ms" => Some(Locale::Id),
        "fr" => Some(Locale::Fr),
        "ru" => Some(Locale::Ru),
        "pt" => Some(Locale::Pt),
        "it" => Some(Locale::It),
        "zh" => match subtags.next() {
            Some("hant" | "tw" | "hk" | "mo") => Some(Locale::ZhHant),
            _ => Some(Locale::ZhHans),
        },
        "nl" => Some(Locale::Nl),
        "ar" => Some(Locale::Ar),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_tag_roundtrip() {
        for locale in Locale::ALL {
            let tag = locale.tag();
            let parsed = Locale::from_tag(tag).expect("tag should parse back");
            assert_eq!(*locale, parsed);
        }
    }

    #[test]
    fn locale_names_are_non_empty() {
        for locale in Locale::ALL {
            assert!(!locale.name().is_empty());
        }
    }

    #[test]
    fn translate_english_returns_english() {
        let result = translate(Locale::En, "FAQ");
        assert_eq!(result, "FAQ");
    }

    #[test]
    fn translate_unknown_msgid_returns_msgid() {
        let result = translate(Locale::En, "this-does-not-exist");
        assert_eq!(result, "this-does-not-exist");
    }

    #[test]
    fn translate_non_english_returns_translated() {
        let result = translate(Locale::Es, "Country");
        assert!(!result.is_empty());
        // Spanish for Country should not be "Country"
        assert_ne!(result, "Country");
    }

    #[test]
    fn negotiate_locale_empty_header() {
        let headers = HeaderMap::new();
        assert_eq!(negotiate_locale(&headers), Locale::En);
    }

    #[test]
    fn negotiate_locale_japanese() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Accept-Language",
            "ja,en-US;q=0.9,en;q=0.8".parse().unwrap(),
        );
        assert_eq!(negotiate_locale(&headers), Locale::Ja);
    }

    #[test]
    fn negotiate_locale_chinese_traditional() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Accept-Language",
            "zh-TW,zh;q=0.9,en;q=0.8".parse().unwrap(),
        );
        assert_eq!(negotiate_locale(&headers), Locale::ZhHant);
    }

    #[test]
    fn chinese_script_precedes_region() {
        assert_eq!(match_language_tag("zh-Hant-TW"), Some(Locale::ZhHant));
        assert_eq!(match_language_tag("ZH-hans-HK"), Some(Locale::ZhHans));
    }

    #[test]
    fn negotiate_locale_chinese_simplified() {
        let mut headers = HeaderMap::new();
        headers.insert("Accept-Language", "zh-CN,zh;q=0.9".parse().unwrap());
        assert_eq!(negotiate_locale(&headers), Locale::ZhHans);
    }

    #[test]
    fn negotiate_locale_portuguese() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Accept-Language",
            "pt-BR,pt;q=0.9,en;q=0.8".parse().unwrap(),
        );
        assert_eq!(negotiate_locale(&headers), Locale::Pt);
    }

    #[test]
    fn negotiate_locale_arabic() {
        let mut headers = HeaderMap::new();
        headers.insert("Accept-Language", "ar,en;q=0.5".parse().unwrap());
        assert_eq!(negotiate_locale(&headers), Locale::Ar);
    }

    #[test]
    fn negotiate_locale_quality_ordering() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Accept-Language",
            "en;q=0.5,de;q=0.9,fr;q=0.7".parse().unwrap(),
        );
        assert_eq!(negotiate_locale(&headers), Locale::De);
    }

    #[test]
    fn negotiate_locale_ignores_zero_quality() {
        let mut headers = HeaderMap::new();
        headers.insert("Accept-Language", "de;q=0,en;q=0.8".parse().unwrap());
        assert_eq!(negotiate_locale(&headers), Locale::En);
    }

    #[test]
    fn negotiate_locale_accepts_spaced_quality_param() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Accept-Language",
            "en; q = 0.5, fr; q = 0.8".parse().unwrap(),
        );
        assert_eq!(negotiate_locale(&headers), Locale::Fr);
    }

    #[test]
    fn negotiate_locale_unknown_falls_back_to_english() {
        let mut headers = HeaderMap::new();
        headers.insert("Accept-Language", "xx-YY,zz;q=0.5".parse().unwrap());
        assert_eq!(negotiate_locale(&headers), Locale::En);
    }

    #[test]
    fn arabic_is_rtl() {
        assert_eq!(Locale::Ar.html_dir(), "rtl");
    }

    #[test]
    fn english_is_ltr() {
        assert_eq!(Locale::En.html_dir(), "ltr");
    }

    #[test]
    fn mmdb_key_mapping() {
        assert_eq!(Locale::En.mmdb_key(), "en");
        assert_eq!(Locale::De.mmdb_key(), "de");
        assert_eq!(Locale::Pt.mmdb_key(), "pt-BR");
        assert_eq!(Locale::ZhHans.mmdb_key(), "zh-CN");
        assert_eq!(Locale::Ko.mmdb_key(), "en");
    }

    #[test]
    fn translate_rug_pull_string() {
        let msgid_rug_pull = "This service is not going to rug pull on you.";

        for locale in Locale::ALL {
            let result = translate(*locale, msgid_rug_pull);
            assert!(
                !result.is_empty(),
                "locale {:?} has no translation for rug pull string",
                locale
            );
            if *locale != Locale::En {
                assert_ne!(
                    result, msgid_rug_pull,
                    "locale {:?} should have a non-English translation for rug pull string",
                    locale
                );
            }
        }
    }

    #[test]
    fn translate_strings_with_html_href() {
        // Strings containing <a href=\"...\"> have escaped quotes in PO files.
        let msgid_api = "The API is meant for manual use or small projects. If your site uses our API to look up visitor IPs, please use a message queue so requests don't block. If your project has high traffic or needs low latency, you're better off using our open source offline database: <a href=\"https://github.com/NetworkCats/Merged-IP-Data\">Merged IP Database</a>. That's actually what this project uses under the hood.";
        let msgid_data = "Geolocation data mainly comes from the free databases by Maxmind and DB-IP. AS data comes from IPinfo's free database. Proxy data comes from my own <a href=\"https://github.com/NetworkCats/OpenProxyDB\">OpenProxyDB</a>.";

        for locale in Locale::ALL {
            let api_result = translate(*locale, msgid_api);
            assert!(
                !api_result.is_empty(),
                "locale {:?} has no translation for API string",
                locale
            );
            if *locale != Locale::En {
                assert_ne!(
                    api_result, msgid_api,
                    "locale {:?} should have a non-English translation for API string",
                    locale
                );
            }

            let data_result = translate(*locale, msgid_data);
            assert!(
                !data_result.is_empty(),
                "locale {:?} has no translation for data source string",
                locale
            );
            if *locale != Locale::En {
                assert_ne!(
                    data_result, msgid_data,
                    "locale {:?} should have a non-English translation for data source string",
                    locale
                );
            }
        }
    }
}
