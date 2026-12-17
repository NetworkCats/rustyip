//! Run in isolation with cargo test --release --test integration -- --ignored --nocapture.
//! This measures in-process requests and body collection, excluding transport.

use super::*;
use std::hint::black_box;
use std::time::Instant;

#[tokio::test]
#[ignore = "local timing comparison, not a CI threshold"]
async fn route_timings() {
    const REQUESTS: u32 = 10_000;
    let app = build_test_app();
    for uri in [
        "/en?ip=1.1.1.1",
        "/json?ip=1.1.1.1",
        "/sitemap.xml",
        "/openapi.json",
        "/site.webmanifest",
        "/ip?ip=1.1.1.1",
    ] {
        let start = Instant::now();
        let response = get_response(&app, uri, vec![]).await;
        assert_eq!(response.status(), StatusCode::OK);
        let first = start.elapsed();

        let mut samples = [std::time::Duration::ZERO; 7];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..REQUESTS {
                let response = get_response(&app, uri, vec![]).await;
                black_box(response.into_body().collect().await.unwrap().to_bytes());
            }
            *sample = start.elapsed() / REQUESTS;
        }
        samples.sort_unstable();
        println!(
            "{uri} first response={first:?}, median per request={:?}",
            samples[3]
        );
    }
}
