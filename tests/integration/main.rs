//! Shared test harness. Keep one integration test binary so all modules
//! can reuse the same read-only MMDB fixture.

mod api;
mod html;
mod ipv4;
mod metadata;
mod negotiation;
mod performance;

use std::path::Path;
use std::sync::LazyLock;

use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use rustyip::db;
use rustyip::handlers::AppState;
use rustyip::routes::{HostRouter, build_router};

const IPV4_DOMAIN: &str = "noipv6.test.example.com";

// Only read-only tests share this fixture. Tests that change readiness use
// build_test_app_with_db with their own independent database.
static TEST_DB: LazyLock<db::SharedDb> = LazyLock::new(|| {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/Merged-IP.mmdb");
    db::new_shared(db::load_db(&path).expect("download data/Merged-IP.mmdb before testing"))
});

fn build_test_app() -> HostRouter {
    build_test_app_with_dev_mode(false)
}

fn build_test_app_with_dev_mode(dev_mode: bool) -> HostRouter {
    build_test_app_with_db(TEST_DB.clone(), dev_mode)
}

fn build_test_app_with_db(shared_db: db::SharedDb, dev_mode: bool) -> HostRouter {
    let state = AppState {
        db: shared_db,
        site_domain: "test.example.com".into(),
        ipv4_domain: IPV4_DOMAIN.into(),
        dev_mode,
    };
    build_router(state)
}

async fn get(app: &HostRouter, uri: &str) -> (StatusCode, String) {
    get_with_headers(app, uri, vec![]).await
}

async fn get_with_headers(
    app: &HostRouter,
    uri: &str,
    headers: Vec<(&str, &str)>,
) -> (StatusCode, String) {
    let response = get_response(app, uri, headers).await;
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(body.to_vec()).unwrap();
    (status, text)
}

async fn get_response(
    app: &HostRouter,
    uri: &str,
    headers: Vec<(&str, &str)>,
) -> axum::http::Response<axum::body::Body> {
    let mut builder = Request::builder().uri(uri).method("GET");
    for (k, v) in headers {
        builder = builder.header(k, v);
    }
    let request = builder.body(axum::body::Body::empty()).unwrap();
    app.clone().oneshot(request).await.unwrap()
}
