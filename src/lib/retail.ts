/**
 * Links the free-text "commonly retailed species" strings in countries.json to
 * species records. A link is made only when the string names the species
 * explicitly. Ambiguous entries (for example "Canned tuna" without a type,
 * "Kippers / herring", an unspecified anchovy, or "Canned sardines in tomato
 * sauce") stay unlinked on purpose.
 */
interface Rule {
  id: string;
  test: (s: string) => boolean;
}

const notCanned = (s: string) => !/^canned/i.test(s);

export const RETAIL_RULES: Rule[] = [
  { id: 'atlantic-salmon-farmed', test: (s) => /atlantic salmon/i.test(s) },
  { id: 'sockeye-salmon-wild', test: (s) => /sockeye/i.test(s) },
  { id: 'pink-salmon-wild', test: (s) => /\bpink\b/i.test(s) && /salmon/i.test(s) },
  { id: 'rainbow-trout-farmed', test: (s) => /rainbow trout/i.test(s) },
  { id: 'atlantic-cod', test: (s) => /atlantic cod|atlantic \/ pacific cod/i.test(s) },
  { id: 'haddock', test: (s) => /^haddock/i.test(s) },
  { id: 'alaska-pollock', test: (s) => /alaska pollock/i.test(s) },
  { id: 'tilapia', test: (s) => /tilapia/i.test(s) },
  { id: 'pangasius', test: (s) => /pangasius/i.test(s) },
  { id: 'channel-catfish-farmed', test: (s) => /channel catfish/i.test(s) },
  { id: 'common-carp', test: (s) => /common carp/i.test(s) },
  { id: 'atlantic-mackerel', test: (s) => /atlantic mackerel/i.test(s) },
  { id: 'pacific-saury', test: (s) => /pacific saury/i.test(s) },
  { id: 'atlantic-herring', test: (s) => /atlantic herring/i.test(s) },
  { id: 'sardine-canned-in-oil', test: (s) => /^canned sardines/i.test(s) && !/tomato/i.test(s) },
  { id: 'canned-light-tuna-in-water', test: (s) => /^canned tuna/i.test(s) && /skipjack|light|listao/i.test(s) },
  { id: 'canned-albacore-in-water', test: (s) => /^canned tuna/i.test(s) && /albacore/i.test(s) },
  { id: 'yellowfin-tuna', test: (s) => notCanned(s) && /yellowfin/i.test(s) },
  { id: 'skipjack-tuna', test: (s) => notCanned(s) && /skipjack/i.test(s) },
  { id: 'mahi-mahi', test: (s) => /mahi-mahi/i.test(s) },
  { id: 'halibut', test: (s) => /halibut/i.test(s) },
  { id: 'snakehead', test: (s) => /snakehead/i.test(s) },
];

export function speciesIdsForRetailString(s: string): string[] {
  return RETAIL_RULES.filter((r) => r.test(s)).map((r) => r.id);
}
