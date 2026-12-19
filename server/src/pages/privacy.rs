//! Privacy page (`/{lang}/privacy/`). Each section's text may contain `{contact}` tokens, which
//! `components::contact_chunks` turns into links.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::components::{contact_chunks, Chunk};
use crate::i18n::{t, Lang};
use crate::layout::{html, Meta, Shell};

/// One section: its heading and its paragraph, split into text and links.
pub struct SectionView {
    pub heading: &'static str,
    pub chunks: Vec<Chunk>,
}

#[derive(Template)]
#[template(path = "privacy.html")]
pub struct PrivacyPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub updated_label: &'static str,
    pub sections: Vec<SectionView>,
}

pub fn build(lang: Lang) -> PrivacyPage {
    let d = t(lang);
    let p = &d.privacy;
    let meta =
        Meta::new("/privacy/", p.meta_title, p.description).crumb(d.nav.privacy, "/privacy/");
    PrivacyPage {
        shell: Shell::new(lang, meta),
        heading: p.title,
        updated_label: d.footer.updated,
        sections: p
            .sections
            .iter()
            .map(|s| SectionView {
                heading: s.h,
                chunks: contact_chunks(s.p),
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
    fn contact_tokens_become_links() {
        let page = build(Lang::En);
        assert!(page
            .sections
            .iter()
            .any(|s| s.chunks.iter().any(|c| c.link)));
    }
}
