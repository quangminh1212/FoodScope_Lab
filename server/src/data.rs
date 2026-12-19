//! Port of src/lib/data.ts: the embedded data files, validated once at startup,
//! and the derived fish records used by every page.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::LazyLock;

use serde::de::DeserializeOwned;

use crate::format::locale_compare;
use crate::retail::species_ids_for_retail_string;
use crate::schema::{
    load, CountriesFile, Country, FdaCategory, MercuryRow, MethodologyFile, RetailFoodMarket,
    SafetyFile, Species, SpeciesFile,
};
use crate::score::{foodscope, ScoreInput, ScoreResult};

const SPECIES_JSON: &str = include_str!("../../src/data/species.json");
const SAFETY_JSON: &str = include_str!("../../src/data/safety.json");
const COUNTRIES_JSON: &str = include_str!("../../src/data/countries.json");
const RETAIL_JSON: &str = include_str!("../../src/data/retail-food-categories-vn.json");
const METHODOLOGY_JSON: &str = include_str!("../../src/data/methodology.json");

/// Parses and validates one embedded file. Panics with the file name and every problem found.
fn must_load<T: DeserializeOwned>(
    name: &str,
    raw: &str,
    validate: impl FnOnce(&T) -> Vec<String>,
) -> T {
    load(name, raw, validate).unwrap_or_else(|e| panic!("FoodScope data is invalid: {e}"))
}

pub static SPECIES_FILE: LazyLock<SpeciesFile> =
    LazyLock::new(|| must_load("species.json", SPECIES_JSON, SpeciesFile::validate));
pub static SAFETY_FILE: LazyLock<SafetyFile> =
    LazyLock::new(|| must_load("safety.json", SAFETY_JSON, SafetyFile::validate));
pub static COUNTRIES_FILE: LazyLock<CountriesFile> =
    LazyLock::new(|| must_load("countries.json", COUNTRIES_JSON, CountriesFile::validate));
pub static VIETNAM_RETAIL_FOOD_MARKET: LazyLock<RetailFoodMarket> = LazyLock::new(|| {
    must_load(
        "retail-food-categories-vn.json",
        RETAIL_JSON,
        RetailFoodMarket::validate,
    )
});
pub static METHODOLOGY_FILE: LazyLock<MethodologyFile> = LazyLock::new(|| {
    must_load(
        "methodology.json",
        METHODOLOGY_JSON,
        MethodologyFile::validate,
    )
});

/// Explicit join from species id to one row of the FDA mercury table in safety.json.
/// Each value is a substring that must match exactly one row's species_match text.
/// Rows marked "NOT LISTED" carry a null mean.
pub const MERCURY_MATCH: &[(&str, &str)] = &[
    ("atlantic-salmon-farmed", "target: Atlantic salmon, farmed"),
    ("sockeye-salmon-wild", "target: sockeye/pink salmon"),
    ("pink-salmon-wild", "target: sockeye/pink salmon"),
    ("rainbow-trout-farmed", "TROUT (FRESHWATER)"),
    ("atlantic-cod", "COD ["),
    ("haddock", "HADDOCK"),
    ("alaska-pollock", "POLLOCK ["),
    ("tilapia", "TILAPIA ["),
    ("pangasius", "NOT LISTED: pangasius"),
    ("channel-catfish-farmed", "CATFISH ["),
    ("common-carp", "CARP ["),
    ("atlantic-mackerel", "MACKEREL ATLANTIC"),
    ("pacific-saury", "NOT LISTED: Pacific saury"),
    ("atlantic-herring", "HERRING ["),
    ("pacific-herring", "HERRING ["),
    ("european-anchovy", "ANCHOVIES"),
    ("sardine-canned-in-oil", "SARDINE ["),
    ("canned-light-tuna-in-water", "TUNA (CANNED, LIGHT)"),
    ("canned-albacore-in-water", "TUNA (CANNED, ALBACORE)"),
    ("yellowfin-tuna", "TUNA (FRESH/FROZEN, YELLOWFIN)"),
    ("skipjack-tuna", "TUNA (FRESH/FROZEN, SKIPJACK)"),
    ("swordfish", "SWORDFISH ["),
    ("mahi-mahi", "MAHI MAHI"),
    ("halibut", "HALIBUT ["),
    ("sea-bass-mixed", "BASS (SALTWATER"),
    ("florida-pompano", "NOT LISTED: pompano"),
    ("snakehead", "NOT LISTED: snakehead"),
];

