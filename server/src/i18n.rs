//! Port of src/lib/i18n.ts: the language enum, every UI string in English and
//! Vietnamese, and the helpers that build localized paths and fill placeholders.
//!
//! Key names follow the TS dictionary, converted to snake_case (`nav.products`,
//! `fish_detail.label_title`). The dictionary structs are typed, so a missing or
//! misspelled key is a compile error and both languages always share one shape.
//!
//! Placeholders keep the TS spelling (`{n}`, `{total}`, `{usdaChanges}`). `fill`
//! only substitutes `\w+` names, so `{github-privacy}` in the privacy text is left
//! as written and must be replaced by the template explicitly.

use crate::config::{base_path, with_base};
use crate::data::FormCategory;
use crate::schema::{Country, FdaCategory, Production, Species, WaterType};
use crate::score::{Grade, HgTier, RequiredField, ScoreFlag};

/// A UI string.
pub type Text = &'static str;
/// A list of UI paragraphs or bullet strings.
pub type TextList = &'static [&'static str];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    En,
    Vi,
}

pub const LANGS: [Lang; 2] = [Lang::En, Lang::Vi];
pub const DEFAULT_LANG: Lang = Lang::En;

impl Lang {
    /// The URL segment and `lang` attribute value: "en" or "vi".
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Vi => "vi",
        }
    }

    /// Parses a URL segment. Anything other than "en" or "vi" gives `None`.
    pub fn parse(s: &str) -> Option<Lang> {
        match s {
            "en" => Some(Lang::En),
            "vi" => Some(Lang::Vi),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Dict {
    pub lang_name: Text,
    pub other_lang_label: Text,
    pub switch_lang: Text,
    pub skip: Text,
    pub site_tagline: Text,
    pub nav_label: Text,
    pub footer_nav_label: Text,
    pub breadcrumb_label: Text,
    pub nav: NavStrings,
    pub theme: ThemeStrings,
    pub footer: FooterStrings,
    pub not_reported: Text,
    pub not_available: Text,
    pub per_100: Text,
    pub form: Text,
    pub production: Text,
    pub water_type: Text,
    pub production_values: ProductionValues,
    pub water_values: WaterValues,
    pub form_values: FormValues,
    pub grade: GradeStrings,
    pub hg_tier: HgTierStrings,
    pub hg_category: HgCategoryStrings,
    pub flags: FlagStrings,
    pub missing_fields: MissingFieldStrings,
    pub nutrients: NutrientStrings,
    pub table: TableStrings,
    pub filters: FilterStrings,
    pub home: HomeStrings,
    pub findings: FindingStrings,
    pub fish_index: FishIndexStrings,
    pub fish_detail: FishDetailStrings,
    pub search: SearchStrings,
    pub compare: CompareStrings,
    pub countries_index: CountriesIndexStrings,
    pub country_detail: CountryDetailStrings,
    pub methodology: MethodologyStrings,
    pub sources: SourcesStrings,
    pub data: DataStrings,
    pub about: AboutStrings,
    pub privacy: PrivacyStrings,
    pub disclaimer: DisclaimerStrings,
    pub not_found: NotFoundStrings,
    pub method_link: Text,
    pub disclaimer_short: Text,
    pub source_label: Text,
    pub retrieved: Text,
    pub english_source: Text,
    pub catalog: CatalogStrings,
    pub layout: LayoutStrings,
    pub abbr: AbbrStrings,
}

#[derive(Debug)]
pub struct NavStrings {
    pub home: Text,
    pub products: Text,
    pub fish: Text,
    pub compare: Text,
    pub search: Text,
    pub countries: Text,
    pub methodology: Text,
    pub sources: Text,
    pub data: Text,
    pub about: Text,
    pub privacy: Text,
    pub disclaimer: Text,
}

#[derive(Debug)]
pub struct ThemeStrings {
    pub toggle: Text,
    pub light: Text,
    pub dark: Text,
}

#[derive(Debug)]
pub struct FooterStrings {
    pub corrections: Text,
    pub not_advice: Text,
    pub license: Text,
    pub updated: Text,
    pub version: Text,
    pub independence: Text,
}

#[derive(Debug)]
pub struct ProductionValues {
    pub farmed: Text,
    pub wild: Text,
    pub mixed: Text,
}

impl ProductionValues {
    pub fn for_production(&self, production: Production) -> Text {
        match production {
            Production::Farmed => self.farmed,
            Production::Wild => self.wild,
            Production::Mixed => self.mixed,
        }
    }
}

#[derive(Debug)]
pub struct WaterValues {
    pub marine: Text,
    pub freshwater: Text,
    pub diadromous: Text,
}

impl WaterValues {
    pub fn for_water(&self, water: WaterType) -> Text {
        match water {
            WaterType::Marine => self.marine,
            WaterType::Freshwater => self.freshwater,
            WaterType::Diadromous => self.diadromous,
        }
    }
}

#[derive(Debug)]
pub struct FormValues {
    pub raw: Text,
    pub canned: Text,
}

impl FormValues {
    pub fn for_form(&self, form: FormCategory) -> Text {
        match form {
            FormCategory::Raw => self.raw,
            FormCategory::Canned => self.canned,
        }
    }
}

#[derive(Debug)]
pub struct GradeStrings {
    pub label: Text,
    /// TS key `final`, renamed because `final` is reserved in Rust.
    pub final_grade: Text,
    pub nutrition: Text,
    pub not_rated: Text,
    pub text: GradeLetters,
    pub cap_note: Text,
}

#[derive(Debug)]
pub struct GradeLetters {
    pub a: Text,
    pub b: Text,
    pub c: Text,
    pub d: Text,
    pub e: Text,
}

impl GradeLetters {
    pub fn for_grade(&self, grade: Grade) -> Text {
        match grade {
            Grade::A => self.a,
            Grade::B => self.b,
            Grade::C => self.c,
            Grade::D => self.d,
            Grade::E => self.e,
        }
    }
}

#[derive(Debug)]
pub struct HgTierStrings {
    pub hg0: Text,
    pub hg1: Text,
    pub hg2: Text,
    pub hg3: Text,
    /// TS key `UNKNOWN`.
    pub unknown: Text,
}

impl HgTierStrings {
    pub fn for_tier(&self, tier: HgTier) -> Text {
        match tier {
            HgTier::Hg0 => self.hg0,
            HgTier::Hg1 => self.hg1,
            HgTier::Hg2 => self.hg2,
            HgTier::Hg3 => self.hg3,
            HgTier::Unknown => self.unknown,
        }
    }
}

#[derive(Debug)]
pub struct HgCategoryStrings {
    pub best_choice: Text,
    pub good_choice: Text,
    pub choices_to_avoid: Text,
    pub split: Text,
    pub none: Text,
}

impl HgCategoryStrings {
    /// `None` (not listed by FDA/EPA) maps to `none`.
    pub fn for_category(&self, category: Option<FdaCategory>) -> Text {
        match category {
            Some(FdaCategory::BestChoice) => self.best_choice,
            Some(FdaCategory::GoodChoice) => self.good_choice,
            Some(FdaCategory::ChoicesToAvoid) => self.choices_to_avoid,
            None => self.none,
        }
    }
}

#[derive(Debug)]
pub struct FlagStrings {
    pub provisional_hg_not_assessed: Text,
    pub limit_1_serving_week: Text,
    pub provisional_incomplete_micronutrients: Text,
}

impl FlagStrings {
    pub fn for_flag(&self, flag: ScoreFlag) -> Text {
        match flag {
            ScoreFlag::ProvisionalHgNotAssessed => self.provisional_hg_not_assessed,
            ScoreFlag::Limit1ServingWeek => self.limit_1_serving_week,
            ScoreFlag::ProvisionalIncompleteMicronutrients => {
                self.provisional_incomplete_micronutrients
            }
        }
    }
}

#[derive(Debug)]
pub struct MissingFieldStrings {
    pub protein_g: Text,
    pub epa_dha_mg: Text,
    pub sodium_mg: Text,
    pub sat_fat_g: Text,
}

impl MissingFieldStrings {
    pub fn for_field(&self, field: RequiredField) -> Text {
        match field {
            RequiredField::ProteinG => self.protein_g,
            RequiredField::EpaDhaMg => self.epa_dha_mg,
            RequiredField::SodiumMg => self.sodium_mg,
            RequiredField::SatFatG => self.sat_fat_g,
        }
    }
}

#[derive(Debug)]
pub struct NutrientStrings {
    pub energy: Text,
    pub protein: Text,
    pub fat: Text,
    pub sat_fat: Text,
    pub cholesterol: Text,
    pub sodium: Text,
    pub salt: Text,
    pub epa_dha: Text,
    pub vit_d: Text,
    pub b12: Text,
    pub selenium: Text,
    pub mercury: Text,
}

#[derive(Debug)]
pub struct TableStrings {
    pub name: Text,
    pub grade: Text,
    pub score: Text,
    pub energy: Text,
    pub protein: Text,
    pub epa_dha: Text,
    pub sodium: Text,
    pub mercury: Text,
    pub sort_by: Text,
    pub sorted_asc: Text,
    pub sorted_desc: Text,
    pub scroll_hint: Text,
}

#[derive(Debug)]
pub struct FilterStrings {
    pub legend: Text,
    pub country: Text,
    pub water: Text,
    pub production: Text,
    pub form: Text,
    pub grade: Text,
    pub any: Text,
    pub apply: Text,
    pub reset: Text,
    pub showing: Text,
    pub no_js: Text,
}

#[derive(Debug)]
pub struct HomeStrings {
    pub title: Text,
    /// second half of the hero headline, set in the serif italic voice
    pub title_tail: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub cta_table: Text,
    pub cta_method: Text,
    pub findings_title: Text,
    pub top_title: Text,
    pub top_caption: Text,
    pub countries_title: Text,
    pub countries_lede: Text,
    pub vn_title: Text,
    pub vn_body: Text,
    pub vn_cta: Text,
    pub about_title: Text,
    pub about_body: Text,
}

#[derive(Debug)]
pub struct FindingStrings {
    pub rated: Text,
    pub grade_a: Text,
    pub capped: Text,
    pub hg_unknown: Text,
    pub omega: Text,
}

#[derive(Debug)]
pub struct FishIndexStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub caption: Text,
    pub downloads: Text,
}

#[derive(Debug)]
pub struct FishDetailStrings {
    pub meta_title: Text,
    pub description: Text,
    pub label_title: Text,
    pub label_caption: Text,
    pub ri_column: Text,
    pub ri_note: Text,
    pub weekly: Text,
    pub no_ri: Text,
    pub unverified: Text,
    pub avoid_notice: Text,
    pub hg3_notice: Text,
    pub advice_link: Text,
    pub hg_table_link: Text,
    pub hg_old_source: Text,
    pub hg_small_sample: Text,
    pub hg_advice: HgAdviceStrings,
    pub score_title: Text,
    pub score_caption: Text,
    pub component: Text,
    pub points: Text,
    pub max: Text,
    pub positive: Text,
    pub negative: Text,
    pub total: Text,
    pub comp: FishComponentStrings,
    pub mercury_title: Text,
    pub mercury_mean: Text,
    pub mercury_row: Text,
    pub mercury_category: Text,
    pub mercury_null: Text,
    pub mercury_tier: Text,
    pub source_title: Text,
    pub source_record: Text,
    pub notes_title: Text,
    pub retail_title: Text,
    pub retail_none: Text,
    pub not_rated_body: Text,
    pub nutrition_vs_final: Text,
    pub compare_link: Text,
    pub back: Text,
}

#[derive(Debug)]
pub struct HgAdviceStrings {
    pub best_choice: Text,
    pub good_choice: Text,
    pub choices_to_avoid: Text,
}

impl HgAdviceStrings {
    /// `None` (no FDA/EPA category) gives no advice line.
    pub fn for_category(&self, category: Option<FdaCategory>) -> Option<Text> {
        match category {
            Some(FdaCategory::BestChoice) => Some(self.best_choice),
            Some(FdaCategory::GoodChoice) => Some(self.good_choice),
            Some(FdaCategory::ChoicesToAvoid) => Some(self.choices_to_avoid),
            None => None,
        }
    }
}

#[derive(Debug)]
pub struct FishComponentStrings {
    pub o: Text,
    pub pr: Text,
    pub d: Text,
    pub b: Text,
    pub se: Text,
    pub na: Text,
    pub sf: Text,
}

#[derive(Debug)]
pub struct SearchStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub label: Text,
    pub placeholder: Text,
    pub submit: Text,
    pub no_js: Text,
    pub results: Text,
    pub none: Text,
    pub kinds: SearchKinds,
}

