//! Shared page shell: `<head>` metadata, header, breadcrumbs, footer and scripts.
//!
//! A page builds a `Meta`, turns it into a `Shell` with `Shell::new(lang, meta)`, and stores the
//! shell in its template struct as the `shell` field. `templates/base.html` reads only `shell`,
//! so every page gets the same chrome, and the static UI strings come from `shell.d`.

use askama::Template;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::sync::LazyLock;

use crate::assets;
use crate::config::{abs_url, contact_url, with_base, LAST_MODIFIED, SITE_NAME};
use crate::export::Json;
use crate::format::fmt_date;
use crate::i18n::{localize_path, t, Dict, Lang, LANGS};
use crate::site_env;

/// The CSP repeated as a `<meta>` element, because GitHub Pages cannot send `_headers`.
pub static CSP_META: LazyLock<String> = LazyLock::new(site_env::csp_meta);

/// A breadcrumb step: display name and language-neutral path (for example `/about/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub name: &'static str,
    pub path: String,
}

/// Per-page metadata. Build it with `Meta::new` and the chained helpers.
#[derive(Debug, Clone)]
pub struct Meta {
    /// Language-neutral path, for example `/fish/`. `/` means no breadcrumbs.
    pub path: String,
    pub title: String,
    pub description: String,
    pub og_type: &'static str,
    /// Nav key to mark `aria-current`, for example `products`.
    pub current: Option<&'static str>,
    /// Breadcrumb steps after the implicit Home step.
    pub breadcrumbs: Vec<Crumb>,
    /// Page JSON-LD, emitted before the BreadcrumbList.
    pub json_ld: Vec<Json>,
    /// False drops canonical, hreflang alternates and og:url (used by 404).
    pub indexable: bool,
    pub noindex: bool,
}

