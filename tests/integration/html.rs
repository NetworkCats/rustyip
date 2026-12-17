use super::*;

#[tokio::test]
async fn root_redirects_browser_to_lang_path() {
    let app = build_test_app();
    let response = get_response(
        &app,
        "/",
        vec![
            (
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
            ("CF-Connecting-IP", "45.77.77.77"),
        ],
    )
    .await;
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        location.starts_with("/en"),
        "redirect should go to /en, got: {location}"
    );
}

#[tokio::test]
async fn root_redirects_to_japanese_for_ja_accept_language() {
    let app = build_test_app();
    let response = get_response(
        &app,
        "/",
        vec![
            ("User-Agent", "Mozilla/5.0"),
            ("Accept-Language", "ja,en;q=0.5"),
            ("CF-Connecting-IP", "1.1.1.1"),
        ],
    )
    .await;
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(location, "/ja");
}

#[tokio::test]
async fn browser_returns_html_at_lang_path() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=45.77.77.77",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("45.77.77.77"));
    assert!(body.contains("Piscataway"));
    assert!(body.contains("AS20473"));
    assert!(body.contains("icon-check bool-true"));
    assert!(body.contains("icon-minus bool-false"));
}

#[tokio::test]
async fn browser_returns_html_in_spanish() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/es?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lang=\"es\""));
    assert!(body.contains("45.77.77.77"));
}

#[tokio::test]
async fn browser_returns_html_in_arabic_with_rtl() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/ar?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lang=\"ar\""));
    assert!(body.contains("dir=\"rtl\""));
}

#[tokio::test]
async fn root_without_cf_header_redirects() {
    let app = build_test_app();
    let response = get_response(
        &app,
        "/",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    // Root should redirect to /en when no Accept-Language header
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
}

#[tokio::test]
async fn lang_path_without_cf_header_returns_error() {
    let app = build_test_app();
    let (status, _) = get_with_headers(
        &app,
        "/en",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn html_uses_th_for_row_headers() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=45.77.77.77",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<th scope=\"row\">ASN</th>"));
    assert!(body.contains("<th scope=\"row\">Country</th>"));
    assert!(body.contains("autocapitalize=\"none\""));
}

#[tokio::test]
async fn html_contains_lang_attribute() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/de?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lang=\"de\""));
}

#[tokio::test]
async fn html_contains_language_selector() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lang-select"));
    assert!(body.contains("value=\"/en\""));
    assert!(body.contains("value=\"/es\""));
    assert!(body.contains("value=\"/ja\""));
    assert!(body.contains("value=\"/zh-Hant\""));
    assert!(body.contains("value=\"/ar\""));
}

#[tokio::test]
async fn search_form_posts_to_lang_path() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/fr?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("action=\"/fr\""));
}

#[tokio::test]
async fn invalid_lang_tag_returns_404() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/xx?ip=45.77.77.77",
        vec![("User-Agent", "Mozilla/5.0")],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("404"));
}

#[tokio::test]
async fn dev_mode_root_redirects_without_cf_header() {
    let app = build_test_app_with_dev_mode(true);
    let response = get_response(
        &app,
        "/",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
}

#[tokio::test]
async fn dev_mode_lang_path_returns_html_without_cf_header() {
    let app = build_test_app_with_dev_mode(true);
    let (status, body) = get_with_headers(
        &app,
        "/en",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("1.1.1.1"));
}

#[tokio::test]
async fn not_found_returns_html_error_page() {
    let app = build_test_app();
    let (status, body) = get(&app, "/nonexistent-page").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("404"));
    assert!(body.contains("Not Found"));
    assert!(body.contains("Go to Home"));
}

#[tokio::test]
async fn browser_invalid_ip_shows_alert_html() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=not-an-ip",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("role=\"alert\""));
    assert!(body.contains("not-an-ip"));
}

#[tokio::test]
async fn browser_non_public_ip_shows_alert_html() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=0.0.0.0",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("role=\"alert\""));
}

#[tokio::test]
async fn browser_missing_client_ip_shows_alert_html() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("role=\"alert\""));
}

#[tokio::test]
async fn error_alert_page_has_search_form() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=bad-ip",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("<form"));
    assert!(body.contains("value=\"bad-ip\""));
    assert!(body.contains("autofocus"));
}

