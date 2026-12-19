//! Port of src/lib/catalog-core.mjs: validation, grouping, merging and ranking of the
//! packaged-food table. Pure functions over serde_json values, so the same rules run at
//! startup (catalog.rs) and in unit tests.
//!
//! Known approximations: `is_alphabetic` stands in for `\p{L}`, and `js_number_of` does not
//! accept hexadecimal strings the way JavaScript `Number()` does.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use serde_json::{Map, Value};

use crate::export::{Json, Row};
use crate::format::{js_number, locale_compare};

/// Per-100 g nutrients, in the order used by the published CSV and JSON.
pub const NUTRIENT_KEYS: [&str; 10] = [
    "energy-kj",
    "energy-kcal",
    "fat",
    "saturated-fat",
    "carbohydrates",
    "sugars",
    "proteins",
    "fiber",
    "salt",
    "sodium",
];

/// Physical range per nutrient (same order as `NUTRIENT_KEYS`). Outside it the whole row is rejected.
const LIMITS: [(f64, f64); 10] = [
    (0.0, 4000.0),
    (0.0, 1000.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 100.0),
    (0.0, 40.0),
];

pub const GROUP_IDS: [&str; 8] = [
    "noodles", "dairy", "drinks", "snacks", "sweets", "sauces", "cereal", "other",
];

/// First group whose tag appears in the product's categories wins.
const GROUP_TAGS: [(&str, &[&str]); 7] = [
    ("noodles", &["en:instant-noodles", "en:noodles"]),
    (
        "dairy",
        &[
            "en:yogurts",
            "en:fermented-milks",
            "en:milks",
            "en:cheeses",
            "en:dairies",
        ],
    ),
    (
        "drinks",
        &[
            "en:sodas",
            "en:carbonated-drinks",
            "en:waters",
            "en:fruit-juices",
            "en:beverages",
        ],
    ),
    (
        "snacks",
        &[
            "en:crisps",
            "en:chips-and-fries",
            "en:biscuits",
            "en:salty-snacks",
            "en:sweet-snacks",
            "en:snacks",
        ],
    ),
    ("sweets", &["en:chocolates", "en:confectioneries"]),
    ("sauces", &["en:sauces", "en:condiments"]),
    (
        "cereal",
        &["en:breakfast-cereals", "en:breads", "en:pastas"],
    ),
];

// Indices into `NUTRIENT_KEYS`.
const KJ: usize = 0;
const KCAL: usize = 1;
const FAT: usize = 2;
const SAT_FAT: usize = 3;
const CARBS: usize = 4;
const SUGARS: usize = 5;
const PROTEIN: usize = 6;
const FIBER: usize = 7;
const SALT: usize = 8;
const SODIUM: usize = 9;

/// One value per entry of `NUTRIENT_KEYS`; `None` means the source did not report it.
pub type Nutriments = [Option<f64>; 10];

/// Where a row came from. Curated rows replace Open Food Facts rows with the same code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    OpenFoodFacts,
    Curated,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::OpenFoodFacts => "open-food-facts",
            Source::Curated => "curated",
        }
    }
}

/// Port of the TypeScript `CatalogProduct`.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogProduct {
    pub code: String,
    pub name: String,
    pub name_vi: Option<String>,
    pub brands: Option<String>,
    /// One of `GROUP_IDS`.
    pub group: &'static str,
    pub quantity: Option<String>,
    pub nutriments: Nutriments,
    /// Lowercase "a" to "e", or None.
    pub nutriscore_grade: Option<String>,
    /// 1 to 4, or None.
    pub nova_group: Option<u8>,
    pub source: Source,
    pub source_url: String,
    /// An https photograph from a checked host, or None.
    pub image_url: Option<String>,
}

impl CatalogProduct {
    /// One nutrient per 100 g by its TypeScript key (e.g. "sugars"). None when unreported or the key is unknown.
    pub fn nutriment(&self, key: &str) -> Option<f64> {
        nutrient_index(key).and_then(|i| self.nutriments[i])
    }
}

