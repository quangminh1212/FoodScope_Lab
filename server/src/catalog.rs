//! Port of src/lib/catalog.ts: the packaged-food table, merged and validated once at startup
//! from the embedded JSON files.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::Value;

use crate::catalog_core::{merge_catalog, CatalogProduct};
use crate::i18n::Lang;

const OFF_JSON: &str = include_str!("../../src/data/products-off.json");
const CURATED_JSON: &str = include_str!("../../src/data/products-curated.json");
const IMAGES_JSON: &str = include_str!("../../src/data/product-images.json");

fn parse_file(name: &str, raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or_else(|e| panic!("FoodScope data is invalid: {name}: {e}"))
}

/// The `products` array of a source file; empty when the key is absent.
fn product_rows_of(doc: &Value) -> &[Value] {
    doc.get("products")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// Every product, merged and sorted by name. Invalid embedded data panics at startup.
pub static PRODUCTS: LazyLock<Vec<CatalogProduct>> = LazyLock::new(|| {
    let off = parse_file("products-off.json", OFF_JSON);
    let curated = parse_file("products-curated.json", CURATED_JSON);
    let images = parse_file("product-images.json", IMAGES_JSON);
    let images = images
        .get("images")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    merge_catalog(product_rows_of(&off), product_rows_of(&curated), &images)
        .unwrap_or_else(|e| panic!("FoodScope data is invalid: {e}"))
});

/// Lookup by record id.
pub static PRODUCT_BY_CODE: LazyLock<HashMap<&'static str, &'static CatalogProduct>> =
    LazyLock::new(|| PRODUCTS.iter().map(|p| (p.code.as_str(), p)).collect());

/// The product with this record id, if it exists.
pub fn get_product(code: &str) -> Option<&'static CatalogProduct> {
    PRODUCT_BY_CODE.get(code).copied()
}

/// The name in the requested language: the Vietnamese name on /vi/ pages when one exists.
pub fn product_name(product: &CatalogProduct, lang: Lang) -> &str {
    match (lang, &product.name_vi) {
        (Lang::Vi, Some(vi)) => vi,
        _ => &product.name,
    }
}

/// Forces the catalog so that invalid data panics at startup.
pub fn init() {
    LazyLock::force(&PRODUCTS);
    LazyLock::force(&PRODUCT_BY_CODE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog_core::{rank_by, Source};

    #[test]
    fn published_table_has_unique_https_rows_and_ranks() {
        let rows = PRODUCTS.as_slice();
        assert!(rows.len() > 100, "only {} rows", rows.len());
        assert_eq!(
            PRODUCT_BY_CODE.len(),
            rows.len(),
            "record ids must be unique"
        );
        assert!(rows.iter().all(|r| r.source_url.starts_with("https://")));
        assert!(rows.iter().any(|r| r.source == Source::Curated));
        assert!(rows.iter().all(|r| r.image_url.as_deref().is_none_or(|u| {
            u.starts_with("https://images.openfoodfacts.org/")
                || u.starts_with("https://static.openfoodfacts.org/")
                || u.starts_with("https://thmilk.vn/wp-content/uploads/")
        })));
        let lowest = rank_by(rows, "sugars", false);
        let first = lowest
            .first()
            .and_then(|p| p.nutriment("sugars"))
            .unwrap_or(0.0);
        let second = lowest
            .get(1)
            .and_then(|p| p.nutriment("sugars"))
            .unwrap_or(0.0);
        assert!(first <= second);
    }

    #[test]
    fn product_name_prefers_vietnamese_on_vi_pages() {
        let rows = PRODUCTS.as_slice();
        let with_vi = rows
            .iter()
            .find(|r| r.name_vi.is_some())
            .expect("a row with a Vietnamese name");
        assert_eq!(
            product_name(with_vi, Lang::Vi),
            with_vi.name_vi.as_deref().unwrap_or_default()
        );
        assert_eq!(product_name(with_vi, Lang::En), with_vi.name);
    }

    #[test]
    fn get_product_is_none_for_unknown_codes() {
        assert!(get_product("does-not-exist").is_none());
        let first = PRODUCTS.first().expect("catalog not empty");
        assert_eq!(
            get_product(&first.code).map(|p| p.code.as_str()),
            Some(first.code.as_str())
        );
    }
}