#[tokio::test]
async fn trailing_slash_redirects_to_canonical() {
    let app = build_test_app_with_dev_mode(true);
    let tags = [
        "en", "es", "de", "ja", "ko", "id", "fr", "ru", "pt", "it", "zh-Hant", "zh-Hans", "nl",
        "ar",
    ];
    for tag in tags {
        let uri = format!("/{tag}/");
        let response = get_response(&app, &uri, vec![("User-Agent", "Mozilla/5.0")]).await;
        assert_eq!(
            response.status(),
            StatusCode::PERMANENT_REDIRECT,
            "/{tag}/ should redirect with 308, got {}",
            response.status()
        );
        let location = response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap();
        assert_eq!(
            location,
            format!("/{tag}"),
            "/{tag}/ should redirect to /{tag}"
        );
    }
}

#[tokio::test]
async fn trailing_slash_preserves_query_params() {
    let app = build_test_app_with_dev_mode(true);
    let response = get_response(&app, "/de/?ip=1.2.3.4", vec![("User-Agent", "Mozilla/5.0")]).await;
    assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(location, "/de?ip=1.2.3.4");
}

#[tokio::test]
async fn root_with_ip_query_redirects_with_ip() {
    let app = build_test_app();
    let response = get_response(
        &app,
        "/?ip=1.2.3.4",
        vec![
            ("User-Agent", "Mozilla/5.0"),
            ("CF-Connecting-IP", "1.1.1.1"),
        ],
    )
    .await;
    assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        location.contains("ip=1.2.3.4"),
        "redirect should contain ip param: {location}"
    );
}

#[tokio::test]
async fn all_locale_paths_return_200() {
    let app = build_test_app_with_dev_mode(true);
    let tags = [
        "en", "es", "de", "ja", "ko", "id", "fr", "ru", "pt", "it", "zh-Hant", "zh-Hans", "nl",
        "ar",
    ];
    for tag in tags {
        let uri = format!("/{tag}");
        let (status, body) =
            get_with_headers(&app, &uri, vec![("User-Agent", "Mozilla/5.0")]).await;
        assert_eq!(status, StatusCode::OK, "expected 200 for /{tag}");
        assert!(
            body.contains(&format!("lang=\"{tag}\"")),
            "/{tag} should have lang=\"{tag}\" attribute"
        );
    }
}

#[tokio::test]
async fn error_page_has_localized_go_home_link() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/nonexistent",
        vec![("User-Agent", "Mozilla/5.0"), ("Accept-Language", "en")],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("Go to Home"));
    assert!(body.contains("href=\"/en\""));
}

#[tokio::test]
async fn german_page_contains_translated_escaped_quote_strings() {
    let app = build_test_app_with_dev_mode(true);
    let (status, body) = get_with_headers(&app, "/de", vec![("User-Agent", "Mozilla/5.0")]).await;
    assert_eq!(status, StatusCode::OK);
    // These strings were previously untranslated due to escaped quotes in PO files.
    assert!(
        !body.contains("Rest assured, this service will definitely not"),
        "German page should not contain English Rug Pull string"
    );
    assert!(
        body.contains("Rug Pull"),
        "German page should still contain Rug Pull term"
    );
    assert!(
        !body.contains("Our API is only suitable for manual calls"),
        "German page should not contain English API string"
    );
    assert!(
        !body.contains("IP geographic data primarily comes from"),
        "German page should not contain English data source string"
    );
}

#[tokio::test]
async fn browser_private_ipv4_shows_error() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=192.168.1.1",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("<!DOCTYPE html>"));
    assert!(body.contains("role=\"alert\""));
    assert!(body.contains("192.168.1.1"));
}

#[tokio::test]
async fn browser_loopback_shows_error() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=127.0.0.1",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("role=\"alert\""));
}

#[tokio::test]
async fn browser_broadcast_shows_error() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en?ip=255.255.255.255",
        vec![(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
        )],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.contains("role=\"alert\""));
}

#[tokio::test]
async fn unknown_trailing_slash_paths_are_not_redirected() {
    let app = build_test_app();
    for uri in ["/xx/", "/%2Funknown/", "/ip/"] {
        let response = get_response(&app, uri, vec![]).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
        assert!(!response.headers().contains_key("location"));
    }
}

#[tokio::test]
async fn language_form_works_without_scripts_and_keeps_the_query() {
    let app = build_test_app();
    let (_, page) = get(&app, "/en?ip=1.1.1.1").await;
    assert!(page.contains(r#"class="footer-lang" method="GET" action="/""#));
    assert!(page.contains(r#"type="hidden" name="ip" value="1.1.1.1""#));

    for (uri, expected) in [
        ("/?lang=%2Fzh-Hant&ip=1.1.1.1", "/zh-Hant?ip=1.1.1.1"),
        ("/?lang=%2Fja", "/ja"),
        ("/?lang=%2Funknown", "/es"),
    ] {
        let response = get_response(&app, uri, vec![("Accept-Language", "es")]).await;
        assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(response.headers()["location"], expected);
    }
}
