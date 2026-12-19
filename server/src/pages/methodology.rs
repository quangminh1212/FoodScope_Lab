//! Methodology page (`/{lang}/methodology/`): how the table is built and how products are ranked.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::i18n::{t, Lang};
use crate::layout::{html, Meta, Shell};

#[derive(Template)]
#[template(path = "methodology.html")]
pub struct MethodologyPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub lede: &'static str,
    pub paragraphs: &'static [&'static str],
}

pub fn build(lang: Lang) -> MethodologyPage {
    let d = t(lang);
    let c = &d.catalog;
    let meta = Meta::new("/methodology/", c.method_meta, c.method_description)
        .crumb(d.nav.methodology, "/methodology/")
        .current("methodology");
    MethodologyPage {
        shell: Shell::new(lang, meta),
        heading: c.method_title,
        lede: c.method_lede,
        paragraphs: c.method,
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
    fn has_paragraphs_in_both_languages() {
        assert!(!build(Lang::En).paragraphs.is_empty());
        assert_eq!(
            build(Lang::En).paragraphs.len(),
            build(Lang::Vi).paragraphs.len()
        );
    }
}
