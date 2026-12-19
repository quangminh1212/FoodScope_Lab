//! Startup pre-rendering. At boot every response the server can give is rendered once through the
//! router, its body stored three ways (identity, gzip and brotli) with a strong ETag per
//! representation, and the results kept in memory. A request is then a hash lookup, an
//! Accept-Encoding choice and, when the client already holds the ETag, an empty 304.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{self, Write};
use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use flate2::write::GzEncoder;
use tower::ServiceExt;

use crate::assets::ASSETS;
use crate::i18n::LANGS;
use crate::routes::{neutral_page_paths, slash_redirect_target};

/// A path no route matches. Its response is the 404 page served for every unknown page path.
const NOT_FOUND_PROBE: &str = "/prerender-probe-not-found/";
const HEALTH_PATH: &str = "/healthz";
/// Feeds and generated files that are not per-language pages.
const FEEDS: [&str; 7] = [
    "/robots.txt",
    "/sitemap.xml",
    "/data/foodscope-products-2026.csv",
    "/data/foodscope-products-2026.json",
    "/data/retail-food-categories-vn.json",
    "/search-index/en.json",
    "/search-index/vi.json",
];
/// The largest body collected from one rendered response.
const MAX_BODY: usize = 16 << 20;
/// Brotli window, as a power of two. Pages are far smaller than the default 4 MiB window.
const BROTLI_WINDOW: i32 = 20;

/// Compression settings for the stored copies.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// gzip level, 0 to 9.
    pub gzip_level: u32,
    /// brotli quality, 0 to 11.
    pub brotli_quality: i32,
}

/// Settings used at boot. Chosen so that pre-rendering finishes inside the 2 s startup budget.
pub const BOOT: Options = Options {
    gzip_level: 9,
    brotli_quality: 5,
};

/// One stored representation of a response: its bytes and the headers that describe them.
#[derive(Clone)]
struct Representation {
    body: Bytes,
    etag: HeaderValue,
    length: HeaderValue,
}

impl Representation {
    fn new(body: Bytes, hash: u64, suffix: &str) -> Result<Self, String> {
        let etag = HeaderValue::from_str(&format!("\"{hash:016x}{suffix}\""))
            .map_err(|e| e.to_string())?;
        let length = HeaderValue::from_str(&body.len().to_string()).map_err(|e| e.to_string())?;
        Ok(Self { body, etag, length })
    }
}

/// A response as the router produced it, plus its three representations.
#[derive(Clone)]
struct Stored {
    status: StatusCode,
    /// Headers the router set (security set, content type, cache control), without any
    /// encoding-specific header. `Vary` is added at build time.
    headers: HeaderMap,
    identity: Representation,
    gzip: Representation,
    brotli: Representation,
}

impl Stored {
    /// Writes the response for one request: the representation the client accepts, a 304 when its
    /// If-None-Match already names that representation, and the stored headers either way.
    fn respond(&self, request_headers: &HeaderMap) -> Response {
        let (rep, token) = match negotiate(request_headers.get(header::ACCEPT_ENCODING)) {
            Coding::Brotli => (&self.brotli, Some("br")),
            Coding::Gzip => (&self.gzip, Some("gzip")),
            Coding::Identity => (&self.identity, None),
        };
        let mut headers = self.headers.clone();
        headers.insert(header::ETAG, rep.etag.clone());
        if let Some(token) = token {
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(token));
        }
        if self.status == StatusCode::OK && if_none_match(request_headers, &rep.etag) {
            return (StatusCode::NOT_MODIFIED, headers).into_response();
        }
        headers.insert(header::CONTENT_LENGTH, rep.length.clone());
        let mut res = Response::new(Body::from(rep.body.clone()));
        *res.status_mut() = self.status;
        *res.headers_mut() = headers;
        res
    }
}

