//! Search page (`/{lang}/search/`). The server renders the form and the result list shell;
//! `static/search.js` loads the per-language index and filters it in the browser.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::assets;
use crate::config::with_base;
use crate::i18n::{t, Lang};
use crate::layout::{html, Meta, Shell};

#[derive(Template)]
#[template(path = "search.html")]
pub struct SearchPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub lede: &'static str,
    pub no_js: &'static str,
    pub index_url: String,
    pub results: &'static str,
    pub none: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub submit: &'static str,
    pub script_url: String,
}

pub fn build(lang: Lang) -> SearchPage {
    let d = t(lang);
    let s = &d.search;
    let meta = Meta::new("/search/", s.meta_title, s.description)
        .crumb(d.nav.search, "/search/")
        .current("search");
    SearchPage {
        shell: Shell::new(lang, meta),
        heading: s.title,
        lede: s.lede,
        no_js: s.no_js,
        index_url: with_base(&format!("/search-index/{}.json", lang.code())),
        results: s.results,
        none: s.none,
        label: s.label,
        placeholder: s.placeholder,
        submit: s.submit,
        script_url: assets::url(assets::SEARCH_JS_PATH),
    }
}

pub fn render(lang: Lang) -> Response {
    html(StatusCode::OK, &build(lang))
}

pub async fn handler(Path(lang): Path<String>) -> Response {
    match Lang::parse(&lang) {
        Some(lang) => render(lang),
        None => crate::pages::not_found::render(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_url_is_per_language() {
        assert!(build(Lang::En).index_url.ends_with("/search-index/en.json"));
        assert!(build(Lang::Vi).index_url.ends_with("/search-index/vi.json"));
    }
}
