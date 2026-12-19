//! Product detail (`/{lang}/products/{code}/`): photo, nutrient table, grades and source record.
//! Unknown codes get the 404 page.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::catalog::{get_product, product_name};
use crate::catalog_core::{CatalogProduct, Source, NUTRIENT_KEYS};
use crate::components::{num, NumView};
use crate::i18n::{fill, localize_path, t, Lang};
use crate::layout::{html, Meta, Shell};

/// One row of the nutrient table.
pub struct NutrientRow {
    pub label: &'static str,
    pub value: NumView,
}

#[derive(Template)]
#[template(path = "product.html")]
pub struct ProductPage {
    pub shell: Shell,
    pub name: &'static str,
    pub photo: Option<String>,
    pub per_100: &'static str,
    pub brand: Option<String>,
    pub label_brand: &'static str,
    pub label_group: &'static str,
    pub group_name: &'static str,
    pub label_code: &'static str,
    pub code: String,
    pub quantity: Option<String>,
    pub label_quantity: &'static str,
    pub label_caption: &'static str,
    pub label_title: &'static str,
    pub amount: &'static str,
    pub rows: Vec<NutrientRow>,
    pub show_grades: bool,
    pub nutriscore: Option<String>,
    pub label_nutriscore: &'static str,
    pub nova: Option<u8>,
    pub label_nova: &'static str,
    pub not_our_grade: &'static str,
    /// `data-keep-en` marker on English-only source text, set only in Vietnamese.
    pub keep_en: Option<&'static str>,
    pub label_source: &'static str,
    pub source_href: String,
    pub curated: bool,
    pub label_curated: &'static str,
    pub back_href: String,
    pub back_label: &'static str,
    pub compare_href: String,
    pub compare_label: &'static str,
}

/// The `<title>` text: the detail title, or the bare name when that title runs past 60 UTF-16 units.
fn meta_title(lang: Lang, name: &str) -> String {
    let title = fill(t(lang).catalog.detail_meta, &[("name", name)]);
    if title.encode_utf16().count() > 60 {
        let units: Vec<u16> = name.encode_utf16().take(60).collect();
        String::from_utf16_lossy(&units)
    } else {
        title
    }
}

pub fn build(lang: Lang, product: &'static CatalogProduct) -> ProductPage {
    let d = t(lang);
    let name: &'static str = product_name(product, lang);
    let path = format!("/products/{}/", product.code);
    let meta = Meta::new(
        path.clone(),
        meta_title(lang, name),
        fill(d.catalog.detail_description, &[("name", name)]),
    )
    .crumb(d.nav.products, "/products/")
    .crumb(name, path)
    .current("products");

    let nutriscore = product
        .nutriscore_grade
        .as_deref()
        .filter(|grade| !grade.is_empty())
        .map(str::to_uppercase);
    let nova = product.nova_group.filter(|group| *group != 0);
    let show_grades = nutriscore.is_some() || nova.is_some();
    let rows = NUTRIENT_KEYS
        .iter()
        .map(|&key| NutrientRow {
            label: d.catalog.nutrients.for_key(key).unwrap_or(key),
            value: num(lang, product.nutriment(key), None, 3, false),
        })
        .collect();

    ProductPage {
        shell: Shell::new(lang, meta),
        name,
        photo: product.image_url.clone(),
        per_100: d.per_100,
        brand: product.brands.clone().filter(|brand| !brand.is_empty()),
        label_brand: d.catalog.brand,
        label_group: d.catalog.group,
        group_name: d.catalog.groups.for_group(product.group),
        label_code: d.catalog.code,
        code: product.code.clone(),
        quantity: product
            .quantity
            .clone()
            .filter(|quantity| !quantity.is_empty()),
        label_quantity: d.catalog.quantity,
        label_caption: d.catalog.label_caption,
        label_title: d.catalog.label_title,
        amount: d.catalog.amount,
        rows,
        show_grades,
        nutriscore,
        label_nutriscore: d.catalog.nutriscore,
        nova,
        label_nova: d.catalog.nova,
        not_our_grade: d.catalog.not_our_grade,
        keep_en: (lang == Lang::Vi).then_some("source-title"),
        label_source: d.catalog.source_record,
        source_href: product.source_url.clone(),
        curated: matches!(product.source, Source::Curated),
        label_curated: d.catalog.source_curated,
        back_href: localize_path(lang, "/products/"),
        back_label: d.catalog.back,
        compare_href: localize_path(lang, &format!("/compare/?p={}", product.code)),
        compare_label: d.catalog.compare_this,
    }
}

pub fn render(lang: Lang, product: &'static CatalogProduct) -> Response {
    html(StatusCode::OK, &build(lang, product))
}

pub async fn handler(Path((lang, code)): Path<(String, String)>) -> Response {
    let (Some(lang), Some(product)) = (Lang::parse(&lang), get_product(&code)) else {
        return crate::pages::not_found::render();
    };
    render(lang, product)
}