/// Index of a nutrient key in `NUTRIENT_KEYS`.
pub fn nutrient_index(key: &str) -> Option<usize> {
    NUTRIENT_KEYS.iter().position(|k| *k == key)
}

/// JavaScript `String(v ?? '')` for the value kinds that occur in the source files.
fn js_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => match n.as_i64() {
            Some(i) => i.to_string(),
            None => n.as_f64().map(js_number).unwrap_or_default(),
        },
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => String::new(),
    }
}

/// JavaScript `Number(v)`. NaN when the value does not convert; `None` (undefined) gives NaN.
fn js_number_of(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Some(_) => f64::NAN,
    }
}

/// JavaScript truthiness.
fn is_js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Length in UTF-16 code units, as JavaScript `.length` counts.
fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Collapses whitespace and trims. None for non-strings and for lengths outside 2 to 180.
fn clean_text(v: Option<&Value>) -> Option<String> {
    let collapsed = v?
        .as_str()?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (2..=180).contains(&js_len(&collapsed)).then_some(collapsed)
}

/// A real label, not a placeholder such as "gg". Short names like "7Up" stay.
fn usable_name(s: &str) -> bool {
    let letters: Vec<char> = s.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() >= 3 {
        return true;
    }
    if letters.len() < 2 {
        return false;
    }
    let distinct: HashSet<String> = letters
        .iter()
        .map(|c| c.to_lowercase().collect::<String>())
        .collect();
    distinct.len() > 1
}

/// `^https://\S{8,300}$` on the trimmed value.
fn https_url(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?.trim();
    let rest = s.strip_prefix("https://")?;
    if !(8..=300).contains(&rest.chars().count()) || rest.chars().any(char::is_whitespace) {
        return None;
    }
    Some(s.to_string())
}

/// A photograph of this product, only from a host we have checked. Returns the href.
fn product_image(v: Option<&Value>) -> Option<String> {
    let raw = v?.as_str()?;
    if js_len(raw) > 400 {
        return None;
    }
    let rest = match raw.get(..8) {
        Some(prefix) if prefix.eq_ignore_ascii_case("https://") => &raw[8..],
        _ => return None,
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);
    if authority.contains('@') {
        return None;
    }
    let host = authority
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let path = tail.split(['?', '#']).next().unwrap_or("");
    let lower = path.to_ascii_lowercase();
    if ![".jpg", ".jpeg", ".png", ".webp"]
        .iter()
        .any(|ext| lower.ends_with(*ext))
    {
        return None;
    }
    let trusted = matches!(
        host.as_str(),
        "images.openfoodfacts.org" | "static.openfoodfacts.org"
    ) || (host == "thmilk.vn" && path.starts_with("/wp-content/uploads/"));
    trusted.then(|| href_of(raw))
}

/// Percent-encodes the way the WHATWG URL parser does for `URL.href`, which the
/// TypeScript source returns for product images: controls, spaces, non-ASCII
/// and the specials of each component. Existing delimiters and escapes stay.
fn href_of(raw: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(raw.len() + 16);
    let mut in_path = true;
    let mut in_fragment = false;
    let mut buf = [0u8; 4];
    for c in raw.chars() {
        if in_path && c == '?' {
            in_path = false;
            out.push(c);
            continue;
        }
        if !in_fragment && c == '#' {
            in_fragment = true;
            in_path = false;
            out.push(c);
            continue;
        }
        let special = c <= ' '
            || c > '~'
            || matches!(c, '"' | '<' | '>')
            || (in_path && matches!(c, '`' | '{' | '}'))
            || (in_fragment && c == '`');
        if !special {
            out.push(c);
            continue;
        }
        for b in c.encode_utf8(&mut buf).bytes() {
            out.push('%');
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 15)]));
        }
    }
    out
}

