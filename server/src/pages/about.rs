//! About and corrections page (`/{lang}/about/`).
//!
//! This is the worked example for the page porters. The pattern is:
//! 1. A template struct with a `shell: Shell` field, plus the page's own precomputed fields.
//! 2. A `build(lang)` function that fills the struct from `t(lang)` and the view-model helpers.
//! 3. `render(lang)` wraps it in `layout::html`, and `handler` parses the `{lang}` route segment.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::components::{contact_chunks, Chunk};
use crate::format::fmt_date;
use crate::i18n::{t, Lang};
use crate::layout::{html, Meta, Shell};

/// One changelog entry, with its ISO date for `datetime` and the formatted date for display.
pub struct ChangeRow {
    pub date_iso: &'static str,
    pub date_text: String,
    pub text: &'static str,
}

#[derive(Template)]
#[template(path = "about.html")]
pub struct AboutPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub independence_title: &'static str,
    pub independence: &'static str,
    pub corrections_title: &'static str,
    /// The corrections paragraph, split at `{contact}` into text and links.
    pub corrections: Vec<Chunk>,
    pub changelog_title: &'static str,
    pub changelog: Vec<ChangeRow>,
}

pub fn build(lang: Lang) -> AboutPage {
    let d = t(lang);
    let a = &d.about;
    let meta = Meta::new("/about/", a.meta_title, a.description).crumb(d.nav.about, "/about/");
    AboutPage {
        shell: Shell::new(lang, meta),
        heading: a.title,
        independence_title: a.independence_title,
        independence: a.independence,
        corrections_title: a.corrections_title,
        corrections: contact_chunks(a.corrections),
        changelog_title: a.changelog_title,
        changelog: a
            .changelog
            .iter()
            .map(|entry| ChangeRow {
                date_iso: entry.date,
                date_text: fmt_date(entry.date, lang),
                text: entry.text,
            })
            .collect(),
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
    fn corrections_link_to_the_contact_url() {
        let page = build(Lang::En);
        assert!(page
            .corrections
            .iter()
            .any(|c| c.link && c.text == "GitHub Issues"));
    }

    #[test]
    fn changelog_dates_are_formatted_per_language() {
        let en = build(Lang::En);
        let vi = build(Lang::Vi);
        assert_eq!(en.changelog[0].date_iso, "2026-11-22");
        assert_eq!(en.changelog[0].date_text, "November 22, 2026");
        assert_ne!(en.changelog[0].date_text, vi.changelog[0].date_text);
    }
}