/// The mercury join key for a species id, if one is defined.
pub fn mercury_key(species_id: &str) -> Option<&'static str> {
    MERCURY_MATCH
        .iter()
        .find(|(id, _)| *id == species_id)
        .map(|(_, key)| *key)
}

/// The single mercury row for a species. Errors unless exactly one row matches.
pub fn find_mercury_row<'a>(
    species_id: &str,
    rows: &'a [MercuryRow],
) -> Result<&'a MercuryRow, String> {
    let key = mercury_key(species_id)
        .ok_or_else(|| format!("No mercury mapping for species \"{species_id}\""))?;
    let hits: Vec<&'a MercuryRow> = rows
        .iter()
        .filter(|r| r.species_match.contains(key))
        .collect();
    match hits.as_slice() {
        [only] => Ok(*only),
        _ => Err(format!(
            "Mercury mapping \"{key}\" for \"{species_id}\" matched {} rows (expected 1)",
            hits.len()
        )),
    }
}

/// Values that the verified source notes flag as needing a check before they are relied on.
pub fn unverified_values(species_id: &str) -> &'static [&'static str] {
    match species_id {
        // Notes: "Vitamin D of 24.7 ug is unusually high for a lean freshwater fish ... should be checked".
        "common-carp" => &["vitamin_d_ug"],
        _ => &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormCategory {
    Raw,
    Canned,
}

impl FormCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            FormCategory::Raw => "raw",
            FormCategory::Canned => "canned",
        }
    }
}

/// ISO codes of countries whose retail list names the species explicitly.
pub fn countries_for_species<'a>(species_id: &str, countries: &'a [Country]) -> Vec<&'a str> {
    countries
        .iter()
        .filter(|c| {
            c.commonly_retailed_species
                .iter()
                .any(|s| species_ids_for_retail_string(s).contains(&species_id))
        })
        .map(|c| c.code.as_str())
        .collect()
}

/// One species with its mercury row, score and retail links.
/// Derefs to `Species`, so `record.name_en`, `record.per_100g` etc. work directly.
#[derive(Debug)]
pub struct FishRecord {
    pub species: &'static Species,
    pub mercury: &'static MercuryRow,
    pub fda_avoid_listed: bool,
    pub score: ScoreResult,
    pub form_category: FormCategory,
    pub countries: Vec<&'static str>,
}

impl Deref for FishRecord {
    type Target = Species;

    fn deref(&self) -> &Species {
        self.species
    }
}

fn build_record(
    species: &'static Species,
    mercury_rows: &'static [MercuryRow],
    countries: &'static [Country],
) -> Result<FishRecord, String> {
    let mercury = find_mercury_row(&species.id, mercury_rows)?;
    let fda_avoid_listed = mercury.fda_epa_category == Some(FdaCategory::ChoicesToAvoid);
    let p = &species.per_100g;
    let score = foodscope(&ScoreInput {
        protein_g: p.protein_g,
        epa_dha_mg: p.epa_dha_mg,
        sodium_mg: p.sodium_mg,
        sat_fat_g: p.saturated_fat_g,
        vit_d_ug: p.vitamin_d_ug,
        b12_ug: p.vitamin_b12_ug,
        selenium_ug: p.selenium_ug,
        hg_mean_mg_per_kg: mercury.mean_ppm,
        fda_avoid_listed,
    });
    let form_category = if species.form.to_ascii_lowercase().starts_with("canned") {
        FormCategory::Canned
    } else {
        FormCategory::Raw
    };
    Ok(FishRecord {
        species,
        mercury,
        fda_avoid_listed,
        score,
        form_category,
        countries: countries_for_species(&species.id, countries),
    })
}

/// Countries from the validated countries file.
pub fn countries() -> &'static [Country] {
    &COUNTRIES_FILE.countries
}