/// An explicit group from the source wins; otherwise the first matching tag; otherwise "other".
fn group_of(categories: Option<&Value>, explicit: Option<&Value>) -> &'static str {
    if let Some(id) = explicit.and_then(Value::as_str) {
        if let Some(group) = GROUP_IDS.iter().copied().find(|g| *g == id) {
            return group;
        }
    }
    let tags: Vec<&str> = categories
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    GROUP_TAGS
        .iter()
        .find(|(_, list)| list.iter().any(|tag| tags.contains(tag)))
        .map_or("other", |&(id, _)| id)
}

/// `^[0-9A-Za-z][0-9A-Za-z._-]{2,40}$`
fn is_code(code: &str) -> bool {
    let bytes = code.as_bytes();
    (3..=41).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Reads one nutrient. `Ok(None)` when unreported; `Err` when the value is not a finite number
/// or is outside its physical range, which rejects the whole row.
fn nutriment(raw: &Value, index: usize) -> Result<Option<f64>, ()> {
    let v = raw
        .get("nutriments")
        .and_then(|n| n.get(NUTRIENT_KEYS[index]));
    let unreported = match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.is_empty(),
        Some(_) => false,
    };
    if unreported {
        return Ok(None);
    }
    let n = js_number_of(v);
    let (lo, hi) = LIMITS[index];
    if !n.is_finite() || n < lo || n > hi {
        return Err(());
    }
    Ok(Some(n))
}

/// Port of `acceptProduct` plus the `withImage` step of `mergeCatalog`. When the row has no
/// photograph of its own, `images` (keyed by record id) may supply one.
fn accept_row(raw: &Value, source: Source, images: &Map<String, Value>) -> Option<CatalogProduct> {
    if !raw.is_object() {
        return None;
    }
    let code = js_string(raw.get("code")).trim().to_string();
    if !is_code(&code) {
        return None;
    }
    let name = clean_text(raw.get("name"));
    let name_vi = clean_text(raw.get("name_vi")).filter(|v| usable_name(v));
    let display = name
        .filter(|n| usable_name(n))
        .or_else(|| name_vi.clone())?;

    let mut nutriments: Nutriments = [None; 10];
    for (index, slot) in nutriments.iter_mut().enumerate() {
        *slot = nutriment(raw, index).ok()?;
    }
    if nutriments.iter().all(Option::is_none) {
        return None;
    }
    if let (Some(sugars), Some(carbs)) = (nutriments[SUGARS], nutriments[CARBS]) {
        if sugars > carbs + 1.0 {
            return None;
        }
    }
    if let (Some(sat), Some(fat)) = (nutriments[SAT_FAT], nutriments[FAT]) {
        if sat > fat + 1.0 {
            return None;
        }
    }
    if let (Some(kcal), Some(kj)) = (nutriments[KCAL], nutriments[KJ]) {
        let expect = kj / 4.184;
        if (kcal - expect).abs() > 20.0_f64.max(expect * 0.25) {
            return None;
        }
    }

    let source_url = match source {
        Source::Curated => https_url(raw.get("source_url"))?,
        Source::OpenFoodFacts => format!("https://world.openfoodfacts.org/product/{code}"),
    };

    let nutriscore = js_string(raw.get("nutriscore_grade")).to_lowercase();
    let nutriscore_grade = ["a", "b", "c", "d", "e"]
        .contains(&nutriscore.as_str())
        .then_some(nutriscore);
    let nova = js_number_of(raw.get("nova_group"));
    let nova_group = [1.0, 2.0, 3.0, 4.0].contains(&nova).then_some(nova as u8);

    let own_image = raw.get("image_url");
    let image_url = if is_js_truthy(own_image) {
        product_image(own_image)
    } else {
        product_image(images.get(&code))
    };

    Some(CatalogProduct {
        code,
        name: display,
        name_vi,
        brands: clean_text(raw.get("brands")),
        group: group_of(raw.get("categories"), raw.get("group")),
        quantity: clean_text(raw.get("quantity")),
        nutriments,
        nutriscore_grade,
        nova_group,
        source,
        source_url,
        image_url,
    })
}

/// Port of `acceptProduct`: one raw row becomes a `CatalogProduct`, or `None` when it must be dropped.
pub fn accept_product(raw: &Value, source: Source) -> Option<CatalogProduct> {
    accept_row(raw, source, &Map::new())
}

