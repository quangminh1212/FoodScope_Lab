//! Machine-readable outputs: robots.txt, sitemap.xml, the product CSV and JSON, the retail
//! category JSON and the per-language search index. Each generated body is built once, on first use.

use std::sync::LazyLock;

use axum::extract::Path;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;

use crate::catalog::{product_name, PRODUCTS};
use crate::catalog_core::{product_rows, products_to_csv};
use crate::config::{
    abs_url, with_base, DATA_RETRIEVED, LAST_MODIFIED, PRODUCT_LICENSE_NAME, PRODUCT_LICENSE_URL,
    SITE_NAME,
};
use crate::data::VIETNAM_RETAIL_FOOD_MARKET;
use crate::export::Json;
use crate::i18n::{localize_path, t, Lang, LANGS};
use crate::pages::not_found;
use crate::routes::neutral_page_paths;

const TEXT_PLAIN: &str = "text/plain; charset=utf-8";
const XML: &str = "application/xml; charset=utf-8";
const CSV: &str = "text/csv; charset=utf-8";
const JSON: &str = "application/json; charset=utf-8";

/// The retail category data as the site publishes it: the validated record, pretty-printed the way
/// `JSON.stringify(value, null, 2) + "\n"` does. Key order follows the struct fields, which follow the file.
static RETAIL_JSON: LazyLock<String> = LazyLock::new(|| {
    let body = serde_json::to_string_pretty(&*VIETNAM_RETAIL_FOOD_MARKET).unwrap_or_else(|e| {
        panic!("FoodScope data cannot be serialized: retail-food-categories-vn.json: {e}")
    });
    format!("{body}\n")
});

static ROBOTS: LazyLock<String> = LazyLock::new(|| {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}\n",
        abs_url(&with_base("/sitemap.xml"))
    )
});
static SITEMAP: LazyLock<String> = LazyLock::new(build_sitemap);
static PRODUCTS_CSV: LazyLock<String> = LazyLock::new(|| products_to_csv(&PRODUCTS));
static PRODUCTS_JSON: LazyLock<String> = LazyLock::new(build_products_json);
/// Index 0 is English, index 1 is Vietnamese.
static SEARCH_INDEX: [LazyLock<String>; 2] = [
    LazyLock::new(|| build_search_index(Lang::En)),
    LazyLock::new(|| build_search_index(Lang::Vi)),
];

fn build_sitemap() -> String {
    let mut urls = Vec::new();
    for path in neutral_page_paths() {
        for lang in LANGS {
            let mut url = format!(
                "  <url>\n    <loc>{}</loc>\n    <lastmod>{LAST_MODIFIED}</lastmod>\n",
                abs_url(&localize_path(lang, &path))
            );
            for alt in LANGS {
                url.push_str(&format!(
                    "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>\n",
                    alt.code(),
                    abs_url(&localize_path(alt, &path))
                ));
            }
            url.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>\n  </url>",
                abs_url(&localize_path(Lang::En, &path))
            ));
            urls.push(url);
        }
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n{}\n</urlset>\n",
        urls.join("\n")
    )
}

fn build_products_json() -> String {
    let records: Vec<Json> = product_rows(&PRODUCTS).into_iter().map(Json::Obj).collect();
    let doc = Json::Obj(vec![
        (
            "name",
            Json::Str(format!("{SITE_NAME} Vietnam packaged-food nutrients")),
        ),
        (
            "license",
            Json::Obj(vec![
                ("name", Json::from(PRODUCT_LICENSE_NAME)),
                ("url", Json::from(PRODUCT_LICENSE_URL)),
            ]),
        ),
        ("date_modified", Json::from(LAST_MODIFIED)),
        ("retrieved", Json::from(DATA_RETRIEVED)),
        (
            "basis",
            Json::from("per 100 g as published. Empty values were not reported and are not zero."),
        ),
        ("records", Json::Arr(records)),
    ]);
    format!("{}\n", doc.to_pretty())
}

