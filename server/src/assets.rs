//! Static files embedded at compile time. Each URL carries a content hash as `?v=`, so a
//! versioned URL can be cached for a year while an unversioned one is only cached briefly.

use std::sync::LazyLock;

use axum::extract::RawQuery;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

use crate::config::with_base;

/// Unversioned files: short-lived, and PNGs for a day, as the `/*.png` rule in `_headers` says.
const UNVERSIONED_CACHE: &str = "public, max-age=3600";
const UNVERSIONED_PNG_CACHE: &str = "public, max-age=86400";
const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";

/// Shared layout script (`static/base.js`).
pub const BASE_JS_PATH: &str = "/base.js";

/// Page scripts (`static/compare.js`, `static/search.js`).
pub const COMPARE_JS_PATH: &str = "/compare.js";
pub const SEARCH_JS_PATH: &str = "/search.js";
/// Product list script (`static/product-table.js`).
pub const PRODUCT_JS_PATH: &str = "/product-table.js";

struct Embedded {
    path: &'static str,
    mime: &'static str,
    body: &'static [u8],
}

macro_rules! embed {
    ($path:literal, $mime:literal, $file:literal) => {
        Embedded {
            path: $path,
            mime: $mime,
            body: include_bytes!($file),
        }
    };
}

const EMBEDDED: &[Embedded] = &[
    embed!("/app.css", "text/css; charset=utf-8", "../static/app.css"),
    embed!(
        "/theme-init.js",
        "text/javascript; charset=utf-8",
        "../static/theme-init.js"
    ),
    embed!(
        "/base.js",
        "text/javascript; charset=utf-8",
        "../static/base.js"
    ),
    embed!("/logo.png", "image/png", "../static/logo.png"),
    embed!("/favicon-32.png", "image/png", "../static/favicon-32.png"),
    embed!("/icon-192.png", "image/png", "../static/icon-192.png"),
    embed!("/icon-512.png", "image/png", "../static/icon-512.png"),
    embed!(
        "/apple-touch-icon.png",
        "image/png",
        "../static/apple-touch-icon.png"
    ),
    embed!("/og-image.png", "image/png", "../static/og-image.png"),
    embed!("/favicon.svg", "image/svg+xml", "../static/favicon.svg"),
    embed!(
        "/manifest.webmanifest",
        "application/manifest+json",
        "../static/manifest.webmanifest"
    ),
    embed!(
        "/compare.js",
        "text/javascript; charset=utf-8",
        "../static/compare.js"
    ),
    embed!(
        "/search.js",
        "text/javascript; charset=utf-8",
        "../static/search.js"
    ),
    embed!(
        "/product-table.js",
        "text/javascript; charset=utf-8",
        "../static/product-table.js"
    ),
];

/// One embedded file with its version hash, computed once at startup.
pub struct Asset {
    pub path: &'static str,
    pub mime: &'static str,
    pub body: &'static [u8],
    pub version: String,
}

/// FNV-1a, 64-bit. Cheap, dependency-free, and stable across builds for the same bytes.
const fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    hash
}

pub static ASSETS: LazyLock<Vec<Asset>> = LazyLock::new(|| {
    EMBEDDED
        .iter()
        .map(|e| Asset {
            path: e.path,
            mime: e.mime,
            body: e.body,
            version: format!("{:08x}", fnv1a(e.body) as u32),
        })
        .collect()
});

/// Builds the asset table now, so that it is ready before the first request.
pub fn init() {
    LazyLock::force(&ASSETS);
}

fn find(path: &str) -> Option<&'static Asset> {
    ASSETS.iter().find(|a| a.path == path)
}

/// URL of an embedded file with its `?v=` hash. Unknown paths come back unchanged.
pub fn url(path: &str) -> String {
    match find(path) {
        Some(asset) => with_base(&format!("{}?v={}", asset.path, asset.version)),
        None => with_base(path),
    }
}

/// True when the raw query carries `v=<version>`. The raw form is read on purpose: a query that
/// fails to deserialize (a repeated or non-UTF-8 `v`) must still get the file, not a 400.
fn is_versioned(raw_query: Option<&str>, version: &str) -> bool {
    raw_query.is_some_and(|q| {
        q.split('&')
            .any(|pair| pair.strip_prefix("v=") == Some(version))
    })
}

fn serve(asset: &Asset, raw_query: Option<&str>) -> Response {
    let cache = if is_versioned(raw_query, &asset.version) {
        IMMUTABLE_CACHE
    } else if asset.mime.starts_with("image/png") {
        UNVERSIONED_PNG_CACHE
    } else {
        UNVERSIONED_CACHE
    };
    (
        [
            (header::CONTENT_TYPE, asset.mime),
            (header::CACHE_CONTROL, cache),
        ],
        asset.body,
    )
        .into_response()
}

/// Registers one GET route per embedded file.
pub fn add_routes(router: Router) -> Router {
    ASSETS.iter().fold(router, |router, asset| {
        router.route(
            asset.path,
            get(move |RawQuery(query): RawQuery| async move { serve(asset, query.as_deref()) }),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_asset_has_a_short_hex_version() {
        for asset in ASSETS.iter() {
            assert_eq!(asset.version.len(), 8, "{}", asset.path);
            assert!(
                asset.version.chars().all(|c| c.is_ascii_hexdigit()),
                "{}",
                asset.path
            );
        }
    }

    #[test]
    fn url_appends_the_version() {
        let css = url("/app.css");
        assert!(css.starts_with("/app.css?v="), "{css}");
        assert_eq!(url("/missing.txt"), "/missing.txt");
    }

    #[test]
    fn base_script_is_served_under_the_bundle_name() {
        assert!(find(BASE_JS_PATH).is_some());
    }

    #[test]
    fn version_is_read_from_the_raw_query() {
        assert!(is_versioned(Some("v=0123abcd"), "0123abcd"));
        assert!(is_versioned(Some("x=1&v=0123abcd"), "0123abcd"));
        assert!(!is_versioned(Some("v=0123abce"), "0123abcd"));
        assert!(is_versioned(Some("v=%FF&v=0123abcd"), "0123abcd"));
        assert!(!is_versioned(Some("v=%FF"), "0123abcd"));
        assert!(!is_versioned(None, "0123abcd"));
    }
}
