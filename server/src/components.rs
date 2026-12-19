//! View models for the shared components in `templates/components/`.
//!
//! Askama macros cannot call Rust functions, so every string a component shows (number
//! formatting, sort keys, caveats, links) is computed here. The macros only lay the values out.

use crate::catalog::product_name;
use crate::catalog_core::CatalogProduct;
use crate::config::{contact_url, DATA_RETRIEVED, GITHUB_PRIVACY_URL};
use crate::data::{unverified_values, FishRecord};
use crate::format::{fmt_date, fmt_number_with, fmt_percent, fmt_unit_with, js_number};
use crate::i18n::{fill, fish_name, localize_path, pick, t, Lang};
use crate::schema::FdaCategory;
use crate::score::{Grade, HgTier, Rated};

/// Advice page linked from the mercury panel.
pub const ADVICE_URL: &str = "https://www.fda.gov/food/consumers/advice-about-eating-fish";

// EU Regulation 1169/2011 Annex XIII reference intakes / NRVs.
const RI_ENERGY_KJ: f64 = 8400.0;
const RI_FAT_G: f64 = 70.0;
const RI_SAT_FAT_G: f64 = 20.0;
const RI_PROTEIN_G: f64 = 50.0;
const RI_SALT_G: f64 = 6.0;
const RI_VIT_D_UG: f64 = 5.0;
const RI_B12_UG: f64 = 2.5;
const RI_SELENIUM_UG: f64 = 55.0;
// Not an Annex XIII value: EFSA (2010) adequate intake for EPA+DHA, 250 mg/day x 7.
const EPA_DHA_WEEK_MG: f64 = 1750.0;

// ---------------------------------------------------------------------------
// contact-text

/// One piece of a UI string: plain text, or a link made from a `{contact}`-style token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub text: String,
    pub link: bool,
    pub href: String,
}

fn plain(text: &str) -> Chunk {
    Chunk {
        text: text.to_string(),
        link: false,
        href: String::new(),
    }
}

/// Splits a UI string at `{contact}` and `{github-privacy}`.
pub fn contact_chunks(text: &str) -> Vec<Chunk> {
    let tokens = [
        ("{contact}", contact_url(), "GitHub Issues"),
        (
            "{github-privacy}",
            GITHUB_PRIVACY_URL,
            "GitHub General Privacy Statement",
        ),
    ];
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((at, len, href, label)) = tokens
        .iter()
        .filter_map(|(token, href, label)| {
            rest.find(token).map(|at| (at, token.len(), *href, *label))
        })
        .min_by_key(|hit| hit.0)
    {
        if at > 0 {
            out.push(plain(&rest[..at]));
        }
        out.push(Chunk {
            text: label.to_string(),
            link: true,
            href: href.to_string(),
        });
        rest = &rest[at + len..];
    }
    if !rest.is_empty() {
        out.push(plain(rest));
    }
    out
}

// ---------------------------------------------------------------------------
// num

/// A sourced number. `has_value` false means "not reported", which is never shown as zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumView {
    pub has_value: bool,
    /// Machine value for `<data value>` (JS `String(n)` form).
    pub value: String,
    /// Locale-formatted text, unit included.
    pub text: String,
    /// Compact cells keep "not reported" screen-reader only.
    pub compact: bool,
    pub not_reported: &'static str,
}

pub fn num(
    lang: Lang,
    value: Option<f64>,
    unit: Option<&str>,
    max: usize,
    compact: bool,
) -> NumView {
    let not_reported = t(lang).not_reported;
    match value {
        Some(v) => NumView {
            has_value: true,
            value: js_number(v),
            text: match unit {
                Some(u) => fmt_unit_with(v, u, lang, max, 0),
                None => fmt_number_with(v, lang, max, 0),
            },
            compact,
            not_reported,
        },
        None => NumView {
            has_value: false,
            value: String::new(),
            text: String::new(),
            compact,
            not_reported,
        },
    }
}

