//! Port of src/lib/schema.ts.
//!
//! zod `.strict()` becomes `#[serde(deny_unknown_fields)]`. zod `.nullable()`
//! (key must be present, value may be null) becomes `deserialize_with = "present"`.
//! Each `.refine(...)` and regex/min-length rule becomes a `validate` check.
//! Regexes are hand-written because the crate has no regex dependency.

use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize};

/// Requires the key to be present even when its value is null.
pub fn present<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(d)
}

/// `^[a-z0-9]+(?:-[a-z0-9]+)*$`
pub fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `^[A-Z]{2}$`
pub fn is_country_code(s: &str) -> bool {
    s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// `^\d{4}-\d{2}-\d{2}$`
pub fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

/// Approximates zod's `.url()` (`new URL()` accepts it): scheme, `://`, non-empty host, no whitespace.
pub fn is_url(s: &str) -> bool {
    let Some((scheme, rest)) = s.split_once("://") else {
        return false;
    };
    let scheme_ok = scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '.' || c == '-');
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    scheme_ok && !host.is_empty() && !s.chars().any(char::is_whitespace)
}

fn nonempty(s: &str) -> bool {
    !s.is_empty()
}

/// `z.number().finite().nonnegative().nullable()` on an already-present value.
fn nonneg_opt(v: Option<f64>) -> bool {
    match v {
        Some(x) => x.is_finite() && x >= 0.0,
        None => true,
    }
}

