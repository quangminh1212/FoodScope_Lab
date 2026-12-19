//! Port of src/lib/export.ts: the flat dataset rows, JSON and CSV downloads.
//!
//! `Json` keeps insertion order (JS object semantics) and mirrors `JSON.stringify`:
//! `Undefined` values are omitted from objects, and non-finite numbers become null.

use std::fmt::Write as _;

use crate::config::{
    abs_url, with_base, DATA_LICENSE_NAME, DATA_LICENSE_URL, DATA_RETRIEVED, LAST_MODIFIED,
    SCORE_VERSION, SITE_NAME,
};
use crate::data::FishRecord;
use crate::format::{js_number, js_round};
use crate::score::{RequiredField, ScoreResult};

/// Ordered JSON value. `Undefined` marks a key that JS would have set to undefined.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Undefined,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(&'static str, Json)>),
}

impl From<&str> for Json {
    fn from(s: &str) -> Self {
        Json::Str(s.to_string())
    }
}

impl From<String> for Json {
    fn from(s: String) -> Self {
        Json::Str(s)
    }
}

impl From<f64> for Json {
    fn from(v: f64) -> Self {
        Json::Num(v)
    }
}

impl From<bool> for Json {
    fn from(v: bool) -> Self {
        Json::Bool(v)
    }
}

impl Json {
    /// `Some(v)` becomes the value, `None` becomes null (JS `?? null`).
    pub fn opt<T: Into<Json>>(v: Option<T>) -> Json {
        v.map_or(Json::Null, Into::into)
    }

    /// Compact form, as `JSON.stringify(value)`.
    pub fn to_compact(&self) -> String {
        let mut out = String::new();
        write_json(self, None, 0, &mut out);
        out
    }