#[derive(Debug)]
pub struct SearchKinds {
    pub fish: Text,
    pub country: Text,
    pub category: Text,
    pub product: Text,
}

impl SearchKinds {
    pub fn for_kind(&self, kind: &str) -> Option<Text> {
        match kind {
            "fish" => Some(self.fish),
            "country" => Some(self.country),
            "category" => Some(self.category),
            "product" => Some(self.product),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct CompareStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub choose: Text,
    pub submit: Text,
    pub limit: Text,
    pub caption: Text,
    pub attribute: Text,
    pub no_js: Text,
    pub selected: Text,
}

#[derive(Debug)]
pub struct CountriesIndexStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub retailers: Text,
    pub species: Text,
    pub linked: Text,
}

#[derive(Debug)]
pub struct CountryDetailStrings {
    pub meta_title: Text,
    pub description: Text,
    pub retailers: Text,
    pub species: Text,
    pub species_caption: Text,
    pub retail_item: Text,
    pub scored: Text,
    pub not_scored: Text,
    pub fct: Text,
    pub advice: Text,
    pub labelling: Text,
    pub sources: Text,
    pub food_categories: Text,
    pub food_categories_caption: Text,
    pub food_group: Text,
    pub retail_category_names: Text,
    pub example_products: Text,
    pub snapshot_date: Text,
    pub english_note: Text,
    pub retailers_note: Text,
}

#[derive(Debug)]
pub struct MethodologyStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub summary_title: Text,
    pub summary: TextList,
    pub grade_table_caption: Text,
    pub tier_table_caption: Text,
    pub tier_avoid: Text,
    pub tier_unknown: Text,
    pub band: Text,
    pub condition: Text,
    pub effect: Text,
    pub full_spec: Text,
    pub full_spec_note: Text,
    pub pseudocode: Text,
    pub references: Text,
    pub ref_caption: Text,
    pub ref_name: Text,
    pub ref_value: Text,
    pub ref_source: Text,
    pub standards: Text,
    pub standards_body: TextList,
}

#[derive(Debug)]
pub struct SourcesStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub composition: Text,
    pub composition_caption: Text,
    pub mercury: Text,
    pub mercury_caption: Text,
    pub guidance: Text,
    pub caveats: Text,
    pub sustainability: Text,
    pub references: Text,
    pub fish: Text,
    pub record: Text,
    pub row: Text,
    pub mean: Text,
    pub category: Text,
    pub used_by: Text,
}

#[derive(Debug)]
pub struct DataStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub lede: Text,
    pub files: Text,
    pub csv: Text,
    pub json: Text,
    pub market_categories_title: Text,
    pub market_categories_body: Text,
    pub auto_title: Text,
    pub auto_body: Text,
    pub auto_stats: Text,
    pub license: Text,
    pub license_body: Text,
    pub citation: Text,
    /// Empty in English; the Vietnamese text explains why the citation title stays English.
    pub citation_note: Text,
    pub license_link: Text,
    pub fields: Text,
    pub fields_body: TextList,
}

#[derive(Debug)]
pub struct AboutStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub independence_title: Text,
    pub independence: Text,
    pub corrections_title: Text,
    pub corrections: Text,
    pub changelog_title: Text,
    pub changelog: &'static [ChangelogEntry],
}

#[derive(Debug)]
pub struct ChangelogEntry {
    pub date: Text,
    pub text: Text,
}

#[derive(Debug)]
pub struct PrivacyStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub sections: &'static [PrivacySection],
}

#[derive(Debug)]
pub struct PrivacySection {
    pub h: Text,
    pub p: Text,
}

#[derive(Debug)]
pub struct DisclaimerStrings {
    pub title: Text,
    pub meta_title: Text,
    pub description: Text,
    pub paragraphs: TextList,
}

#[derive(Debug)]
pub struct NotFoundStrings {
    pub title: Text,
    pub body: Text,
    pub home: Text,
}

#[derive(Debug)]
pub struct CatalogStrings {
    pub stat_products: Text,
    pub stat_groups: Text,
    pub stat_curated: Text,
    pub ranks_title: Text,
    pub ranks_lede: Text,
    pub lowest: Text,
    pub highest: Text,
    pub see_all: Text,
    pub photos_title: Text,
    pub photos_lede: Text,
    pub index_title: Text,
    pub index_meta: Text,
    pub index_description: Text,
    pub index_lede: Text,
    pub caption: Text,
    pub col_name: Text,
    pub brand: Text,
    pub group: Text,
    pub code: Text,
    pub quantity: Text,
    pub nova: Text,
    pub nutriscore: Text,
    pub not_our_grade: Text,
    pub source_record: Text,
    pub source_curated: Text,
    pub filters_legend: Text,
    pub any: Text,
    pub apply: Text,
    pub reset: Text,
    pub showing: Text,
    pub no_js: Text,
    pub downloads: Text,
    pub detail_meta: Text,
    pub detail_description: Text,
    pub label_caption: Text,
    pub label_title: Text,
    pub amount: Text,
    pub back: Text,
    pub compare_this: Text,
    pub groups_title: Text,
    pub groups: CatalogGroupStrings,
    pub nutrients: CatalogNutrientStrings,
    pub compare_title: Text,
    pub compare_meta: Text,
    pub compare_description: Text,
    pub compare_lede: Text,
    pub compare_no_js: Text,
    pub compare_label: Text,
    pub compare_add: Text,
    pub compare_clear: Text,
    pub compare_limit: Text,
    pub compare_missing: Text,
    pub compare_selected: Text,
    pub compare_caption: Text,
    pub compare_attribute: Text,
    pub method_title: Text,
    pub method_meta: Text,
    pub method_description: Text,
    pub method_lede: Text,
    pub method: TextList,
    pub sources_title: Text,
    pub sources_meta: Text,
    pub sources_description: Text,
    pub sources_lede: Text,
    pub sources_off: Text,
    pub sources_curated: Text,
    pub data_title: Text,
    pub data_meta: Text,
    pub data_description: Text,
    pub data_lede: Text,
    pub data_csv: Text,
    pub data_json: Text,
    pub data_licence: Text,
}

#[derive(Debug)]
pub struct CatalogGroupStrings {
    pub noodles: Text,
    pub dairy: Text,
    pub drinks: Text,
    pub snacks: Text,
    pub sweets: Text,
    pub sauces: Text,
    pub cereal: Text,
    pub other: Text,
}

impl CatalogGroupStrings {
    /// Unknown ids fall back to `other`, as the catalog does.
    pub fn for_group(&self, id: &str) -> Text {
        match id {
            "noodles" => self.noodles,
            "dairy" => self.dairy,
            "drinks" => self.drinks,
            "snacks" => self.snacks,
            "sweets" => self.sweets,
            "sauces" => self.sauces,
            "cereal" => self.cereal,
            _ => self.other,
        }
    }
}

#[derive(Debug)]
pub struct CatalogNutrientStrings {
    pub energy_kj: Text,
    pub energy_kcal: Text,
    pub fat: Text,
    pub saturated_fat: Text,
    pub carbohydrates: Text,
    pub sugars: Text,
    pub proteins: Text,
    pub fiber: Text,
    pub salt: Text,
    pub sodium: Text,
}

