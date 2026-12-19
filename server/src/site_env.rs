//! Port of src/site-env.mjs: deployment settings, CSP and URL normalisation.
//!
//! The Rust server serves the site at the domain root, so the default base
//! path is "" (the Astro build used "/FoodScope_Lab" for GitHub Pages).

pub const DEFAULT_SITE_URL: &str = "https://foodscope.xlabrnd.com";
pub const DEFAULT_BASE: &str = "";
pub const DEFAULT_CONTACT_URL: &str = "https://github.com/quangminh1212/FoodScope_Lab/issues";

/// Content-Security-Policy, sent as the response header.
pub const CSP_DIRECTIVES: [&str; 12] = [
    "default-src 'self'",
    "script-src 'self'",
    "style-src 'self'",
    "img-src 'self' https://images.openfoodfacts.org https://static.openfoodfacts.org https://thmilk.vn",
    "font-src 'self'",
    "connect-src 'self'",
    "manifest-src 'self'",
    "object-src 'none'",
    "base-uri 'self'",
    "form-action 'self'",
    "frame-ancestors 'none'",
    "upgrade-insecure-requests",
];

/// Directives browsers ignore in a <meta http-equiv> CSP (header-only).
const HEADER_ONLY_DIRECTIVES: [&str; 3] = ["frame-ancestors", "report-uri", "sandbox"];

pub const REFERRER_POLICY: &str = "strict-origin-when-cross-origin";

/// Full CSP header value.
pub fn csp_header() -> String {
    CSP_DIRECTIVES.join("; ")
}

/// CSP for a <meta> fallback: header-only directives removed.
pub fn csp_meta() -> String {
    CSP_DIRECTIVES
        .iter()
        .filter(|d| {
            let name = d.split(' ').next().unwrap_or("");
            !HEADER_ONLY_DIRECTIVES.contains(&name)
        })
        .copied()
        .collect::<Vec<_>>()
        .join("; ")
}

/// Resolved deployment settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteEnv {
    /// Origin without a trailing slash, e.g. "https://foodscope.xlabrnd.com".
    pub site_url: String,
    /// "" (root) or "/segment[/segment]" without a trailing slash.
    pub base: String,
    /// Public corrections and contact page.
    pub contact_url: String,
}

/// Normalises a base path to "" (root) or "/segment[/segment]".
pub fn normalize_base(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_matches('/');
    // A drive letter, space or backslash means the shell rewrote the value
    // (Git Bash turns "/FoodScope_Lab" into "C:/Program Files/Git/FoodScope_Lab").
    if trimmed.contains([':', '\\']) || trimmed.chars().any(char::is_whitespace) {
        return Err(format!(
            "BASE_PATH must be a URL path such as /docs, got \"{raw}\""
        ));
    }
    Ok(if trimmed.is_empty() {
        String::new()
    } else {
        format!("/{trimmed}")
    })
}

/// Returns "scheme://host[:port]" for an http(s) URL, lower-cased like `new URL().origin`.
fn origin_of(raw: &str) -> Result<String, String> {
    let (scheme, rest) = raw
        .split_once("://")
        .ok_or_else(|| format!("SITE_URL is not a URL ({raw})"))?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return Err(format!("SITE_URL must be http or https ({raw})"));
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') || authority.chars().any(char::is_whitespace)
    {
        return Err(format!("SITE_URL has no valid host ({raw})"));
    }
    Ok(format!("{scheme}://{}", authority.to_ascii_lowercase()))
}

/// Resolves settings from an environment lookup. Empty values count as unset.
///
/// Reads `SITE_URL`, `BASE_PATH` and `CONTACT_URL`.
pub fn resolve_site_env<F>(get: F) -> Result<SiteEnv, String>
where
    F: Fn(&str) -> Option<String>,
{
    let non_empty = |key: &str| get(key).filter(|v| !v.trim().is_empty());
    let site_url =
        origin_of(&non_empty("SITE_URL").unwrap_or_else(|| DEFAULT_SITE_URL.to_string()))?;
    let base = match get("BASE_PATH") {
        Some(raw) => normalize_base(&raw)?,
        None => normalize_base(DEFAULT_BASE)?,
    };
    let contact_url = non_empty("CONTACT_URL").unwrap_or_else(|| DEFAULT_CONTACT_URL.to_string());
    Ok(SiteEnv {
        site_url,
        base,
        contact_url,
    })
}