impl Meta {
    pub fn new(
        path: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            title: title.into(),
            description: description.into(),
            og_type: "website",
            current: None,
            breadcrumbs: Vec::new(),
            json_ld: Vec::new(),
            indexable: true,
            noindex: false,
        }
    }

    pub fn crumb(mut self, name: &'static str, path: impl Into<String>) -> Self {
        self.breadcrumbs.push(Crumb {
            name,
            path: path.into(),
        });
        self
    }

    pub fn current(mut self, key: &'static str) -> Self {
        self.current = Some(key);
        self
    }

    pub fn article(mut self) -> Self {
        self.og_type = "article";
        self
    }

    pub fn with_json_ld(mut self, value: Json) -> Self {
        self.json_ld.push(value);
        self
    }

    /// No canonical, alternates or og:url, and `<meta name="robots" content="noindex">`.
    pub fn not_indexed(mut self) -> Self {
        self.indexable = false;
        self.noindex = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct Alternate {
    pub hreflang: &'static str,
    pub href: String,
}

#[derive(Debug, Clone)]
pub struct NavLink {
    pub label: &'static str,
    pub href: String,
    pub current: bool,
}

#[derive(Debug, Clone)]
pub struct Switch {
    pub href: String,
    pub code: &'static str,
    pub upper: String,
    pub title: &'static str,
    pub label: &'static str,
    /// `data-keep-en` marker, set only on the English-to-Vietnamese switch.
    pub keep_en: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct CrumbLink {
    pub name: &'static str,
    pub href: String,
    pub last: bool,
}

/// Everything `templates/base.html` needs. Built once per request by `Shell::new`.
#[derive(Debug, Clone)]
pub struct Shell {
    pub lang: Lang,
    /// Static UI strings for the page language.
    pub d: &'static Dict,
    pub html_lang: &'static str,
    pub site_name: &'static str,
    /// Localized home path, for example `/vi/`.
    pub home_href: String,
    /// `<title>`: the page title plus " | FoodScope Lab" when it fits in 60 characters.
    pub title: String,
    /// The raw page title, used by og:title and twitter:title.
    pub page_title: String,
    pub description: String,
    pub og_type: &'static str,
    pub og_image: String,
    pub og_image_alt: &'static str,
    pub og_locale: &'static str,
    pub og_locale_alt: &'static str,
    pub indexable: bool,
    pub noindex: bool,
    pub canonical: String,
    pub alternates: Vec<Alternate>,
    pub x_default: String,
    pub csp_meta: &'static str,
    pub referrer: &'static str,
    pub logo_url: String,
    pub manifest_url: String,
    pub csv_href: String,
    pub json_href: String,
    pub theme_init_url: String,
    pub base_js_url: String,
    pub css_url: String,
    pub nav: Vec<NavLink>,
    pub footer_nav: Vec<NavLink>,
    pub switch: Switch,
    pub crumbs: Vec<CrumbLink>,
    pub contact_url: &'static str,
    pub methodology_href: String,
    pub last_modified_iso: &'static str,
    pub last_modified_text: String,
    /// Compact JSON-LD blocks, each with `<` escaped.
    pub json_ld: Vec<String>,
}

fn nav_label(d: &'static Dict, key: &str) -> &'static str {
    match key {
        "home" => d.nav.home,
        "products" => d.nav.products,
        "fish" => d.nav.fish,
        "compare" => d.nav.compare,
        "search" => d.nav.search,
        "countries" => d.nav.countries,
        "methodology" => d.nav.methodology,
        "sources" => d.nav.sources,
        "data" => d.nav.data,
        "about" => d.nav.about,
        "privacy" => d.nav.privacy,
        "disclaimer" => d.nav.disclaimer,
        _ => "",
    }
}

fn json_script(value: &Json) -> String {
    value.to_compact().replace('<', "\\u003c")
}

fn breadcrumb_json(lang: Lang, crumbs: &[Crumb]) -> Json {
    let items = crumbs
        .iter()
        .enumerate()
        .map(|(i, c)| {
            Json::Obj(vec![
                ("@type", Json::Str("ListItem".to_string())),
                ("position", Json::Num((i + 1) as f64)),
                ("name", Json::Str(c.name.to_string())),
                ("item", Json::Str(abs_url(&localize_path(lang, &c.path)))),
            ])
        })
        .collect();
    Json::Obj(vec![
        ("@context", Json::Str("https://schema.org".to_string())),
        ("@type", Json::Str("BreadcrumbList".to_string())),
        ("itemListElement", Json::Arr(items)),
    ])
}

impl Shell {
    pub fn new(lang: Lang, meta: Meta) -> Self {
        let d = t(lang);
        let path = meta.path.as_str();
        let other = if lang == Lang::En { Lang::Vi } else { Lang::En };
        let brand_suffix = format!(" | {SITE_NAME}");
        let title = if meta.title.encode_utf16().count() + brand_suffix.encode_utf16().count() <= 60
        {
            format!("{}{}", meta.title, brand_suffix)
        } else {
            meta.title.clone()
        };
        let alternates = LANGS
            .iter()
            .map(|&l| Alternate {
                hreflang: l.code(),
                href: abs_url(&localize_path(l, path)),
            })
            .collect();

        let crumb_steps: Vec<Crumb> = if path == "/" {
            Vec::new()
        } else {
            std::iter::once(Crumb {
                name: d.nav.home,
                path: "/".to_string(),
            })
            .chain(meta.breadcrumbs.iter().cloned())
            .collect()
        };
        let mut json_ld: Vec<String> = meta.json_ld.iter().map(json_script).collect();
        if !crumb_steps.is_empty() {
            json_ld.push(json_script(&breadcrumb_json(lang, &crumb_steps)));
        }
        let crumbs = crumb_steps
            .iter()
            .enumerate()
            .map(|(i, c)| CrumbLink {
                name: c.name,
                href: localize_path(lang, &c.path),
                last: i + 1 == crumb_steps.len(),
            })
            .collect();

        let nav = [
            ("home", "/"),
            ("products", "/products/"),
            ("compare", "/compare/"),
            ("search", "/search/"),
            ("methodology", "/methodology/"),
            ("sources", "/sources/"),
        ]
        .iter()
        .map(|&(key, path)| NavLink {
            label: nav_label(d, key),
            href: localize_path(lang, path),
            current: meta.current == Some(key),
        })
        .collect();
        let footer_nav = [
            ("methodology", "/methodology/"),
            ("sources", "/sources/"),
            ("data", "/data/"),
            ("about", "/about/"),
            ("privacy", "/privacy/"),
            ("disclaimer", "/disclaimer/"),
        ]
        .iter()
        .map(|&(key, path)| NavLink {
            label: nav_label(d, key),
            href: localize_path(lang, path),
            current: false,
        })
        .collect();

        let (og_locale, og_locale_alt) = match lang {
            Lang::En => ("en_US", "vi_VN"),
            Lang::Vi => ("vi_VN", "en_US"),
        };

        Shell {
            lang,
            d,
            html_lang: lang.code(),
            site_name: SITE_NAME,
            home_href: localize_path(lang, "/"),
            title,
            page_title: meta.title.clone(),
            description: meta.description.clone(),
            og_type: meta.og_type,
            og_image: abs_url(&with_base("/logo.png")),
            og_image_alt: d.layout.og_image_alt,
            og_locale,
            og_locale_alt,
            indexable: meta.indexable,
            noindex: meta.noindex,
            canonical: abs_url(&localize_path(lang, path)),
            alternates,
            x_default: abs_url(&localize_path(Lang::En, path)),
            csp_meta: CSP_META.as_str(),
            referrer: site_env::REFERRER_POLICY,
            logo_url: assets::url("/logo.png"),
            manifest_url: assets::url("/manifest.webmanifest"),
            csv_href: assets::url("/data/foodscope-products-2026.csv"),
            json_href: assets::url("/data/foodscope-products-2026.json"),
            theme_init_url: assets::url("/theme-init.js"),
            base_js_url: assets::url(assets::BASE_JS_PATH),
            css_url: assets::url("/app.css"),
            nav,
            footer_nav,
            switch: Switch {
                href: localize_path(other, path),
                code: other.code(),
                upper: other.code().to_uppercase(),
                title: d.switch_lang,
                label: d.other_lang_label,
                keep_en: (other == Lang::En).then_some("lang-switch"),
            },
            crumbs,
            contact_url: contact_url(),
            methodology_href: localize_path(lang, "/methodology/"),
            last_modified_iso: LAST_MODIFIED,
            last_modified_text: fmt_date(LAST_MODIFIED, lang),
            json_ld,
        }
    }
}

/// Renders a template as an HTML response with the given status.
pub fn html<T: Template>(status: StatusCode, page: &T) -> Response {
    match page.render() {
        Ok(body) => (
            status,
            [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
            body,
        )
            .into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response(),
    }
}
