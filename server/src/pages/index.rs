//! Language chooser at the site root (`/`). This is a standalone page: it has no shared shell,
//! no header or footer, and no hreflang, because `/en/` and `/vi/` do not link back to it.

use askama::Template;
use axum::http::StatusCode;
use axum::response::Response;

use crate::assets;
use crate::config::{abs_url, SITE_NAME};
use crate::i18n::{localize_path, t, Lang};
use crate::layout::{html, CSP_META};
use crate::site_env::REFERRER_POLICY;

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage {
    pub csp_meta: &'static str,
    pub site_name: &'static str,
    pub description: &'static str,
    pub canonical: String,
    pub en_home: String,
    pub en_label: String,
    pub vi_home: String,
    pub vi_label: String,
    pub referrer: &'static str,
    pub logo_url: String,
    pub theme_init_url: String,
    pub css_url: String,
}

pub fn build() -> IndexPage {
    let en = t(Lang::En);
    let vi = t(Lang::Vi);
    let en_home = localize_path(Lang::En, "/");
    IndexPage {
        csp_meta: CSP_META.as_str(),
        site_name: SITE_NAME,
        description: en.home.description,
        canonical: abs_url(&en_home),
        en_home,
        en_label: format!("English: {}", en.nav.home),
        vi_home: localize_path(Lang::Vi, "/"),
        vi_label: format!("Tiếng Việt: {}", vi.nav.home),
        referrer: REFERRER_POLICY,
        logo_url: assets::url("/logo.png"),
        theme_init_url: assets::url("/theme-init.js"),
        css_url: assets::url("/app.css"),
    }
}

pub fn render() -> Response {
    html(StatusCode::OK, &build())
}

pub async fn handler() -> Response {
    render()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_both_languages_and_points_canonical_at_english() {
        let page = build();
        assert!(page.canonical.ends_with("/en/"));
        assert_eq!(page.vi_home, localize_path(Lang::Vi, "/"));
        assert!(page.en_label.starts_with("English: "));
    }
}
