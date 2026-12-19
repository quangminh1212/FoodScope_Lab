//! Product catalog list (`/{lang}/products/`): filter and sort controls, the full table and downloads.
//! The table is rendered in name order; `static/product-table.js` adds sorting and filtering.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::assets;
use crate::catalog::PRODUCTS;
use crate::catalog_core::GROUP_IDS;
use crate::components::{product_table, ProductTable};
use crate::i18n::{t, Lang};
use crate::jsonld::dataset_json_ld;
use crate::layout::{html, Meta, Shell};

/// One option of the group filter.
pub struct GroupOption {
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(Template)]
#[template(path = "products.html")]
pub struct ProductsPage {
    pub shell: Shell,
    pub groups: Vec<GroupOption>,
    pub table: ProductTable,
    pub product_js: String,
}

pub fn build(lang: Lang) -> ProductsPage {
    let d = t(lang);
    let groups = GROUP_IDS
        .into_iter()
        .filter(|id| PRODUCTS.iter().any(|p| p.group == *id))
        .map(|id| GroupOption {
            id,
            label: d.catalog.groups.for_group(id),
        })
        .collect();
    let table = product_table(lang, PRODUCTS.iter(), "product-table", d.catalog.caption);
    let meta = Meta::new(
        "/products/",
        d.catalog.index_meta,
        d.catalog.index_description,
    )
    .crumb(d.nav.products, "/products/")
    .current("products")
    .with_json_ld(dataset_json_ld(lang));
    ProductsPage {
        shell: Shell::new(lang, meta),
        groups,
        table,
        product_js: assets::url(assets::PRODUCT_JS_PATH),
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
