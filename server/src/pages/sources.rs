//! Sources page (`/{lang}/sources/`): where the numbers come from, and the hand-checked rows.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::catalog::{product_name, PRODUCTS};
use crate::catalog_core::Source;
use crate::config::DATA_RETRIEVED;
use crate::format::fmt_date;
use crate::i18n::{fill, localize_path, t, Lang};
use crate::layout::{html, Meta, Shell};

/// One hand-checked product: its page, its name, and the publisher page its numbers came from.
pub struct CuratedRow {
    pub href: String,
    pub name: String,
    pub source_url: String,
}

#[derive(Template)]
#[template(path = "sources.html")]
pub struct SourcesPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub lede: &'static str,
    /// `data-keep-en` on the English source names, set on Vietnamese pages only.
    pub keep_en: Option<&'static str>,
    pub off_text: String,
    pub curated_text: &'static str,
    pub caption: &'static str,
    pub col_name: &'static str,
    pub col_record: &'static str,
    pub rows: Vec<CuratedRow>,
}

pub fn build(lang: Lang) -> SourcesPage {
    let d = t(lang);
    let c = &d.catalog;
    let meta = Meta::new("/sources/", c.sources_meta, c.sources_description)
        .crumb(d.nav.sources, "/sources/")
        .current("sources");
    let retrieved = fmt_date(DATA_RETRIEVED, lang);
    let rows = PRODUCTS
        .iter()
        .filter(|p| p.source == Source::Curated)
        .map(|p| CuratedRow {
            href: localize_path(lang, &format!("/products/{}/", p.code)),
            name: product_name(p, lang).to_string(),
            source_url: p.source_url.clone(),
        })
        .collect();
    SourcesPage {
        shell: Shell::new(lang, meta),
        heading: c.sources_title,
        lede: c.sources_lede,
        keep_en: (lang == Lang::Vi).then_some("source-title"),
        off_text: fill(c.sources_off, &[("date", retrieved.as_str())]),
        curated_text: c.sources_curated,
        caption: c.source_curated,
        col_name: c.col_name,
        col_record: c.source_record,
        rows,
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
    fn lists_only_curated_products() {
        let page = build(Lang::En);
        let curated = PRODUCTS
            .iter()
            .filter(|p| p.source == Source::Curated)
            .count();
        assert_eq!(page.rows.len(), curated);
        assert!(page.off_text.contains("November 22, 2026"));
    }
}
