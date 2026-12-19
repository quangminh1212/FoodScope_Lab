//! Disclaimer page (`/{lang}/disclaimer/`).

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::i18n::{t, Lang};
use crate::layout::{html, Meta, Shell};

#[derive(Template)]
#[template(path = "disclaimer.html")]
pub struct DisclaimerPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub paragraphs: &'static [&'static str],
    pub methodology_label: &'static str,
}

pub fn build(lang: Lang) -> DisclaimerPage {
    let d = t(lang);
    let x = &d.disclaimer;
    let meta = Meta::new("/disclaimer/", x.meta_title, x.description)
        .crumb(d.nav.disclaimer, "/disclaimer/");
    DisclaimerPage {
        shell: Shell::new(lang, meta),
        heading: x.title,
        paragraphs: x.paragraphs,
        methodology_label: d.nav.methodology,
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