/// Every pre-rendered response, keyed by request path. Built once by [`build`].
#[derive(Default)]
pub struct Cache {
    /// Responses by path. The query string is ignored.
    by_path: HashMap<String, Stored>,
    /// Versioned assets, keyed by `path?v=<hash>`: the variant the asset route caches for a year.
    by_version: HashMap<String, Stored>,
    /// The 404 page, served for any unknown page path.
    not_found: Option<Stored>,
    pub stats: Stats,
}

impl Cache {
    fn lookup(&self, path: &str, query: Option<&str>) -> Option<&Stored> {
        if let Some(version) = query.and_then(version_param) {
            if let Some(stored) = self.by_version.get(&format!("{path}?v={version}")) {
                return Some(stored);
            }
        }
        self.by_path.get(path)
    }
}

/// What the boot-time pre-render produced.
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub responses: usize,
    pub identity_bytes: usize,
    pub gzip_bytes: usize,
    pub brotli_bytes: usize,
    pub render: Duration,
    pub encode: Duration,
}

impl Stats {
    pub fn summary(&self) -> String {
        let mb = |n: usize| n as f64 / 1_000_000.0;
        format!(
            "prerendered {} responses in {} ms (render {} ms, compress {} ms): identity {:.2} MB, gzip {:.2} MB, brotli {:.2} MB",
            self.responses,
            (self.render + self.encode).as_millis(),
            self.render.as_millis(),
            self.encode.as_millis(),
            mb(self.identity_bytes),
            mb(self.gzip_bytes),
            mb(self.brotli_bytes)
        )
    }
}

/// Where a rendered response is stored.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Path,
    Versioned,
    NotFound,
}