/// Code used in error text for a curated row, as `raw?.code ?? '(no code)'` gives it.
fn code_for_error(raw: &Value) -> String {
    match raw.get("code") {
        None | Some(Value::Null) => "(no code)".to_string(),
        other => js_string(other),
    }
}

/// Port of `mergeCatalog`. Invalid Open Food Facts rows are skipped. An invalid hand-checked row is an
/// error, so a bad edit cannot ship quietly. A curated row replaces the Open Food Facts row with the same code.
/// The result is sorted by name (English collation), then by code.
pub fn merge_catalog(
    off: &[Value],
    curated: &[Value],
    images: &Map<String, Value>,
) -> Result<Vec<CatalogProduct>, String> {
    let mut by_code: HashMap<String, CatalogProduct> = HashMap::new();
    for raw in off {
        if let Some(row) = accept_row(raw, Source::OpenFoodFacts, images) {
            by_code.insert(row.code.clone(), row);
        }
    }
    for raw in curated {
        let row = accept_row(raw, Source::Curated, images)
            .ok_or_else(|| format!("Invalid curated product: {}", code_for_error(raw)))?;
        by_code.insert(row.code.clone(), row);
    }
    let mut rows: Vec<CatalogProduct> = by_code.into_values().collect();
    rows.sort_by(|a, b| {
        locale_compare(&a.name, &b.name).then_with(|| locale_compare(&a.code, &b.code))
    });
    Ok(rows)
}

/// Port of `rankBy`. Products that do not report `key` are left out, and an unknown key gives an empty list.
/// `desc` puts the largest value first. Ties fall back to the record id.
pub fn rank_by<'a>(
    products: &'a [CatalogProduct],
    key: &str,
    desc: bool,
) -> Vec<&'a CatalogProduct> {
    let Some(index) = nutrient_index(key) else {
        return Vec::new();
    };
    let mut ranked: Vec<(&CatalogProduct, f64)> = products
        .iter()
        .filter_map(|p| p.nutriments[index].map(|v| (p, v)))
        .collect();
    ranked.sort_by(|(a, va), (b, vb)| {
        let by_value = if desc {
            vb.partial_cmp(va)
        } else {
            va.partial_cmp(vb)
        };
        by_value
            .unwrap_or(Ordering::Equal)
            .then_with(|| locale_compare(&a.code, &b.code))
    });
    ranked.into_iter().map(|(p, _)| p).collect()
}

/// Port of `productRows`: one object per product, fields in CSV column order.
pub fn product_rows(products: &[CatalogProduct]) -> Vec<Row> {
    products
        .iter()
        .map(|p| {
            let mut row: Row = vec![
                ("code", Json::from(p.code.as_str())),
                ("name", Json::from(p.name.as_str())),
                ("name_vi", Json::opt(p.name_vi.as_deref())),
                ("brands", Json::opt(p.brands.as_deref())),
                ("group", Json::from(p.group)),
                ("quantity", Json::opt(p.quantity.as_deref())),
            ];
            for (index, key) in NUTRIENT_KEYS.iter().enumerate() {
                row.push((*key, Json::opt(p.nutriments[index])));
            }
            row.extend([
                ("nutriscore_grade", Json::opt(p.nutriscore_grade.as_deref())),
                ("nova_group", Json::opt(p.nova_group.map(f64::from))),
                ("source", Json::from(p.source.as_str())),
                ("source_url", Json::from(p.source_url.as_str())),
                ("image_url", Json::opt(p.image_url.as_deref())),
            ]);
            row
        })
        .collect()
}

