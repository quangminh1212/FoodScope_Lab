//! HTTP integration tests. Each request goes through the same router the binary serves, via
//! `tower::ServiceExt::oneshot`, except the connection-cap test, which needs a real socket.

use std::time::{Duration, Instant};

use axum::body::{to_bytes, Body};
use axum::http::{header, HeaderName, Method, Request, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use foodscope::limits::{LimitedListener, Limits};
use foodscope::{app, asset_url, secure_with};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

const PRODUCT_CODE: &str = "0014100047957";

const SECURITY_HEADERS: [&str; 7] = [
    "content-security-policy",
    "strict-transport-security",
    "x-content-type-options",
    "referrer-policy",
    "permissions-policy",
    "cross-origin-opener-policy",
    "x-frame-options",
];

fn request(method: Method, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .expect("test request is well formed")
}

async fn get_from(router: Router, uri: &str) -> Response {
    router
        .oneshot(request(Method::GET, uri))
        .await
        .expect("router is infallible")
}

async fn get_app(uri: &str) -> Response {
    get_from(app(), uri).await
}

async fn body_bytes(res: Response) -> Vec<u8> {
    to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body is readable")
        .to_vec()
}

fn header_str<'a>(res: &'a Response, name: &str) -> &'a str {
    res.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}

fn assert_security_headers(res: &Response, what: &str) {
    for name in SECURITY_HEADERS {
        assert!(res.headers().contains_key(name), "{what}: missing {name}");
    }
    assert_eq!(header_str(res, "x-frame-options"), "DENY", "{what}");
    assert_eq!(
        header_str(res, "x-content-type-options"),
        "nosniff",
        "{what}"
    );
    assert_eq!(
        header_str(res, "cross-origin-opener-policy"),
        "same-origin",
        "{what}"
    );
    assert!(
        header_str(res, "content-security-policy").contains("script-src 'self'"),
        "{what}"
    );
}

fn assert_html(res: &Response, what: &str) {
    assert!(
        header_str(res, "content-type").starts_with("text/html"),
        "{what}: {}",
        header_str(res, "content-type")
    );
}

// Status codes and headers for the page routes.

#[tokio::test]
async fn healthz_is_plain_text_ok_with_security_headers() {
    let res = get_app("/healthz").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(header_str(&res, "content-type").starts_with("text/plain"));
    assert_security_headers(&res, "/healthz");
    assert_eq!(body_bytes(res).await, b"ok");
}