/// One response as the router rendered it, waiting for compression.
struct Job {
    key: String,
    slot: Slot,
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

/// The compressed copies of one job's body.
struct Encoded {
    hash: u64,
    gzip: Vec<u8>,
    brotli: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Coding {
    Identity,
    Gzip,
    Brotli,
}

/// Renders every response through `app` and stores the compressed copies. Fails when a route does
/// not answer as expected, so a broken page stops the server at boot instead of failing later.
pub async fn build(app: &Router, options: Options) -> Result<Cache, String> {
    let started = Instant::now();
    let mut jobs = Vec::new();
    for (key, slot) in targets() {
        let (status, headers, body) = render(app, &key).await?;
        let expected = if slot == Slot::NotFound {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::OK
        };
        if status != expected {
            return Err(format!("{key} rendered {status} (expected {expected})"));
        }
        jobs.push(Job {
            key,
            slot,
            status,
            headers,
            body,
        });
    }
    let rendered = started.elapsed();
    let encoding = Instant::now();
    let encoded = encode_all(&jobs, options)?;
    let encode = encoding.elapsed();

    let mut cache = Cache::default();
    let mut stats = Stats {
        render: rendered,
        encode,
        ..Stats::default()
    };
    for (job, enc) in jobs.into_iter().zip(encoded) {
        stats.responses += 1;
        stats.identity_bytes += job.body.len();
        stats.gzip_bytes += enc.gzip.len();
        stats.brotli_bytes += enc.brotli.len();
        let (slot, key) = (job.slot, job.key.clone());
        let stored = store(job, enc)?;
        match slot {
            Slot::Path => cache.by_path.insert(key, stored),
            Slot::Versioned => cache.by_version.insert(key, stored),
            Slot::NotFound => cache.not_found.replace(stored),
        };
    }
    cache.stats = stats;
    Ok(cache)
}

/// The router the server runs: stored responses first, then the router itself.
pub fn serving(app: Router, cache: Cache) -> Router {
    app.layer(middleware::from_fn_with_state(Arc::new(cache), serve))
}

/// Answers GET and HEAD from the cache. Anything else goes to the router, and so does a page path
/// without its trailing slash, which the router redirects.
pub async fn serve(State(cache): State<Arc<Cache>>, req: Request, next: Next) -> Response {
    if req.method() != Method::GET && req.method() != Method::HEAD {
        return next.run(req).await;
    }
    let path = req.uri().path();
    if let Some(stored) = cache.lookup(path, req.uri().query()) {
        return stored.respond(req.headers());
    }
    if let (None, Some(stored)) = (slash_redirect_target(path), &cache.not_found) {
        return stored.respond(req.headers());
    }
    next.run(req).await
}

/// Every request path to pre-render, with the slot it is stored in.
fn targets() -> Vec<(String, Slot)> {
    let mut out = vec![("/".to_string(), Slot::Path)];
    for lang in LANGS {
        for page in neutral_page_paths() {
            out.push((format!("/{}{page}", lang.code()), Slot::Path));
        }
    }
    out.extend(FEEDS.iter().map(|path| (path.to_string(), Slot::Path)));
    out.push((HEALTH_PATH.to_string(), Slot::Path));
    for asset in ASSETS.iter() {
        out.push((asset.path.to_string(), Slot::Path));
        out.push((
            format!("{}?v={}", asset.path, asset.version),
            Slot::Versioned,
        ));
    }
    out.push((NOT_FOUND_PROBE.to_string(), Slot::NotFound));
    out
}

/// Sends one GET through the router. The request carries no Accept-Encoding, so the body is the
/// identity representation. `Content-Length` is dropped because each copy sets its own.
async fn render(app: &Router, uri: &str) -> Result<(StatusCode, HeaderMap, Bytes), String> {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .body(Body::empty())
        .map_err(|e| format!("{uri}: {e}"))?;
    let res = app
        .clone()
        .oneshot(req)
        .await
        .map_err(|e| format!("{uri}: {e}"))?;
    let (parts, body) = res.into_parts();
    let body = axum::body::to_bytes(body, MAX_BODY)
        .await
        .map_err(|e| format!("{uri}: {e}"))?;
    let mut headers = parts.headers;
    headers.remove(header::CONTENT_LENGTH);
    Ok((parts.status, headers, body))
}

/// Compresses every job on as many threads as the machine has. Results come back in job order.
fn encode_all(jobs: &[Job], options: Options) -> Result<Vec<Encoded>, String> {
    let threads = thread::available_parallelism()
        .map_or(1, NonZero::get)
        .min(jobs.len().max(1));
    let next = AtomicUsize::new(0);
    let finished: Vec<Vec<(usize, io::Result<Encoded>)>> = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(index) else { break };
                        done.push((index, encode(&job.body, options)));
                    }
                    done
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });

    let mut slots: Vec<Option<Encoded>> = jobs.iter().map(|_| None).collect();
    for (index, result) in finished.into_iter().flatten() {
        let encoded =
            result.map_err(|e| format!("{}: compression failed: {e}", jobs[index].key))?;
        slots[index] = Some(encoded);
    }
    slots
        .into_iter()
        .enumerate()
        .map(|(index, slot)| {
            slot.ok_or_else(|| format!("{}: compression worker failed", jobs[index].key))
        })
        .collect()
}

fn encode(body: &[u8], options: Options) -> io::Result<Encoded> {
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let hash = hasher.finish();

    let mut encoder = GzEncoder::new(
        Vec::with_capacity(body.len() / 4),
        flate2::Compression::new(options.gzip_level),
    );
    encoder.write_all(body)?;
    let mut gzip = encoder.finish()?;
    gzip.shrink_to_fit();

    let mut brotli = Vec::with_capacity(body.len() / 4);
    let params = brotli::enc::BrotliEncoderParams {
        quality: options.brotli_quality,
        lgwin: BROTLI_WINDOW,
        ..Default::default()
    };
    brotli::enc::BrotliCompress(&mut &body[..], &mut brotli, &params)?;
    brotli.shrink_to_fit();
    Ok(Encoded { hash, gzip, brotli })
}

fn store(job: Job, enc: Encoded) -> Result<Stored, String> {
    let Job {
        status,
        mut headers,
        body,
        ..
    } = job;
    headers.insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    Ok(Stored {
        status,
        headers,
        identity: Representation::new(body, enc.hash, "")?,
        gzip: Representation::new(Bytes::from(enc.gzip), enc.hash, "-gzip")?,
        brotli: Representation::new(Bytes::from(enc.brotli), enc.hash, "-br")?,
    })
}

