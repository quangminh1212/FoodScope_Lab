//! Port of src/lib/findings.ts: headline statistics across the fish table.

use crate::data::{FishRecord, FISH};
use crate::i18n::{fill, fish_name, t, Lang};
use crate::score::{Grade, HgTier, EPA_DHA_WEEK_MG};

/// Counts over a set of fish records. `capped` lists rated fish whose final grade is lower
/// than their nutrition grade, because of the mercury cap.
#[derive(Debug, Clone)]
pub struct Stats<'a> {
    pub total: usize,
    pub rated: usize,
    pub not_rated: usize,
    pub grade_a: usize,
    pub capped: Vec<&'a FishRecord>,
    pub hg_unknown: usize,
    pub omega: usize,
}

/// Port of `computeStats`. Pass `FISH.as_slice()` for the whole table.
pub fn compute_stats(records: &[FishRecord]) -> Stats<'_> {
    let mut stats = Stats {
        total: records.len(),
        rated: 0,
        not_rated: 0,
        grade_a: 0,
        capped: Vec::new(),
        hg_unknown: 0,
        omega: 0,
    };
    for record in records {
        match record.score.rated() {
            Some(rated) => {
                stats.rated += 1;
                if rated.grade == Grade::A {
                    stats.grade_a += 1;
                }
                if rated.grade != rated.nutrition_grade {
                    stats.capped.push(record);
                }
                if rated.hg_tier == HgTier::Unknown {
                    stats.hg_unknown += 1;
                }
            }
            None => stats.not_rated += 1,
        }
        if record.per_100g.epa_dha_mg.unwrap_or(0.0) >= EPA_DHA_WEEK_MG {
            stats.omega += 1;
        }
    }
    stats
}

/// The five headline sentences shown on the home page, in the given language.
pub fn findings(lang: Lang) -> Vec<String> {
    let d = &t(lang).findings;
    let s = compute_stats(FISH.as_slice());
    let names = s
        .capped
        .iter()
        .map(|f| fish_name(f, lang))
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        fill(
            d.rated,
            &[
                ("rated", &s.rated.to_string()),
                ("total", &s.total.to_string()),
                ("notRated", &s.not_rated.to_string()),
            ],
        ),
        fill(d.grade_a, &[("n", &s.grade_a.to_string())]),
        fill(d.omega, &[("n", &s.omega.to_string())]),
        fill(
            d.capped,
            &[("n", &s.capped.len().to_string()), ("names", &names)],
        ),
        fill(d.hg_unknown, &[("n", &s.hg_unknown.to_string())]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_partition_the_table() {
        let s = compute_stats(FISH.as_slice());
        assert_eq!(s.total, FISH.len());
        assert_eq!(s.rated + s.not_rated, s.total);
        assert!(s.grade_a <= s.rated);
        assert!(s.capped.iter().all(|f| f.score.rated().is_some()));
    }

    #[test]
    fn findings_are_five_filled_sentences() {
        for lang in [Lang::En, Lang::Vi] {
            let out = findings(lang);
            assert_eq!(out.len(), 5);
            assert!(
                out.iter().all(|s| !s.contains('{')),
                "unfilled placeholder in {out:?}"
            );
        }
    }
}