/// One CSV cell: empty for null, quoted when it holds a quote, comma or line break.
fn csv_cell(value: Option<&Json>) -> String {
    let text = match value {
        Some(Json::Str(s)) => s.clone(),
        Some(Json::Num(n)) => js_number(*n),
        Some(Json::Bool(b)) => b.to_string(),
        _ => return String::new(),
    };
    if text.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

/// Port of `productsToCsv`: UTF-8 byte-order mark, CRLF line endings, a trailing CRLF.
pub fn products_to_csv(products: &[CatalogProduct]) -> String {
    let rows = product_rows(products);
    let header: Vec<&str> = match rows.first() {
        Some(first) => first.iter().map(|(key, _)| *key).collect(),
        None => vec!["code"],
    };
    let mut lines = vec![header.join(",")];
    for row in &rows {
        let cells: Vec<String> = header
            .iter()
            .map(|key| csv_cell(row.iter().find(|(k, _)| k == key).map(|(_, v)| v)))
            .collect();
        lines.push(cells.join(","));
    }
    format!("\u{feff}{}\r\n", lines.join("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const OFF: Source = Source::OpenFoodFacts;

    fn off() -> Value {
        json!({
            "code": "1234567890123",
            "name": "Sample biscuit",
            "brands": "Sample",
            "categories": ["en:biscuits", "en:snacks"],
            "nutriments": {
                "energy-kcal": 400,
                "fat": 10,
                "sugars": 20,
                "carbohydrates": 60,
                "proteins": 5,
                "salt": 0.4
            }
        })
    }

    fn with(field: &str, value: Value) -> Value {
        let mut row = off();
        row[field] = value;
        row
    }

    fn sample(code: &str, nutriments: Value) -> CatalogProduct {
        let mut raw = off();
        raw["code"] = json!(code);
        raw["nutriments"] = nutriments;
        accept_product(&raw, OFF).expect("valid sample row")
    }

    #[test]
    fn keeps_named_product_and_assigns_group() {
        let row = accept_product(&off(), OFF).expect("row kept");
        assert_eq!(row.group, "snacks");
        assert_eq!(
            row.source_url,
            "https://world.openfoodfacts.org/product/1234567890123"
        );
        assert_eq!(row.nutriments[SUGARS], Some(20.0));
        assert_eq!(row.nutriment("fat"), Some(10.0));
        assert_eq!(row.nutriment("nope"), None);
    }

    #[test]
    fn drops_impossible_rows_and_rows_without_a_nutrient() {
        assert!(accept_product(&with("nutriments", json!({"fat": 101})), OFF).is_none());
        assert!(accept_product(
            &with("nutriments", json!({"sugars": 30, "carbohydrates": 10})),
            OFF
        )
        .is_none());
        assert!(accept_product(&with("nutriments", json!({})), OFF).is_none());
        assert!(accept_product(&with("name", json!(" ")), OFF).is_none());
        assert!(accept_product(&with("name", json!("gg")), OFF).is_none());
    }

    #[test]
    fn keeps_short_real_names() {
        let row = accept_product(&with("name", json!("7Up")), OFF).expect("7Up kept");
        assert_eq!(row.name, "7Up");
    }

    #[test]
    fn keeps_photograph_only_from_checked_host() {
        let ok = "https://images.openfoodfacts.org/images/products/123/456/789/0123/front.400.jpg";
        let kept = accept_product(&with("image_url", json!(ok)), OFF).expect("row kept");
        assert_eq!(kept.image_url.as_deref(), Some(ok));
        let evil = accept_product(
            &with("image_url", json!("https://evil.example/front.jpg")),
            OFF,
        )
        .expect("row kept");
        assert!(evil.image_url.is_none());
        assert!(accept_product(&off(), OFF)
            .expect("row kept")
            .image_url
            .is_none());
    }

    #[test]
    fn product_image_href_is_percent_encoded_like_url_href() {
        let raw = "https://thmilk.vn/wp-content/uploads/2025/10/2.L\u{1ed1}c-1.png";
        assert_eq!(
            product_image(Some(&json!(raw))).as_deref(),
            Some("https://thmilk.vn/wp-content/uploads/2025/10/2.L%E1%BB%91c-1.png")
        );
        assert_eq!(
            href_of("https://images.openfoodfacts.org/a b.jpg?q=\u{e9}#x y"),
            "https://images.openfoodfacts.org/a%20b.jpg?q=%C3%A9#x%20y"
        );
    }

    #[test]
    fn product_image_accepts_thmilk_uploads_only() {
        let good = json!("https://thmilk.vn/wp-content/uploads/2026/01/front.webp");
        let bad_path = json!("https://thmilk.vn/front.webp");
        let userinfo = json!("https://user@images.openfoodfacts.org/a.jpg");
        assert!(product_image(Some(&good)).is_some());
        assert!(product_image(Some(&bad_path)).is_none());
        assert!(product_image(Some(&userinfo)).is_none());
    }

    #[test]
    fn hand_checked_row_replaces_the_same_code() {
        let mut curated = off();
        curated["name"] = json!("Checked biscuit");
        curated["source_url"] = json!("https://example.com/label");
        curated["nutriments"] = json!({"energy-kcal": 410, "fat": 11});
        let rows = merge_catalog(&[off()], &[curated], &Map::new()).expect("merge ok");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Checked biscuit");
        assert_eq!(rows[0].source, Source::Curated);
        assert_eq!(rows[0].nutriments[FAT], Some(11.0));
    }

    #[test]
    fn hand_checked_row_without_https_source_is_an_error() {
        let mut bad = off();
        bad["source_url"] = json!("http://example.com/label");
        let err = merge_catalog(&[], &[bad], &Map::new()).expect_err("must fail");
        assert!(err.starts_with("Invalid curated"), "{err}");
        assert!(err.ends_with("1234567890123"), "{err}");
    }

    #[test]
    fn merge_sorts_by_name_then_code() {
        let mut b = off();
        b["code"] = json!("2234567890123");
        b["name"] = json!("Apple juice");
        let rows = merge_catalog(&[off(), b], &[], &Map::new()).expect("merge ok");
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["Apple juice", "Sample biscuit"]);
    }

    #[test]
    fn rank_by_orders_and_skips_unreported() {
        let rows = vec![
            sample("1234567890123", json!({"sugars": 5, "carbohydrates": 10})),
            sample("2234567890123", json!({"sugars": 9, "carbohydrates": 10})),
            sample("3234567890123", json!({"fat": 3})),
        ];
        let asc: Vec<&str> = rank_by(&rows, "sugars", false)
            .iter()
            .map(|p| p.code.as_str())
            .collect();
        assert_eq!(asc, ["1234567890123", "2234567890123"]);
        let desc: Vec<&str> = rank_by(&rows, "sugars", true)
            .iter()
            .map(|p| p.code.as_str())
            .collect();
        assert_eq!(desc, ["2234567890123", "1234567890123"]);
        assert!(rank_by(&rows, "unknown", false).is_empty());
    }

    #[test]
    fn group_prefers_explicit_then_tags_then_other() {
        let cats = json!(["en:biscuits"]);
        assert_eq!(group_of(Some(&cats), Some(&json!("drinks"))), "drinks");
        assert_eq!(group_of(Some(&cats), Some(&json!("bogus"))), "snacks");
        assert_eq!(group_of(None, None), "other");
    }

    #[test]
    fn csv_has_bom_crlf_header_and_quotes_commas() {
        let mut raw = off();
        raw["name"] = json!("Biscuit, mint");
        let csv = products_to_csv(&[accept_product(&raw, OFF).expect("row kept")]);
        assert!(csv.starts_with(
            "\u{feff}code,name,name_vi,brands,group,quantity,energy-kj,energy-kcal,fat,saturated-fat,\
             carbohydrates,sugars,proteins,fiber,salt,sodium,nutriscore_grade,nova_group,source,source_url,image_url\r\n"
        ));
        assert!(csv.contains("\"Biscuit, mint\""));
        assert!(csv.ends_with("\r\n"));
    }

    #[test]
    fn clean_text_collapses_and_bounds_length() {
        assert_eq!(
            clean_text(Some(&json!("  a   b  "))).as_deref(),
            Some("a b")
        );
        assert!(clean_text(Some(&json!("x"))).is_none());
        assert!(clean_text(Some(&json!(42))).is_none());
    }
}
