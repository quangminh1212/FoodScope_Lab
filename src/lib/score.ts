/**
 * FoodScope Score v1.0, implemented exactly as the published pseudocode in
 * src/data/methodology.json (score_pseudocode). Do not change weights or
 * cutoffs without bumping SCORE_VERSION and adding a changelog entry.
 */
export const NRV = { protein_ref_g: 20, epa_dha_week_mg: 1750, vit_d_ug: 5.0, b12_ug: 2.5, se_ug: 55 } as const;
export const GRADES = ['A', 'B', 'C', 'D', 'E'] as const;
export type Grade = (typeof GRADES)[number];
export type HgTier = 'Hg0' | 'Hg1' | 'Hg2' | 'Hg3' | 'UNKNOWN';
export type ScoreFlag =
  | 'PROVISIONAL_HG_NOT_ASSESSED'
  | 'LIMIT_1_SERVING_WEEK'
  | 'PROVISIONAL_INCOMPLETE_MICRONUTRIENTS';

export interface ScoreInput {
  protein_g: number | null;
  /** EPA + DHA combined, mg per 100 g (equivalent to epa_mg + dha_mg in the pseudocode). */
  epa_dha_mg: number | null;
  sodium_mg: number | null;
  sat_fat_g: number | null;
  vit_d_ug: number | null;
  b12_ug: number | null;
  selenium_ug: number | null;
  hg_mean_mg_per_kg: number | null;
  fda_avoid_listed: boolean;
}

export interface Components {
  O: number;
  Pr: number;
  D: number;
  B: number;
  Se: number;
  Na: number;
  Sf: number;
}

export type RequiredField = 'protein_g' | 'epa_dha_mg' | 'sodium_mg' | 'sat_fat_g';

export interface NotRated {
  status: 'NOT_RATED';
  grade: null;
  missing: RequiredField[];
  score_version: string;
}

export interface Rated {
  status: 'RATED';
  grade: Grade;
  nutrition_grade: Grade;
  hg_cap: Grade;
  /** Rounded to one decimal, for display. */
  S: number;
  /** Full precision, used for banding. */
  S_raw: number;
  P: number;
  N: number;
  components: Components;
  hg_tier: HgTier;
  flags: ScoreFlag[];
  salt_g: number;
  score_version: string;
}

export type ScoreResult = Rated | NotRated;

export const SCORE_VERSION = '1.0';

export const clamp01 = (x: number): number => Math.min(1, Math.max(0, x));

export function nutritionGrade(S: number): Grade {
  return S >= 32 ? 'A' : S >= 20 ? 'B' : S >= 12 ? 'C' : S >= 4 ? 'D' : 'E';
}

export function mercuryTier(
  hg: number | null,
  avoidListed: boolean,
): { tier: HgTier; cap: Grade; flags: ScoreFlag[] } {
  if (hg == null && !avoidListed) return { tier: 'UNKNOWN', cap: 'A', flags: ['PROVISIONAL_HG_NOT_ASSESSED'] };
  if (hg != null && hg > 1.0) return { tier: 'Hg3', cap: 'D', flags: [] };
  if (avoidListed || (hg != null && hg > 0.46)) return { tier: 'Hg2', cap: 'C', flags: [] };
  if (hg != null && hg > 0.15) return { tier: 'Hg1', cap: 'B', flags: ['LIMIT_1_SERVING_WEEK'] };
  return { tier: 'Hg0', cap: 'A', flags: [] };
}

export function worseOf(a: Grade, b: Grade): Grade {
  return GRADES[Math.max(GRADES.indexOf(a), GRADES.indexOf(b))] as Grade;
}

const round1 = (x: number): number => Math.round(x * 10) / 10;

export function foodscope(p: ScoreInput): ScoreResult {
  const required: [RequiredField, number | null][] = [
    ['protein_g', p.protein_g],
    ['epa_dha_mg', p.epa_dha_mg],
    ['sodium_mg', p.sodium_mg],
    ['sat_fat_g', p.sat_fat_g],
  ];
  const missing = required.filter(([, v]) => v == null).map(([k]) => k);
  if (missing.length > 0) return { status: 'NOT_RATED', grade: null, missing, score_version: SCORE_VERSION };

  const protein = p.protein_g as number;
  const epaDha = p.epa_dha_mg as number;
  const sodium = p.sodium_mg as number;
  const sfa = p.sat_fat_g as number;

  const O = 20 * clamp01(epaDha / NRV.epa_dha_week_mg);
  const Pr = 15 * clamp01(protein / NRV.protein_ref_g);
  const D = p.vit_d_ug == null ? 0 : 5 * clamp01(p.vit_d_ug / NRV.vit_d_ug);
  const B = p.b12_ug == null ? 0 : 5 * clamp01(p.b12_ug / NRV.b12_ug);
  const Se = p.selenium_ug == null ? 0 : 5 * clamp01(p.selenium_ug / NRV.se_ug);
  const P = O + Pr + D + B + Se;

  const Na = 15 * clamp01((sodium - 120) / (600 - 120));
  const Sf = 5 * clamp01((sfa - 1.5) / (5.0 - 1.5));
  const N = Na + Sf;

  const S = P - N;
  const nut = nutritionGrade(S);
  const hg = mercuryTier(p.hg_mean_mg_per_kg, p.fda_avoid_listed);
  const flags: ScoreFlag[] = [...hg.flags];
  const missingMicro = [p.vit_d_ug, p.b12_ug, p.selenium_ug].filter((v) => v == null).length;
  if (missingMicro >= 2) flags.push('PROVISIONAL_INCOMPLETE_MICRONUTRIENTS');

  return {
    status: 'RATED',
    grade: worseOf(nut, hg.cap),
    nutrition_grade: nut,
    hg_cap: hg.cap,
    S: round1(S),
    S_raw: S,
    P,
    N,
    components: { O, Pr, D, B, Se, Na, Sf },
    hg_tier: hg.tier,
    flags,
    salt_g: (sodium * 2.5) / 1000,
    score_version: SCORE_VERSION,
  };
}
