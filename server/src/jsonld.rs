//! Port of src/lib/jsonld.ts: schema.org Dataset markup for the packaged-food table.

use crate::catalog_core::NUTRIENT_KEYS;
use crate::config::{
    abs_url, home_url, with_base, DATA_RETRIEVED, LAST_MODIFIED, PRODUCT_LICENSE_URL, SITE_NAME,
};
use crate::export::Json;
use crate::i18n::{localize_path, t, Lang};

/// The Dataset object, keys in the same order as the TypeScript literal.
pub fn dataset_json_ld(lang: Lang) -> Json {
    let d = t(lang);
    let variables = NUTRIENT_KEYS
        .iter()
        .map(|name| {
            Json::Obj(vec![
                ("@type", "PropertyValue".into()),
                ("name", (*name).into()),
            ])
        })
        .collect();
    Json::Obj(vec![
        ("@context", "https://schema.org".into()),
        ("@type", "Dataset".into()),
        (
            "name",
            format!("{SITE_NAME}: {}", d.catalog.index_meta).into(),
        ),
        ("description", d.catalog.index_description.into()),
        ("url", abs_url(&localize_path(lang, "/products/")).into()),
        ("license", PRODUCT_LICENSE_URL.into()),
        ("isAccessibleForFree", true.into()),
        (
            "creator",
            Json::Obj(vec![
                ("@type", "Organization".into()),
                ("name", SITE_NAME.into()),
                ("url", home_url().into()),
            ]),
        ),
        ("dateModified", LAST_MODIFIED.into()),
        ("temporalCoverage", DATA_RETRIEVED.into()),
        ("inLanguage", lang.code().into()),
        ("variableMeasured", Json::Arr(variables)),
        ("isBasedOn", "https://world.openfoodfacts.org/".into()),
        (
            "distribution",
            Json::Arr(vec![
                Json::Obj(vec![
                    ("@type", "DataDownload".into()),
                    ("encodingFormat", "text/csv".into()),
                    (
                        "contentUrl",
                        abs_url(&with_base("/data/foodscope-products-2026.csv")).into(),
                    ),
                ]),
                Json::Obj(vec![
                    ("@type", "DataDownload".into()),
                    ("encodingFormat", "application/json".into()),
                    (
                        "contentUrl",
                        abs_url(&with_base("/data/foodscope-products-2026.json")).into(),
                    ),
                ]),
            ]),
        ),
    ])
}

/// Compact JSON for a `<script type="application/ld+json">` block. `<` is escaped so the
/// text can never close the tag early.
pub fn json_ld_script(lang: Lang) -> String {
    dataset_json_ld(lang).to_compact().replace('<', "\\u003c")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dataset_has_schema_context_and_language() {
        let text = json_ld_script(Lang::Vi);
        assert!(text.starts_with("{\"@context\":\"https://schema.org\",\"@type\":\"Dataset\""));
        assert!(text.contains("\"inLanguage\":\"vi\""));
        assert!(text.contains("\"name\":\"energy-kj\""));
        assert!(!text.contains('<'));
    }
}