/// A table cell. Numeric cells carry a sort key and one or more `NumView` parts
/// (energy shows kJ / kcal). Text cells carry `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub sort: String,
    pub numeric: bool,
    pub parts: Vec<NumView>,
    pub text: String,
}

pub fn text_cell(sort: impl Into<String>, text: impl Into<String>) -> Cell {
    Cell {
        sort: sort.into(),
        numeric: false,
        parts: Vec::new(),
        text: text.into(),
    }
}

pub fn num_cell(lang: Lang, value: Option<f64>, unit: Option<&str>, max: usize) -> Cell {
    Cell {
        sort: value.map(js_number).unwrap_or_default(),
        numeric: true,
        parts: vec![num(lang, value, unit, max, true)],
        text: String::new(),
    }
}

// ---------------------------------------------------------------------------
// grade-badge

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradeView {
    /// `data-grade`: the letter, or "none".
    pub data_grade: String,
    /// The visible letter, or an en dash.
    pub letter: String,
    pub label: String,
    pub large: bool,
    pub show_text: bool,
}

pub fn grade_badge(lang: Lang, grade: Option<Grade>, large: bool, show_text: bool) -> GradeView {
    let d = t(lang);
    let (data_grade, letter, label) = match grade {
        Some(g) => (
            g.as_str().to_string(),
            g.as_str().to_string(),
            format!(
                "{} {}: {}",
                d.grade.label,
                g.as_str(),
                d.grade.text.for_grade(g)
            ),
        ),
        None => (
            "none".to_string(),
            "–".to_string(),
            d.grade.not_rated.to_string(),
        ),
    };
    GradeView {
        data_grade,
        letter,
        label,
        large,
        show_text,
    }
}