/// Returns (scheme, host) for an absolute URL, or None when it does not parse.
fn scheme_and_host(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?;
    if host.is_empty() {
        return None;
    }
    Some((scheme.to_ascii_lowercase(), host.to_ascii_lowercase()))
}

fn is_placeholder_host(host: &str) -> bool {
    ["example", "invalid", "test", "localhost"]
        .iter()
        .any(|p| host == *p || host.ends_with(&format!(".{p}")))
}

/// Release-gate problems for a production build (empty means OK).
pub fn production_problems(env: &SiteEnv) -> Vec<String> {
    let mut problems = Vec::new();
    if let Some((_, host)) = scheme_and_host(&env.site_url) {
        if is_placeholder_host(&host) {
            problems.push(format!(
                "site URL is a placeholder ({}); set SITE_URL",
                env.site_url
            ));
        }
    }
    match scheme_and_host(&env.contact_url) {
        None => problems.push(format!(
            "contact URL is not a URL ({}); set CONTACT_URL",
            env.contact_url
        )),
        Some((scheme, host)) => {
            if scheme != "https" {
                problems.push(format!("contact URL must be https ({})", env.contact_url));
            } else if is_placeholder_host(&host) {
                problems.push(format!(
                    "contact URL is a placeholder ({}); set CONTACT_URL",
                    env.contact_url
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_from<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |k: &str| {
            pairs
                .iter()
                .find(|(key, _)| *key == k)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn defaults_when_unset() {
        let env = resolve_site_env(env_from(&[])).expect("defaults are valid");
        assert_eq!(env.site_url, "https://foodscope.xlabrnd.com");
        assert_eq!(env.base, "");
        assert_eq!(env.contact_url, DEFAULT_CONTACT_URL);
    }

    #[test]
    fn empty_values_fall_back_to_defaults() {
        let env =
            resolve_site_env(env_from(&[("SITE_URL", "  "), ("CONTACT_URL", "")])).expect("valid");
        assert_eq!(env.site_url, DEFAULT_SITE_URL);
        assert_eq!(env.contact_url, DEFAULT_CONTACT_URL);
    }

    #[test]
    fn overrides_apply_and_origin_is_normalised() {
        let env = resolve_site_env(env_from(&[
            ("SITE_URL", "https://Example.org/some/path/"),
            ("BASE_PATH", "/docs/"),
            ("CONTACT_URL", "https://example.org/issues"),
        ]))
        .expect("valid");
        assert_eq!(env.site_url, "https://example.org");
        assert_eq!(env.base, "/docs");
        assert_eq!(env.contact_url, "https://example.org/issues");
    }

    #[test]
    fn normalize_base_cases() {
        assert_eq!(normalize_base("/").expect("ok"), "");
        assert_eq!(normalize_base("//a/b//").expect("ok"), "/a/b");
        assert_eq!(normalize_base("").expect("ok"), "");
        assert!(normalize_base("/C:/Program Files/Git/FoodScope_Lab").is_err());
        assert!(normalize_base("a b").is_err());
        assert!(normalize_base("\\FoodScope_Lab").is_err());
    }

    #[test]
    fn rejects_non_http_site_url() {
        assert!(resolve_site_env(env_from(&[("SITE_URL", "ftp://x.org")])).is_err());
        assert!(resolve_site_env(env_from(&[("SITE_URL", "not a url")])).is_err());
    }

    #[test]
    fn production_problems_flag_placeholders_and_http() {
        let bad = SiteEnv {
            site_url: "https://site.example".into(),
            base: String::new(),
            contact_url: "http://localhost/issues".into(),
        };
        // An http contact URL is reported as a scheme problem only, so the placeholder check
        // does not run on it: two problems in total.
        let problems = production_problems(&bad);
        assert_eq!(problems.len(), 2, "{problems:?}");
        let placeholder_contact = SiteEnv {
            site_url: "https://foodscope.xlabrnd.com".into(),
            base: String::new(),
            contact_url: "https://localhost/issues".into(),
        };
        assert_eq!(production_problems(&placeholder_contact).len(), 1);
        let good = SiteEnv {
            site_url: "https://foodscope.xlabrnd.com".into(),
            base: String::new(),
            contact_url: DEFAULT_CONTACT_URL.into(),
        };
        assert!(production_problems(&good).is_empty());
    }

    #[test]
    fn csp_meta_drops_header_only_directives() {
        let meta = csp_meta();
        assert!(!meta.contains("frame-ancestors"));
        assert!(meta.contains("script-src 'self'"));
        assert!(csp_header().contains("frame-ancestors 'none'"));
    }
}
