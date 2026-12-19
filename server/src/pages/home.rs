//! Home page (`/{lang}/`): hero, search, side cards, a photo grid and four rank boards.
//! Every list is computed from the embedded catalog when the page is requested.

use askama::Template;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::Response;

use crate::catalog::{product_name, PRODUCTS};
use crate::catalog_core::{rank_by, CatalogProduct, Source, GROUP_IDS};
use crate::components::{num, NumView};
use crate::config::{abs_url, home_url, with_base, DATE_PUBLISHED, LAST_MODIFIED, SITE_NAME};
use crate::export::Json;
use crate::format::fmt_date;
use crate::i18n::{fill, localize_path, t, Lang};
use crate::layout::{html, Meta, Shell};

/// One card in the photo grid. `kcal` follows the brand when the product reports energy.
pub struct Featured {
    pub href: String,
    pub image: String,
    pub name: String,
    pub brand_or_group: String,
    pub kcal: Option<NumView>,
}

/// One row of a rank board.
pub struct RankItem {
    pub href: String,
    pub image: Option<String>,
    pub name: String,
    pub value: NumView,
}

/// A ranked list of the five best products for one nutrient.
pub struct RankBoard {
    pub key: &'static str,
    pub title: String,
    pub items: Vec<RankItem>,
}

/// A side-navigation link to a food group, with its product count.
pub struct GroupLink {
    pub href: String,
    pub label: &'static str,
    pub count: usize,
}

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage {
    pub shell: Shell,
    pub logo_src: String,
    pub lede: String,
    pub date_published: String,
    pub date_published_iso: &'static str,
    pub date_modified: String,
    pub search_href: String,
    pub products_href: String,
    pub compare_href: String,
    pub disclaimer_href: String,
    pub about_href: String,
    pub groups: Vec<GroupLink>,
    pub product_count: usize,
    pub group_count: usize,
    pub curated_count: usize,
    pub featured: Vec<Featured>,
    pub boards: Vec<RankBoard>,
}

fn website_json_ld(lang: Lang) -> Json {
    Json::Obj(vec![
        ("@context", Json::Str("https://schema.org".to_string())),
        ("@type", Json::Str("WebSite".to_string())),
        ("name", Json::Str(SITE_NAME.to_string())),
        ("url", Json::Str(abs_url(&localize_path(lang, "/")))),
        ("inLanguage", Json::Str(lang.code().to_string())),
        (
            "description",
            Json::Str(t(lang).home.description.to_string()),
        ),
    ])
}

fn organization_json_ld() -> Json {
    Json::Obj(vec![
        ("@context", Json::Str("https://schema.org".to_string())),
        ("@type", Json::Str("Organization".to_string())),
        ("name", Json::Str(SITE_NAME.to_string())),
        ("url", Json::Str(home_url())),
        ("logo", Json::Str(abs_url(&with_base("/logo.png")))),
    ])
}

fn featured_view(lang: Lang, p: &CatalogProduct) -> Option<Featured> {
    let image = p.image_url.clone()?;
    let brand_or_group = p
        .brands
        .clone()
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| t(lang).catalog.groups.for_group(p.group).to_string());
    Some(Featured {
        href: localize_path(lang, &format!("/products/{}/", p.code)),
        image,
        name: product_name(p, lang).to_string(),
        brand_or_group,
        kcal: p
            .nutriment("energy-kcal")
            .map(|v| num(lang, Some(v), Some("kcal"), 3, true)),
    })
}

/// Up to eight photographs: the first with a photo in each group, then the rest in catalog order.
fn featured_list(lang: Lang) -> Vec<Featured> {
    let with_photo: Vec<&CatalogProduct> =
        PRODUCTS.iter().filter(|p| p.image_url.is_some()).collect();
    let mut picked: Vec<&CatalogProduct> = Vec::new();
    for id in GROUP_IDS {
        if let Some(hit) = with_photo.iter().copied().find(|p| p.group == id) {
            picked.push(hit);
        }
    }
    for product in with_photo.iter().copied() {
        if picked.len() >= 8 {
            break;
        }
        if !picked.iter().any(|p| p.code == product.code) {
            picked.push(product);
        }
    }
    picked
        .into_iter()
        .filter_map(|p| featured_view(lang, p))
        .collect()
}

fn rank_boards(lang: Lang) -> Vec<RankBoard> {
    let d = t(lang);
    let specs: [(&'static str, bool, &'static str); 4] = [
        ("sugars", false, d.catalog.lowest),
        ("salt", false, d.catalog.lowest),
        ("proteins", true, d.catalog.highest),
        ("saturated-fat", false, d.catalog.lowest),
    ];
    specs
        .into_iter()
        .map(|(key, desc, template)| {
            let nutrient = d.catalog.nutrients.for_key(key).unwrap_or("");
            let items: Vec<RankItem> = rank_by(PRODUCTS.as_slice(), key, desc)
                .into_iter()
                .take(5)
                .map(|p| RankItem {
                    href: localize_path(lang, &format!("/products/{}/", p.code)),
                    image: p.image_url.clone(),
                    name: product_name(p, lang).to_string(),
                    value: num(lang, p.nutriment(key), None, 3, true),
                })
                .collect();
            RankBoard {
                key,
                title: fill(template, &[("nutrient", nutrient)]),
                items,
            }
        })
        .collect()
}

pub fn build(lang: Lang) -> HomePage {
    let d = t(lang);
    let product_count = PRODUCTS.len();
    let total = product_count.to_string();
    let groups: Vec<GroupLink> = GROUP_IDS
        .into_iter()
        .filter_map(|id| {
            let count = PRODUCTS.iter().filter(|p| p.group == id).count();
            (count > 0).then(|| GroupLink {
                href: format!("{}?group={id}", localize_path(lang, "/products/")),
                label: d.catalog.groups.for_group(id),
                count,
            })
        })
        .collect();
    let curated_count = PRODUCTS
        .iter()
        .filter(|p| matches!(p.source, Source::Curated))
        .count();
    let meta = Meta::new("/", d.home.meta_title, d.home.description)
        .current("home")
        .with_json_ld(website_json_ld(lang))
        .with_json_ld(organization_json_ld());
    HomePage {
        shell: Shell::new(lang, meta),
        logo_src: with_base("/logo.png"),
        lede: fill(d.home.lede, &[("n", total.as_str())]),
        date_published: fmt_date(DATE_PUBLISHED, lang),
        date_published_iso: DATE_PUBLISHED,
        date_modified: fmt_date(LAST_MODIFIED, lang),
        search_href: localize_path(lang, "/search/"),
        products_href: localize_path(lang, "/products/"),
        compare_href: localize_path(lang, "/compare/"),
        disclaimer_href: localize_path(lang, "/disclaimer/"),
        about_href: localize_path(lang, "/about/"),
        group_count: groups.len(),
        groups,
        product_count,
        curated_count,
        featured: featured_list(lang),
        boards: rank_boards(lang),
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