#[tokio::test]
async fn chooser_and_language_home_are_html_with_short_cache() {
    for uri in ["/", "/en/", "/vi/"] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_html(&res, uri);
        assert_eq!(
            header_str(&res, "cache-control"),
            "public, max-age=300",
            "{uri}"
        );
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn content_pages_resolve_in_both_languages() {
    for uri in [
        "/en/products/",
        "/vi/products/",
        "/en/search/",
        "/en/compare/",
        "/en/methodology/",
        "/en/sources/",
        "/en/data/",
        "/en/about/",
        "/en/privacy/",
        "/en/disclaimer/",
        "/vi/about/",
    ] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_html(&res, uri);
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn product_page_resolves_for_a_catalog_code() {
    for lang in ["en", "vi"] {
        let uri = format!("/{lang}/products/{PRODUCT_CODE}/");
        let res = get_app(&uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_html(&res, &uri);
        assert_eq!(
            header_str(&res, "cache-control"),
            "public, max-age=300",
            "{uri}"
        );
    }
    let res = get_app(&format!("/en/products/{PRODUCT_CODE}")).await;
    assert_eq!(res.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        header_str(&res, "location"),
        format!("/en/products/{PRODUCT_CODE}/")
    );
}

#[tokio::test]
async fn unknown_product_code_is_404_html() {
    for uri in [
        "/en/products/no-such-product/",
        "/en/products/0000000000000/",
    ] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        assert_html(&res, uri);
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn unknown_route_and_language_are_404_html_with_security_headers() {
    for uri in [
        "/nope/",
        "/xx/about/",
        "/en/nope/",
        "/robots.txt/",
        "/en/products/a/b/",
    ] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        assert_html(&res, uri);
        assert_security_headers(&res, uri);
    }
}

// Path handling: traversal and undecodable paths never reach a handler.

#[tokio::test]
async fn traversal_attempts_are_404() {
    for uri in [
        "/en/products/%2e%2e/",
        "/en/products/..%2F..%2Fx/",
        "/en/products/%2e%2e%2f%2e%2e%2fetc%2fpasswd/",
        "/search-index/..%2Fen.json",
        "/data/../robots.txt",
        "/en/products/%00/",
    ] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn undecodable_percent_encoded_paths_are_404_not_400() {
    for uri in [
        "/en/products/%FF/",
        "/%FF/",
        "/en/%FF/about/",
        "/en/%C3/about/",
        "/data/%FF",
    ] {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        assert_html(&res, uri);
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn oversized_product_code_is_404() {
    // Long enough to stress the route matcher, short enough for the `http` crate's URI limit.
    let uri = format!("/en/products/{}/", "9".repeat(20_000));
    assert_eq!(get_app(&uri).await.status(), StatusCode::NOT_FOUND);
}

// Redirects.

#[tokio::test]
async fn page_path_without_trailing_slash_redirects_308_and_keeps_the_query() {
    let cases = [
        ("/en/about", "/en/about/"),
        ("/en", "/en/"),
        ("/en?ref=1", "/en/?ref=1"),
        ("/en/products", "/en/products/"),
        (
            "/en/about?next=//evil.example",
            "/en/about/?next=//evil.example",
        ),
    ];
    for (uri, location) in cases {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::PERMANENT_REDIRECT, "{uri}");
        assert_eq!(header_str(&res, "location"), location, "{uri}");
        assert_security_headers(&res, uri);
        assert!(
            body_bytes(res).await.is_empty(),
            "{uri}: redirect has a body"
        );
    }
}

#[tokio::test]
async fn redirect_is_not_issued_for_non_page_paths() {
    assert_eq!(get_app("/en/nope").await.status(), StatusCode::NOT_FOUND);
    assert_eq!(get_app("/robots.txt").await.status(), StatusCode::OK);
}

// Methods and HEAD.

#[tokio::test]
async fn post_to_a_page_is_405_with_allow_and_security_headers() {
    let res = get_from(app(), "/en/about/").await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = app()
        .oneshot(request(Method::POST, "/en/about/"))
        .await
        .expect("router is infallible");
    assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(
        header_str(&res, "allow").contains("GET"),
        "allow: {}",
        header_str(&res, "allow")
    );
    assert_security_headers(&res, "POST /en/about/");
}

#[tokio::test]
async fn head_matches_get_headers_and_sends_no_body() {
    for uri in [
        "/en/about/",
        "/en/products/0001893523031/",
        "/app.css",
        "/healthz",
        "/data/foodscope-products-2026.json",
        "/robots.txt",
    ] {
        let get = get_app(uri).await;
        let get_status = get.status();
        let get_headers = get.headers().clone();
        let head = app()
            .oneshot(request(Method::HEAD, uri))
            .await
            .expect("router is infallible");
        assert_eq!(head.status(), get_status, "{uri}");
        assert_eq!(
            head.headers(),
            &get_headers,
            "{uri}: HEAD headers differ from GET"
        );
        assert!(
            body_bytes(head).await.is_empty(),
            "{uri}: HEAD returned a body"
        );
    }
}

#[tokio::test]
async fn head_on_unknown_route_is_404_without_body() {
    let res = app()
        .oneshot(request(Method::HEAD, "/nope/"))
        .await
        .expect("router is infallible");
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_security_headers(&res, "HEAD /nope/");
    assert!(body_bytes(res).await.is_empty());
}

// Static assets.

#[tokio::test]
async fn versioned_asset_url_is_immutable() {
    let uri = asset_url("/app.css");
    let res = get_app(&uri).await;
    assert_eq!(res.status(), StatusCode::OK, "{uri}");
    assert_eq!(header_str(&res, "content-type"), "text/css; charset=utf-8");
    assert_eq!(
        header_str(&res, "cache-control"),
        "public, max-age=31536000, immutable"
    );
    assert_security_headers(&res, &uri);
}

#[tokio::test]
async fn unversioned_asset_has_short_cache_and_png_has_a_day() {
    let res = get_app("/app.css").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(header_str(&res, "cache-control"), "public, max-age=3600");

    let res = get_app("/logo.png").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(header_str(&res, "content-type"), "image/png");
    assert_eq!(header_str(&res, "cache-control"), "public, max-age=86400");
    assert_security_headers(&res, "/logo.png");
}

#[tokio::test]
async fn asset_content_types_are_correct() {
    let cases = [
        ("/favicon.svg", "image/svg+xml"),
        ("/manifest.webmanifest", "application/manifest+json"),
        ("/theme-init.js", "text/javascript; charset=utf-8"),
        ("/og-image.png", "image/png"),
    ];
    for (uri, mime) in cases {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_eq!(header_str(&res, "content-type"), mime, "{uri}");
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn version_query_is_read_without_failing_the_request() {
    let version = asset_url("/app.css");
    let version = version.trim_start_matches("/app.css?v=");

    let res = get_app(&format!("/app.css?v={version}")).await;
    assert_eq!(
        header_str(&res, "cache-control"),
        "public, max-age=31536000, immutable"
    );

    // A duplicate, a bad escape or a wrong version must still serve the file (200, not 400).
    let cases = [
        format!("/app.css?v=%00&v={version}"),
        "/app.css?v=%FF".to_string(),
        "/app.css?v=1&v=2".to_string(),
        "/app.css?v=0000000000000000".to_string(),
    ];
    for uri in cases {
        let res = get_app(&uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_security_headers(&res, &uri);
    }
    let res = get_app("/app.css?v=%FF").await;
    assert_eq!(header_str(&res, "cache-control"), "public, max-age=3600");
}

// Generated feeds and data files.

#[tokio::test]
async fn data_files_allow_cross_origin_reads_and_cache_for_an_hour() {
    let cases = [
        ("/data/foodscope-products-2026.json", "application/json"),
        ("/data/foodscope-products-2026.csv", "text/csv"),
        ("/data/retail-food-categories-vn.json", "application/json"),
    ];
    for (uri, mime) in cases {
        let res = get_app(uri).await;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert!(header_str(&res, "content-type").starts_with(mime), "{uri}");
        assert_eq!(
            header_str(&res, "access-control-allow-origin"),
            "*",
            "{uri}"
        );
        assert_eq!(
            header_str(&res, "cache-control"),
            "public, max-age=3600",
            "{uri}"
        );
        assert_security_headers(&res, uri);
    }
}

#[tokio::test]
async fn missing_data_file_is_404_with_the_short_html_cache_not_the_data_cache() {
    let res = get_app("/data/missing.json").await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_html(&res, "/data/missing.json");
    assert_eq!(header_str(&res, "cache-control"), "public, max-age=300");
    // CORS is set on every /data/ reply, errors included, so a page can read the 404.
    assert_eq!(header_str(&res, "access-control-allow-origin"), "*");
}

#[tokio::test]
async fn robots_and_sitemap_are_served_with_their_types() {
    let robots = get_app("/robots.txt").await;
    assert_eq!(robots.status(), StatusCode::OK);
    assert!(header_str(&robots, "content-type").starts_with("text/plain"));
    assert_security_headers(&robots, "/robots.txt");

    let sitemap = get_app("/sitemap.xml").await;
    assert_eq!(sitemap.status(), StatusCode::OK);
    assert!(header_str(&sitemap, "content-type").starts_with("application/xml"));
    assert_security_headers(&sitemap, "/sitemap.xml");
}

#[tokio::test]
async fn search_index_serves_only_known_languages() {
    let res = get_app("/search-index/en.json").await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(header_str(&res, "content-type").starts_with("application/json"));
    assert_security_headers(&res, "/search-index/en.json");

    for uri in [
        "/search-index/xx.json",
        "/search-index/..%2Fen.json",
        "/search-index/en",
    ] {
        assert_eq!(get_app(uri).await.status(), StatusCode::NOT_FOUND, "{uri}");
    }
}

// Compression.

#[tokio::test]
async fn gzip_is_negotiated_and_varies_on_accept_encoding() {
    let req = Request::builder()
        .uri("/en/about/")
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .expect("test request is well formed");
    let res = app().oneshot(req).await.expect("router is infallible");
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(header_str(&res, "content-encoding"), "gzip");
    assert!(header_str(&res, "vary")
        .to_ascii_lowercase()
        .contains("accept-encoding"));
    assert_security_headers(&res, "/en/about/ gzip");
}

// Request limits.

async fn slow() -> &'static str {
    tokio::time::sleep(Duration::from_secs(2)).await;
    "late"
}

#[tokio::test]
async fn slow_handler_is_answered_with_503_at_the_time_limit() {
    let limits = Limits {
        timeout: Duration::from_millis(50),
        ..Limits::default()
    };
    let router = secure_with(Router::new().route("/slow", get(slow)), &limits);
    let started = Instant::now();
    let res = get_from(router, "/slow").await;
    let elapsed = started.elapsed();

    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(elapsed < Duration::from_secs(1), "503 took {elapsed:?}");
    assert_eq!(header_str(&res, "cache-control"), "no-store");
    assert_eq!(header_str(&res, "retry-after"), "1");
    assert_security_headers(&res, "/slow 503");
}

async fn boom() -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

#[tokio::test]
async fn server_errors_are_never_cached() {
    let router = secure_with(Router::new().route("/boom", get(boom)), &Limits::default());
    let res = get_from(router, "/boom").await;
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(header_str(&res, "cache-control"), "no-store");
    assert_eq!(header_str(&res, "retry-after"), "");
    assert_security_headers(&res, "/boom 500");
}

#[tokio::test]
async fn oversized_request_body_is_413_with_security_headers() {
    let req = Request::builder()
        .method(Method::GET)
        .uri("/en/about/")
        .header(header::CONTENT_LENGTH, "5000")
        .body(Body::from(vec![b'x'; 5000]))
        .expect("test request is well formed");
    let res = app().oneshot(req).await.expect("router is infallible");
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_security_headers(&res, "413");
}

#[tokio::test]
async fn small_request_body_is_within_the_limit() {
    let req = Request::builder()
        .method(Method::GET)
        .uri("/healthz")
        .header(header::CONTENT_LENGTH, "4")
        .body(Body::from("abcd"))
        .expect("test request is well formed");
    let res = app().oneshot(req).await.expect("router is infallible");
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn connection_cap_holds_extra_clients_until_a_slot_frees() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral port");
    let addr = listener.local_addr().expect("local address");
    let capped = LimitedListener::new(
        listener,
        &Limits {
            max_connections: 1,
            ..Limits::default()
        },
    );
    tokio::spawn(async move { axum::serve(capped, app()).await });

    // The first client keeps its keep-alive connection open, so it holds the only slot.
    let mut first = TcpStream::connect(addr)
        .await
        .expect("first client connects");
    first
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: test\r\n\r\n")
        .await
        .expect("first request is written");
    let mut seen = Vec::new();
    let mut chunk = [0u8; 256];
    while !seen.windows(2).any(|w| w == b"ok") {
        let n = tokio::time::timeout(Duration::from_secs(5), first.read(&mut chunk))
            .await
            .expect("first response arrives")
            .expect("first read succeeds");
        assert!(n > 0, "server closed the first connection");
        seen.extend_from_slice(&chunk[..n]);
    }

    // The second client is accepted by the kernel but not by the server, so it gets no reply yet.
    let mut second = TcpStream::connect(addr)
        .await
        .expect("second client connects");
    second
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .await
        .expect("second request is written");
    let reader = tokio::spawn(async move {
        let mut reply = Vec::new();
        second.read_to_end(&mut reply).await.map(|_| reply)
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !reader.is_finished(),
        "second client was served while the cap was full"
    );

    // Closing the first connection frees its slot, and the waiting client is served.
    drop(first);
    let reply = tokio::time::timeout(Duration::from_secs(5), reader)
        .await
        .expect("second client is served once a slot frees")
        .expect("reader task completes")
        .expect("second read succeeds");
    let text = String::from_utf8_lossy(&reply);
    assert!(text.starts_with("HTTP/1.1 200"), "{text}");
}

#[tokio::test]
async fn every_response_type_carries_the_security_headers() {
    let headers: [&str; 7] = SECURITY_HEADERS;
    let uris = [
        "/en/about/",
        "/nope/",
        "/en/about",
        "/app.css",
        "/robots.txt",
        "/healthz",
    ];
    for uri in uris {
        let res = get_app(uri).await;
        for name in headers {
            let name: HeaderName = name.parse().expect("valid header name");
            assert!(res.headers().contains_key(&name), "{uri}: missing {name}");
        }
    }
}
