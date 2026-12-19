//! Port of src/lib/routes.ts: the language-neutral page paths, used by the sitemap, and the rules
//! for redirecting a page path that is missing its trailing slash.

use crate::catalog::{get_product, PRODUCTS};
use crate::i18n::Lang;

/// Page segments that sit directly under `/{lang}/`.
const PAGE_SEGMENTS: [&str; 9] = [
    "products",
    "compare",
    "search",
    "methodology",
    "sources",
    "data",
    "about",
    "privacy",
    "disclaimer",
];

/// Every language-neutral page path. Paths have no base prefix and no language prefix.
pub fn neutral_page_paths() -> Vec<String> {
    let mut paths = vec!["/".to_string(), "/products/".to_string()];
    paths.extend(PRODUCTS.iter().map(|p| format!("/products/{}/", p.code)));
    paths.extend(
        [
            "/compare/",
            "/search/",
            "/methodology/",
            "/sources/",
            "/data/",
            "/about/",
            "/privacy/",
            "/disclaimer/",
        ]
        .map(String::from),
    );
    paths
}

/// True when `path`, including its trailing slash, names a page this server renders.
pub fn is_page_path(path: &str) -> bool {
    if !path.starts_with('/') || !path.ends_with('/') {
        return false;
    }
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match parts.as_slice() {
        [lang] => Lang::parse(lang).is_some(),
        [lang, "products", code] => Lang::parse(lang).is_some() && get_product(code).is_some(),
        [lang, page] => Lang::parse(lang).is_some() && PAGE_SEGMENTS.contains(page),
        _ => false,
    }
}

/// The slash form of a page path that lacks its trailing slash, or `None` when it names no page.
pub fn slash_redirect_target(path: &str) -> Option<String> {
    if path.is_empty() || path.ends_with('/') {
        return None;
    }
    let with_slash = format!("{path}/");
    is_page_path(&with_slash).then_some(with_slash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_fixed_pages_then_every_product() {
        let paths = neutral_page_paths();
        assert_eq!(&paths[..2], &["/".to_string(), "/products/".to_string()]);
        assert_eq!(paths.len(), 2 + PRODUCTS.len() + 8);
        assert!(paths.iter().any(|p| p == "/disclaimer/"));
    }

    #[test]
    fn page_paths_are_recognised_with_a_trailing_slash() {
        let code = PRODUCTS[0].code.as_str();
        assert!(is_page_path("/en/"));
        assert!(is_page_path("/vi/products/"));
        assert!(is_page_path(&format!("/en/products/{code}/")));
        assert!(is_page_path("/en/disclaimer/"));
        assert!(!is_page_path("/xx/"));
        assert!(!is_page_path("/en/products/no-such-product/"));
        assert!(!is_page_path("/en/nope/"));
        assert!(!is_page_path("/"));
    }

    #[test]
    fn missing_slash_redirects_only_for_pages() {
        assert_eq!(slash_redirect_target("/en").as_deref(), Some("/en/"));
        assert_eq!(
            slash_redirect_target("/vi/about").as_deref(),
            Some("/vi/about/")
        );
        assert_eq!(slash_redirect_target("/en/nope"), None);
        assert_eq!(slash_redirect_target("/en/"), None);
    }
}