/// Parses one embedded JSON file and runs its schema checks. Returns every problem found.
pub fn load<T>(name: &str, raw: &str, validate: impl FnOnce(&T) -> Vec<String>) -> Result<T, String>
where
    T: DeserializeOwned,
{
    let parsed: T = serde_json::from_str(raw).map_err(|e| format!("{name}: {e}"))?;
    let problems = validate(&parsed);
    if problems.is_empty() {
        Ok(parsed)
    } else {
        Err(format!("{name}: {}", problems.join("; ")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Per100g {
    #[serde(deserialize_with = "present")]
    pub energy_kcal: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub energy_kj: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub protein_g: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub fat_g: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub saturated_fat_g: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub cholesterol_mg: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub sodium_mg: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub selenium_ug: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub vitamin_b12_ug: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub vitamin_d_ug: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub epa_dha_mg: Option<f64>,
}

impl Per100g {
    fn validate(&self) -> Vec<String> {
        let all = [
            self.energy_kcal,
            self.energy_kj,
            self.protein_g,
            self.fat_g,
            self.saturated_fat_g,
            self.cholesterol_mg,
            self.sodium_mg,
            self.selenium_ug,
            self.vitamin_b12_ug,
            self.vitamin_d_ug,
            self.epa_dha_mg,
        ];
        if all.iter().all(|v| nonneg_opt(*v)) {
            Vec::new()
        } else {
            vec!["per_100g values must be finite and nonnegative".into()]
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Production {
    Farmed,
    Wild,
    Mixed,
}

impl Production {
    pub fn as_str(self) -> &'static str {
        match self {
            Production::Farmed => "farmed",
            Production::Wild => "wild",
            Production::Mixed => "mixed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaterType {
    Marine,
    Freshwater,
    Diadromous,
}

impl WaterType {
    pub fn as_str(self) -> &'static str {
        match self {
            WaterType::Marine => "marine",
            WaterType::Freshwater => "freshwater",
            WaterType::Diadromous => "diadromous",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesSource {
    pub name: String,
    pub id: String,
    pub url: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Species {
    pub id: String,
    pub name_en: String,
    pub name_vi: String,
    /// Latin name(s) only; explanatory notes go in `scientific_name_note(_vi)`.
    pub scientific_name: String,
    #[serde(default)]
    pub scientific_name_note: Option<String>,
    #[serde(default)]
    pub scientific_name_note_vi: Option<String>,
    pub form: String,
    pub form_vi: String,
    pub production: Production,
    pub water_type: WaterType,
    pub per_100g: Per100g,
    pub source: SpeciesSource,
    pub notes: String,
    pub notes_vi: String,
}

impl Species {
    fn validate(&self, out: &mut Vec<String>) {
        let id = &self.id;
        if !is_slug(id) {
            out.push(format!("species id \"{id}\" must be a lowercase slug"));
        }
        if !nonempty(&self.name_en) || !nonempty(&self.name_vi) {
            out.push(format!("{id}: name_en and name_vi must not be empty"));
        }
        if !nonempty(&self.scientific_name) || self.scientific_name.contains(['(', ')']) {
            out.push(format!("{id}: scientific_name holds Latin names only"));
        }
        for (label, v) in [
            ("scientific_name_note", &self.scientific_name_note),
            ("scientific_name_note_vi", &self.scientific_name_note_vi),
        ] {
            if let Some(v) = v {
                if !nonempty(v) {
                    out.push(format!("{id}: {label} must not be empty"));
                }
            }
        }
        if !nonempty(&self.form) || !nonempty(&self.form_vi) {
            out.push(format!("{id}: form and form_vi must not be empty"));
        }
        let s = &self.source;
        if !nonempty(&s.name) || !nonempty(&s.id) || !nonempty(&s.description) || !is_url(&s.url) {
            out.push(format!(
                "{id}: source needs name, id, description and a URL"
            ));
        }
        self.per_100g
            .validate()
            .into_iter()
            .for_each(|p| out.push(format!("{id}: {p}")));
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeciesFile {
    pub species: Vec<Species>,
    pub caveats: Vec<String>,
    pub caveats_vi: Vec<String>,
}

impl SpeciesFile {
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.species.is_empty() {
            out.push("species must not be empty".into());
        }
        for s in &self.species {
            s.validate(&mut out);
        }
        if self.caveats_vi.len() != self.caveats.len() {
            out.push("caveats_vi must match caveats".into());
        }
        if !self
            .species
            .iter()
            .all(|s| s.notes.is_empty() == s.notes_vi.is_empty())
        {
            out.push("notes_vi must be present when notes is".into());
        }
        if !self
            .species
            .iter()
            .all(|s| s.scientific_name_note.is_none() == s.scientific_name_note_vi.is_none())
        {
            out.push(
                "scientific_name_note and scientific_name_note_vi must be set together".into(),
            );
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum FdaCategory {
    #[serde(rename = "best-choice")]
    BestChoice,
    #[serde(rename = "good-choice")]
    GoodChoice,
    #[serde(rename = "choices-to-avoid")]
    ChoicesToAvoid,
}

impl FdaCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            FdaCategory::BestChoice => "best-choice",
            FdaCategory::GoodChoice => "good-choice",
            FdaCategory::ChoicesToAvoid => "choices-to-avoid",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MercuryRow {
    pub species_match: String,
    pub species_match_vi: String,
    #[serde(deserialize_with = "present")]
    pub mean_ppm: Option<f64>,
    #[serde(deserialize_with = "present")]
    pub fda_epa_category: Option<FdaCategory>,
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guidance {
    pub authority: String,
    pub authority_vi: String,
    pub summary: String,
    pub summary_vi: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SafetyFile {
    pub mercury: Vec<MercuryRow>,
    pub guidance: Vec<Guidance>,
    pub sustainability_notes: Vec<String>,
    pub sustainability_notes_vi: Vec<String>,
}

impl SafetyFile {
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.mercury.is_empty() {
            out.push("mercury must not be empty".into());
        }
        for m in &self.mercury {
            if !nonempty(&m.species_match) || !nonempty(&m.species_match_vi) {
                out.push("mercury species_match and species_match_vi must not be empty".into());
            }
            if !nonneg_opt(m.mean_ppm) {
                out.push(format!(
                    "mercury mean_ppm must be finite and nonnegative ({})",
                    m.species_match
                ));
            }
            if !is_url(&m.source_url) {
                out.push(format!(
                    "mercury source_url is not a URL ({})",
                    m.species_match
                ));
            }
        }
        for g in &self.guidance {
            if !nonempty(&g.authority)
                || !nonempty(&g.authority_vi)
                || !nonempty(&g.summary)
                || !nonempty(&g.summary_vi)
            {
                out.push(format!(
                    "guidance fields must not be empty ({})",
                    g.authority
                ));
            }
            if !is_url(&g.url) {
                out.push(format!("guidance url is not a URL ({})", g.authority));
            }
        }
        if self.sustainability_notes_vi.len() != self.sustainability_notes.len() {
            out.push("sustainability_notes_vi must match".into());
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositionTable {
    pub name: String,
    pub name_vi: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationalFishAdvice {
    pub authority: String,
    pub authority_vi: String,
    pub summary: String,
    pub summary_vi: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Country {
    pub code: String,
    pub name_en: String,
    pub name_vi: String,
    pub major_retailers: Vec<String>,
    pub commonly_retailed_species: Vec<String>,
    pub commonly_retailed_species_vi: Vec<String>,
    pub national_composition_table: CompositionTable,
    pub national_fish_advice: NationalFishAdvice,
    pub labeling_rules: String,
    pub labeling_rules_vi: String,
    pub sources: Vec<String>,
}

impl Country {
    fn validate(&self, out: &mut Vec<String>) {
        let code = &self.code;
        if !is_country_code(code) {
            out.push(format!(
                "country code \"{code}\" must be two uppercase letters"
            ));
        }
        if !nonempty(&self.name_en) || !nonempty(&self.name_vi) {
            out.push(format!("{code}: country names must not be empty"));
        }
        if self
            .commonly_retailed_species_vi
            .iter()
            .any(|s| !nonempty(s))
        {
            out.push(format!(
                "{code}: commonly_retailed_species_vi entries must not be empty"
            ));
        }
        let t = &self.national_composition_table;
        if !nonempty(&t.name_vi) || !is_url(&t.url) {
            out.push(format!(
                "{code}: national_composition_table needs name_vi and a URL"
            ));
        }
        let a = &self.national_fish_advice;
        if !nonempty(&a.authority_vi) || !nonempty(&a.summary_vi) || !is_url(&a.url) {
            out.push(format!(
                "{code}: national_fish_advice needs authority_vi, summary_vi and a URL"
            ));
        }
        if !nonempty(&self.labeling_rules_vi) {
            out.push(format!("{code}: labeling_rules_vi must not be empty"));
        }
        if !self.sources.iter().all(|u| is_url(u)) {
            out.push(format!("{code}: sources must be URLs"));
        }
        if self.commonly_retailed_species_vi.len() != self.commonly_retailed_species.len() {
            out.push(format!(
                "{code}: commonly_retailed_species_vi must match commonly_retailed_species"
            ));
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountriesFile {
    pub countries: Vec<Country>,
}

impl CountriesFile {
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.countries.is_empty() {
            out.push("countries must not be empty".into());
        }
        for c in &self.countries {
            c.validate(&mut out);
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RetailRetailer {
    pub id: String,
    pub name: String,
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RetailLabel {
    pub retailer_id: String,
    pub label_vi: String,
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RetailExample {
    pub retailer_id: String,
    pub name_vi: String,
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RetailCategory {
    pub id: String,
    pub name_en: String,
    pub name_vi: String,
    pub retailer_labels: Vec<RetailLabel>,
    pub examples: Vec<RetailExample>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RetailFoodMarket {
    pub country_code: String,
    pub snapshot_date: String,
    pub scope_en: String,
    pub scope_vi: String,
    pub retailers: Vec<RetailRetailer>,
    pub categories: Vec<RetailCategory>,
}

impl RetailFoodMarket {
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !is_country_code(&self.country_code) {
            out.push("retail country_code must be two uppercase letters".into());
        }
        if !is_iso_date(&self.snapshot_date) {
            out.push("retail snapshot_date must be YYYY-MM-DD".into());
        }
        if !nonempty(&self.scope_en) || !nonempty(&self.scope_vi) {
            out.push("retail scope_en and scope_vi must not be empty".into());
        }
        if self.retailers.len() < 2 {
            out.push("retailers needs at least two entries".into());
        }
        for r in &self.retailers {
            if !is_slug(&r.id) || !nonempty(&r.name) || !is_url(&r.source_url) {
                out.push(format!("retailer \"{}\" is malformed", r.id));
            }
        }
        if self.categories.is_empty() {
            out.push("categories must not be empty".into());
        }
        for c in &self.categories {
            if !is_slug(&c.id) || !nonempty(&c.name_en) || !nonempty(&c.name_vi) {
                out.push(format!("category \"{}\" is malformed", c.id));
            }
            if c.retailer_labels.is_empty() || c.examples.is_empty() {
                out.push(format!("category \"{}\" needs labels and examples", c.id));
            }
            for l in &c.retailer_labels {
                if !is_slug(&l.retailer_id) || !nonempty(&l.label_vi) || !is_url(&l.source_url) {
                    out.push(format!(
                        "category \"{}\" has a malformed retailer label",
                        c.id
                    ));
                }
            }
            for e in &c.examples {
                if !is_slug(&e.retailer_id) || !nonempty(&e.name_vi) || !is_url(&e.source_url) {
                    out.push(format!("category \"{}\" has a malformed example", c.id));
                }
            }
        }
        // Refinements: unique ids, and every label/example must name a listed retailer.
        let mut retailer_ids: Vec<&str> = self.retailers.iter().map(|r| r.id.as_str()).collect();
        retailer_ids.sort_unstable();
        retailer_ids.dedup();
        if retailer_ids.len() != self.retailers.len() {
            out.push("retailer ids must be unique".into());
        }
        let mut category_ids: Vec<&str> = self.categories.iter().map(|c| c.id.as_str()).collect();
        category_ids.sort_unstable();
        category_ids.dedup();
        if category_ids.len() != self.categories.len() {
            out.push("food category ids must be unique".into());
        }
        let known = |id: &str| retailer_ids.binary_search(&id).is_ok();
        let refs_ok = self.categories.iter().all(|c| {
            c.retailer_labels.iter().all(|l| known(&l.retailer_id))
                && c.examples.iter().all(|e| known(&e.retailer_id))
        });
        if !refs_ok {
            out.push("each category label and example must refer to a listed retailer".into());
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceValue {
    pub name: String,
    pub name_vi: String,
    pub value: String,
    pub value_vi: String,
    pub source: String,
    /// Localized source line, for entries that describe rather than title a source.
    #[serde(default)]
    pub source_vi: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MethodologyFile {
    pub score_method_markdown: String,
    pub score_method_markdown_vi: String,
    pub score_pseudocode: String,
    pub score_pseudocode_vi: String,
    pub reference_values: Vec<ReferenceValue>,
    pub web_standards_checklist: Vec<String>,
}

impl MethodologyFile {
    pub fn validate(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (label, v) in [
            ("score_method_markdown", &self.score_method_markdown),
            ("score_method_markdown_vi", &self.score_method_markdown_vi),
            ("score_pseudocode", &self.score_pseudocode),
            ("score_pseudocode_vi", &self.score_pseudocode_vi),
        ] {
            if !nonempty(v) {
                out.push(format!("methodology {label} must not be empty"));
            }
        }
        for r in &self.reference_values {
            if !nonempty(&r.name_vi) || !nonempty(&r.value_vi) || !is_url(&r.url) {
                out.push(format!("reference value \"{}\" is malformed", r.name));
            }
            if r.source_vi.as_deref().is_some_and(|s| !nonempty(s)) {
                out.push(format!(
                    "reference value \"{}\": source_vi must not be empty",
                    r.name
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_regex_equivalent() {
        assert!(is_slug("atlantic-salmon-farmed"));
        assert!(is_slug("h2o"));
        assert!(!is_slug(""));
        assert!(!is_slug("-a"));
        assert!(!is_slug("a-"));
        assert!(!is_slug("a--b"));
        assert!(!is_slug("Atlantic"));
        assert!(!is_slug("a_b"));
    }

    #[test]
    fn country_code_and_date_regex_equivalent() {
        assert!(is_country_code("VN"));
        assert!(!is_country_code("vn"));
        assert!(!is_country_code("VNM"));
        assert!(is_iso_date("2026-11-15"));
        assert!(!is_iso_date("2026-1-15"));
        assert!(!is_iso_date("2026/11/15"));
    }

    #[test]
    fn url_check() {
        assert!(is_url("https://www.fda.gov/food/x"));
        assert!(!is_url("not a url"));
        assert!(!is_url("https://"));
        assert!(!is_url("https://exa mple.com"));
    }

    #[test]
    fn species_file_rejects_unknown_fields() {
        let raw = r#"{"species":[],"caveats":[],"caveats_vi":[],"extra":1}"#;
        let r: Result<SpeciesFile, _> = serde_json::from_str(raw);
        assert!(r.is_err());
    }

    #[test]
    fn nullable_field_must_be_present() {
        // `mean_ppm` is nullable but not optional: a missing key is an error, null is fine.
        let base = r#"{"species_match":"a","species_match_vi":"b","fda_epa_category":null,"source_url":"https://x.gov/a"}"#;
        assert!(serde_json::from_str::<MercuryRow>(base).is_err());
        let ok = r#"{"species_match":"a","species_match_vi":"b","mean_ppm":null,"fda_epa_category":null,"source_url":"https://x.gov/a"}"#;
        let row: MercuryRow = serde_json::from_str(ok).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(row.mean_ppm, None);
    }

    #[test]
    fn caveat_length_refinement() {
        let f = SpeciesFile {
            species: vec![],
            caveats: vec!["a".into()],
            caveats_vi: vec![],
        };
        assert!(f
            .validate()
            .iter()
            .any(|p| p.contains("caveats_vi must match caveats")));
    }

    #[test]
    fn retail_reference_and_unique_ids() {
        let r = |id: &str| RetailRetailer {
            id: id.into(),
            name: "n".into(),
            source_url: "https://a.vn/x".into(),
        };
        let label = |rid: &str| RetailLabel {
            retailer_id: rid.into(),
            label_vi: "x".into(),
            source_url: "https://a.vn/x".into(),
        };
        let cat = |id: &str, rid: &str| RetailCategory {
            id: id.into(),
            name_en: "n".into(),
            name_vi: "n".into(),
            retailer_labels: vec![label(rid)],
            examples: vec![RetailExample {
                retailer_id: rid.into(),
                name_vi: "x".into(),
                source_url: "https://a.vn/x".into(),
            }],
        };
        let base =
            |retailers: Vec<RetailRetailer>, categories: Vec<RetailCategory>| RetailFoodMarket {
                country_code: "VN".into(),
                snapshot_date: "2026-11-15".into(),
                scope_en: "s".into(),
                scope_vi: "s".into(),
                retailers,
                categories,
            };
        assert!(base(vec![r("a"), r("b")], vec![cat("c", "a")])
            .validate()
            .is_empty());
        assert!(!base(vec![r("a"), r("a")], vec![cat("c", "a")])
            .validate()
            .is_empty());
        assert!(!base(vec![r("a"), r("b")], vec![cat("c", "z")])
            .validate()
            .is_empty());
        assert!(
            !base(vec![r("a"), r("b")], vec![cat("c", "a"), cat("c", "a")])
                .validate()
                .is_empty()
        );
        assert!(!base(vec![r("a")], vec![cat("c", "a")])
            .validate()
            .is_empty());
    }
}