/// The codings this server can send, chosen the way the client ranks them: brotli, then gzip.
/// A coding the client lists with q=0 is refused.
fn negotiate(accept: Option<&HeaderValue>) -> Coding {
    let Some(value) = accept.and_then(|v| v.to_str().ok()) else {
        return Coding::Identity;
    };
    let (mut brotli, mut gzip) = (false, false);
    for item in value.split(',') {
        let mut parts = item.split(';');
        let coding = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        let refused = parts.any(|p| {
            p.trim()
                .strip_prefix("q=")
                .and_then(|q| q.parse::<f32>().ok())
                == Some(0.0)
        });
        if refused {
            continue;
        }
        match coding.as_str() {
            "br" => brotli = true,
            "gzip" | "x-gzip" => gzip = true,
            "*" => {
                brotli = true;
                gzip = true;
            }
            _ => {}
        }
    }
    if brotli {
        Coding::Brotli
    } else if gzip {
        Coding::Gzip
    } else {
        Coding::Identity
    }
}

/// RFC 9110 If-None-Match: `*` or any listed tag that matches (weak comparison, so a `W/` prefix
/// is ignored).
fn if_none_match(headers: &HeaderMap, etag: &HeaderValue) -> bool {
    let Some(value) = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    let Ok(etag) = etag.to_str() else {
        return false;
    };
    value
        .split(',')
        .map(str::trim)
        .any(|tag| tag == "*" || tag.strip_prefix("W/").unwrap_or(tag) == etag)
}