/// All fish records, in species.json order.
pub static FISH: LazyLock<Vec<FishRecord>> = LazyLock::new(|| {
    SPECIES_FILE
        .species
        .iter()
        .map(|s| build_record(s, &SAFETY_FILE.mercury, &COUNTRIES_FILE.countries))
        .collect::<Result<Vec<_>, _>>()
        .unwrap_or_else(|e| panic!("FoodScope data is invalid: {e}"))
});

/// Default ordering: rated first by unrounded S (desc), then by English name.
pub fn by_score(a: &FishRecord, b: &FishRecord) -> Ordering {
    let sa = a.score.rated().map_or(f64::NEG_INFINITY, |r| r.s_raw);
    let sb = b.score.rated().map_or(f64::NEG_INFINITY, |r| r.s_raw);
    sb.partial_cmp(&sa)
        .unwrap_or(Ordering::Equal)
        .then_with(|| locale_compare(&a.name_en, &b.name_en))
}

/// Fish sorted by `by_score`.
pub static FISH_SORTED: LazyLock<Vec<&'static FishRecord>> = LazyLock::new(|| {
    let mut v: Vec<&'static FishRecord> = FISH.iter().collect();
    v.sort_by(|a, b| by_score(a, b));
    v
});

/// Lookup by species id.
pub static FISH_BY_ID: LazyLock<HashMap<&'static str, &'static FishRecord>> =
    LazyLock::new(|| FISH.iter().map(|f| (f.species.id.as_str(), f)).collect());

/// The fish record for a species id, if it exists.
pub fn get_fish(id: &str) -> Option<&'static FishRecord> {
    FISH_BY_ID.get(id).copied()
}

/// Forces every data file and derived record, so any invalid data panics at startup.
pub fn init() {
    LazyLock::force(&SPECIES_FILE);
    LazyLock::force(&SAFETY_FILE);
    LazyLock::force(&COUNTRIES_FILE);
    LazyLock::force(&VIETNAM_RETAIL_FOOD_MARKET);
    LazyLock::force(&METHODOLOGY_FILE);
    LazyLock::force(&FISH);
    LazyLock::force(&FISH_SORTED);
    LazyLock::force(&FISH_BY_ID);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_loads_and_validates() {
        init();
    }

    #[test]
    fn has_27_species_and_every_one_maps_to_mercury() {
        assert_eq!(FISH.len(), 27);
        for f in FISH.iter() {
            assert!(
                mercury_key(&f.species.id).is_some(),
                "no mercury key for {}",
                f.species.id
            );
        }
    }

    #[test]
    fn country_codes_in_file_order() {
        let codes: Vec<&str> = countries().iter().map(|c| c.code.as_str()).collect();
        assert_eq!(codes, ["VN", "US", "JP", "KR", "GB", "DE", "FR", "AU"]);
    }

    #[test]
    fn salmon_is_retailed_in_eight_countries() {
        let salmon = get_fish("atlantic-salmon-farmed").expect("salmon exists");
        assert_eq!(salmon.countries.len(), 8);
    }

    #[test]
    fn snakehead_has_null_sodium() {
        let snake = get_fish("snakehead").expect("snakehead exists");
        assert_eq!(snake.per_100g.sodium_mg, None);
    }

    #[test]
    fn sorted_puts_rated_first_by_score() {
        let first_unrated = FISH_SORTED
            .iter()
            .position(|f| !f.score.is_rated())
            .unwrap_or(FISH_SORTED.len());
        assert!(FISH_SORTED[..first_unrated]
            .iter()
            .all(|f| f.score.is_rated()));
        let scores: Vec<f64> = FISH_SORTED[..first_unrated]
            .iter()
            .filter_map(|f| f.score.rated().map(|r| r.s_raw))
            .collect();
        assert!(scores.windows(2).all(|w| w[0] >= w[1]));
    }

    #[test]
    fn unknown_species_is_none() {
        assert!(get_fish("no-such-fish").is_none());
    }

    #[test]
    fn find_mercury_row_rejects_unknown_species() {
        assert!(find_mercury_row("no-such-fish", &SAFETY_FILE.mercury).is_err());
    }
}
