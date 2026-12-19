//! Compare page (`/{lang}/compare/`). Up to four products side by side. The server renders the
//! form and the product datalist; `static/compare.js` loads the public JSON file and builds the
//! table in the browser.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::assets;
use crate::catalog::{product_name, PRODUCTS};
use crate::catalog_core::NUTRIENT_KEYS;
use crate::config::with_base;
use crate::export::Json;
use crate::i18n::{localize_path, t, Lang};
use crate::layout::{html, Meta, Shell};

/// One option of the product datalist: the name to type, and the record id shown beside it.
pub struct NameOption {
    pub value: String,
    pub code: String,
}

#[derive(Template)]
#[template(path = "compare.html")]
pub struct ComparePage {
    pub shell: Shell,
    pub lang_code: &'static str,
    pub heading: &'static str,
    pub lede: &'static str,
    pub no_js: &'static str,
    pub products_href: String,
    pub products_label: &'static str,
    pub data_url: String,
    pub labels_json: String,
    pub caption: &'static str,
    pub attribute: &'static str,
    pub limit: &'static str,
    pub missing: &'static str,
    pub selected: &'static str,
    pub label: &'static str,
    pub add: &'static str,
    pub clear: &'static str,
    pub names: Vec<NameOption>,
    pub script_url: String,
}

/// `JSON.stringify` of the nutrient labels, keyed by nutrient id in catalog order.
pub fn labels_json(lang: Lang) -> String {
    let labels = &t(lang).catalog.nutrients;
    let pairs = NUTRIENT_KEYS
        .iter()
        .filter_map(|key| {
            labels
                .for_key(key)
                .map(|label| (*key, Json::Str(label.to_string())))
        })
        .collect();
    Json::Obj(pairs).to_compact()
}

pub fn build(lang: Lang) -> ComparePage {
    let d = t(lang);
    let c = &d.catalog;
    let meta = Meta::new("/compare/", c.compare_meta, c.compare_description)
        .crumb(d.nav.compare, "/compare/")
        .current("compare");
    ComparePage {
        shell: Shell::new(lang, meta),
        lang_code: lang.code(),
        heading: c.compare_title,
        lede: c.compare_lede,
        no_js: c.compare_no_js,
        products_href: localize_path(lang, "/products/"),
        products_label: d.home.cta_table,
        data_url: with_base("/data/foodscope-products-2026.json"),
        labels_json: labels_json(lang),
        caption: c.compare_caption,
        attribute: c.compare_attribute,
        limit: c.compare_limit,
        missing: c.compare_missing,
        selected: c.compare_selected,
        label: c.compare_label,
        add: c.compare_add,
        clear: c.compare_clear,
        names: PRODUCTS
            .iter()
            .map(|p| NameOption {
                value: product_name(p, lang).to_string(),
                code: p.code.clone(),
            })
            .collect(),
        script_url: assets::url(assets::COMPARE_JS_PATH),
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
    fn labels_are_a_json_object_with_every_nutrient() {
        let text = labels_json(Lang::En);
        assert!(text.starts_with("{\"energy-kj\":\"Energy (kJ)\""), "{text}");
        let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
        assert_eq!(
            value.as_object().map(|o| o.len()),
            Some(NUTRIENT_KEYS.len())
        );
    }

    #[test]
    fn datalist_offers_every_product_by_name() {
        let page = build(Lang::Vi);
        assert_eq!(page.names.len(), PRODUCTS.len());
        assert!(page
            .names
            .iter()
            .all(|n| !n.value.is_empty() && !n.code.is_empty()));
    }
}