/// One search entry per product: kind, display name, searchable text, URL and optional image.
fn build_search_index(lang: Lang) -> String {
    let kind = t(lang).search.kinds.product;
    let entries: Vec<Json> = PRODUCTS
        .iter()
        .map(|p| {
            let words: Vec<&str> = [
                Some(p.name.as_str()),
                p.name_vi.as_deref(),
                p.brands.as_deref(),
                Some(p.code.as_str()),
            ]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect();
            let url = localize_path(lang, &format!("/products/{}/", p.code));
            let mut entry: Vec<(&'static str, Json)> = vec![
                ("k", Json::from(kind)),
                ("t", Json::from(product_name(p, lang))),
                ("x", Json::from(words.join(" ").as_str())),
                ("u", Json::from(url.as_str())),
            ];
            if let Some(src) = p.image_url.as_deref() {
                entry.push(("i", Json::from(src)));
            }
            Json::Obj(entry)
        })
        .collect();
    Json::Arr(entries).to_compact()
}

fn plain(content_type: &'static str, body: &'static str) -> Response {
    ([(header::CONTENT_TYPE, content_type)], body).into_response()
}

async fn robots() -> Response {
    plain(TEXT_PLAIN, ROBOTS.as_str())
}

async fn sitemap() -> Response {
    plain(XML, SITEMAP.as_str())
}

async fn products_csv() -> Response {
    plain(CSV, PRODUCTS_CSV.as_str())
}

async fn products_json() -> Response {
    plain(JSON, PRODUCTS_JSON.as_str())
}

async fn retail_json() -> Response {
    plain(JSON, RETAIL_JSON.as_str())
}

async fn search_index(Path(file): Path<String>) -> Response {
    let Some(code) = file.strip_suffix(".json") else {
        return not_found::render();
    };
    let Some(lang) = Lang::parse(code) else {
        return not_found::render();
    };
    let body = match lang {
        Lang::En => SEARCH_INDEX[0].as_str(),
        Lang::Vi => SEARCH_INDEX[1].as_str(),
    };
    plain(JSON, body)
}

/// Builds every generated body now, so that a failure stops startup rather than a request.
pub fn init() {
    LazyLock::force(&RETAIL_JSON);
    LazyLock::force(&ROBOTS);
    LazyLock::force(&SITEMAP);
    LazyLock::force(&PRODUCTS_CSV);
    LazyLock::force(&PRODUCTS_JSON);
    LazyLock::force(&SEARCH_INDEX[0]);
    LazyLock::force(&SEARCH_INDEX[1]);
}

/// Routes for the generated feeds and data files.
pub fn routes() -> Router {
    Router::new()
        .route("/robots.txt", get(robots))
        .route("/sitemap.xml", get(sitemap))
        .route("/data/foodscope-products-2026.csv", get(products_csv))
        .route("/data/foodscope-products-2026.json", get(products_json))
        .route("/data/retail-food-categories-vn.json", get(retail_json))
        .route("/search-index/{file}", get(search_index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products_csv_has_a_bom_and_one_line_per_product() {
        assert!(PRODUCTS_CSV.starts_with('\u{feff}'));
        assert!(PRODUCTS_CSV.matches("\r\n").count() > PRODUCTS.len());
    }

    #[test]
    fn sitemap_lists_every_page_in_both_languages() {
        let pages = neutral_page_paths().len();
        assert_eq!(SITEMAP.matches("<url>").count(), 2 * pages);
        assert!(SITEMAP.contains("/vi/about/</loc>"));
        assert!(SITEMAP.contains("hreflang=\"x-default\""));
    }

    #[test]
    fn search_index_has_one_entry_per_product() {
        for slot in &SEARCH_INDEX {
            let value: serde_json::Value = serde_json::from_str(slot.as_str()).unwrap();
            assert_eq!(value.as_array().map(Vec::len), Some(PRODUCTS.len()));
        }
    }

    #[test]
    fn json_feeds_parse_and_robots_points_at_the_sitemap() {
        let products: serde_json::Value = serde_json::from_str(PRODUCTS_JSON.as_str()).unwrap();
        assert_eq!(
            products["records"].as_array().map(Vec::len),
            Some(PRODUCTS.len())
        );
        assert!(serde_json::from_str::<serde_json::Value>(RETAIL_JSON.as_str()).is_ok());
        assert!(ROBOTS.contains("Sitemap: "));
        assert!(ROBOTS.contains("/sitemap.xml"));
    }

    #[test]
    fn retail_json_is_pretty_printed_in_file_key_order() {
        assert!(RETAIL_JSON.starts_with("{\n  \"country_code\": \"VN\",\n  \"snapshot_date\": "));
        assert!(RETAIL_JSON.ends_with("    }\n  ]\n}\n"));
    }
}
