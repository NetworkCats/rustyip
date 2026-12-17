//! Site documents depend only on startup configuration. Build each once and
//! share the underlying bytes across requests for this router.

use std::fmt::Write as _;

use axum::Router;
use axum::body::Bytes;
use axum::http::header;
use axum::response::Redirect;
use axum::routing::{MethodRouter, get};

use crate::i18n::Locale;

use super::AppState;

pub(crate) fn site_routes(domain: &str) -> Router<AppState> {
    Router::new()
        .route(
            "/favicon.ico",
            get(|| async { Redirect::permanent("/static/icons/favicon.ico") }),
        )
        .route(
            "/site.webmanifest",
            document("application/manifest+json; charset=utf-8", manifest(domain)),
        )
        .route(
            "/openapi.json",
            document("application/json; charset=utf-8", openapi_json(domain)),
        )
        .route(
            "/robots.txt",
            document("text/plain; charset=utf-8", robots_txt(domain)),
        )
        .route(
            "/sitemap.xml",
            document("application/xml; charset=utf-8", sitemap_xml(domain)),
        )
}

fn document(content_type: &'static str, body: String) -> MethodRouter<AppState> {
    let bytes = Bytes::from(body);
    get(move || async move {
        (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
    })
}

fn openapi_json(site_domain: &str) -> String {
    let mut spec: serde_json::Value = serde_json::from_str(include_str!("../../openapi.json"))
        .expect("openapi.json must be valid");

    let server_url = format!("https://{site_domain}");
    spec["servers"] = serde_json::json!([{ "url": server_url }]);

    serde_json::to_string_pretty(&spec).expect("serialization cannot fail")
}

fn robots_txt(domain: &str) -> String {
    let mut disallow = String::new();
    for path in &[
        "/json",
        "/ip",
        "/asn",
        "/org",
        "/country",
        "/city",
        "/proxy",
        "/vpn",
        "/hosting",
        "/tor",
        "/health",
        "/openapi.json",
    ] {
        writeln!(disallow, "Disallow: {path}").unwrap();
    }

    format!("User-agent: *\nAllow: /\n{disallow}\nSitemap: https://{domain}/sitemap.xml\n")
}

fn sitemap_xml(domain: &str) -> String {
    let mut alternates = String::new();
    for locale in Locale::ALL {
        let tag = locale.tag();
        writeln!(
            alternates,
            r#"    <xhtml:link rel="alternate" hreflang="{tag}" href="https://{domain}/{tag}"/>"#
        )
        .unwrap();
    }
    writeln!(
        alternates,
        r#"    <xhtml:link rel="alternate" hreflang="x-default" href="https://{domain}/"/>"#
    )
    .unwrap();

    let mut body = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:xhtml="http://www.w3.org/1999/xhtml">
"#,
    );
    for locale in Locale::ALL {
        let tag = locale.tag();
        writeln!(
            body,
            "  <url>\n    <loc>https://{domain}/{tag}</loc>\n{alternates}  </url>"
        )
        .unwrap();
    }
    body.push_str("</urlset>\n");
    body
}

fn manifest(domain: &str) -> String {
    let manifest = serde_json::json!({
        "name": domain,
        "short_name": domain,
        "start_url": "/",
        "display": "standalone",
        "background_color": "#FFFFFF",
        "theme_color": "#007AFF",
        "icons": [
            {
                "src": "/static/icons/android-chrome-192x192.png",
                "sizes": "192x192",
                "type": "image/png"
            },
            {
                "src": "/static/icons/android-chrome-512x512.png",
                "sizes": "512x512",
                "type": "image/png"
            },
            {
                "src": "/static/icons/android-chrome-512x512.png",
                "sizes": "512x512",
                "type": "image/png",
                "purpose": "maskable"
            }
        ]
    });

    serde_json::to_string_pretty(&manifest).expect("manifest serialization cannot fail")
}
