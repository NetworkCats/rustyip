use super::*;

#[tokio::test]
async fn robots_txt_returns_valid_response() {
    let app = build_test_app();
    let (status, body) = get(&app, "/robots.txt").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("User-agent: *"));
    assert!(body.contains("Disallow: /json"));
    assert!(body.contains("Disallow: /health"));
    assert!(body.contains("Sitemap: https://test.example.com/sitemap.xml"));
}

#[tokio::test]
async fn sitemap_xml_returns_valid_response() {
    let app = build_test_app();
    let (status, body) = get(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<?xml version=\"1.0\""));
    assert!(body.contains("<loc>https://test.example.com/en</loc>"));
    assert!(body.contains("<loc>https://test.example.com/es</loc>"));
    assert!(body.contains("<loc>https://test.example.com/ja</loc>"));
    assert!(body.contains("hreflang=\"en\""));
    assert!(body.contains("hreflang=\"x-default\""));
    assert!(body.contains("hreflang=\"zh-Hant\""));
    assert!(body.contains("xmlns:xhtml"));
}

#[tokio::test]
async fn html_contains_seo_meta_tags() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en",
        vec![
            (
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
            ("CF-Connecting-IP", "45.77.77.77"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("<meta name=\"description\""));
    assert!(body.contains("<link rel=\"canonical\""));
    assert!(body.contains("<meta property=\"og:title\""));
    assert!(body.contains("<meta property=\"og:description\""));
    assert!(body.contains("<meta property=\"og:type\" content=\"website\""));
    assert!(body.contains("<meta name=\"twitter:card\" content=\"summary\""));
    assert!(body.contains("<meta name=\"theme-color\""));
    assert!(body.contains("hreflang=\"en\""));
    assert!(body.contains("hreflang=\"x-default\""));
    assert!(body.contains("hreflang=\"es\""));
    assert!(!body.contains("noindex"));
}

#[tokio::test]
async fn html_query_result_has_noindex() {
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
    assert!(body.contains("<meta name=\"robots\" content=\"noindex, nofollow\">"));
    assert!(!body.contains("<meta name=\"description\""));
    assert!(!body.contains("<link rel=\"canonical\""));
    assert!(!body.contains("<meta property=\"og:title\""));
    assert!(!body.contains("hreflang="));
    assert!(body.contains("<meta name=\"theme-color\""));
}

#[tokio::test]
async fn html_contains_jsonld_on_landing_page() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en",
        vec![
            (
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
            ("CF-Connecting-IP", "45.77.77.77"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("application/ld+json"),
        "landing page should contain JSON-LD script tag"
    );
    assert!(
        body.contains("\"@type\": \"WebApplication\""),
        "landing page should contain WebApplication JSON-LD"
    );
    assert!(
        !body.contains("\"@type\": \"FAQPage\""),
        "landing page should not contain FAQPage JSON-LD"
    );
    assert!(
        body.contains("\"applicationCategory\": \"UtilitiesApplication\""),
        "WebApplication should have applicationCategory"
    );
}

#[tokio::test]
async fn html_query_result_has_no_jsonld() {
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
    assert!(
        !body.contains("application/ld+json"),
        "query result page should not contain JSON-LD"
    );
}

#[tokio::test]
async fn html_contains_microdata_faq() {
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
    assert!(
        body.contains("itemtype=\"https://schema.org/FAQPage\""),
        "FAQ section should have FAQPage microdata"
    );
    assert!(
        body.contains("itemtype=\"https://schema.org/Question\""),
        "FAQ items should have Question microdata"
    );
    assert!(
        body.contains("itemtype=\"https://schema.org/Answer\""),
        "FAQ items should have Answer microdata"
    );
    assert!(
        body.contains("itemprop=\"name\""),
        "FAQ questions should have name itemprop"
    );
    assert!(
        body.contains("itemprop=\"acceptedAnswer\""),
        "FAQ questions should have acceptedAnswer itemprop"
    );
    assert!(
        body.contains("itemprop=\"text\""),
        "FAQ answers should have text itemprop"
    );
}

#[tokio::test]
async fn html_contains_microdata_ip_result() {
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
    assert!(
        body.contains("itemtype=\"https://schema.org/WebPage\""),
        "IP result section should have WebPage microdata"
    );
    assert!(
        body.contains("itemtype=\"https://schema.org/Organization\""),
        "Org row should have Organization microdata"
    );
    assert!(
        body.contains("itemprop=\"addressCountry\""),
        "Country row should have addressCountry itemprop"
    );
    assert!(
        body.contains("itemtype=\"https://schema.org/Place\""),
        "Location rows should have Place microdata"
    );
}

#[tokio::test]
async fn jsonld_contains_available_languages() {
    let app = build_test_app();
    let (status, body) = get_with_headers(
        &app,
        "/en",
        vec![
            (
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36",
            ),
            ("CF-Connecting-IP", "45.77.77.77"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("\"availableLanguage\""),
        "WebApplication JSON-LD should list available languages"
    );
    assert!(
        body.contains("\"inLanguage\": \"en\""),
        "WebApplication JSON-LD should specify current language"
    );
}

#[tokio::test]
async fn personal_responses_are_not_cacheable() {
    let app = build_test_app_with_dev_mode(true);
    for uri in ["/", "/en", "/ip", "/json", "/country", "/fr?ip=invalid"] {
        let response = get_response(&app, uri, vec![]).await;
        assert_eq!(
            response.headers()["cache-control"],
            "private, no-store",
            "{uri}"
        );
    }
    let response = get_response(&app, "/", vec![("Host", IPV4_DOMAIN)]).await;
    assert_eq!(response.headers()["cache-control"], "private, no-store");
}

#[tokio::test]
async fn site_documents_use_configured_domain() {
    let app = build_test_app();
    for (path, content_type, field) in [
        ("/openapi.json", "application/json", "/servers/0/url"),
        ("/site.webmanifest", "application/manifest+json", "/name"),
    ] {
        let response = get_response(&app, path, vec![]).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            response.headers()["content-type"]
                .to_str()
                .unwrap()
                .starts_with(content_type)
        );
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(
            json.pointer(field)
                .unwrap()
                .as_str()
                .unwrap()
                .ends_with("test.example.com")
        );
    }
}

#[tokio::test]
async fn only_current_versioned_assets_are_immutable() {
    let app = build_test_app();
    for page in ["/en?ip=1.1.1.1", "/en?ip=invalid"] {
        let (_, html) = get(&app, page).await;
        for filename in ["style.css", "simple-line-icons.css", "script.js"] {
            let path = format!("/static/{filename}");
            let version = rustyip::static_assets::asset_version(filename);
            let versioned = format!("{path}?v={version}");
            assert!(html.contains(&versioned), "{versioned} on {page}");
            let response = get_response(&app, &versioned, vec![]).await;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response.headers()["cache-control"],
                "public, max-age=31536000, immutable"
            );
            for uri in [format!("{path}?v=stale"), path] {
                let response = get_response(&app, &uri, vec![]).await;
                assert_eq!(response.headers()["cache-control"], "public, max-age=86400");
            }
        }
    }
}
