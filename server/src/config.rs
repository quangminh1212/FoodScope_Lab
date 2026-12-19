//! Port of src/config.ts: site-wide constants and URL helpers.
//!
//! Deployment settings (origin, base path, contact URL) are read once from the
//! environment through `site_env::resolve_site_env`. Everything else is compiled in.

use std::sync::LazyLock;

use crate::site_env::{self, SiteEnv};

pub const SITE_NAME: &str = "FoodScope Lab";
pub const REPORT_TITLE: &str = "Vietnam packaged foods 2026";
pub const DATE_PUBLISHED: &str = "2026-11-15";
pub const LAST_MODIFIED: &str = "2026-11-22";
pub const DATA_RETRIEVED: &str = "2026-11-22";
pub const SCORE_VERSION: &str = "1.0";
pub const PRODUCT_LICENSE_NAME: &str = "ODbL 1.0";
pub const PRODUCT_LICENSE_URL: &str = "https://opendatacommons.org/licenses/odbl/1.0/";
pub const GITHUB_PRIVACY_URL: &str =
    "https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement";
pub const DATASET_SLUG: &str = "foodscope-products-2026";
pub const DATA_LICENSE_NAME: &str = "CC BY 4.0";
pub const DATA_LICENSE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";

/// Resolved deployment settings. Set `PRODUCTION=1` to refuse placeholder hosts at startup.
pub static SITE: LazyLock<SiteEnv> = LazyLock::new(|| {
    let env = site_env::resolve_site_env(|k| std::env::var(k).ok())
        .unwrap_or_else(|e| panic!("invalid site configuration: {e}"));
    if std::env::var("PRODUCTION").is_ok_and(|v| v == "1") {
        let problems = site_env::production_problems(&env);
        assert!(
            problems.is_empty(),
            "PRODUCTION=1 but {}",
            problems.join("; ")
        );
    }
    env
});

/// Origin without a trailing slash.
pub fn site_url() -> &'static str {
    &SITE.site_url
}

/// Base path: "" at the domain root, otherwise "/segment[/segment]".
pub fn base_path() -> &'static str {
    &SITE.base
}

/// Public corrections and contact page.
pub fn contact_url() -> &'static str {
    &SITE.contact_url
}

/// Prefixes a root-relative path ("/data/x.csv") with the base path.
pub fn with_base(path: &str) -> String {
    let clean = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };
    format!("{}{clean}", base_path())
}

/// Absolute URL for a path that already includes the base (output of `with_base` / `localize_path`).
pub fn abs_url(based_path: &str) -> String {
    format!("{}{based_path}", site_url())
}

/// Absolute URL of the site home (the language chooser).
pub fn home_url() -> String {
    abs_url(&with_base("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_base_adds_leading_slash() {
        assert_eq!(
            with_base("data/x.csv"),
            format!("{}/data/x.csv", base_path())
        );
        assert_eq!(with_base("/"), format!("{}/", base_path()));
    }

    #[test]
    fn abs_url_joins_origin() {
        assert_eq!(abs_url("/en/"), format!("{}/en/", site_url()));
        assert!(home_url().starts_with("https://"));
    }
}