// ---------------------------------------------------------------------------
// score-breakdown

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreRow {
    pub label: String,
    /// Machine value for `<data value>`.
    pub value: String,
    pub text: String,
    pub max: &'static str,
    /// Subtotal and total rows (P, N, S) are emphasised.
    pub total: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreView {
    pub caption_id: String,
    pub caption: String,
    pub col_component: String,
    pub col_points: String,
    pub col_max: String,
    pub rows: Vec<ScoreRow>,
    pub note: String,
}

fn score_row(lang: Lang, label: String, v: f64, max: &'static str, total: bool) -> ScoreRow {
    ScoreRow {
        label,
        value: format!("{v:.4}"),
        text: fmt_number_with(v, lang, 2, 2),
        max,
        total,
    }
}

pub fn score_breakdown(lang: Lang, rated: &Rated, id: &str) -> ScoreView {
    let d = t(lang);
    let f = &d.fish_detail;
    let c = &rated.components;
    let rows = vec![
        score_row(lang, format!("+ {}", f.comp.o), c.o, "20", false),
        score_row(lang, format!("+ {}", f.comp.pr), c.pr, "15", false),
        score_row(lang, format!("+ {}", f.comp.d), c.d, "5", false),
        score_row(lang, format!("+ {}", f.comp.b), c.b, "5", false),
        score_row(lang, format!("+ {}", f.comp.se), c.se, "5", false),
        score_row(lang, format!("{} (P)", f.positive), rated.p, "50", true),
        score_row(lang, format!("\u{2212} {}", f.comp.na), c.na, "15", false),
        score_row(lang, format!("\u{2212} {}", f.comp.sf), c.sf, "5", false),
        score_row(lang, format!("{} (N)", f.negative), rated.n, "20", true),
        ScoreRow {
            label: f.total.to_string(),
            value: js_number(rated.s),
            text: fmt_number_with(rated.s, lang, 1, 1),
            max: "50",
            total: true,
        },
    ];
    ScoreView {
        caption_id: format!("score-cap-{id}"),
        caption: fill(f.score_caption, &[("v", rated.score_version)]),
        col_component: f.component.to_string(),
        col_points: f.points.to_string(),
        col_max: f.max.to_string(),
        rows,
        note: fill(
            f.nutrition_vs_final,
            &[
                ("n", rated.nutrition_grade.as_str()),
                ("c", rated.hg_cap.as_str()),
                ("f", rated.grade.as_str()),
            ],
        ),
    }
}

// ---------------------------------------------------------------------------
// product-table

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColHead {
    pub key: &'static str,
    pub label: String,
    pub numeric: bool,
    /// `aria-sort="descending"` on the header (the default sort).
    pub sort_desc: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductRow {
    /// Group id, for `data-group`.
    pub group: String,
    pub href: String,
    pub image: Option<String>,
    pub name: String,
    pub name_sort: String,
    /// Brand, group, then the numeric nutrient columns, in header order after the name.
    pub cells: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductTable {
    pub id: String,
    pub caption: String,
    pub sorted_asc: &'static str,
    pub sorted_desc: &'static str,
    pub cols: Vec<ColHead>,
    pub rows: Vec<ProductRow>,
}

/// Nutrient columns, in header order. Keys match `CatalogProduct::nutriment`.
pub const PRODUCT_NUMERIC_KEYS: [&str; 6] = [
    "energy-kcal",
    "sugars",
    "fat",
    "saturated-fat",
    "proteins",
    "salt",
];

pub fn product_table<'a>(
    lang: Lang,
    products: impl IntoIterator<Item = &'a CatalogProduct>,
    id: &str,
    caption: &str,
) -> ProductTable {
    let d = t(lang);
    let nutrient_label = |key: &str| {
        d.catalog
            .nutrients
            .for_key(key)
            .map_or_else(|| key.to_string(), str::to_string)
    };
    let mut cols = vec![
        ColHead {
            key: "name",
            label: d.catalog.col_name.to_string(),
            numeric: false,
            sort_desc: false,
        },
        ColHead {
            key: "brand",
            label: d.catalog.brand.to_string(),
            numeric: false,
            sort_desc: false,
        },
        ColHead {
            key: "group",
            label: d.catalog.group.to_string(),
            numeric: false,
            sort_desc: false,
        },
    ];
    for &key in PRODUCT_NUMERIC_KEYS.iter() {
        cols.push(ColHead {
            key,
            label: nutrient_label(key),
            numeric: true,
            sort_desc: false,
        });
    }

    let mut rows = Vec::new();
    for p in products {
        let group_label = d.catalog.groups.for_group(p.group).to_string();
        let brand = p.brands.clone().unwrap_or_default();
        let mut cells = vec![
            text_cell(
                brand.clone(),
                p.brands.clone().unwrap_or_else(|| "—".to_string()),
            ),
            text_cell(group_label.clone(), group_label),
        ];
        for &key in PRODUCT_NUMERIC_KEYS.iter() {
            cells.push(num_cell(lang, p.nutriment(key), None, 3));
        }
        let name = product_name(p, lang).to_string();
        rows.push(ProductRow {
            group: p.group.to_string(),
            href: localize_path(lang, &format!("/products/{}/", p.code)),
            image: p.image_url.clone(),
            name_sort: name.clone(),
            name,
            cells,
        });
    }

    ProductTable {
        id: id.to_string(),
        caption: caption.to_string(),
        sorted_asc: d.table.sorted_asc,
        sorted_desc: d.table.sorted_desc,
        cols,
        rows,
    }
}

// ---------------------------------------------------------------------------
// nutrition-label

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelRow {
    pub label: String,
    /// Render the label as "EPA + DHA (omega-3)" with abbreviations.
    pub epa: bool,
    pub indent: bool,
    pub value: NumView,
    /// Marked with an asterisk: the value is in the unverified list.
    pub unverified: bool,
    /// Percent of the reference intake, with any note appended.
    pub ri: Option<String>,
    /// No reference intake exists for this nutrient.
    pub no_ri: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NutritionLabel {
    pub id: String,
    pub caption: String,
    pub title: String,
    pub per_header: String,
    pub ri_header: String,
    pub energy_label: String,
    pub energy: Vec<NumView>,
    pub energy_ri: Option<String>,
    pub rows: Vec<LabelRow>,
    pub no_ri_text: String,
    pub unverified_text: String,
    pub not_reported: &'static str,
    /// Full names used as `<abbr title>` for EPA and DHA.
    pub epa_title: &'static str,
    pub dha_title: &'static str,
    /// Shown when any value is unverified.
    pub show_unverified_note: bool,
    pub ri_note: String,
}

fn ri_pct(lang: Lang, value: Option<f64>, ri: f64) -> Option<String> {
    value.map(|v| fmt_percent(v / ri, lang))
}

fn label_row(
    lang: Lang,
    unverified: &[&str],
    key: &'static str,
    label: String,
    value: Option<f64>,
    unit: &str,
    max: usize,
) -> LabelRow {
    LabelRow {
        label,
        epa: false,
        indent: false,
        value: num(lang, value, Some(unit), max, false),
        unverified: value.is_some() && unverified.contains(&key),
        ri: None,
        no_ri: false,
    }
}

pub fn nutrition_label(lang: Lang, fish: &FishRecord) -> NutritionLabel {
    let d = t(lang);
    let p = &fish.per_100g;
    let unverified = unverified_values(&fish.id);
    let salt = p.sodium_mg.map(|s| s * 2.5 / 1000.0);
    let n = &d.nutrients;

    let energy = if p.energy_kj.is_none() && p.energy_kcal.is_none() {
        vec![num(lang, None, None, 3, false)]
    } else {
        vec![
            num(lang, p.energy_kj, Some("kJ"), 3, true),
            num(lang, p.energy_kcal, Some("kcal"), 3, true),
        ]
    };

    let mut rows = vec![
        label_row(
            lang,
            unverified,
            "protein_g",
            n.protein.to_string(),
            p.protein_g,
            "g",
            3,
        ),
        label_row(
            lang,
            unverified,
            "fat_g",
            n.fat.to_string(),
            p.fat_g,
            "g",
            3,
        ),
        label_row(
            lang,
            unverified,
            "saturated_fat_g",
            n.sat_fat.to_string(),
            p.saturated_fat_g,
            "g",
            3,
        ),
        label_row(
            lang,
            unverified,
            "cholesterol_mg",
            n.cholesterol.to_string(),
            p.cholesterol_mg,
            "mg",
            3,
        ),
        label_row(
            lang,
            unverified,
            "sodium_mg",
            n.sodium.to_string(),
            p.sodium_mg,
            "mg",
            3,
        ),
        label_row(lang, unverified, "salt_g", n.salt.to_string(), salt, "g", 2),
        label_row(
            lang,
            unverified,
            "epa_dha_mg",
            n.epa_dha.to_string(),
            p.epa_dha_mg,
            "mg",
            3,
        ),
        label_row(
            lang,
            unverified,
            "vitamin_d_ug",
            n.vit_d.to_string(),
            p.vitamin_d_ug,
            "µg",
            3,
        ),
        label_row(
            lang,
            unverified,
            "vitamin_b12_ug",
            n.b12.to_string(),
            p.vitamin_b12_ug,
            "µg",
            3,
        ),
        label_row(
            lang,
            unverified,
            "selenium_ug",
            n.selenium.to_string(),
            p.selenium_ug,
            "µg",
            3,
        ),
    ];
    // Reference-intake percentages, in row order. Cholesterol and sodium have no RI.
    let ri_values: [(Option<f64>, f64); 10] = [
        (p.protein_g, RI_PROTEIN_G),
        (p.fat_g, RI_FAT_G),
        (p.saturated_fat_g, RI_SAT_FAT_G),
        (None, 0.0),
        (None, 0.0),
        (salt, RI_SALT_G),
        (p.epa_dha_mg, EPA_DHA_WEEK_MG),
        (p.vitamin_d_ug, RI_VIT_D_UG),
        (p.vitamin_b12_ug, RI_B12_UG),
        (p.selenium_ug, RI_SELENIUM_UG),
    ];
    for (idx, (row, (value, ri))) in rows.iter_mut().zip(ri_values).enumerate() {
        let no_ri = idx == 3 || idx == 4;
        row.no_ri = no_ri;
        row.ri = if no_ri { None } else { ri_pct(lang, value, ri) };
    }
    rows[2].indent = true;
    rows[5].indent = true;
    rows[6].epa = true;
    if let Some(pct) = rows[6].ri.take() {
        rows[6].ri = Some(format!("{pct} {}", d.fish_detail.weekly));
    }

    let show_unverified_note = rows.iter().any(|r| r.unverified);
    let per_full = d.per_100;
    NutritionLabel {
        id: fish.id.clone(),
        caption: fill(
            d.fish_detail.label_caption,
            &[(
                "form",
                pick(lang, fish.form.as_str(), fish.form_vi.as_str()),
            )],
        ),
        title: d.fish_detail.label_title.to_string(),
        per_header: per_full.split(',').next().unwrap_or(per_full).to_string(),
        ri_header: d.fish_detail.ri_column.to_string(),
        energy_label: n.energy.to_string(),
        energy,
        energy_ri: ri_pct(lang, p.energy_kj, RI_ENERGY_KJ),
        rows,
        no_ri_text: d.fish_detail.no_ri.to_string(),
        unverified_text: d.fish_detail.unverified.to_string(),
        not_reported: d.not_reported,
        epa_title: d.abbr.epa,
        dha_title: d.abbr.dha,
        show_unverified_note,
        ri_note: d.fish_detail.ri_note.to_string(),
    }
}

// ---------------------------------------------------------------------------
// fish-table

/// A `<data>` cell: machine value and display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataCell {
    pub value: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FishRow {
    pub id: String,
    /// Country codes, space separated, for `data-country`.
    pub countries: String,
    pub water: &'static str,
    pub production: &'static str,
    pub form: &'static str,
    pub name_sort: String,
    pub href: String,
    pub name: String,
    pub scientific: String,
    /// " (note)" or empty.
    pub sci_note: String,
    pub grade: GradeView,
    pub grade_sort: String,
    /// The final grade is lower than the nutrition grade (mercury cap applied).
    pub capped: bool,
    pub cap_note: String,
    pub score_sort: String,
    /// `None` when the fish is not rated.
    pub score: Option<DataCell>,
    pub energy: Cell,
    pub protein: Cell,
    pub epa: Cell,
    pub sodium: Cell,
    pub mercury: Cell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FishTable {
    pub id: String,
    pub caption: String,
    pub sortable: bool,
    pub sorted_asc: &'static str,
    pub sorted_desc: &'static str,
    pub heads: Vec<ColHead>,
    pub epa_title: &'static str,
    pub dha_title: &'static str,
    pub not_rated: String,
    pub footer: String,
    pub rows: Vec<FishRow>,
}

fn energy_cell(lang: Lang, per: &crate::schema::Per100g) -> Cell {
    let sort_value = per.energy_kj.or(per.energy_kcal.map(|kcal| kcal * 4.184));
    let parts = if per.energy_kj.is_none() && per.energy_kcal.is_none() {
        vec![num(lang, None, None, 3, true)]
    } else {
        vec![
            num(lang, per.energy_kj, None, 3, true),
            num(lang, per.energy_kcal, None, 3, true),
        ]
    };
    Cell {
        sort: sort_value.map(js_number).unwrap_or_default(),
        numeric: true,
        parts,
        text: String::new(),
    }
}

fn fish_row(lang: Lang, f: &FishRecord) -> FishRow {
    let d = t(lang);
    let per = &f.per_100g;
    let rated = f.score.rated();
    let grade = rated.map(|r| r.grade);
    let capped = rated.is_some_and(|r| r.grade != r.nutrition_grade);
    let note = if lang == Lang::Vi {
        f.scientific_name_note_vi.as_deref()
    } else {
        f.scientific_name_note.as_deref()
    }
    .unwrap_or("");
    let name = fish_name(f, lang).to_string();
    FishRow {
        id: f.id.clone(),
        countries: f.countries.join(" "),
        water: f.water_type.as_str(),
        production: f.production.as_str(),
        form: f.form_category.as_str(),
        name_sort: name.clone(),
        href: localize_path(lang, &format!("/fish/{}/", f.id)),
        name,
        scientific: f.scientific_name.clone(),
        sci_note: if note.is_empty() {
            String::new()
        } else {
            format!(" ({note})")
        },
        grade: grade_badge(lang, grade, false, false),
        grade_sort: grade.map_or_else(|| "Z".to_string(), |g| g.as_str().to_string()),
        capped,
        cap_note: d.grade.cap_note.to_string(),
        score_sort: rated.map(|r| js_number(r.s_raw)).unwrap_or_default(),
        score: rated.map(|r| DataCell {
            value: js_number(r.s_raw),
            text: fmt_number_with(r.s, lang, 1, 1),
        }),
        energy: energy_cell(lang, per),
        protein: num_cell(lang, per.protein_g, None, 3),
        epa: num_cell(lang, per.epa_dha_mg, None, 3),
        sodium: num_cell(lang, per.sodium_mg, None, 3),
        mercury: num_cell(lang, f.mercury.mean_ppm, None, 3),
    }
}

pub fn fish_table<'a>(
    lang: Lang,
    records: impl IntoIterator<Item = &'a FishRecord>,
    id: &str,
    caption: &str,
    sortable: bool,
) -> FishTable {
    let d = t(lang);
    let tbl = &d.table;
    let head = |key: &'static str, label: &str, numeric: bool, sort_desc: bool| ColHead {
        key,
        label: label.to_string(),
        numeric,
        sort_desc,
    };
    let heads = vec![
        head("name", tbl.name, false, false),
        head("grade", tbl.grade, false, false),
        head("score", tbl.score, true, sortable),
        head("energy", tbl.energy, true, false),
        head("protein", tbl.protein, true, false),
        head("epa-dha", "", true, false),
        head("sodium", tbl.sodium, true, false),
        head("mercury", tbl.mercury, true, false),
    ];
    let per_100 = d.per_100;
    let mut chars = per_100.chars();
    let capitalized = match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    FishTable {
        id: id.to_string(),
        caption: caption.to_string(),
        sortable,
        sorted_asc: tbl.sorted_asc,
        sorted_desc: tbl.sorted_desc,
        heads,
        epa_title: d.abbr.epa,
        dha_title: d.abbr.dha,
        not_rated: d.grade.not_rated.to_string(),
        footer: format!("— = {}. {}.", d.not_reported, capitalized),
        rows: records.into_iter().map(|f| fish_row(lang, f)).collect(),
    }
}

// ---------------------------------------------------------------------------
// mercury-panel

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub avoid: Option<String>,
    pub hg3: Option<String>,
    pub advice_label: String,
    pub retrieved_label: String,
    pub retrieved_date: String,
    pub retrieved_iso: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier {
    /// "Hg2: <meaning>".
    pub text: String,
    pub warn: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MercuryPanel {
    pub warn: bool,
    pub notice: Option<Notice>,
    pub advice_url: &'static str,
    pub mean_title: String,
    pub mean: NumView,
    pub mean_null: bool,
    pub mean_null_text: String,
    pub old_source: Option<String>,
    pub small_sample: Option<String>,
    pub category_title: String,
    pub category: String,
    pub advice_text: Option<String>,
    pub advice_link: bool,
    pub advice_label: String,
    pub tier_title: String,
    pub tier: Option<Tier>,
    pub row_title: String,
    pub species_match: String,
    pub row_href: String,
    pub row_label: String,
}

/// The sample size written as "n = 12" in a species-match annotation.
fn sample_size(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    for (i, &c) in bytes.iter().enumerate() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if !(c == b'n' || c == b'N') || !word_start {
            continue;
        }
        let mut j = i + 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b'=' {
            continue;
        }
        j += 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        let start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > start {
            return text[start..j].parse().ok();
        }
    }
    None
}

pub fn mercury_panel(lang: Lang, fish: &FishRecord) -> MercuryPanel {
    let d = t(lang);
    let f = &d.fish_detail;
    let m = fish.mercury;
    let tier: Option<HgTier> = fish.score.rated().map(|r| r.hg_tier);
    let warn = matches!(tier, Some(HgTier::Hg2) | Some(HgTier::Hg3));
    let category: Option<FdaCategory> = m.fda_epa_category;
    let not_listed = m.species_match.starts_with("NOT LISTED");
    let category_text = match category {
        Some(c) => d.hg_category.for_category(Some(c)).to_string(),
        None if not_listed => d.hg_category.none.to_string(),
        None => d.hg_category.split.to_string(),
    };
    let advice_text = category
        .and_then(|c| f.hg_advice.for_category(Some(c)))
        .map(str::to_string);
    let notice = warn.then(|| Notice {
        avoid: (category == Some(FdaCategory::ChoicesToAvoid)).then(|| f.avoid_notice.to_string()),
        hg3: (tier == Some(HgTier::Hg3)).then(|| f.hg3_notice.to_string()),
        advice_label: f.advice_link.to_string(),
        retrieved_label: d.retrieved.to_string(),
        retrieved_date: fmt_date(DATA_RETRIEVED, lang),
        retrieved_iso: DATA_RETRIEVED,
    });
    let small_sample = sample_size(&m.species_match).filter(|n| *n < 10).map(|n| {
        let text = n.to_string();
        fill(f.hg_small_sample, &[("n", text.as_str())])
    });
    let is_table_row = m.source_url != ADVICE_URL;

    MercuryPanel {
        warn,
        notice,
        advice_url: ADVICE_URL,
        mean_title: f.mercury_mean.to_string(),
        mean: num(lang, m.mean_ppm, Some("mg/kg"), 3, false),
        mean_null: m.mean_ppm.is_none(),
        mean_null_text: f.mercury_null.to_string(),
        old_source: m
            .species_match
            .to_ascii_uppercase()
            .contains("NMFS")
            .then(|| f.hg_old_source.to_string()),
        small_sample,
        category_title: f.mercury_category.to_string(),
        category: category_text,
        advice_text,
        advice_link: !warn && category.is_some(),
        advice_label: f.advice_link.to_string(),
        tier_title: f.mercury_tier.to_string(),
        tier: tier.map(|tr| Tier {
            text: format!("{}: {}", tr.as_str(), d.hg_tier.for_tier(tr)),
            warn,
        }),
        row_title: f.mercury_row.to_string(),
        species_match: pick(lang, m.species_match.as_str(), m.species_match_vi.as_str())
            .to_string(),
        row_href: m.source_url.clone(),
        row_label: (if is_table_row {
            f.hg_table_link
        } else {
            f.advice_link
        })
        .to_string(),
    }
}

/// Compile-time check that every component macro type-checks. Askama only compiles
/// templates reachable from a derived struct, so this keeps the macro files honest
/// before a page uses them. The struct is never rendered.
#[cfg(test)]
mod template_check {
    use askama::Template;

    use super::{
        Chunk, FishTable, GradeView, MercuryPanel, NumView, NutritionLabel, ProductTable, ScoreView,
    };

    #[allow(dead_code)]
    #[derive(Template)]
    #[template(path = "components/check.html")]
    struct ComponentCheck {
        chunks: Vec<Chunk>,
        num_view: NumView,
        grade_view: GradeView,
        score_view: ScoreView,
        table: ProductTable,
        label_view: NutritionLabel,
        fish_view: FishTable,
        mercury_view: MercuryPanel,
    }
}
