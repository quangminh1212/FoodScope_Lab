//! 404 page. Served for unknown routes, unknown languages and unknown product codes.
//!
//! The page has no stable URL, so it is not indexable and carries no breadcrumb. The Vietnamese
//! message is always shown next to the English one, whichever language was requested.

use askama::Template;
use axum::http::StatusCode;
use axum::response::Response;

use crate::i18n::{localize_path, t, Lang};
use crate::layout::{html, Meta, Shell};

#[derive(Template)]
#[template(path = "not_found.html")]
pub struct NotFoundPage {
    pub shell: Shell,
    pub title: &'static str,
    pub body: &'static str,
    pub home: &'static str,
    pub vi_title: &'static str,
    pub vi_body: &'static str,
    pub vi_home: &'static str,
    pub vi_home_href: String,
}

pub fn render() -> Response {
    let en = &t(Lang::En).not_found;
    let vi = &t(Lang::Vi).not_found;
    let meta = Meta::new("/", en.title, en.body).not_indexed();
    let page = NotFoundPage {
        shell: Shell::new(Lang::En, meta),
        title: en.title,
        body: en.body,
        home: en.home,
        vi_title: vi.title,
        vi_body: vi.body,
        vi_home: vi.home,
        vi_home_href: localize_path(Lang::Vi, "/"),
    };
    html(StatusCode::NOT_FOUND, &page)
}
