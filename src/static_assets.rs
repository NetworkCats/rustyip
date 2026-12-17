//! Embedded static files with content-based cache versions.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hasher};
use std::sync::LazyLock;

use axum::extract::{Path, RawQuery};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use static_files::Resource;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

struct Asset {
    resource: Resource,
    version: u64,
}

static ASSETS: LazyLock<HashMap<&'static str, Asset>> = LazyLock::new(|| {
    generate()
        .into_iter()
        .map(|(name, resource)| {
            let mut hasher = DefaultHasher::new();
            hasher.write(resource.data);
            (
                name,
                Asset {
                    resource,
                    version: hasher.finish(),
                },
            )
        })
        .collect()
});

pub fn asset_version(filename: &str) -> u64 {
    ASSETS.get(filename).map(|asset| asset.version).unwrap_or(0)
}

pub async fn serve_static(Path(path): Path<String>, RawQuery(query): RawQuery) -> Response {
    let Some(asset) = ASSETS.get(path.as_str()) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let requested_version = query
        .as_deref()
        .and_then(|query| query.strip_prefix("v="))
        .and_then(|version| version.parse::<u64>().ok());
    let cache_control = if requested_version == Some(asset.version) {
        "public, max-age=31536000, immutable"
    } else {
        "public, max-age=86400"
    };

    (
        [
            (header::CONTENT_TYPE, asset.resource.mime_type),
            (header::CACHE_CONTROL, cache_control),
        ],
        asset.resource.data,
    )
        .into_response()
}
