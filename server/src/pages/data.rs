//! Data downloads page (`/{lang}/data/`): the CSV and JSON files, their licences, and the
//! Dataset JSON-LD that describes them.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::config::{
    abs_url, with_base, DATASET_SLUG, PRODUCT_LICENSE_NAME, PRODUCT_LICENSE_URL, SITE_NAME,
};
use crate::i18n::{localize_path, t, Lang};
use crate::jsonld::dataset_json_ld;
use crate::layout::{html, Meta, Shell};

#[derive(Template)]
#[template(path = "data.html")]
pub struct DataPage {
    pub shell: Shell,
    pub heading: &'static str,
    pub lede: &'static str,
    pub csv_text: &'static str,
    pub csv_href: String,
    pub csv_file: String,
    pub json_text: &'static str,
    pub json_href: String,
    pub json_file: String,
    pub licence_text: &'static str,
    pub licence_url: &'static str,
    pub licence_name: &'static str,
    /// `data-keep-en` on the English licence name, set on Vietnamese pages only.
    pub keep_en: Option<&'static str>,
    pub site_name: &'static str,
    pub self_url: String,
}

pub fn build(lang: Lang) -> DataPage {
    let d = t(lang);
    let c = &d.catalog;
    let meta = Meta::new("/data/", c.data_meta, c.data_description)
        .crumb(d.nav.data, "/data/")
        .with_json_ld(dataset_json_ld(lang));
    let csv_file = format!("{DATASET_SLUG}.csv");
    let json_file = format!("{DATASET_SLUG}.json");
    DataPage {
        shell: Shell::new(lang, meta),
        heading: c.data_title,
        lede: c.data_lede,
        csv_text: c.data_csv,
        csv_href: with_base(&format!("/data/{csv_file}")),
        csv_file,
        json_text: c.data_json,
        json_href: with_base(&format!("/data/{json_file}")),
        json_file,
        licence_text: c.data_licence,
        licence_url: PRODUCT_LICENSE_URL,
        licence_name: PRODUCT_LICENSE_NAME,
        keep_en: (lang == Lang::Vi).then_some("source-title"),
        site_name: SITE_NAME,
        self_url: abs_url(&localize_path(lang, "/data/")),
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
    fn downloads_point_at_the_published_files() {
        let page = build(Lang::En);
        assert_eq!(page.csv_href, "/data/foodscope-products-2026.csv");
        assert_eq!(page.json_file, "foodscope-products-2026.json");
        assert!(page.self_url.ends_with("/en/data/"));
    }
}