impl CatalogNutrientStrings {
    /// Keys use the catalog's nutrient ids, such as "energy-kj" and "saturated-fat".
    pub fn for_key(&self, key: &str) -> Option<Text> {
        match key {
            "energy-kj" => Some(self.energy_kj),
            "energy-kcal" => Some(self.energy_kcal),
            "fat" => Some(self.fat),
            "saturated-fat" => Some(self.saturated_fat),
            "carbohydrates" => Some(self.carbohydrates),
            "sugars" => Some(self.sugars),
            "proteins" => Some(self.proteins),
            "fiber" => Some(self.fiber),
            "salt" => Some(self.salt),
            "sodium" => Some(self.sodium),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct LayoutStrings {
    pub og_image_alt: Text,
    pub dataset_csv: Text,
    pub dataset_json: Text,
}

#[derive(Debug)]
pub struct AbbrStrings {
    pub epa: Text,
    pub dha: Text,
}

/// Replaces `{name}` placeholders (`name` is `\w+`). Unknown names stay as written.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let key_len = after
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if key_len > 0 && after.as_bytes().get(key_len) == Some(&b'}') {
            let key = &after[..key_len];
            if let Some((_, value)) = values.iter().find(|(k, _)| *k == key) {
                out.push_str(value);
                rest = &after[key_len + 1..];
                continue;
            }
        }
        out.push('{');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Builds a localized, base-prefixed path. `rest` is language-neutral, e.g. "/fish/"
/// gives "/en/fish/" (with the base path in front when one is configured).
pub fn localize_path(lang: Lang, rest: &str) -> String {
    let clean = if rest.starts_with('/') {
        rest.to_string()
    } else {
        format!("/{rest}")
    };
    with_base(&format!("/{}{clean}", lang.code()))
}

/// Strips the base path and a leading "/en" or "/vi" from a request path.
pub fn neutral_path(pathname: &str) -> String {
    let base = base_path();
    let unbased = match pathname.strip_prefix(base) {
        Some(rest) if !base.is_empty() && rest.starts_with('/') => rest,
        _ => pathname,
    };
    for prefix in ["/en", "/vi"] {
        if let Some(rest) = unbased.strip_prefix(prefix) {
            if rest.is_empty() {
                return "/".to_string();
            }
            if rest.starts_with('/') {
                return rest.to_string();
            }
        }
    }
    unbased.to_string()
}

pub fn fish_name(fish: &Species, lang: Lang) -> &str {
    match lang {
        Lang::Vi => &fish.name_vi,
        Lang::En => &fish.name_en,
    }
}

pub fn country_name(country: &Country, lang: Lang) -> &str {
    match lang {
        Lang::Vi => &country.name_vi,
        Lang::En => &country.name_en,
    }
}

/// Picks the Vietnamese variant of a data field on /vi/ pages, the English source otherwise.
pub fn pick<T>(lang: Lang, en: T, vi: T) -> T {
    match lang {
        Lang::Vi => vi,
        Lang::En => en,
    }
}

/// The dictionary for a language.
pub fn t(lang: Lang) -> &'static Dict {
    match lang {
        Lang::En => &EN,
        Lang::Vi => &VI,
    }
}

pub static EN: Dict = Dict {
    lang_name: "English",
    other_lang_label: "Tiếng Việt",
    switch_lang: "Đọc bằng tiếng Việt",
    skip: "Skip to main content",
    site_tagline: "Vietnam packaged foods, ranked by each nutrient per 100 g",
    nav_label: "Main",
    footer_nav_label: "Site information",
    breadcrumb_label: "Breadcrumb",
    nav: NavStrings {
        home: "Home",
        products: "Products",
        fish: "Fish",
        compare: "Compare",
        search: "Search",
        countries: "Countries",
        methodology: "Methodology",
        sources: "Sources",
        data: "Data download",
        about: "About & corrections",
        privacy: "Privacy",
        disclaimer: "Disclaimer",
    },
    theme: ThemeStrings {
        toggle: "Dark theme",
        light: "Light",
        dark: "Dark",
    },
    footer: FooterStrings {
        corrections: "Report an error",
        not_advice: "Informational nutrient profile, not medical advice.",
        license: "Text and code under MIT. The food table is ODbL, with CC BY 4.0 hand-checked rows.",
        updated: "Last updated",
        version: "Dataset",
        independence: "Not affiliated with Open Food Facts, Nutri-Score or any brand or retailer.",
    },
    not_reported: "not reported in source",
    not_available: "not available",
    per_100: "per 100 g, as published",
    form: "Form",
    production: "Production",
    water_type: "Water",
    production_values: ProductionValues {
        farmed: "Farmed",
        wild: "Wild",
        mixed: "Not stated / mixed",
    },
    water_values: WaterValues {
        marine: "Marine",
        freshwater: "Freshwater",
        diadromous: "Migratory (sea and river)",
    },
    form_values: FormValues {
        raw: "Raw",
        canned: "Canned",
    },
    grade: GradeStrings {
        label: "Grade",
        final_grade: "FoodScope grade",
        nutrition: "Nutrition grade",
        not_rated: "Not rated",
        text: GradeLetters {
            a: "highest",
            b: "high",
            c: "middle",
            d: "low",
            e: "lowest",
        },
        cap_note: "Capped by mercury tier",
    },
    hg_tier: HgTierStrings {
        hg0: "Low mercury (mean ≤ 0.15 mg/kg)",
        hg1: "Moderate mercury (mean 0.15–0.46 mg/kg)",
        hg2: "High mercury (mean above 0.46 mg/kg or FDA/EPA Choices to Avoid)",
        hg3: "Very high mercury (above EU limit for predatory fish)",
        unknown: "Mercury not assessed",
    },
    hg_category: HgCategoryStrings {
        best_choice: "Best Choice",
        good_choice: "Good Choice",
        choices_to_avoid: "Choice to Avoid",
        split: "No single category: the FDA/EPA advice splits this pooled table row by species",
        none: "Not listed by FDA/EPA",
    },
    flags: FlagStrings {
        provisional_hg_not_assessed: "Provisional: mercury not assessed",
        limit_1_serving_week: "FoodScope mercury tier Hg1 (mean above 0.15 mg/kg): FoodScope suggests at most 1 serving a week during pregnancy and for children. See the FDA/EPA advice category under Mercury.",
        provisional_incomplete_micronutrients: "Provisional: incomplete micronutrient data",
    },
    missing_fields: MissingFieldStrings {
        protein_g: "protein",
        epa_dha_mg: "EPA+DHA",
        sodium_mg: "sodium",
        sat_fat_g: "saturated fat",
    },
    nutrients: NutrientStrings {
        energy: "Energy",
        protein: "Protein",
        fat: "Fat",
        sat_fat: "of which saturates",
        cholesterol: "Cholesterol",
        sodium: "Sodium",
        salt: "Salt (derived: sodium × 2.5)",
        epa_dha: "EPA + DHA (omega-3)",
        vit_d: "Vitamin D",
        b12: "Vitamin B12",
        selenium: "Selenium",
        mercury: "Mercury, mean",
    },
    table: TableStrings {
        name: "Fish",
        grade: "Grade",
        score: "Score S",
        energy: "Energy (kJ / kcal)",
        protein: "Protein (g)",
        epa_dha: "EPA+DHA (mg)",
        sodium: "Sodium (mg)",
        mercury: "Mercury (mg/kg)",
        sort_by: "Sort by",
        sorted_asc: "sorted ascending",
        sorted_desc: "sorted descending",
        scroll_hint: "Fish comparison table, scrollable",
    },
    filters: FilterStrings {
        legend: "Filter fish",
        country: "Sold in",
        water: "Water",
        production: "Production",
        form: "Form",
        grade: "Grade",
        any: "Any",
        apply: "Apply filters",
        reset: "Reset filters",
        showing: "Showing {n} of {total} fish",
        no_js: "Filtering and sorting need JavaScript. The full table below is sorted by score.",
    },
    home: HomeStrings {
        title: "Packaged foods",
        title_tail: "in Vietnam",
        meta_title: "Vietnam foods ranked by nutrient",
        description: "Nutrition per 100 g for packaged foods recorded in Vietnam. Sort sugar, salt, fat and protein separately. There is no single score.",
        lede: "{n} products have a name and at least one published nutrient per 100 g. Each nutrient is ranked on its own. A blank cell was not reported. It is not zero.",
        cta_table: "See the full table",
        cta_method: "How the table is built",
        findings_title: "Key findings",
        top_title: "Highest-scoring fish",
        top_caption: "Top fish by FoodScope Score S, per 100 g as sold",
        countries_title: "Countries covered",
        countries_lede: "Retail lists and labelling rules for eight markets.",
        vn_title: "Vietnam supermarket categories",
        vn_body: "A dated, source-linked sample of the food groups on Vietnamese supermarket sites. Listing names stay in Vietnamese; no nutrition values or grades are inferred.",
        vn_cta: "See Vietnam food categories",
        about_title: "What this is (and is not)",
        about_body: "FoodScope lists published nutrient values so you can compare products. It is not a health score, not medical advice, and not a complete census of Vietnamese shops.",
    },
    findings: FindingStrings {
        rated: "{rated} of {total} fish have enough data to be graded; {notRated} are marked “Not rated”.",
        grade_a: "{n} fish reach grade A. Oily fish lead because one 100 g portion can cover a week’s EPA+DHA reference intake.",
        capped: "Mercury lowers the final grade of {n} fish: {names}.",
        hg_unknown: "{n} fish have no sourced mercury value and are graded provisionally.",
        omega: "{n} fish supply at least 1,750\u{a0}mg EPA+DHA per 100\u{a0}g, a full week of the EFSA adequate intake.",
    },
    fish_index: FishIndexStrings {
        title: "All fish",
        meta_title: "All fish: nutrition and mercury table",
        description: "Sortable table of 27 supermarket fish with FoodScope grade, energy, protein, EPA+DHA, sodium and mean mercury per 100 g.",
        lede: "Every value is per 100 g of edible portion in the form sold (raw unless stated). Select a fish for its full nutrition label and sources.",
        caption: "Fish compared per 100 g edible portion, as sold. Grades capped by mercury where applicable.",
        downloads: "Download this dataset",
    },
    fish_detail: FishDetailStrings {
        meta_title: "{name}: nutrition, mercury and grade",
        description: "{name} ({sci}), {form}: FoodScope grade {grade}, protein, EPA+DHA, sodium and mercury per 100 g with sources.",
        label_title: "Nutrition facts",
        label_caption: "Nutrition per 100 g edible portion ({form})",
        ri_column: "% reference",
        ri_note: "Reference intakes: EU Regulation 1169/2011 Annex XIII (energy 8,400\u{a0}kJ, fat 70\u{a0}g, saturates 20\u{a0}g, protein 50\u{a0}g, salt 6\u{a0}g; NRVs vitamin D 5\u{a0}µg, B12 2.5\u{a0}µg, selenium 55\u{a0}µg). EPA+DHA is shown against 1,750\u{a0}mg a week (EFSA adequate intake 250\u{a0}mg/day × 7). Energy in kJ is the figure published by the source, not kcal × 4.184.",
        weekly: "of weekly",
        no_ri: "no reference intake (EU 1169/2011 sets none)",
        unverified: "Flagged in the source notes as needing a check; shown as published.",
        avoid_notice: "FDA/EPA list this fish under “Choices to Avoid” (highest mercury levels) in their advice for people who are or might become pregnant, people who are breastfeeding, and children.",
        hg3_notice: "Mean mercury is above 1.0 mg/kg, the EU maximum level for predatory fish (Regulation (EU) 2023/915).",
        advice_link: "FDA/EPA, Advice about Eating Fish",
        hg_table_link: "FDA, Mercury Levels in Commercial Fish and Shellfish (1990–2012)",
        hg_old_source: "This row comes from an older NMFS report quoted in the FDA table, not from FDA 1990–2012 monitoring.",
        hg_small_sample: "Based on only {n} samples; use with caution.",
        hg_advice: HgAdviceStrings {
            best_choice: "FDA/EPA advice: 2 to 3 servings a week.",
            good_choice: "FDA/EPA advice: 1 serving a week.",
            choices_to_avoid: "FDA/EPA advice: avoid during pregnancy and breastfeeding, and for children.",
        },
        score_title: "How this grade was calculated",
        score_caption: "FoodScope Score v{v} components",
        component: "Component",
        points: "Points",
        max: "Max",
        positive: "Positive points",
        negative: "Negative points",
        total: "Score S = P − N",
        comp: FishComponentStrings {
            o: "Omega-3 (EPA+DHA)",
            pr: "Protein",
            d: "Vitamin D",
            b: "Vitamin B12",
            se: "Selenium",
            na: "Sodium",
            sf: "Saturated fat",
        },
        mercury_title: "Mercury",
        mercury_mean: "FDA mean mercury",
        mercury_row: "FDA table row",
        mercury_category: "FDA/EPA advice category",
        mercury_null: "No FDA mean is available for this species.",
        mercury_tier: "FoodScope mercury tier",
        source_title: "Source",
        source_record: "Source record",
        notes_title: "Notes from the source",
        retail_title: "Commonly sold in",
        retail_none: "Not named explicitly in any country retail list in this report.",
        not_rated_body: "This fish is not graded because these required values are missing in the source: {fields}.",
        nutrition_vs_final: "Nutrition grade {n}; mercury cap {c}; final grade {f}.",
        compare_link: "Compare with other fish",
        back: "Back to all fish",
    },
    search: SearchStrings {
        title: "Search",
        meta_title: "Search packaged foods",
        description: "Search the Vietnam packaged-food table by product name, Vietnamese name, brand or record id.",
        lede: "Search by product name, brand or record id.",
        label: "Search term",
        placeholder: "e.g. yogurt, sữa chua, biscuit",
        submit: "Search",
        no_js: "Search needs JavaScript. Without it, use the full product table.",
        results: "{n} results for \"{q}\".",
        none: "No results for \"{q}\".",
        kinds: SearchKinds {
            fish: "Fish",
            country: "Country",
            category: "Vietnam food category",
            product: "Product",
        },
    },
    compare: CompareStrings {
        title: "Compare fish",
        meta_title: "Compare fish side by side",
        description: "Compare up to four supermarket fish side by side: grade, energy, protein, omega-3, sodium, vitamins and mercury per 100 g.",
        lede: "Choose up to four fish. Values are per 100 g of edible portion in the form sold.",
        choose: "Choose fish to compare (up to 4)",
        submit: "Compare",
        limit: "You can compare up to 4 fish. Clear one to add another.",
        caption: "Side-by-side comparison per 100 g edible portion",
        attribute: "Attribute",
        no_js: "Choosing fish needs JavaScript. Without it, the default comparison of three fish is shown; every fish is in the full table.",
        selected: "Comparing {list}.",
    },
    countries_index: CountriesIndexStrings {
        title: "Countries",
        meta_title: "Supermarket fish by country",
        description: "Which fish supermarkets sell in Vietnam, the US, Japan, Korea, the UK, Germany, France and Australia, with labelling rules and national advice.",
        lede: "For each market: the major supermarket groups, the fish commonly sold, the national food composition table, national fish advice and nutrition-labelling rules.",
        retailers: "Major retailers",
        species: "Species listed",
        linked: "Scored in this report",
    },
    country_detail: CountryDetailStrings {
        meta_title: "Supermarket fish in {country}",
        description: "Fish commonly sold in {country} supermarkets, with grades where scored, plus labelling rules and national fish advice.",
        retailers: "Major supermarket groups",
        species: "Fish commonly sold",
        species_caption: "Fish commonly sold in {country} and their FoodScope grade where scored",
        retail_item: "Retail listing",
        scored: "Scored record",
        not_scored: "not scored in this report",
        fct: "National food composition table",
        advice: "National fish advice",
        labelling: "Nutrition labelling rules",
        sources: "Sources for this country",
        food_categories: "Food categories on Vietnamese supermarket sites",
        food_categories_caption: "A source-linked snapshot of food groups and representative catalog listings.",
        food_group: "Food group",
        retail_category_names: "Retailer labels (Vietnamese)",
        example_products: "Example listing names (Vietnamese)",
        snapshot_date: "Snapshot date",
        english_note: "Vietnamese translation by FoodScope Lab; the English original is the reference text.",
        retailers_note: "Retailer names are listed for context only; FoodScope has no relationship with them.",
    },
    methodology: MethodologyStrings {
        title: "Methodology",
        meta_title: "Methodology: FoodScope Score v1.0",
        description: "How the FoodScope A–E score for fish is calculated: components, thresholds, mercury caps, missing-data rules and limitations.",
        lede: "The FoodScope Score combines nutrient points and a mercury safety cap. It is versioned, and every input is traceable to a cited source.",
        summary_title: "In brief",
        summary: &[
            "Positive points (max 50): omega-3 EPA+DHA 20, protein 15, vitamin D 5, vitamin B12 5, selenium 5.",
            "Negative points (max 20): sodium 15, saturated fat 5. Energy is shown but not scored.",
            "Grade from S = P − N: A ≥ 32, B 20 to < 32, C 12 to < 20, D 4 to < 12, E < 4.",
            "Mercury caps the grade: moderate mercury at B, FDA/EPA “Choices to Avoid” or > 0.46 mg/kg at C, > 1.0 mg/kg at D.",
            "Missing protein, EPA+DHA, sodium or saturated fat means “Not rated”.",
            "FoodScope imputes nothing itself. Some source values are imputed by the publisher (USDA derivation codes CAZN, BFZN and BFSN, such as selenium for seven species); they are used as published and flagged in each fish’s notes. Florida pompano is a labelled proxy for golden pompano.",
        ],
        grade_table_caption: "Grade bands for the nutrition score S",
        tier_table_caption: "Mercury tiers and their effect",
        tier_avoid: "FDA/EPA “Choices to Avoid”",
        tier_unknown: "no sourced mercury value",
        band: "Band",
        condition: "Condition",
        effect: "Effect",
        full_spec: "Full specification",
        full_spec_note: "Vietnamese translation by FoodScope Lab; the English original is the reference text.",
        pseudocode: "Reference pseudocode",
        references: "Reference values",
        ref_caption: "Reference values used by the score",
        ref_name: "Reference",
        ref_value: "Value",
        ref_source: "Source",
        standards: "Accessibility and web standards",
        standards_body: &[
            "This site aims to conform to WCAG 2.2 Level AA. All content can be read without JavaScript; only filtering, sorting and choosing fish to compare need it. The site loads no third-party resources, sets no cookies, and supports light, dark and print styles.",
            "If you have trouble using any part of the site, tell us by opening an issue on {contact}.",
        ],
    },
    sources: SourcesStrings {
        title: "Sources",
        meta_title: "Sources and bibliography",
        description: "Bibliography for FoodScope: food composition tables, FDA mercury monitoring, national fish advice and labelling regulations, with retrieval dates.",
        lede: "All values were retrieved or checked on {date}. Source titles are given in their original language.",
        composition: "Food composition records",
        composition_caption: "Composition source for each fish",
        mercury: "Mercury monitoring",
        mercury_caption: "FDA mercury table rows used (mean mg/kg = ppm)",
        guidance: "Fish consumption advice",
        caveats: "Data caveats",
        sustainability: "Sustainability notes (not scored)",
        references: "Regulations and reference values",
        fish: "Fish",
        record: "Record",
        row: "Row",
        mean: "Mean (mg/kg)",
        category: "FDA/EPA category",
        used_by: "Used for",
    },
    data: DataStrings {
        title: "Data download",
        meta_title: "Download FoodScope datasets",
        description: "Download the FoodScope fish nutrition dataset and a source-linked Vietnam supermarket category snapshot under CC BY 4.0.",
        lede: "The fish nutrition dataset and the dated Vietnam supermarket category snapshot are available under the Creative Commons Attribution 4.0 licence.",
        files: "Files",
        csv: "CSV (UTF-8, comma-separated)",
        json: "JSON",
        market_categories_title: "Vietnam supermarket categories",
        market_categories_body: "A dated sample of retailer category labels and example products. Listing names remain in Vietnamese; no nutrition values or grades are inferred.",
        auto_title: "Automated source checks",
        auto_body: "Every week a scheduled job re-fetches the USDA FoodData Central records, compares the FDA mercury table and link-checks every cited source. Changes arrive as a public pull request and are published only after review.",
        auto_stats: "Last check {date}: {usda} USDA records ({usdaChanges} changed), {fda} FDA rows compared ({fdaDrift} differ), {links} source links checked ({dead} unreachable).",
        license: "Licence",
        license_body: "Data: CC BY 4.0. Source values remain subject to the terms of their original publishers (USDA FoodData Central is public domain; FDA tables are US Government works; check national tables before reuse).",
        citation: "Suggested citation",
        citation_note: "",
        license_link: "Creative Commons Attribution 4.0 International",
        fields: "Field notes",
        fields_body: &[
            "All nutrient values are per 100 g edible portion in the form stated in \"form\".",
            "Empty CSV cells and JSON null mean “not reported in source”; they are never zero.",
            "salt_g_derived = sodium_mg × 2.5 / 1000.",
            "hg_mean_mg_per_kg is the species mean from the FDA table “Mercury Levels in Commercial Fish and Shellfish (1990–2012)” (mg/kg = ppm). A few rows of that table come from older NMFS reports; hg_source_row names the exact row, its source and sample size.",
            "score_S is rounded to one decimal; grades were assigned from the unrounded value.",
            "The Vietnam category JSON is a dated, source-linked sample; it contains no prices or inferred nutrition grades.",
        ],
    },
    about: AboutStrings {
        title: "About and corrections",
        meta_title: "About FoodScope Lab and corrections",
        description: "Who makes FoodScope Lab, how it stays independent, how to report an error, and the changelog of data and score versions.",
        independence_title: "Independence",
        independence: "FoodScope Lab is an independent project. It takes no advertising or payment from brands or retailers. It is not affiliated with Open Food Facts or Nutri-Score. Open Food Facts data is used under its public licence.",
        corrections_title: "Corrections",
        corrections: "If you find an error, open an issue on {contact} with the page address, the value and the source you believe is correct. Issues are public, so do not include personal data you do not want published. We aim to reply within 10 working days and record every accepted correction below.",
        changelog_title: "Changelog",
        changelog: &[
            ChangelogEntry {
                date: "2026-11-22",
                text: "Replaced the fish report on the site with a Vietnam packaged-food table. Each nutrient is ranked on its own. Open Food Facts supplies the rows, and hand-checked publisher pages can replace the same record id.",
            },
            ChangelogEntry {
                date: "2026-11-15",
                text: "Added a source-linked Vietnam supermarket food-category snapshot from Co.op Online, Bách Hóa Xanh and AEONESHOP. FoodScope grades remain limited to the fish dataset.",
            },
            ChangelogEntry {
                date: "2026-11-15",
                text: "First publication. FoodScope Score v1.0. 27 fish, 8 countries. All USDA values checked against the SR Legacy bulk download.",
            },
        ],
    },
    privacy: PrivacyStrings {
        title: "Privacy",
        meta_title: "Privacy notice",
        description: "FoodScope Lab sets no cookies, uses no tracking or third-party requests, and stores only your theme choice in your own browser.",
        sections: &[
            PrivacySection {
                h: "Controller and contact",
                p: "FoodScope Lab, an independent research project. We have no postal address; contact us through {contact}.",
            },
            PrivacySection {
                h: "What we process",
                p: "This site sets no cookies, loads no third-party resources, and uses no analytics or tracking. When you visit, the web servers of our hosting provider, GitHub Pages, process technical data needed to deliver pages: IP address, date and time, requested URL, referrer and user agent (server logs). GitHub may log visitors’ IP addresses for security purposes.",
            },
            PrivacySection {
                h: "Purpose and legal basis",
                p: "Server logs are processed to deliver the site and keep it secure, on the basis of legitimate interests (GDPR Art. 6(1)(f)).",
            },
            PrivacySection {
                h: "Retention",
                p: "FoodScope Lab has no access to server logs and keeps no visitor data. Logs created by GitHub are retained according to GitHub’s own policies, described in the GitHub General Privacy Statement.",
            },
            PrivacySection {
                h: "Hosting provider",
                p: "The site is hosted on GitHub Pages, operated by GitHub, Inc. (88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA). GitHub processes server logs as described in its privacy statement: {github-privacy}. Corrections and contact requests sent through {contact} are also processed by GitHub and are publicly visible.",
            },
            PrivacySection {
                h: "Stored in your browser",
                p: "If you use the theme switch, your choice is saved in your browser’s localStorage under the key \"foodscope-theme\". It never leaves your device and you can clear it at any time.",
            },
            PrivacySection {
                h: "Your rights",
                p: "You have the right of access, rectification, erasure, restriction, data portability and objection (GDPR Art. 15–21), and the right to complain to a data protection supervisory authority. Contact us through {contact} to exercise them; for personal requests you do not want to make public, you can ask us there for a private channel.",
            },
        ],
    },
    disclaimer: DisclaimerStrings {
        title: "Disclaimer",
        meta_title: "Disclaimer: not medical advice",
        description: "The table is an informational nutrient list, not medical or dietary advice, and not an official label.",
        paragraphs: &[
            "These pages list published nutrient values so products can be compared. They are not medical, dietary or legal advice, and they are not a health score.",
            "People who are pregnant, breastfeeding, or managing a condition such as diabetes or kidney disease should follow their clinician and the product label.",
            "A value is what the cited source published per 100 g. The pack you buy can differ. Read that label.",
            "Open Food Facts records are contributed by volunteers and can be incomplete or out of date. A blank cell was not reported. It is not zero.",
            "FoodScope is not affiliated with Open Food Facts, Nutri-Score or any brand. Names are used only to identify the product and the source.",
        ],
    },
    not_found: NotFoundStrings {
        title: "Page not found",
        body: "The page you asked for does not exist or has moved.",
        home: "Go to the home page",
    },
    method_link: "How the table is built",
    disclaimer_short: "Informational nutrient profile, not medical advice.",
    source_label: "Source",
    retrieved: "retrieved",
    english_source: "Source titles are kept in English",
    catalog: CatalogStrings {
        stat_products: "products with a published nutrient",
        stat_groups: "food groups",
        stat_curated: "hand-checked labels",
        ranks_title: "Ranked one nutrient at a time",
        ranks_lede: "Each list includes only products that report that nutrient per 100 g. A low number is not a grade. Missing values are left out, not treated as zero.",
        lowest: "Lowest {nutrient}",
        highest: "Highest {nutrient}",
        see_all: "Open the full table",
        photos_title: "Products with a photograph",
        photos_lede: "A photograph is shown only when that source published one of this product.",
        index_title: "Packaged foods",
        index_meta: "Vietnam foods by nutrient",
        index_description: "Sort packaged foods recorded in Vietnam by energy, sugar, fat, protein or salt per 100 g. No single score.",
        index_lede: "Values are per 100 g as published. Sort any column. Filter by group when JavaScript is available.",
        caption: "Packaged foods recorded in Vietnam, nutrients per 100 g as published.",
        col_name: "Product",
        brand: "Brand",
        group: "Group",
        code: "Record id",
        quantity: "Pack size",
        nova: "NOVA",
        nutriscore: "Nutri-Score",
        not_our_grade: "Nutri-Score and NOVA are copied from the source. FoodScope does not calculate a combined grade.",
        source_record: "Source record",
        source_curated: "Hand-checked label",
        filters_legend: "Filter by group",
        any: "Any group",
        apply: "Apply filter",
        reset: "Reset filter",
        showing: "Showing {n} of {total} products",
        no_js: "Filtering and sorting need JavaScript. The table below is in name order.",
        downloads: "Download this table",
        detail_meta: "{name}: nutrients per 100 g",
        detail_description: "{name}: energy, fat, sugars, protein and salt per 100 g, with the source record.",
        label_caption: "Nutrients per 100 g",
        label_title: "Nutrient",
        amount: "Amount",
        back: "Back to the table",
        compare_this: "Compare this product",
        groups_title: "Groups in this table",
        groups: CatalogGroupStrings {
            noodles: "Noodles",
            dairy: "Dairy",
            drinks: "Drinks",
            snacks: "Snacks",
            sweets: "Sweets",
            sauces: "Sauces",
            cereal: "Cereal and pasta",
            other: "Other",
        },
        nutrients: CatalogNutrientStrings {
            energy_kj: "Energy (kJ)",
            energy_kcal: "Energy (kcal)",
            fat: "Fat (g)",
            saturated_fat: "Saturated fat (g)",
            carbohydrates: "Carbohydrate (g)",
            sugars: "Sugars (g)",
            proteins: "Protein (g)",
            fiber: "Fibre (g)",
            salt: "Salt (g)",
            sodium: "Sodium (g)",
        },
        compare_title: "Compare products",
        compare_meta: "Compare up to four foods",
        compare_description: "Compare up to four packaged foods on the same nutrients per 100 g.",
        compare_lede: "Add up to four products. Blank cells were not reported by the source.",
        compare_no_js: "Choosing products needs JavaScript.",
        compare_label: "Product name or record id",
        compare_add: "Add",
        compare_clear: "Clear",
        compare_limit: "You can compare four products at a time.",
        compare_missing: "No matching product.",
        compare_selected: "{n} products selected",
        compare_caption: "Nutrients per 100 g",
        compare_attribute: "Nutrient",
        method_title: "How ranking works",
        method_meta: "Per-nutrient ranking",
        method_description: "FoodScope ranks packaged foods recorded in Vietnam by each nutrient per 100 g. It does not compute a single grade.",
        method_lede: "A product can be low in sugar and high in salt. Each nutrient is sorted on its own.",
        method: &[
            "A product stays in the table only when it has a real name (not a placeholder such as \"gg\") and at least one nutrient per 100 g inside a physical range: fat, carbohydrate, sugars, protein, fibre and salt from 0 to 100 g, sodium up to 40 g, and energy up to 1,000 kcal or 4,000 kJ.",
            "The row is dropped when sugars exceed carbohydrate, or saturated fat exceeds fat, by more than 1 g per 100 g. It is also dropped when the published kilojoules and kilocalories disagree by more than 25 percent.",
            "Missing nutrients stay blank. They are never stored or sorted as zero.",
            "Open Food Facts is the main source. Its database is ODbL and its contents are DbCL. A hand-checked row with the same record id replaces the Open Food Facts row. Hand-checked numbers are copied from the publisher page linked on the product.",
            "The Vietnam country tag means Open Food Facts recorded the product for Vietnam. It is not a shop census and not a guarantee that the label is current.",
            "Nutri-Score and NOVA, when shown, are copied from the source. They are not a FoodScope grade.",
        ],
        sources_title: "Sources",
        sources_meta: "Sources for the food table",
        sources_description: "Open Food Facts and hand-checked publisher pages supply the per-100 g values.",
        sources_lede: "Each product page links to the record the numbers came from.",
        sources_off: "Vietnam country tag, retrieved {date}. Labels are contributed by the Open Food Facts community.",
        sources_curated: "Hand-checked rows are copied from the publisher page in the last column. They replace an Open Food Facts row only when the record id matches.",
        data_title: "Data download",
        data_meta: "Download the food table",
        data_description: "CSV and JSON of the packaged foods on this site, per 100 g.",
        data_lede: "The files contain the rows published on this site after the quality checks. An empty cell means the source did not report that nutrient.",
        data_csv: "One row per product, nutrients per 100 g.",
        data_json: "The same rows as JSON, with the licence and retrieval date.",
        data_licence: "This file is a database derived from Open Food Facts and is shared under the Open Database Licence. Hand-checked rows in the same file are CC BY 4.0. Open Food Facts contents stay under the Database Contents Licence.",
    },
    layout: LayoutStrings {
        og_image_alt: "XLab logo",
        dataset_csv: "FoodScope dataset (CSV)",
        dataset_json: "FoodScope dataset (JSON)",
    },
    abbr: AbbrStrings {
        epa: "eicosapentaenoic acid",
        dha: "docosahexaenoic acid",
    },
};

pub static VI: Dict = Dict {
    lang_name: "Tiếng Việt",
    other_lang_label: "English",
    switch_lang: "Read in English",
    skip: "Chuyển đến nội dung chính",
    site_tagline: "Thực phẩm đóng gói tại Việt Nam, xếp theo từng chất trên 100 g",
    nav_label: "Điều hướng chính",
    footer_nav_label: "Thông tin trang",
    breadcrumb_label: "Đường dẫn",
    nav: NavStrings {
        home: "Trang chủ",
        products: "Sản phẩm",
        fish: "Các loại cá",
        compare: "So sánh",
        search: "Tìm kiếm",
        countries: "Quốc gia",
        methodology: "Phương pháp",
        sources: "Nguồn",
        data: "Tải dữ liệu",
        about: "Giới thiệu & đính chính",
        privacy: "Quyền riêng tư",
        disclaimer: "Miễn trừ trách nhiệm",
    },
    theme: ThemeStrings {
        toggle: "Giao diện tối",
        light: "Sáng",
        dark: "Tối",
    },
    footer: FooterStrings {
        corrections: "Báo lỗi",
        not_advice: "Hồ sơ dinh dưỡng mang tính tham khảo, không phải lời khuyên y tế.",
        license: "Văn bản và mã nguồn theo MIT. Bảng thực phẩm theo ODbL, dòng nhập tay theo CC BY 4.0.",
        updated: "Cập nhật lần cuối",
        version: "Bộ dữ liệu",
        independence: "Không liên kết với Open Food Facts, Nutri-Score hay nhãn hàng, nhà bán lẻ nào.",
    },
    not_reported: "nguồn không công bố",
    not_available: "không có dữ liệu",
    per_100: "trên 100 g, theo nguồn đã công bố",
    form: "Dạng",
    production: "Nguồn gốc",
    water_type: "Môi trường",
    production_values: ProductionValues {
        farmed: "Nuôi trồng",
        wild: "Khai thác tự nhiên",
        mixed: "Không ghi rõ / hỗn hợp",
    },
    water_values: WaterValues {
        marine: "Nước mặn",
        freshwater: "Nước ngọt",
        diadromous: "Di cư (biển và sông)",
    },
    form_values: FormValues {
        raw: "Sống (chưa nấu)",
        canned: "Đóng hộp",
    },
    grade: GradeStrings {
        label: "Hạng",
        final_grade: "Hạng FoodScope",
        nutrition: "Hạng dinh dưỡng",
        not_rated: "Chưa xếp hạng",
        text: GradeLetters {
            a: "cao nhất",
            b: "cao",
            c: "trung bình",
            d: "thấp",
            e: "thấp nhất",
        },
        cap_note: "Bị hạ hạng do thủy ngân",
    },
    hg_tier: HgTierStrings {
        hg0: "Thủy ngân thấp (trung bình ≤ 0,15 mg/kg)",
        hg1: "Thủy ngân vừa (trung bình 0,15–0,46 mg/kg)",
        hg2: "Thủy ngân cao (trung bình trên 0,46 mg/kg hoặc thuộc nhóm “Nên tránh” của FDA/EPA)",
        hg3: "Thủy ngân rất cao (vượt giới hạn EU cho cá săn mồi)",
        unknown: "Chưa đánh giá",
    },
    hg_category: HgCategoryStrings {
        best_choice: "Lựa chọn tốt nhất (Best Choice)",
        good_choice: "Lựa chọn tốt (Good Choice)",
        choices_to_avoid: "Nên tránh (Choices to Avoid)",
        split: "Không có nhóm chung: khuyến nghị FDA/EPA tách dòng gộp này theo từng loài",
        none: "FDA/EPA không liệt kê",
    },
    flags: FlagStrings {
        provisional_hg_not_assessed: "Tạm thời: chưa đánh giá thủy ngân",
        limit_1_serving_week: "Mức thủy ngân Hg1 của FoodScope (trung bình trên 0,15 mg/kg): FoodScope khuyên phụ nữ mang thai và trẻ em ăn tối đa 1 khẩu phần mỗi tuần. Xem nhóm khuyến nghị FDA/EPA trong mục Thủy ngân.",
        provisional_incomplete_micronutrients: "Tạm thời: thiếu dữ liệu vi chất",
    },
    missing_fields: MissingFieldStrings {
        protein_g: "protein",
        epa_dha_mg: "EPA+DHA",
        sodium_mg: "natri",
        sat_fat_g: "chất béo bão hòa",
    },
    nutrients: NutrientStrings {
        energy: "Năng lượng",
        protein: "Protein (chất đạm)",
        fat: "Chất béo",
        sat_fat: "trong đó chất béo bão hòa",
        cholesterol: "Cholesterol",
        sodium: "Natri",
        salt: "Muối (suy ra: natri × 2,5)",
        epa_dha: "EPA + DHA (omega-3)",
        vit_d: "Vitamin D",
        b12: "Vitamin B12",
        selenium: "Selen",
        mercury: "Thủy ngân, trung bình",
    },
    table: TableStrings {
        name: "Loại cá",
        grade: "Hạng",
        score: "Điểm S",
        energy: "Năng lượng (kJ / kcal)",
        protein: "Protein (g)",
        epa_dha: "EPA+DHA (mg)",
        sodium: "Natri (mg)",
        mercury: "Thủy ngân (mg/kg)",
        sort_by: "Sắp xếp theo",
        sorted_asc: "tăng dần",
        sorted_desc: "giảm dần",
        scroll_hint: "Bảng so sánh cá, có thể cuộn",
    },
    filters: FilterStrings {
        legend: "Lọc cá",
        country: "Bán tại",
        water: "Môi trường",
        production: "Nguồn gốc",
        form: "Dạng",
        grade: "Hạng",
        any: "Tất cả",
        apply: "Áp dụng bộ lọc",
        reset: "Xóa bộ lọc",
        showing: "Đang hiển thị {n} trên {total} loại cá",
        no_js: "Lọc và sắp xếp cần JavaScript. Bảng đầy đủ bên dưới được sắp xếp theo điểm.",
    },
    home: HomeStrings {
        title: "Thực phẩm đóng gói",
        title_tail: "tại Việt Nam",
        meta_title: "Xếp thực phẩm theo từng chất",
        description: "Thành phần trên 100 g của thực phẩm đóng gói được ghi nhận tại Việt Nam. Xếp riêng đường, muối, chất béo và đạm. Không có một điểm tổng.",
        lede: "{n} sản phẩm có tên và ít nhất một chất được công bố trên 100 g. Mỗi chất được xếp riêng. Ô trống nghĩa là nguồn không ghi, không phải bằng không.",
        cta_table: "Xem toàn bộ bảng",
        cta_method: "Cách lập bảng",
        findings_title: "Kết quả chính",
        top_title: "Các loại cá điểm cao nhất",
        top_caption: "Các loại cá dẫn đầu theo điểm FoodScope S, trên 100 g ở dạng bán ra",
        countries_title: "Các quốc gia",
        countries_lede: "Danh sách cá bán lẻ và quy định ghi nhãn tại tám thị trường.",
        vn_title: "Ngành hàng siêu thị Việt Nam",
        vn_body: "Bản ghi theo ngày, có dẫn nguồn, về các nhóm thực phẩm trên website siêu thị tại Việt Nam. Tên sản phẩm giữ bằng tiếng Việt; không suy ra giá trị dinh dưỡng hay điểm.",
        vn_cta: "Xem ngành hàng thực phẩm Việt Nam",
        about_title: "Phạm vi và giới hạn của trang",
        about_body: "FoodScope liệt kê giá trị dinh dưỡng đã công bố để so sánh sản phẩm. Đây không phải điểm sức khỏe, không phải lời khuyên y tế, và không phải danh sách đầy đủ của các cửa hàng.",
    },
    findings: FindingStrings {
        rated: "{rated} trên {total} loại cá có đủ dữ liệu để xếp hạng; {notRated} loại được ghi “Chưa xếp hạng”.",
        grade_a: "{n} loại cá đạt hạng A. Cá béo dẫn đầu vì một khẩu phần 100 g có thể đáp ứng lượng ăn vào đầy đủ (AI) EPA+DHA của cả tuần.",
        capped: "Thủy ngân làm giảm hạng cuối của {n} loại cá: {names}.",
        hg_unknown: "{n} loại cá không có giá trị thủy ngân có nguồn và được xếp hạng tạm thời.",
        omega: "{n} loại cá cung cấp ít nhất 1.750\u{a0}mg EPA+DHA trên 100\u{a0}g, bằng lượng ăn vào đầy đủ (AI) của EFSA cho cả tuần.",
    },
    fish_index: FishIndexStrings {
        title: "Tất cả các loại cá",
        meta_title: "Bảng dinh dưỡng và thủy ngân của cá",
        description: "Bảng có thể sắp xếp gồm 27 loại cá siêu thị với hạng FoodScope, năng lượng, protein, EPA+DHA, natri và thủy ngân trên 100 g.",
        lede: "Mọi giá trị tính trên 100 g phần ăn được ở dạng bán ra (sống, chưa nấu, nếu không ghi khác). Chọn một loại cá để xem nhãn dinh dưỡng đầy đủ và nguồn.",
        caption: "So sánh cá trên 100 g phần ăn được, ở dạng bán ra. Hạng có thể bị hạ do thủy ngân.",
        downloads: "Tải bộ dữ liệu này",
    },
    fish_detail: FishDetailStrings {
        meta_title: "{name}: dinh dưỡng, thủy ngân, hạng",
        description: "{name} ({sci}), {form}: hạng FoodScope {grade}, protein, EPA+DHA, natri và thủy ngân trên 100 g kèm nguồn.",
        label_title: "Thành phần dinh dưỡng",
        label_caption: "Dinh dưỡng trên 100 g phần ăn được ({form})",
        ri_column: "% RI/NRV",
        ri_note: "Theo Quy định EU 1169/2011 Phụ lục XIII: lượng tham chiếu (RI) năng lượng 8.400\u{a0}kJ, chất béo 70\u{a0}g, chất béo bão hòa 20\u{a0}g, protein 50\u{a0}g, muối 6\u{a0}g; giá trị dinh dưỡng tham chiếu (NRV) vitamin D 5\u{a0}µg, B12 2,5\u{a0}µg, selen 55\u{a0}µg. EPA+DHA so với 1.750\u{a0}mg mỗi tuần (lượng ăn vào đầy đủ (AI) của EFSA 250\u{a0}mg/ngày × 7). Năng lượng kJ là giá trị do nguồn công bố, không quy đổi từ kcal × 4,184.",
        weekly: "lượng cả tuần",
        no_ri: "không có RI/NRV (EU 1169/2011 không quy định)",
        unverified: "Ghi chú của nguồn cho biết giá trị này cần kiểm tra lại; hiển thị đúng như công bố.",
        avoid_notice: "FDA/EPA xếp loài cá này vào nhóm “Nên tránh” (mức thủy ngân cao nhất) trong khuyến nghị dành cho người đang hoặc có thể mang thai, người cho con bú và trẻ em.",
        hg3_notice: "Thủy ngân trung bình trên 1,0 mg/kg, mức tối đa của EU cho cá săn mồi (Quy định (EU) 2023/915).",
        advice_link: "FDA/EPA, Advice about Eating Fish (tiếng Anh)",
        hg_table_link: "FDA, Mercury Levels in Commercial Fish and Shellfish (1990–2012) (tiếng Anh)",
        hg_old_source: "Dòng này lấy từ một báo cáo NMFS cũ được trích trong bảng FDA, không phải từ đợt giám sát 1990–2012 của FDA.",
        hg_small_sample: "Chỉ dựa trên {n} mẫu; cần thận trọng khi sử dụng.",
        hg_advice: HgAdviceStrings {
            best_choice: "Khuyến nghị FDA/EPA: 2–3 khẩu phần mỗi tuần.",
            good_choice: "Khuyến nghị FDA/EPA: 1 khẩu phần mỗi tuần.",
            choices_to_avoid: "Khuyến nghị FDA/EPA: phụ nữ mang thai, đang cho con bú và trẻ em không nên ăn.",
        },
        score_title: "Cách tính hạng này",
        score_caption: "Các thành phần của FoodScope Score v{v}",
        component: "Thành phần",
        points: "Điểm",
        max: "Tối đa",
        positive: "Điểm cộng",
        negative: "Điểm trừ",
        total: "Điểm S = P − N",
        comp: FishComponentStrings {
            o: "Omega-3 (EPA+DHA)",
            pr: "Protein",
            d: "Vitamin D",
            b: "Vitamin B12",
            se: "Selen",
            na: "Natri",
            sf: "Chất béo bão hòa",
        },
        mercury_title: "Thủy ngân",
        mercury_mean: "Thủy ngân trung bình (FDA)",
        mercury_row: "Dòng trong bảng FDA",
        mercury_category: "Nhóm khuyến nghị FDA/EPA",
        mercury_null: "FDA không có giá trị trung bình cho loài này.",
        mercury_tier: "Mức thủy ngân FoodScope",
        source_title: "Nguồn",
        source_record: "Bản ghi nguồn",
        notes_title: "Ghi chú về dữ liệu nguồn",
        retail_title: "Thường bán tại",
        retail_none: "Không được nêu rõ trong danh sách bán lẻ của quốc gia nào trong báo cáo này.",
        not_rated_body: "Loại cá này chưa được xếp hạng vì nguồn thiếu các giá trị bắt buộc: {fields}.",
        nutrition_vs_final: "Hạng dinh dưỡng {n}; giới hạn do thủy ngân {c}; hạng cuối {f}.",
        compare_link: "So sánh với loại cá khác",
        back: "Quay lại danh sách cá",
    },
    search: SearchStrings {
        title: "Tìm kiếm",
        meta_title: "Tìm thực phẩm đóng gói",
        description: "Tìm trong bảng thực phẩm đóng gói theo tên, tên tiếng Việt, nhãn hàng hoặc mã.",
        lede: "Tìm theo tên sản phẩm, nhãn hàng hoặc mã.",
        label: "Từ khóa",
        placeholder: "ví dụ: sữa chua, mì, yogurt",
        submit: "Tìm",
        no_js: "Tìm kiếm cần JavaScript. Nếu không có, hãy dùng bảng sản phẩm.",
        results: "{n} kết quả cho \"{q}\".",
        none: "Không có kết quả cho \"{q}\".",
        kinds: SearchKinds {
            fish: "Cá",
            country: "Quốc gia",
            category: "Ngành hàng thực phẩm Việt Nam",
            product: "Sản phẩm",
        },
    },
    compare: CompareStrings {
        title: "So sánh các loại cá",
        meta_title: "So sánh các loại cá",
        description: "So sánh tối đa bốn loại cá siêu thị: hạng, năng lượng, protein, omega-3, natri, vitamin và thủy ngân trên 100 g.",
        lede: "Chọn tối đa bốn loại cá. Giá trị tính trên 100 g phần ăn được ở dạng bán ra.",
        choose: "Chọn cá để so sánh (tối đa 4)",
        submit: "So sánh",
        limit: "Bạn chỉ có thể so sánh tối đa 4 loại cá. Bỏ chọn một loại để thêm loại khác.",
        caption: "Bảng so sánh trên 100 g phần ăn được",
        attribute: "Thuộc tính",
        no_js: "Chọn cá để so sánh cần JavaScript. Khi không có JavaScript, trang hiển thị phần so sánh mặc định gồm ba loại cá; mọi loại cá đều có trong bảng đầy đủ.",
        selected: "Đang so sánh {list}.",
    },
    countries_index: CountriesIndexStrings {
        title: "Các quốc gia",
        meta_title: "Cá siêu thị theo quốc gia",
        description: "Cá bán tại siêu thị ở Việt Nam, Hoa Kỳ, Nhật Bản, Hàn Quốc, Vương quốc Anh, Đức, Pháp và Úc, kèm quy định ghi nhãn và khuyến nghị.",
        lede: "Với mỗi thị trường: các tập đoàn siêu thị lớn, các loại cá thường bán, bảng thành phần thực phẩm quốc gia, khuyến nghị ăn cá và quy định ghi nhãn dinh dưỡng.",
        retailers: "Nhà bán lẻ lớn",
        species: "Loài được liệt kê",
        linked: "Được chấm điểm",
    },
    country_detail: CountryDetailStrings {
        meta_title: "Cá trong siêu thị tại {country}",
        description: "Các loại cá thường bán trong siêu thị tại {country}, kèm hạng nếu đã chấm, quy định ghi nhãn và khuyến nghị ăn cá quốc gia.",
        retailers: "Các tập đoàn siêu thị lớn",
        species: "Các loại cá thường bán",
        species_caption: "Các loại cá thường bán tại {country} và hạng FoodScope nếu đã chấm",
        retail_item: "Mặt hàng bán lẻ",
        scored: "Bản ghi đã chấm điểm",
        not_scored: "chưa chấm trong báo cáo này",
        fct: "Bảng thành phần thực phẩm quốc gia",
        advice: "Khuyến nghị ăn cá quốc gia",
        labelling: "Quy định ghi nhãn dinh dưỡng",
        sources: "Nguồn cho quốc gia này",
        food_categories: "Nhóm thực phẩm trên danh mục siêu thị Việt Nam",
        food_categories_caption: "Bản ghi có dẫn nguồn về các nhóm hàng và sản phẩm ví dụ trên danh mục bán lẻ.",
        food_group: "Nhóm thực phẩm",
        retail_category_names: "Nhãn ngành hàng của nhà bán lẻ",
        example_products: "Tên sản phẩm ví dụ trên danh mục",
        snapshot_date: "Ngày ghi nhận",
        english_note: "Bản dịch tiếng Việt do FoodScope Lab thực hiện; văn bản gốc tiếng Anh là bản có giá trị tham chiếu.",
        retailers_note: "Tên nhà bán lẻ chỉ nêu để tham khảo; FoodScope không có quan hệ với họ.",
    },
    methodology: MethodologyStrings {
        title: "Phương pháp",
        meta_title: "Phương pháp: FoodScope Score v1.0",
        description: "Cách tính điểm FoodScope A–E cho cá: các thành phần, ngưỡng, giới hạn thủy ngân, quy tắc thiếu dữ liệu và hạn chế.",
        lede: "FoodScope Score kết hợp điểm dinh dưỡng và giới hạn an toàn thủy ngân. Thang điểm được quản lý theo phiên bản, và mọi dữ liệu đầu vào đều truy được về nguồn trích dẫn.",
        summary_title: "Tóm tắt",
        summary: &[
            "Điểm cộng (tối đa 50): omega-3 EPA+DHA 20, protein 15, vitamin D 5, vitamin B12 5, selen 5.",
            "Điểm trừ (tối đa 20): natri 15, chất béo bão hòa 5. Năng lượng được hiển thị nhưng không tính điểm.",
            "Hạng theo S = P − N: A ≥ 32, B từ 20 đến < 32, C từ 12 đến < 20, D từ 4 đến < 12, E < 4.",
            "Thủy ngân giới hạn hạng: mức vừa tối đa B; nhóm “Nên tránh” của FDA/EPA hoặc > 0,46 mg/kg tối đa C; > 1,0 mg/kg tối đa D.",
            "Thiếu protein, EPA+DHA, natri hoặc chất béo bão hòa thì “Chưa xếp hạng”.",
            "FoodScope không tự ước tính hay gán số liệu. Một số giá trị do chính đơn vị công bố ước tính (mã USDA CAZN, BFZN và BFSN, ví dụ selen của bảy loài); chúng được dùng đúng như công bố và được ghi chú cho từng loài. Cá chim Florida được dùng thay (có ghi rõ) cho cá chim vây vàng.",
        ],
        grade_table_caption: "Các mức hạng theo điểm dinh dưỡng S",
        tier_table_caption: "Các mức thủy ngân và tác động",
        tier_avoid: "nhóm “Nên tránh” của FDA/EPA",
        tier_unknown: "không có dữ liệu",
        band: "Mức",
        condition: "Điều kiện",
        effect: "Tác động",
        full_spec: "Đặc tả đầy đủ",
        full_spec_note: "Bản dịch tiếng Việt do FoodScope Lab thực hiện; văn bản gốc tiếng Anh là bản có giá trị tham chiếu.",
        pseudocode: "Mã giả tham chiếu",
        references: "Giá trị tham chiếu",
        ref_caption: "Các giá trị tham chiếu dùng trong điểm",
        ref_name: "Tham chiếu",
        ref_value: "Giá trị",
        ref_source: "Nguồn",
        standards: "Khả năng tiếp cận và tiêu chuẩn web",
        standards_body: &[
            "Trang này hướng tới mức tuân thủ WCAG 2.2 AA. Mọi nội dung đều đọc được khi không có JavaScript; chỉ phần lọc, sắp xếp và chọn cá để so sánh cần JavaScript. Trang không tải tài nguyên bên thứ ba, không đặt cookie và hỗ trợ giao diện sáng, tối và bản in.",
            "Nếu bạn gặp khó khăn khi sử dụng bất kỳ phần nào của trang, hãy báo cho chúng tôi bằng cách mở một issue (báo lỗi) trên {contact}.",
        ],
    },
    sources: SourcesStrings {
        title: "Nguồn",
        meta_title: "Nguồn và tài liệu tham khảo",
        description: "Tài liệu tham khảo của FoodScope: bảng thành phần thực phẩm, giám sát thủy ngân FDA, khuyến nghị ăn cá và quy định ghi nhãn, kèm ngày truy cập.",
        lede: "Mọi giá trị được truy cập hoặc kiểm tra ngày {date}. Tên nguồn giữ nguyên ngôn ngữ gốc.",
        composition: "Bản ghi thành phần thực phẩm",
        composition_caption: "Nguồn thành phần cho từng loại cá",
        mercury: "Giám sát thủy ngân",
        mercury_caption: "Các dòng bảng thủy ngân FDA được sử dụng (trung bình mg/kg = ppm)",
        guidance: "Khuyến nghị ăn cá",
        caveats: "Lưu ý về dữ liệu",
        sustainability: "Ghi chú về tính bền vững (không tính điểm)",
        references: "Quy định và giá trị tham chiếu",
        fish: "Loại cá",
        record: "Bản ghi",
        row: "Dòng",
        mean: "Trung bình (mg/kg)",
        category: "Nhóm FDA/EPA",
        used_by: "Dùng cho",
    },
    data: DataStrings {
        title: "Tải dữ liệu",
        meta_title: "Tải các bộ dữ liệu FoodScope",
        description: "Tải bộ dữ liệu dinh dưỡng cá FoodScope và bản ghi danh mục thực phẩm siêu thị Việt Nam có nguồn dẫn, theo giấy phép CC BY 4.0.",
        lede: "Bộ dữ liệu dinh dưỡng cá và bản ghi danh mục siêu thị Việt Nam theo ngày được cung cấp theo giấy phép Creative Commons Ghi công 4.0.",
        files: "Tệp",
        csv: "CSV (UTF-8, phân tách bằng dấu phẩy)",
        json: "JSON",
        market_categories_title: "Danh mục thực phẩm siêu thị Việt Nam",
        market_categories_body: "Mẫu theo ngày về nhãn ngành hàng và sản phẩm ví dụ. Tên trên danh mục được giữ bằng tiếng Việt; không suy ra giá trị dinh dưỡng hay điểm số.",
        auto_title: "Kiểm tra nguồn tự động",
        auto_body: "Mỗi tuần một tác vụ theo lịch lấy lại các bản ghi USDA FoodData Central, đối chiếu bảng thủy ngân của FDA và kiểm tra mọi liên kết nguồn. Thay đổi được đề xuất qua pull request công khai và chỉ xuất bản sau khi được xem xét.",
        auto_stats: "Lần kiểm tra gần nhất {date}: {usda} bản ghi USDA ({usdaChanges} thay đổi), đối chiếu {fda} dòng FDA ({fdaDrift} khác), kiểm tra {links} liên kết nguồn ({dead} không truy cập được).",
        license: "Giấy phép",
        license_body: "Dữ liệu: CC BY 4.0. Giá trị gốc vẫn tuân theo điều khoản của đơn vị công bố (USDA FoodData Central thuộc phạm vi công cộng; bảng FDA là tác phẩm của Chính phủ Mỹ; hãy kiểm tra bảng quốc gia trước khi dùng lại).",
        citation: "Cách trích dẫn",
        citation_note: "Trích dẫn giữ nguyên tiếng Anh để hai phiên bản ngôn ngữ dùng cùng một tên bộ dữ liệu (“Bộ dữ liệu dinh dưỡng và thủy ngân của cá siêu thị”).",
        license_link: "Creative Commons Ghi công 4.0 Quốc tế",
        fields: "Ghi chú trường dữ liệu",
        fields_body: &[
            "Mọi giá trị dinh dưỡng tính trên 100 g phần ăn được ở dạng ghi trong \"form\".",
            "Ô trống trong CSV và giá trị null trong JSON có nghĩa là “nguồn không công bố”, không phải giá trị 0.",
            "salt_g_derived = sodium_mg × 2,5 / 1000.",
            "hg_mean_mg_per_kg là trung bình theo loài trong bảng FDA “Mercury Levels in Commercial Fish and Shellfish (1990–2012)” (mg/kg = ppm). Một vài dòng của bảng lấy từ các báo cáo NMFS cũ hơn; hg_source_row ghi rõ dòng, nguồn và số mẫu.",
            "score_S được làm tròn một chữ số thập phân; hạng được xác định từ giá trị chưa làm tròn.",
            "Tệp JSON danh mục Việt Nam là mẫu theo ngày, có dẫn nguồn; tệp không gồm giá bán hay điểm dinh dưỡng suy diễn.",
        ],
    },
    about: AboutStrings {
        title: "Giới thiệu và đính chính",
        meta_title: "Giới thiệu FoodScope Lab và đính chính",
        description: "Ai thực hiện FoodScope Lab, cách giữ tính độc lập, cách báo lỗi và nhật ký thay đổi dữ liệu, phiên bản điểm.",
        independence_title: "Tính độc lập",
        independence: "FoodScope Lab là dự án độc lập. Dự án không nhận quảng cáo hay thanh toán từ nhãn hàng hay nhà bán lẻ. Dự án không liên kết với Open Food Facts hay Nutri-Score. Dữ liệu Open Food Facts được dùng theo giấy phép công khai của nguồn.",
        corrections_title: "Đính chính",
        corrections: "Nếu phát hiện lỗi, hãy mở một issue (báo lỗi) trên {contact} kèm địa chỉ trang, giá trị và nguồn bạn cho là đúng. Các issue đều công khai, vì vậy đừng ghi dữ liệu cá nhân mà bạn không muốn công bố. Chúng tôi cố gắng phản hồi trong 10 ngày làm việc và ghi lại mọi đính chính được chấp nhận bên dưới.",
        changelog_title: "Nhật ký thay đổi",
        changelog: &[
            ChangelogEntry {
                date: "2026-11-22",
                text: "Thay báo cáo cá trên trang bằng bảng thực phẩm đóng gói tại Việt Nam. Mỗi chất được xếp riêng. Open Food Facts cung cấp các dòng, và trang hãng đã kiểm tra có thể thay dòng cùng mã.",
            },
            ChangelogEntry {
                date: "2026-11-15",
                text: "Bổ sung bản ghi có dẫn nguồn về nhóm thực phẩm siêu thị Việt Nam từ Co.op Online, Bách Hóa Xanh và AEONESHOP. FoodScope hiện chỉ chấm điểm bộ dữ liệu cá.",
            },
            ChangelogEntry {
                date: "2026-11-15",
                text: "Phát hành lần đầu. FoodScope Score v1.0. 27 loại cá, 8 quốc gia. Mọi giá trị USDA được đối chiếu với bản tải xuống SR Legacy.",
            },
        ],
    },
    privacy: PrivacyStrings {
        title: "Quyền riêng tư",
        meta_title: "Thông báo quyền riêng tư",
        description: "FoodScope Lab không đặt cookie, không theo dõi, không gọi bên thứ ba và chỉ lưu lựa chọn giao diện trong trình duyệt của bạn.",
        sections: &[
            PrivacySection {
                h: "Bên kiểm soát dữ liệu và liên hệ",
                p: "FoodScope Lab, một dự án nghiên cứu độc lập. Chúng tôi không có địa chỉ bưu chính; hãy liên hệ qua {contact}.",
            },
            PrivacySection {
                h: "Dữ liệu được xử lý",
                p: "Trang không đặt cookie, không tải tài nguyên bên thứ ba và không dùng công cụ phân tích hay theo dõi. Khi bạn truy cập, máy chủ của nhà cung cấp lưu trữ GitHub Pages xử lý dữ liệu kỹ thuật cần thiết để phục vụ trang: địa chỉ IP, ngày giờ, URL được yêu cầu, trang dẫn nguồn (referrer) và chuỗi định danh trình duyệt (user agent) (nhật ký máy chủ). GitHub có thể ghi lại địa chỉ IP của khách truy cập vì mục đích bảo mật.",
            },
            PrivacySection {
                h: "Mục đích và cơ sở pháp lý",
                p: "Nhật ký máy chủ được xử lý để cung cấp và bảo mật trang, dựa trên lợi ích hợp pháp (GDPR Điều 6(1)(f)).",
            },
            PrivacySection {
                h: "Thời gian lưu trữ",
                p: "FoodScope Lab không truy cập được nhật ký máy chủ và không lưu dữ liệu khách truy cập. Nhật ký do GitHub tạo được lưu theo chính sách riêng của GitHub, mô tả trong Tuyên bố quyền riêng tư chung của GitHub.",
            },
            PrivacySection {
                h: "Nhà cung cấp lưu trữ",
                p: "Trang được lưu trữ trên GitHub Pages do GitHub, Inc. (88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Hoa Kỳ) vận hành. GitHub xử lý nhật ký máy chủ như mô tả trong tuyên bố quyền riêng tư của họ: {github-privacy}. Yêu cầu đính chính và liên hệ gửi qua {contact} cũng do GitHub xử lý và hiển thị công khai.",
            },
            PrivacySection {
                h: "Lưu trong trình duyệt của bạn",
                p: "Nếu bạn dùng nút đổi giao diện, lựa chọn được lưu trong localStorage của trình duyệt với khóa \"foodscope-theme\". Dữ liệu không rời khỏi thiết bị và bạn có thể xóa bất cứ lúc nào.",
            },
            PrivacySection {
                h: "Quyền của bạn",
                p: "Bạn có quyền truy cập, chỉnh sửa, xóa, hạn chế xử lý, di chuyển dữ liệu và phản đối (GDPR Điều 15–21), và quyền khiếu nại tới cơ quan giám sát bảo vệ dữ liệu. Hãy liên hệ qua {contact} để thực hiện các quyền này; nếu không muốn nêu yêu cầu cá nhân công khai, bạn có thể đề nghị chúng tôi một kênh riêng tại đó.",
            },
        ],
    },
    disclaimer: DisclaimerStrings {
        title: "Miễn trừ trách nhiệm",
        meta_title: "Miễn trừ: không phải lời khuyên y tế",
        description: "Bảng này là danh sách dinh dưỡng tham khảo, không phải lời khuyên y tế và không phải nhãn chính thức.",
        paragraphs: &[
            "Các trang này liệt kê giá trị dinh dưỡng đã công bố để so sánh sản phẩm. Đây không phải lời khuyên y tế, dinh dưỡng hay pháp lý, và không phải một điểm sức khỏe.",
            "Người mang thai, cho con bú, hoặc đang theo dõi bệnh như đái tháo đường hay bệnh thận nên làm theo bác sĩ và nhãn sản phẩm.",
            "Con số là giá trị nguồn đã công bố trên 100 g. Gói bạn mua có thể khác. Hãy đọc nhãn đó.",
            "Bản ghi Open Food Facts do cộng đồng đóng góp, có thể thiếu hoặc cũ. Ô trống nghĩa là nguồn không ghi, không phải bằng không.",
            "FoodScope không liên kết với Open Food Facts, Nutri-Score hay nhãn hàng nào. Tên chỉ dùng để xác định sản phẩm và nguồn.",
        ],
    },
    not_found: NotFoundStrings {
        title: "Không tìm thấy trang",
        body: "Trang bạn yêu cầu không tồn tại hoặc đã được chuyển.",
        home: "Về trang chủ",
    },
    method_link: "Cách lập bảng",
    disclaimer_short: "Hồ sơ dinh dưỡng tham khảo, không phải lời khuyên y tế.",
    source_label: "Nguồn",
    retrieved: "truy cập",
    english_source: "Tên nguồn giữ nguyên ngôn ngữ gốc",
    catalog: CatalogStrings {
        stat_products: "sản phẩm có chất dinh dưỡng đã công bố",
        stat_groups: "nhóm thực phẩm",
        stat_curated: "nhãn đã kiểm tra tay",
        ranks_title: "Xếp từng chất một",
        ranks_lede: "Mỗi danh sách chỉ gồm sản phẩm có công bố chất đó trên 100 g. Số thấp không phải là hạng. Giá trị thiếu được bỏ qua, không tính bằng không.",
        lowest: "{nutrient} thấp nhất",
        highest: "{nutrient} cao nhất",
        see_all: "Mở toàn bộ bảng",
        photos_title: "Sản phẩm có ảnh",
        photos_lede: "Ảnh chỉ hiện khi nguồn đã đăng ảnh của đúng sản phẩm đó.",
        index_title: "Thực phẩm đóng gói",
        index_meta: "Thực phẩm theo từng chất",
        index_description: "Sắp xếp thực phẩm đóng gói ghi nhận tại Việt Nam theo năng lượng, đường, chất béo, đạm hoặc muối trên 100 g. Không có điểm tổng.",
        index_lede: "Giá trị trên 100 g theo nguồn đã công bố. Có thể sắp xếp từng cột. Lọc theo nhóm khi trình duyệt bật JavaScript.",
        caption: "Thực phẩm đóng gói ghi nhận tại Việt Nam, chất dinh dưỡng trên 100 g theo nguồn đã công bố.",
        col_name: "Sản phẩm",
        brand: "Nhãn hàng",
        group: "Nhóm",
        code: "Mã bản ghi",
        quantity: "Quy cách",
        nova: "NOVA",
        nutriscore: "Nutri-Score",
        not_our_grade: "Nutri-Score và NOVA được chép từ nguồn. FoodScope không tính một hạng tổng.",
        source_record: "Bản ghi nguồn",
        source_curated: "Nhãn đã kiểm tra",
        filters_legend: "Lọc theo nhóm",
        any: "Mọi nhóm",
        apply: "Áp dụng",
        reset: "Xóa lọc",
        showing: "Đang hiện {n} trên {total} sản phẩm",
        no_js: "Lọc và sắp xếp cần JavaScript. Bảng bên dưới xếp theo tên.",
        downloads: "Tải bảng này",
        detail_meta: "{name}: chất dinh dưỡng trên 100 g",
        detail_description: "{name}: năng lượng, chất béo, đường, đạm và muối trên 100 g, kèm bản ghi nguồn.",
        label_caption: "Chất dinh dưỡng trên 100 g",
        label_title: "Chất",
        amount: "Lượng",
        back: "Về bảng",
        compare_this: "So sánh sản phẩm này",
        groups_title: "Các nhóm trong bảng",
        groups: CatalogGroupStrings {
            noodles: "Mì",
            dairy: "Sữa",
            drinks: "Đồ uống",
            snacks: "Đồ ăn vặt",
            sweets: "Bánh kẹo",
            sauces: "Nước chấm",
            cereal: "Ngũ cốc và mì ống",
            other: "Khác",
        },
        nutrients: CatalogNutrientStrings {
            energy_kj: "Năng lượng (kJ)",
            energy_kcal: "Năng lượng (kcal)",
            fat: "Chất béo (g)",
            saturated_fat: "Chất béo bão hòa (g)",
            carbohydrates: "Carbohydrate (g)",
            sugars: "Đường (g)",
            proteins: "Đạm (g)",
            fiber: "Chất xơ (g)",
            salt: "Muối (g)",
            sodium: "Natri (g)",
        },
        compare_title: "So sánh sản phẩm",
        compare_meta: "So sánh tối đa bốn sản phẩm",
        compare_description: "So sánh tối đa bốn thực phẩm đóng gói trên cùng các chất, tính trên 100 g.",
        compare_lede: "Thêm tối đa bốn sản phẩm. Ô trống là nguồn không công bố.",
        compare_no_js: "Chọn sản phẩm cần JavaScript.",
        compare_label: "Tên sản phẩm hoặc mã",
        compare_add: "Thêm",
        compare_clear: "Xóa",
        compare_limit: "Chỉ so sánh được bốn sản phẩm cùng lúc.",
        compare_missing: "Không thấy sản phẩm khớp.",
        compare_selected: "Đã chọn {n} sản phẩm",
        compare_caption: "Chất dinh dưỡng trên 100 g",
        compare_attribute: "Chất",
        method_title: "Cách xếp",
        method_meta: "Xếp theo từng chất",
        method_description: "FoodScope xếp thực phẩm đóng gói ghi nhận tại Việt Nam theo từng chất trên 100 g. Trang không tính một hạng tổng.",
        method_lede: "Một sản phẩm có thể ít đường và nhiều muối. Mỗi chất được sắp xếp riêng.",
        method: &[
            "Sản phẩm được giữ khi có tên thật (không phải tên giữ chỗ như \"gg\") và ít nhất một chất trên 100 g nằm trong khoảng vật lý: chất béo, carbohydrate, đường, đạm, chất xơ và muối từ 0 đến 100 g, natri tối đa 40 g, năng lượng tối đa 1.000 kcal hoặc 4.000 kJ.",
            "Dòng bị loại khi đường cao hơn carbohydrate, hoặc chất béo bão hòa cao hơn chất béo, quá 1 g trên 100 g. Dòng cũng bị loại khi kilojoule và kilocalorie đã công bố lệch nhau quá 25%.",
            "Chất thiếu được để trống. Không lưu và không sắp xếp như số không.",
            "Open Food Facts là nguồn chính. Cơ sở dữ liệu theo ODbL, nội dung theo DbCL. Dòng kiểm tra tay cùng mã sẽ thay dòng Open Food Facts. Số kiểm tra tay được chép từ trang hãng được dẫn.",
            "Thẻ quốc gia Việt Nam nghĩa là Open Food Facts ghi sản phẩm cho Việt Nam. Đây không phải điều tra cửa hàng và không bảo đảm nhãn còn đúng.",
            "Nutri-Score và NOVA, nếu có, được chép từ nguồn. Đó không phải hạng của FoodScope.",
        ],
        sources_title: "Nguồn",
        sources_meta: "Nguồn của bảng thực phẩm",
        sources_description: "Open Food Facts và trang hãng đã kiểm tra cung cấp giá trị trên 100 g.",
        sources_lede: "Mỗi trang sản phẩm dẫn tới bản ghi của các con số.",
        sources_off: "Thẻ quốc gia Việt Nam, truy cập {date}. Nhãn do cộng đồng Open Food Facts đóng góp.",
        sources_curated: "Dòng kiểm tra tay được chép từ trang hãng ở cột cuối. Dòng đó chỉ thay Open Food Facts khi trùng mã bản ghi.",
        data_title: "Tải dữ liệu",
        data_meta: "Tải bảng thực phẩm",
        data_description: "CSV và JSON của các thực phẩm đóng gói trên trang này, tính trên 100 g.",
        data_lede: "Tệp gồm các dòng đã đăng sau bước kiểm tra. Ô trống nghĩa là nguồn không công bố chất đó.",
        data_csv: "Mỗi sản phẩm một dòng, chất dinh dưỡng trên 100 g.",
        data_json: "Cùng các dòng ở dạng JSON, kèm giấy phép và ngày truy cập.",
        data_licence: "Tệp này là cơ sở dữ liệu dẫn xuất từ Open Food Facts và được chia sẻ theo Open Database Licence. Các dòng kiểm tra tay trong cùng tệp theo CC BY 4.0. Nội dung Open Food Facts vẫn theo Database Contents Licence.",
    },
    layout: LayoutStrings {
        og_image_alt: "Logo XLab",
        dataset_csv: "Bộ dữ liệu FoodScope (CSV)",
        dataset_json: "Bộ dữ liệu FoodScope (JSON)",
    },
    abbr: AbbrStrings {
        epa: "axit eicosapentaenoic",
        dha: "axit docosahexaenoic",
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::FISH;
    use crate::score::Grade;

    #[test]
    fn fill_replaces_known_keys_and_keeps_unknown_ones() {
        assert_eq!(
            fill("{a} and {b} {c}", &[("a", "1"), ("b", "2")]),
            "1 and 2 {c}"
        );
        assert_eq!(fill("{n} of {total}", &[("n", "3")]), "3 of {total}");
        assert_eq!(fill("no placeholders", &[]), "no placeholders");
    }

    #[test]
    fn fill_only_matches_word_keys() {
        // Hyphenated keys are not substituted; the privacy page fills {github-privacy} explicitly.
        assert_eq!(
            fill("{github-privacy}", &[("github-privacy", "x")]),
            "{github-privacy}"
        );
    }

    #[test]
    fn fill_passes_through_braces_that_are_not_placeholders() {
        assert_eq!(fill("{ x } {n}", &[("n", "1")]), "{ x } 1");
    }

    #[test]
    fn lang_codes_and_parsing() {
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(Lang::Vi.code(), "vi");
        assert_eq!(Lang::parse("vi"), Some(Lang::Vi));
        assert_eq!(Lang::parse("fr"), None);
        assert_eq!(LANGS.len(), 2);
    }

    #[test]
    fn dictionaries_are_selected_by_language() {
        assert_eq!(t(Lang::Vi).nav.home, "Trang chủ");
        assert_eq!(t(Lang::En).nav.home, "Home");
        assert_eq!(t(Lang::En).grade.text.for_grade(Grade::A), "highest");
    }

    #[test]
    fn pick_chooses_by_language() {
        assert_eq!(pick(Lang::En, 1, 2), 1);
        assert_eq!(pick(Lang::Vi, 1, 2), 2);
    }

    #[test]
    fn neutral_path_strips_language_prefix() {
        assert_eq!(neutral_path("/en/fish/"), "/fish/");
        assert_eq!(neutral_path("/vi/products/x/"), "/products/x/");
        assert_eq!(neutral_path("/vi"), "/");
        assert_eq!(neutral_path("/english/"), "/english/");
    }

    #[test]
    fn localize_path_adds_language_prefix() {
        assert_eq!(localize_path(Lang::En, "/products/"), "/en/products/");
        assert_eq!(localize_path(Lang::Vi, "/"), "/vi/");
    }

    #[test]
    fn fish_name_follows_language() {
        let fish = &FISH[0];
        assert_eq!(fish_name(fish, Lang::Vi), fish.species.name_vi.as_str());
        assert_eq!(fish_name(fish, Lang::En), fish.species.name_en.as_str());
    }
}
