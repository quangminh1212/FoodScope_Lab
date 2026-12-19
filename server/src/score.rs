//! Port of src/lib/score.ts: FoodScope Score v1.0, exactly as the published
//! pseudocode in src/data/methodology.json. Do not change weights or cutoffs
//! without bumping SCORE_VERSION and adding a changelog entry.

pub use crate::config::SCORE_VERSION;

/// Reference values (NRV and EFSA adequate intake) used by the score.
pub const PROTEIN_REF_G: f64 = 20.0;
pub const EPA_DHA_WEEK_MG: f64 = 1750.0;
pub const VIT_D_UG: f64 = 5.0;
pub const B12_UG: f64 = 2.5;
pub const SE_UG: f64 = 55.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    A,
    B,
    C,
    D,
    E,
}

impl Grade {
    pub const ALL: [Grade; 5] = [Grade::A, Grade::B, Grade::C, Grade::D, Grade::E];

    pub fn as_str(self) -> &'static str {
        match self {
            Grade::A => "A",
            Grade::B => "B",
            Grade::C => "C",
            Grade::D => "D",
            Grade::E => "E",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HgTier {
    Hg0,
    Hg1,
    Hg2,
    Hg3,
    Unknown,
}

impl HgTier {
    pub fn as_str(self) -> &'static str {
        match self {
            HgTier::Hg0 => "Hg0",
            HgTier::Hg1 => "Hg1",
            HgTier::Hg2 => "Hg2",
            HgTier::Hg3 => "Hg3",
            HgTier::Unknown => "UNKNOWN",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScoreFlag {
    ProvisionalHgNotAssessed,
    Limit1ServingWeek,
    ProvisionalIncompleteMicronutrients,
}

impl ScoreFlag {
    /// The TS flag name, used as the CSV/JSON value.
    pub fn as_str(self) -> &'static str {
        match self {
            ScoreFlag::ProvisionalHgNotAssessed => "PROVISIONAL_HG_NOT_ASSESSED",
            ScoreFlag::Limit1ServingWeek => "LIMIT_1_SERVING_WEEK",
            ScoreFlag::ProvisionalIncompleteMicronutrients => {
                "PROVISIONAL_INCOMPLETE_MICRONUTRIENTS"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequiredField {
    ProteinG,
    EpaDhaMg,
    SodiumMg,
    SatFatG,
}

impl RequiredField {
    pub fn as_str(self) -> &'static str {
        match self {
            RequiredField::ProteinG => "protein_g",
            RequiredField::EpaDhaMg => "epa_dha_mg",
            RequiredField::SodiumMg => "sodium_mg",
            RequiredField::SatFatG => "sat_fat_g",
        }
    }
}

/// Inputs to `foodscope`. Values are per 100 g; `None` means not reported.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScoreInput {
    pub protein_g: Option<f64>,
    /// EPA + DHA combined, mg per 100 g.
    pub epa_dha_mg: Option<f64>,
    pub sodium_mg: Option<f64>,
    pub sat_fat_g: Option<f64>,
    pub vit_d_ug: Option<f64>,
    pub b12_ug: Option<f64>,
    pub selenium_ug: Option<f64>,
    pub hg_mean_mg_per_kg: Option<f64>,
    pub fda_avoid_listed: bool,
}

/// Point components, for display in the score breakdown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Components {
    pub o: f64,
    pub pr: f64,
    pub d: f64,
    pub b: f64,
    pub se: f64,
    pub na: f64,
    pub sf: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NotRated {
    pub missing: Vec<RequiredField>,
    pub score_version: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rated {
    /// Final grade: the worse of the nutrition grade and the mercury cap.
    pub grade: Grade,
    pub nutrition_grade: Grade,
    pub hg_cap: Grade,
    /// Rounded to one decimal, for display.
    pub s: f64,
    /// Full precision, used for banding.
    pub s_raw: f64,
    pub p: f64,
    pub n: f64,
    pub components: Components,
    pub hg_tier: HgTier,
    pub flags: Vec<ScoreFlag>,
    pub salt_g: f64,
    pub score_version: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScoreResult {
    Rated(Rated),
    NotRated(NotRated),
}

impl ScoreResult {
    pub fn rated(&self) -> Option<&Rated> {
        match self {
            ScoreResult::Rated(r) => Some(r),
            ScoreResult::NotRated(_) => None,
        }
    }

    pub fn is_rated(&self) -> bool {
        matches!(self, ScoreResult::Rated(_))
    }
}

/// `clamp01` from the TS source.
pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// Grade band for the nutrition score S.
pub fn nutrition_grade(s: f64) -> Grade {
    if s >= 32.0 {
        Grade::A
    } else if s >= 20.0 {
        Grade::B
    } else if s >= 12.0 {
        Grade::C
    } else if s >= 4.0 {
        Grade::D
    } else {
        Grade::E
    }
}

/// Mercury tier, its grade cap and any flags it adds.
#[derive(Debug, Clone, PartialEq)]
pub struct MercuryTier {
    pub tier: HgTier,
    pub cap: Grade,
    pub flags: Vec<ScoreFlag>,
}

pub fn mercury_tier(hg: Option<f64>, avoid_listed: bool) -> MercuryTier {
    let (tier, cap, flags) = match hg {
        None if !avoid_listed => (
            HgTier::Unknown,
            Grade::A,
            vec![ScoreFlag::ProvisionalHgNotAssessed],
        ),
        Some(h) if h > 1.0 => (HgTier::Hg3, Grade::D, vec![]),
        _ if avoid_listed || hg.is_some_and(|h| h > 0.46) => (HgTier::Hg2, Grade::C, vec![]),
        Some(h) if h > 0.15 => (HgTier::Hg1, Grade::B, vec![ScoreFlag::Limit1ServingWeek]),
        _ => (HgTier::Hg0, Grade::A, vec![]),
    };
    MercuryTier { tier, cap, flags }
}

/// The lower of two grades (the worse one).
pub fn worse_of(a: Grade, b: Grade) -> Grade {
    a.max(b)
}

/// Round to one decimal with JS `Math.round` semantics.
fn round1(x: f64) -> f64 {
    crate::format::js_round(x * 10.0) / 10.0
}

/// Computes the FoodScope score. Requires protein, EPA+DHA, sodium and saturated fat.
pub fn foodscope(p: &ScoreInput) -> ScoreResult {
    let required = [
        (RequiredField::ProteinG, p.protein_g),
        (RequiredField::EpaDhaMg, p.epa_dha_mg),
        (RequiredField::SodiumMg, p.sodium_mg),
        (RequiredField::SatFatG, p.sat_fat_g),
    ];
    let missing: Vec<RequiredField> = required
        .iter()
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| *k)
        .collect();
    if !missing.is_empty() {
        return ScoreResult::NotRated(NotRated {
            missing,
            score_version: SCORE_VERSION,
        });
    }
    // All four are Some here; the early return above guarantees it.
    let protein = p.protein_g.unwrap_or(0.0);
    let epa_dha = p.epa_dha_mg.unwrap_or(0.0);
    let sodium = p.sodium_mg.unwrap_or(0.0);
    let sfa = p.sat_fat_g.unwrap_or(0.0);

    let o = 20.0 * clamp01(epa_dha / EPA_DHA_WEEK_MG);
    let pr = 15.0 * clamp01(protein / PROTEIN_REF_G);
    let d = p.vit_d_ug.map_or(0.0, |v| 5.0 * clamp01(v / VIT_D_UG));
    let b = p.b12_ug.map_or(0.0, |v| 5.0 * clamp01(v / B12_UG));
    let se = p.selenium_ug.map_or(0.0, |v| 5.0 * clamp01(v / SE_UG));
    let pos = o + pr + d + b + se;

    let na = 15.0 * clamp01((sodium - 120.0) / (600.0 - 120.0));
    let sf = 5.0 * clamp01((sfa - 1.5) / (5.0 - 1.5));
    let neg = na + sf;

    let s = pos - neg;
    let nut = nutrition_grade(s);
    let hg = mercury_tier(p.hg_mean_mg_per_kg, p.fda_avoid_listed);
    let mut flags = hg.flags.clone();
    let missing_micro = [p.vit_d_ug, p.b12_ug, p.selenium_ug]
        .iter()
        .filter(|v| v.is_none())
        .count();
    if missing_micro >= 2 {
        flags.push(ScoreFlag::ProvisionalIncompleteMicronutrients);
    }

    ScoreResult::Rated(Rated {
        grade: worse_of(nut, hg.cap),
        nutrition_grade: nut,
        hg_cap: hg.cap,
        s: round1(s),
        s_raw: s,
        p: pos,
        n: neg,
        components: Components {
            o,
            pr,
            d,
            b,
            se,
            na,
            sf,
        },
        hg_tier: hg.tier,
        flags,
        salt_g: (sodium * 2.5) / 1000.0,
        score_version: SCORE_VERSION,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn salmon() -> ScoreInput {
        ScoreInput {
            protein_g: Some(20.4),
            epa_dha_mg: Some(1962.0),
            sodium_mg: Some(59.0),
            sat_fat_g: Some(3.05),
            vit_d_ug: Some(11.0),
            b12_ug: Some(3.23),
            selenium_ug: Some(24.0),
            hg_mean_mg_per_kg: Some(0.022),
            fda_avoid_listed: false,
        }
    }

    fn rated(input: &ScoreInput) -> Rated {
        match foodscope(input) {
            ScoreResult::Rated(r) => r,
            ScoreResult::NotRated(n) => panic!("expected RATED, got {n:?}"),
        }
    }

    #[test]
    fn salmon_reference_vector() {
        let r = rated(&salmon());
        assert_eq!(r.components.o, 20.0);
        assert_eq!(r.components.pr, 15.0);
        assert_eq!(r.components.d, 5.0);
        assert_eq!(r.components.b, 5.0);
        assert!(
            (r.components.se - 2.18).abs() < 0.01,
            "se={}",
            r.components.se
        );
        assert_eq!(r.components.na, 0.0);
        assert!(
            (r.components.sf - 2.21).abs() < 0.01,
            "sf={}",
            r.components.sf
        );
        // S is the raw score rounded to one decimal (Math.round(x * 10) / 10), so 44.968 -> 45.
        assert!((r.s - 45.0).abs() < 1e-9, "s={}", r.s);
        assert!((r.s_raw - 44.968).abs() < 0.01, "s_raw={}", r.s_raw);
        assert_eq!(r.grade, Grade::A);
        assert_eq!(r.hg_tier, HgTier::Hg0);
        assert!((r.salt_g - 0.1475).abs() < 1e-6);
        assert_eq!(r.score_version, "1.0");
    }

    #[test]
    fn missing_required_fields_are_not_rated() {
        let mut input = salmon();
        input.protein_g = None;
        input.sat_fat_g = None;
        match foodscope(&input) {
            ScoreResult::NotRated(n) => {
                assert_eq!(
                    n.missing,
                    vec![RequiredField::ProteinG, RequiredField::SatFatG]
                );
                assert_eq!(n.score_version, "1.0");
            }
            ScoreResult::Rated(_) => panic!("must not be rated"),
        }
    }

    #[test]
    fn nutrition_grade_boundaries() {
        assert_eq!(nutrition_grade(32.0), Grade::A);
        assert_eq!(nutrition_grade(31.999), Grade::B);
        assert_eq!(nutrition_grade(20.0), Grade::B);
        assert_eq!(nutrition_grade(19.99), Grade::C);
        assert_eq!(nutrition_grade(12.0), Grade::C);
        assert_eq!(nutrition_grade(4.0), Grade::D);
        assert_eq!(nutrition_grade(3.99), Grade::E);
        assert_eq!(nutrition_grade(-20.0), Grade::E);
    }

    #[test]
    fn mercury_tier_boundaries() {
        assert_eq!(mercury_tier(Some(0.15), false).tier, HgTier::Hg0);
        let m = mercury_tier(Some(0.151), false);
        assert_eq!((m.tier, m.cap), (HgTier::Hg1, Grade::B));
        assert_eq!(m.flags, vec![ScoreFlag::Limit1ServingWeek]);
        assert_eq!(mercury_tier(Some(0.46), false).tier, HgTier::Hg1);
        let c = mercury_tier(Some(0.461), false);
        assert_eq!((c.tier, c.cap), (HgTier::Hg2, Grade::C));
        assert_eq!(mercury_tier(Some(1.0), false).tier, HgTier::Hg2);
        let d = mercury_tier(Some(1.01), false);
        assert_eq!((d.tier, d.cap), (HgTier::Hg3, Grade::D));
        assert_eq!(mercury_tier(Some(0.01), true).tier, HgTier::Hg2);
        let u = mercury_tier(None, false);
        assert_eq!((u.tier, u.cap), (HgTier::Unknown, Grade::A));
        assert_eq!(u.flags, vec![ScoreFlag::ProvisionalHgNotAssessed]);
    }

    #[test]
    fn mercury_cap_lowers_final_grade() {
        let mut input = salmon();
        input.hg_mean_mg_per_kg = Some(1.5);
        let r = rated(&input);
        assert_eq!(r.nutrition_grade, Grade::A);
        assert_eq!(r.hg_cap, Grade::D);
        assert_eq!(r.grade, Grade::D);
    }

    #[test]
    fn micronutrient_flag_needs_two_missing() {
        let mut input = salmon();
        input.vit_d_ug = None;
        assert!(!rated(&input)
            .flags
            .contains(&ScoreFlag::ProvisionalIncompleteMicronutrients));
        input.b12_ug = None;
        assert!(rated(&input)
            .flags
            .contains(&ScoreFlag::ProvisionalIncompleteMicronutrients));
    }

    #[test]
    fn worse_of_picks_lower_grade() {
        assert_eq!(worse_of(Grade::A, Grade::C), Grade::C);
        assert_eq!(worse_of(Grade::E, Grade::B), Grade::E);
    }

    #[test]
    fn clamp_anchors() {
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
        assert_eq!(clamp01(0.25), 0.25);
    }
}