/// The value of the first `v=` parameter: the hash the asset route compares with its own.
fn version_param(query: &str) -> Option<&str> {
    query.split('&').find_map(|pair| pair.strip_prefix("v="))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    use axum::body::to_bytes;

    /// Fast settings for tests: debug builds compress far slower than release builds.
    const TEST_OPTIONS: Options = Options {
        gzip_level: 1,
        brotli_quality: 1,
    };

    fn hv(value: &str) -> HeaderValue {
        HeaderValue::from_str(value).expect("header value")
    }

    #[test]
    fn negotiation_prefers_brotli_then_gzip() {
        assert_eq!(
            negotiate(Some(&hv("gzip, deflate, br, zstd"))),
            Coding::Brotli
        );
        assert_eq!(negotiate(Some(&hv("gzip, deflate"))), Coding::Gzip);
        assert_eq!(negotiate(Some(&hv("br;q=0, gzip"))), Coding::Gzip);
        assert_eq!(negotiate(Some(&hv("identity"))), Coding::Identity);
        assert_eq!(negotiate(Some(&hv("*"))), Coding::Brotli);
        assert_eq!(negotiate(None), Coding::Identity);
    }

    #[test]
    fn if_none_match_accepts_listed_strong_and_weak_tags() {
        let etag = hv("\"00ff-br\"");
        let with = |value: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::IF_NONE_MATCH, hv(value));
            headers
        };
        assert!(if_none_match(&with("\"00ff-br\""), &etag));
        assert!(if_none_match(&with("\"aa\", W/\"00ff-br\""), &etag));
        assert!(if_none_match(&with("*"), &etag));
        assert!(!if_none_match(&with("\"00ff\""), &etag));
        assert!(!if_none_match(&HeaderMap::new(), &etag));
    }

    #[test]
    fn version_parameter_is_read_from_the_query() {
        assert_eq!(version_param("v=abcd1234"), Some("abcd1234"));
        assert_eq!(version_param("x=1&v=abcd1234"), Some("abcd1234"));
        assert_eq!(version_param("x=1"), None);
    }

    async fn send(
        router: &Router,
        uri: &str,
        extra: &[(&str, &str)],
    ) -> (StatusCode, HeaderMap, Bytes) {
        let mut builder = Request::builder().method(Method::GET).uri(uri);
        for (name, value) in extra {
            builder = builder.header(*name, *value);
        }
        let req = builder.body(Body::empty()).expect("request");
        let res = router.clone().oneshot(req).await.expect("infallible");
        let (parts, body) = res.into_parts();
        (
            parts.status,
            parts.headers,
            to_bytes(body, MAX_BODY).await.expect("body"),
        )
    }

    #[tokio::test]
    async fn cached_responses_match_the_router() {
        let plain = crate::app();
        let cache = build(&plain, TEST_OPTIONS).await.expect("prerender");
        assert!(cache.stats.responses > 1000, "{}", cache.stats.summary());
        let served = crate::app_with_cache(cache);
        let code = crate::catalog::PRODUCTS[0].code.clone();
        let version = ASSETS[0].version.clone();
        let asset = format!("{}?v={version}", ASSETS[0].path);
        let product = format!("/en/products/{code}/");
        for uri in [
            "/",
            "/en/",
            "/vi/products/",
            product.as_str(),
            "/robots.txt",
            asset.as_str(),
            "/healthz",
        ] {
            let (want_status, want_headers, want_body) = send(&plain, uri, &[]).await;
            let (status, headers, body) =
                send(&served, uri, &[("accept-encoding", "identity")]).await;
            assert_eq!(status, want_status, "{uri}");
            assert_eq!(body, want_body, "{uri}");
            for (name, value) in &want_headers {
                if *name != header::CONTENT_LENGTH {
                    assert_eq!(headers.get(name), Some(value), "{uri}: {name}");
                }
            }
            assert!(
                headers
                    .get(header::ETAG)
                    .is_some_and(|e| e.to_str().is_ok_and(|s| s.starts_with('"'))),
                "{uri}"
            );
            assert_eq!(
                headers.get(header::VARY).map(|v| v.as_bytes()),
                Some(&b"accept-encoding"[..]),
                "{uri}"
            );
        }

        let (status, headers, body) = send(&served, &product, &[("accept-encoding", "gzip")]).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers.get(header::CONTENT_ENCODING).map(|v| v.as_bytes()),
            Some(&b"gzip"[..])
        );
        let mut plain_body = Vec::new();
        flate2::read::GzDecoder::new(&body[..])
            .read_to_end(&mut plain_body)
            .expect("gzip");
        assert_eq!(plain_body, send(&plain, &product, &[]).await.2);

        let (_, headers, body) = send(&served, &product, &[("accept-encoding", "br")]).await;
        assert_eq!(
            headers.get(header::CONTENT_ENCODING).map(|v| v.as_bytes()),
            Some(&b"br"[..])
        );
        let mut plain_body = Vec::new();
        brotli::Decompressor::new(&body[..], 4096)
            .read_to_end(&mut plain_body)
            .expect("brotli");
        assert_eq!(plain_body, send(&plain, &product, &[]).await.2);

        let (_, headers, _) = send(&served, &product, &[("accept-encoding", "br")]).await;
        let etag = headers
            .get(header::ETAG)
            .expect("etag")
            .to_str()
            .expect("ascii")
            .to_string();
        let (status, _, body) = send(
            &served,
            &product,
            &[("accept-encoding", "br"), ("if-none-match", &etag)],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        assert!(body.is_empty());
        let (status, _, _) = send(
            &served,
            &product,
            &[("accept-encoding", "gzip"), ("if-none-match", &etag)],
        )
        .await;
        assert_eq!(
            status,
            StatusCode::OK,
            "an etag names one representation only"
        );

        let (status, headers, _) = send(&served, "/en/no-such-page/", &[]).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(headers.get(header::CONTENT_SECURITY_POLICY).is_some());
        let (status, headers, _) = send(&served, "/en", &[]).await;
        assert_eq!(status, StatusCode::PERMANENT_REDIRECT);
        assert_eq!(
            headers.get(header::LOCATION).map(|v| v.as_bytes()),
            Some(&b"/en/"[..])
        );
    }
}
