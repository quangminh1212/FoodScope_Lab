//! Response headers applied to every reply, including the 404 fallback. The security set
//! mirrors the Netlify/Cloudflare `_headers` file so both deployments send the same policy.

use std::sync::LazyLock;

use axum::extract::Request;
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::Response;

use crate::pages::not_found;
use crate::site_env;

const HTML_CACHE: &str = "public, max-age=300";
const DATA_CACHE: &str = "public, max-age=3600";
const NO_STORE: &str = "no-store";
const RETRY_AFTER_SECONDS: &str = "1";

static SECURITY: LazyLock<Vec<(HeaderName, HeaderValue)>> = LazyLock::new(|| {
    let pairs = [
        ("content-security-policy", site_env::csp_header()),
        (
            "strict-transport-security",
            "max-age=63072000; includeSubDomains".to_string(),
        ),
        ("x-content-type-options", "nosniff".to_string()),
        ("referrer-policy", site_env::REFERRER_POLICY.to_string()),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), browsing-topics=()".to_string(),
        ),
        ("cross-origin-opener-policy", "same-origin".to_string()),
        ("x-frame-options", "DENY".to_string()),
    ];
    pairs
        .into_iter()
        .filter_map(|(name, value)| {
            Some((
                HeaderName::from_bytes(name.as_bytes()).ok()?,
                HeaderValue::from_str(&value).ok()?,
            ))
        })
        .collect()
});

/// Builds the security header set now, so that it is ready before the first request.
pub fn init() {
    LazyLock::force(&SECURITY);
}

/// Adds the security headers, the CORS and cache rules for `/data/*`, and a short cache
/// lifetime for HTML. Handlers that set their own `Cache-Control` keep it.
///
/// Error responses are never cached, and a 503 (a request that ran out of time) says when to
/// retry. Every reply passes through here, including responses produced by the limit layers.
pub async fn headers(req: Request, next: Next) -> Response {
    let data_feed = req.uri().path().starts_with("/data/");
    let mut res = next.run(req).await;
    let status = res.status();
    let map = res.headers_mut();

    for (name, value) in SECURITY.iter() {
        if !map.contains_key(name) {
            map.insert(name.clone(), value.clone());
        }
    }
    if data_feed {
        map.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        );
        if status.is_success() && !map.contains_key(header::CACHE_CONTROL) {
            map.insert(header::CACHE_CONTROL, HeaderValue::from_static(DATA_CACHE));
        }
    }
    if status.is_server_error() {
        if !map.contains_key(header::CACHE_CONTROL) {
            map.insert(header::CACHE_CONTROL, HeaderValue::from_static(NO_STORE));
        }
        if status == StatusCode::SERVICE_UNAVAILABLE && !map.contains_key(header::RETRY_AFTER) {
            map.insert(
                header::RETRY_AFTER,
                HeaderValue::from_static(RETRY_AFTER_SECONDS),
            );
        }
    }
    let is_html = map
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.starts_with("text/html"));
    if is_html && !map.contains_key(header::CACHE_CONTROL) {
        map.insert(header::CACHE_CONTROL, HeaderValue::from_static(HTML_CACHE));
    }
    res
}

/// Answers a request whose path does not percent-decode to UTF-8 with the 404 page.
///
/// axum's `Path` extractor fails on such a path with a 400 plain-text reply. A path like that
/// names no page, so it gets the same 404 as any other unknown URL.
pub async fn reject_undecodable_path(req: Request, next: Next) -> Response {
    if path_decodes(req.uri().path()) {
        next.run(req).await
    } else {
        not_found::render()
    }
}

/// True when the percent-decoded `path` is valid UTF-8. Only well-formed `%XX` escapes decode,
/// the same rule axum's `Path` extractor applies.
pub fn path_decodes(path: &str) -> bool {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => match hex_byte(bytes.get(i + 1..i + 3)) {
                Some(byte) => {
                    decoded.push(byte);
                    i += 3;
                }
                None => {
                    decoded.push(b'%');
                    i += 1;
                }
            },
            other => {
                decoded.push(other);
                i += 1;
            }
        }
    }
    std::str::from_utf8(&decoded).is_ok()
}

/// The byte for two ASCII hex digits, or `None` for anything else (including a short slice).
fn hex_byte(digits: Option<&[u8]>) -> Option<u8> {
    let digits = digits.filter(|d| d.len() == 2)?;
    if !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let text = std::str::from_utf8(digits).ok()?;
    u8::from_str_radix(text, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_set_is_complete_and_valid() {
        let names: Vec<&str> = SECURITY.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names.len(), 7, "{names:?}");
        assert!(names.contains(&"content-security-policy"));
        assert!(names.contains(&"x-frame-options"));
    }

    #[test]
    fn path_decoding_matches_the_path_extractor_rule() {
        assert!(path_decodes("/en/products/0001893523031/"));
        assert!(path_decodes("/en/%C3%A9t%C3%A9/"));
        assert!(path_decodes("/%2e%2e/"));
        assert!(path_decodes("/bad%zz/"));
        assert!(path_decodes("/trailing%"));
        assert!(path_decodes("/trailing%4"));
        assert!(!path_decodes("/en/%FF/"));
        assert!(!path_decodes("/%C3/"));
        assert!(!path_decodes("/en/%e2%82/"));
    }

    #[test]
    fn hex_byte_needs_exactly_two_hex_digits() {
        assert_eq!(hex_byte(Some(b"2F")), Some(b'/'));
        assert_eq!(hex_byte(Some(b"+F")), None);
        assert_eq!(hex_byte(Some(b"G0")), None);
        assert_eq!(hex_byte(Some(b"2")), None);
        assert_eq!(hex_byte(None), None);
    }
}
