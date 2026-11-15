import speciesJson from '../data/species.json';
import safetyJson from '../data/safety.json';
import countriesJson from '../data/countries.json';
import retailFoodMarketJson from '../data/retail-food-categories-vn.json';
import methodologyJson from '../data/methodology.json';
import {
  countriesFileSchema,
  methodologyFileSchema,
  safetyFileSchema,
  speciesFileSchema,
  retailFoodMarketSchema,
  type Country,
  type MercuryRow,
  type RetailFoodMarket,
  type Species,
} from './schema';
import { foodscope, type ScoreResult } from './score';
import { speciesIdsForRetailString } from './retail';

// Validate every data file at load time: a schema error fails the build.
export const speciesFile = speciesFileSchema.parse(speciesJson);
export const safetyFile = safetyFileSchema.parse(safetyJson);
export const countriesFile = countriesFileSchema.parse(countriesJson);
export const vietnamRetailFoodMarket: RetailFoodMarket = retailFoodMarketSchema.parse(retailFoodMarketJson);
export const methodologyFile = methodologyFileSchema.parse(methodologyJson);

/**
 * Explicit join from species id to one row of the FDA mercury table in
 * safety.json. Each value is a substring that must match exactly one row's
 * species_match text. Rows marked "NOT LISTED" carry a null mean.
 */
export const MERCURY_MATCH: Record<string, string> = {
  'atlantic-salmon-farmed': 'target: Atlantic salmon, farmed',
  'sockeye-salmon-wild': 'target: sockeye/pink salmon',
  'pink-salmon-wild': 'target: sockeye/pink salmon',
  'rainbow-trout-farmed': 'TROUT (FRESHWATER)',
  'atlantic-cod': 'COD [',
  haddock: 'HADDOCK',
  'alaska-pollock': 'POLLOCK [',
  tilapia: 'TILAPIA [',
  pangasius: 'NOT LISTED: pangasius',
  'channel-catfish-farmed': 'CATFISH [',
  'common-carp': 'CARP [',
  'atlantic-mackerel': 'MACKEREL ATLANTIC',
  'pacific-saury': 'NOT LISTED: Pacific saury',
  'atlantic-herring': 'HERRING [',
  'pacific-herring': 'HERRING [',
  'european-anchovy': 'ANCHOVIES',
  'sardine-canned-in-oil': 'SARDINE [',
  'canned-light-tuna-in-water': 'TUNA (CANNED, LIGHT)',
  'canned-albacore-in-water': 'TUNA (CANNED, ALBACORE)',
  'yellowfin-tuna': 'TUNA (FRESH/FROZEN, YELLOWFIN)',
  'skipjack-tuna': 'TUNA (FRESH/FROZEN, SKIPJACK)',
  swordfish: 'SWORDFISH [',
  'mahi-mahi': 'MAHI MAHI',
  halibut: 'HALIBUT [',
  'sea-bass-mixed': 'BASS (SALTWATER',
  'florida-pompano': 'NOT LISTED: pompano',
  snakehead: 'NOT LISTED: snakehead',
};

export function findMercuryRow(speciesId: string, rows: MercuryRow[] = safetyFile.mercury): MercuryRow {
  const key = MERCURY_MATCH[speciesId];
  if (!key) throw new Error(`No mercury mapping for species "${speciesId}"`);
  const hits = rows.filter((r) => r.species_match.includes(key));
  if (hits.length !== 1) {
    throw new Error(`Mercury mapping "${key}" for "${speciesId}" matched ${hits.length} rows (expected 1)`);
  }
  return hits[0] as MercuryRow;
}

/**
 * Values that the verified source notes flag as needing a check before they
 * are relied on. They are shown as published, with a visible caveat.
 */
export const UNVERIFIED_VALUES: Record<string, readonly string[]> = {
  // Notes: "Vitamin D of 24.7 ug is unusually high for a lean freshwater fish ... should be checked".
  'common-carp': ['vitamin_d_ug'],
};

export type FormCategory = 'raw' | 'canned';

export interface FishRecord extends Species {
  mercury: MercuryRow;
  fdaAvoidListed: boolean;
  score: ScoreResult;
  formCategory: FormCategory;
  /** ISO codes of countries whose retail list names this species explicitly. */
  countries: string[];
}

export function countriesForSpecies(id: string, countries: Country[] = countriesFile.countries): string[] {
  return countries
    .filter((c) => c.commonly_retailed_species.some((s) => speciesIdsForRetailString(s).includes(id)))
    .map((c) => c.code);
}

export function buildRecord(s: Species): FishRecord {
  const mercury = findMercuryRow(s.id);
  const fdaAvoidListed = mercury.fda_epa_category === 'choices-to-avoid';
  const p = s.per_100g;
  const score = foodscope({
    protein_g: p.protein_g,
    epa_dha_mg: p.epa_dha_mg,
    sodium_mg: p.sodium_mg,
    sat_fat_g: p.saturated_fat_g,
    vit_d_ug: p.vitamin_d_ug,
    b12_ug: p.vitamin_b12_ug,
    selenium_ug: p.selenium_ug,
    hg_mean_mg_per_kg: mercury.mean_ppm,
    fda_avoid_listed: fdaAvoidListed,
  });
  return {
    ...s,
    mercury,
    fdaAvoidListed,
    score,
    formCategory: /^canned/i.test(s.form) ? 'canned' : 'raw',
    countries: countriesForSpecies(s.id),
  };
}

export const fish: FishRecord[] = speciesFile.species.map(buildRecord);
export const fishById = new Map(fish.map((f) => [f.id, f]));
export const countries = countriesFile.countries;

export function getFish(id: string): FishRecord {
  const f = fishById.get(id);
  if (!f) throw new Error(`Unknown species id "${id}"`);
  return f;
}

/** Default ordering: rated first by unrounded S (desc), then not-rated by English name. */
export function byScore(a: FishRecord, b: FishRecord): number {
  const sa = a.score.status === 'RATED' ? a.score.S_raw : -Infinity;
  const sb = b.score.status === 'RATED' ? b.score.S_raw : -Infinity;
  if (sa !== sb) return sb - sa;
  return a.name_en.localeCompare(b.name_en, 'en');
}

export const fishSorted = [...fish].sort(byScore);
