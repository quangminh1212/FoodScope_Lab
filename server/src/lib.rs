//! FoodScope Lab web server. Every page is rendered per request from data
//! embedded at compile time; there are no runtime file reads.
//!
//! The router is built here so that the binary and the integration tests in `tests/` serve
//! exactly the same stack: the site routes, then the request limits, the path guard, compression
//! and the security headers.

// The port exposes the full public API of each TypeScript module up front, for the template
// and route modules that follow. Unused items are expected until those land.
#![allow(dead_code)]

mod assets;
mod catalog;
mod catalog_core;
mod components;
mod config;
mod data;
mod export;
mod feeds;
mod findings;
mod format;
mod http;
mod i18n;
mod jsonld;
mod layout;
mod markdown;
mod pages;
mod retail;
mod routes;
mod schema;
mod score;
mod site_env;

pub mod limits;
pub mod prerender;

use std::sync::LazyLock;

use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tower_http::compression::CompressionLayer;

use limits::Limits;
use pages::{
    about, compare, disclaimer, home, index, methodology, privacy, product, products, search,
    sources,
};

/// Forces every lazily built value: the embedded data, the catalog, the generated feeds, the asset
/// table, the security headers and the site configuration. A build's `panic = "abort"` profile
/// means a panic on a request would stop the whole server, so anything that can fail is checked
/// here, before the listener accepts a connection. Invalid data or configuration panics at startup.
pub fn init() {
    LazyLock::force(&config::SITE);
    LazyLock::force(&layout::CSP_META);
    data::init();
    catalog::init();
    feeds::init();
    assets::init();
    http::init();
}

async fn healthz() -> &'static str {
    "ok"
}

/// Unknown paths. A page path that lacks its trailing slash is redirected (308) to the slash
/// form, keeping the query string. Anything else gets the localized 404 page.
async fn fallback(uri: Uri) -> Response {
    let Some(target) = routes::slash_redirect_target(uri.path()) else {
        return pages::not_found::render();
    };
    let location = match uri.query() {
        Some(query) => format!("{target}?{query}"),
        None => target,
    };
    match HeaderValue::from_str(&location) {
        Ok(value) => (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, value)]).into_response(),
        Err(_) => pages::not_found::render(),
    }
}

/// Every site route, without the limits and headers that `app` adds around them.
fn site_router() -> Router {
    let pages = Router::new()
        .route("/", get(index::handler))
        .route("/{lang}/", get(home::handler))
        .route("/{lang}/products/", get(products::handler))
        .route("/{lang}/products/{code}/", get(product::handler))
        .route("/{lang}/compare/", get(compare::handler))
        .route("/{lang}/search/", get(search::handler))
        .route("/{lang}/methodology/", get(methodology::handler))
        .route("/{lang}/sources/", get(sources::handler))
        .route("/{lang}/data/", get(pages::data::handler))
        .route("/{lang}/about/", get(about::handler))
        .route("/{lang}/privacy/", get(privacy::handler))
        .route("/{lang}/disclaimer/", get(disclaimer::handler));

    let router = Router::new()
        .route("/healthz", get(healthz))
        .merge(pages)
        .merge(feeds::routes());

    assets::add_routes(router).fallback(fallback)
}

/// The URL of an embedded asset with its content version, as the pages link it.
pub fn asset_url(path: &str) -> String {
    assets::url(path)
}

/// The complete server router with the default limits.
pub fn app() -> Router {
    secure_with(site_router(), &Limits::default())
}

/// The complete server router, answering from the pre-rendered `cache` ahead of the site routes.
/// The cache sits inside the same layers as `app`, so cached replies get the same limits, path
/// guard and security headers as rendered ones.
pub fn app_with_cache(cache: prerender::Cache) -> Router {
    secure_with(prerender::serving(site_router(), cache), &Limits::default())
}

/// Wraps `router` in the request limits, the path guard, compression and the security headers.
/// The headers layer is outermost, so every reply carries them, including the 404, 405, 413 and
/// 503 replies that the inner layers produce.
pub fn secure_with(router: Router, limits: &Limits) -> Router {
    limits::apply_request_limits(router, limits)
        .layer(middleware::from_fn(http::reject_undecodable_path))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(http::headers))
}