    /// Pretty form with two-space indent, as `JSON.stringify(value, null, 2)`.
    pub fn to_pretty(&self) -> String {
        let mut out = String::new();
        write_json(self, Some(2), 0, &mut out);
        out
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn newline_indent(indent: Option<usize>, depth: usize, out: &mut String) {
    if let Some(width) = indent {
        out.push('\n');
        for _ in 0..width * depth {
            out.push(' ');
        }
    }
}

fn write_json(v: &Json, indent: Option<usize>, depth: usize, out: &mut String) {
    match v {
        Json::Null | Json::Undefined => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => {
            if n.is_finite() {
                out.push_str(&js_number(*n));
            } else {
                out.push_str("null");
            }
        }
        Json::Str(s) => write_string(s, out),
        Json::Arr(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline_indent(indent, depth + 1, out);
                write_json(item, indent, depth + 1, out);
            }
            newline_indent(indent, depth, out);
            out.push(']');
        }
        Json::Obj(entries) => {
            let present: Vec<&(&'static str, Json)> = entries
                .iter()
                .filter(|(_, v)| *v != Json::Undefined)
                .collect();
            if present.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (k, val)) in present.iter().map(|e| (e.0, &e.1)).enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline_indent(indent, depth + 1, out);
                write_string(k, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write_json(val, indent, depth + 1, out);
            }
            newline_indent(indent, depth, out);
            out.push('}');
        }
    }
}

/// One flat, machine-readable row. Nulls stay null (JSON) or empty (CSV); they are never zero.
pub type Row = Vec<(&'static str, Json)>;

pub fn to_row(f: &FishRecord) -> Row {
    let p = &f.per_100g;
    let rated = f.score.rated();
    let scientific_name = match f.scientific_name_note.as_deref().filter(|n| !n.is_empty()) {
        Some(note) => format!("{} ({note})", f.scientific_name),
        None => f.scientific_name.clone(),
    };
    let mut row: Row = vec![
        ("id", f.species.id.as_str().into()),
        ("name_en", f.name_en.as_str().into()),
        ("name_vi", f.name_vi.as_str().into()),
        ("scientific_name", scientific_name.into()),
        ("form", f.form.as_str().into()),
        ("production", f.production.as_str().into()),
        ("water_type", f.water_type.as_str().into()),
        ("energy_kcal", Json::opt(p.energy_kcal)),
        ("energy_kj", Json::opt(p.energy_kj)),
        ("protein_g", Json::opt(p.protein_g)),
        ("fat_g", Json::opt(p.fat_g)),
        ("saturated_fat_g", Json::opt(p.saturated_fat_g)),
        ("cholesterol_mg", Json::opt(p.cholesterol_mg)),
        ("sodium_mg", Json::opt(p.sodium_mg)),
        ("selenium_ug", Json::opt(p.selenium_ug)),
        ("vitamin_b12_ug", Json::opt(p.vitamin_b12_ug)),
        ("vitamin_d_ug", Json::opt(p.vitamin_d_ug)),
        ("epa_dha_mg", Json::opt(p.epa_dha_mg)),
    ];
    // Rounded to 4 dp, which avoids float noise.
    let salt_g = p
        .sodium_mg
        .map(|sodium| js_round(sodium * 2.5 * 10.0) / 10000.0);
    row.extend([
        ("salt_g_derived", Json::opt(salt_g)),
        ("hg_mean_mg_per_kg", Json::opt(f.mercury.mean_ppm)),
        (
            "fda_epa_category",
            Json::opt(f.mercury.fda_epa_category.map(|c| c.as_str())),
        ),
        ("hg_source_row", f.mercury.species_match.as_str().into()),
        (
            "score_status",
            if rated.is_some() {
                "RATED"
            } else {
                "NOT_RATED"
            }
            .into(),
        ),
        ("score_S", Json::opt(rated.map(|r| r.s))),
        (
            "nutrition_grade",
            Json::opt(rated.map(|r| r.nutrition_grade.as_str())),
        ),
        ("hg_tier", Json::opt(rated.map(|r| r.hg_tier.as_str()))),
        // Not-rated records have no final grade; JSON omits the key, CSV leaves the cell empty.
        (
            "final_grade",
            rated.map_or(Json::Undefined, |r| r.grade.as_str().into()),
        ),
        (
            "flags",
            rated
                .map(|r| {
                    r.flags
                        .iter()
                        .map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(";")
                })
                .unwrap_or_default()
                .into(),
        ),
        (
            "missing_required",
            match &f.score {
                ScoreResult::NotRated(n) => n
                    .missing
                    .iter()
                    .map(|m: &RequiredField| m.as_str())
                    .collect::<Vec<_>>()
                    .join(";"),
                ScoreResult::Rated(_) => String::new(),
            }
            .into(),
        ),
        ("score_version", SCORE_VERSION.into()),
        ("source_name", f.source.name.as_str().into()),
        ("source_id", f.source.id.as_str().into()),
        ("source_url", f.source.url.as_str().into()),
        ("source_description", f.source.description.as_str().into()),
        ("retail_countries", f.countries.join(";").into()),
    ]);
    row
}

fn row_obj(row: Row) -> Json {
    Json::Obj(row)
}

/// The JSON download: dataset metadata plus one object per species. Ends with a newline.
pub fn to_json(records: &[&FishRecord]) -> String {
    let root = Json::Obj(vec![
        (
            "name",
            format!("{SITE_NAME} fish nutrition and mercury dataset").into(),
        ),
        ("url", abs_url(&with_base("/en/data/")).into()),
        (
            "license",
            Json::Obj(vec![
                ("name", DATA_LICENSE_NAME.into()),
                ("url", DATA_LICENSE_URL.into()),
            ]),
        ),
        ("version", SCORE_VERSION.into()),
        ("date_modified", LAST_MODIFIED.into()),
        ("retrieved", DATA_RETRIEVED.into()),
        (
            "basis",
            "per 100 g edible portion, in the form sold (see \"form\")".into(),
        ),
        (
            "records",
            Json::Arr(records.iter().map(|f| row_obj(to_row(f))).collect()),
        ),
    ]);
    let mut s = root.to_pretty();
    s.push('\n');
    s
}

/// CSV cell text: null and undefined are empty; values containing quotes, commas or line breaks are quoted.
fn csv_cell(v: &Json) -> String {
    let s = match v {
        Json::Null | Json::Undefined => return String::new(),
        Json::Str(s) => s.clone(),
        Json::Num(n) => js_number(*n),
        Json::Bool(b) => b.to_string(),
        Json::Arr(_) | Json::Obj(_) => String::new(),
    };
    if s.contains(['"', ',', '\r', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// The CSV download: UTF-8 BOM, CRLF line endings, a trailing CRLF. Empty input gives an empty string.
pub fn to_csv(records: &[&FishRecord]) -> String {
    let rows: Vec<Row> = records.iter().map(|f| to_row(f)).collect();
    let Some(first) = rows.first() else {
        return String::new();
    };
    let header: Vec<&str> = first.iter().map(|(k, _)| *k).collect();
    let mut lines = vec![header.join(",")];
    for row in &rows {
        let cells: Vec<String> = header
            .iter()
            .map(|k| {
                row.iter()
                    .find(|(rk, _)| rk == k)
                    .map_or(String::new(), |(_, v)| csv_cell(v))
            })
            .collect();
        lines.push(cells.join(","));
    }
    format!("\u{feff}{}\r\n", lines.join("\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{get_fish, FISH};

    #[test]
    fn csv_has_one_line_per_fish_plus_header() {
        let all: Vec<&FishRecord> = FISH.iter().collect();
        let csv = to_csv(&all);
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.ends_with("\r\n"));
        assert_eq!(
            csv.trim_end_matches("\r\n").split("\r\n").count(),
            FISH.len() + 1
        );
    }

    #[test]
    fn empty_csv_is_empty() {
        assert_eq!(to_csv(&[]), "");
    }

    #[test]
    fn snakehead_sodium_is_null_in_json() {
        let snake = get_fish("snakehead").expect("snakehead exists");
        let json = to_json(&[snake]);
        assert!(json.contains("\"sodium_mg\": null"));
        assert!(json.ends_with("}\n"));
    }

    #[test]
    fn not_rated_rows_omit_final_grade_in_json() {
        let rows: Vec<&FishRecord> = FISH.iter().filter(|f| !f.score.is_rated()).collect();
        if let Some(f) = rows.first() {
            assert!(!to_json(&[*f]).contains("final_grade"));
        }
    }

    #[test]
    fn json_strings_escape_like_js() {
        let v = Json::Obj(vec![("k", "a\"b\\c\n\u{1}".into())]);
        assert_eq!(v.to_compact(), "{\"k\":\"a\\\"b\\\\c\\n\\u0001\"}");
    }

    #[test]
    fn pretty_empty_containers() {
        assert_eq!(Json::Arr(vec![]).to_pretty(), "[]");
        assert_eq!(Json::Obj(vec![]).to_pretty(), "{}");
    }
}
