//! Port of src/lib/retail.ts.
//!
//! Links the free-text "commonly retailed species" strings in countries.json to
//! species ids. A link is made only when the string names the species
//! explicitly. Ambiguous entries (for example "Canned tuna" without a type,
//! "Kippers / herring", an unspecified anchovy, or "Canned sardines in tomato
//! sauce") stay unlinked on purpose.
//!
//! The patterns are all ASCII, so matching on an ASCII-lowercased copy of the
//! input is equivalent to the JS `/i` flag here.

/// One rule: a species id and the test that decides whether a lower-case string names it.
pub struct RetailRule {
    pub id: &'static str,
    test: fn(&str) -> bool,
}

/// `\bword\b` (ASCII word boundaries, as JS without the u flag).
fn has_word(s: &str, word: &str) -> bool {
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let bytes = s.as_bytes();
    s.match_indices(word).any(|(i, _)| {
        let before_ok = i == 0 || !is_word(bytes[i - 1]);
        let end = i + word.len();
        let after_ok = end >= bytes.len() || !is_word(bytes[end]);
        before_ok && after_ok
    })
}

fn not_canned(s: &str) -> bool {
    !s.starts_with("canned")
}

/// Rules in the same order as RETAIL_RULES in retail.ts. Order is significant for output.
pub const RETAIL_RULES: &[RetailRule] = &[
    RetailRule {
        id: "atlantic-salmon-farmed",
        test: |s| s.contains("atlantic salmon"),
    },
    RetailRule {
        id: "sockeye-salmon-wild",
        test: |s| s.contains("sockeye"),
    },
    RetailRule {
        id: "pink-salmon-wild",
        test: |s| has_word(s, "pink") && s.contains("salmon"),
    },
    RetailRule {
        id: "rainbow-trout-farmed",
        test: |s| s.contains("rainbow trout"),
    },
    RetailRule {
        id: "atlantic-cod",
        test: |s| s.contains("atlantic cod") || s.contains("atlantic / pacific cod"),
    },
    RetailRule {
        id: "haddock",
        test: |s| s.starts_with("haddock"),
    },
    RetailRule {
        id: "alaska-pollock",
        test: |s| s.contains("alaska pollock"),
    },
    RetailRule {
        id: "tilapia",
        test: |s| s.contains("tilapia"),
    },
    RetailRule {
        id: "pangasius",
        test: |s| s.contains("pangasius"),
    },
    RetailRule {
        id: "channel-catfish-farmed",
        test: |s| s.contains("channel catfish"),
    },
    RetailRule {
        id: "common-carp",
        test: |s| s.contains("common carp"),
    },
    RetailRule {
        id: "atlantic-mackerel",
        test: |s| s.contains("atlantic mackerel"),
    },
    RetailRule {
        id: "pacific-saury",
        test: |s| s.contains("pacific saury"),
    },
    RetailRule {
        id: "atlantic-herring",
        test: |s| s.contains("atlantic herring"),
    },
    RetailRule {
        id: "sardine-canned-in-oil",
        test: |s| s.starts_with("canned sardines") && !s.contains("tomato"),
    },
    RetailRule {
        id: "canned-light-tuna-in-water",
        test: |s| {
            s.starts_with("canned tuna")
                && (s.contains("skipjack") || s.contains("light") || s.contains("listao"))
        },
    },
    RetailRule {
        id: "canned-albacore-in-water",
        test: |s| s.starts_with("canned tuna") && s.contains("albacore"),
    },
    RetailRule {
        id: "yellowfin-tuna",
        test: |s| not_canned(s) && s.contains("yellowfin"),
    },
    RetailRule {
        id: "skipjack-tuna",
        test: |s| not_canned(s) && s.contains("skipjack"),
    },
    RetailRule {
        id: "mahi-mahi",
        test: |s| s.contains("mahi-mahi"),
    },
    RetailRule {
        id: "halibut",
        test: |s| s.contains("halibut"),
    },
    RetailRule {
        id: "snakehead",
        test: |s| s.contains("snakehead"),
    },
];

/// Species ids named by one retail string, in rule order. Case-insensitive.
pub fn species_ids_for_retail_string(s: &str) -> Vec<&'static str> {
    let lower = s.to_ascii_lowercase();
    RETAIL_RULES
        .iter()
        .filter(|r| (r.test)(&lower))
        .map(|r| r.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(s: &str) -> Vec<&'static str> {
        species_ids_for_retail_string(s)
    }

    #[test]
    fn canned_tuna_with_type_links_both_types() {
        let mut got = ids("Canned tuna (skipjack 'light', albacore 'white')");
        got.sort_unstable();
        assert_eq!(
            got,
            vec!["canned-albacore-in-water", "canned-light-tuna-in-water"]
        );
    }

    #[test]
    fn ambiguous_canned_tuna_stays_unlinked() {
        assert!(ids("Canned tuna").is_empty());
    }

    #[test]
    fn canned_sardines_in_tomato_stay_unlinked() {
        assert!(ids("Canned sardines in tomato sauce").is_empty());
    }

    #[test]
    fn canned_tuna_skipjack_or_yellowfin_links_light_only() {
        assert_eq!(
            ids("Canned tuna (skipjack, yellowfin)"),
            vec!["canned-light-tuna-in-water"]
        );
    }

    #[test]
    fn kippers_or_herring_stay_unlinked() {
        assert!(ids("Kippers / herring").is_empty());
    }

    #[test]
    fn pink_needs_a_word_boundary() {
        assert_eq!(ids("Pink salmon"), vec!["pink-salmon-wild"]);
        assert!(!ids("Pinkish salmon").contains(&"pink-salmon-wild"));
    }

    #[test]
    fn matching_is_case_insensitive() {
        assert_eq!(
            ids("ATLANTIC SALMON (FARMED)"),
            vec!["atlantic-salmon-farmed"]
        );
        assert_eq!(ids("Yellowfin tuna (fresh)"), vec!["yellowfin-tuna"]);
    }
}
