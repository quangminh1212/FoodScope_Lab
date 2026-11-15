import { describe, expect, it } from 'vitest';
import { foodscope, mercuryTier, nutritionGrade, worseOf, type ScoreInput } from '../src/lib/score';

const salmon: ScoreInput = {
  protein_g: 20.4,
  epa_dha_mg: 862 + 1100,
  sodium_mg: 59,
  sat_fat_g: 3.05,
  vit_d_ug: 11.0,
  b12_ug: 3.23,
  selenium_ug: 24.0,
  hg_mean_mg_per_kg: 0.022,
  fda_avoid_listed: false,
};

describe('FoodScope Score v1.0 test vectors (methodology.json)', () => {
  it('FDC 175167 farmed Atlantic salmon -> A', () => {
    const r = foodscope(salmon);
    expect(r.status).toBe('RATED');
    if (r.status !== 'RATED') return;
    expect(r.components.O).toBeCloseTo(20, 6);
    expect(r.components.Pr).toBeCloseTo(15, 6);
    expect(r.components.D).toBeCloseTo(5, 6);
    expect(r.components.B).toBeCloseTo(5, 6);
    expect(r.components.Se).toBeCloseTo(2.18, 2);
    expect(r.components.Na).toBe(0);
    expect(r.components.Sf).toBeCloseTo(2.21, 2);
    expect(r.S).toBeCloseTo(44.97, 1);
    expect(r.S_raw).toBeCloseTo(44.968, 2);
    expect(r.nutrition_grade).toBe('A');
    expect(r.hg_tier).toBe('Hg0');
    expect(r.grade).toBe('A');
    expect(r.flags).toEqual([]);
    expect(r.salt_g).toBeCloseTo(0.1475, 6);
  });

  it('cap test: hg 0.995 or FDA avoid-listed -> final in {C,D,E}', () => {
    for (const p of [
      { ...salmon, hg_mean_mg_per_kg: 0.995 },
      { ...salmon, fda_avoid_listed: true },
      { ...salmon, hg_mean_mg_per_kg: null, fda_avoid_listed: true },
    ]) {
      const r = foodscope(p);
      expect(['C', 'D', 'E']).toContain(r.grade);
    }
    const sword = foodscope({ ...salmon, hg_mean_mg_per_kg: 0.995, fda_avoid_listed: true });
    expect(sword.status === 'RATED' && sword.hg_tier).toBe('Hg2');
  });

  it('not-rated test: epa null -> grade null, NOT_RATED', () => {
    const r = foodscope({ ...salmon, epa_dha_mg: null });
    expect(r.grade).toBeNull();
    expect(r.status).toBe('NOT_RATED');
    if (r.status === 'NOT_RATED') expect(r.missing).toEqual(['epa_dha_mg']);
  });

  it('lists every missing required field', () => {
    const r = foodscope({ ...salmon, sodium_mg: null, sat_fat_g: null });
    expect(r.status === 'NOT_RATED' && r.missing).toEqual(['sodium_mg', 'sat_fat_g']);
  });
});

describe('bands and tiers', () => {
  it('nutrition grade boundaries are inclusive at the lower edge', () => {
    expect(nutritionGrade(32)).toBe('A');
    expect(nutritionGrade(31.999)).toBe('B');
    expect(nutritionGrade(20)).toBe('B');
    expect(nutritionGrade(19.99)).toBe('C');
    expect(nutritionGrade(12)).toBe('C');
    expect(nutritionGrade(4)).toBe('D');
    expect(nutritionGrade(3.99)).toBe('E');
    expect(nutritionGrade(-20)).toBe('E');
  });

  it('mercury tiers follow the published thresholds', () => {
    expect(mercuryTier(0.15, false).tier).toBe('Hg0');
    expect(mercuryTier(0.151, false)).toMatchObject({ tier: 'Hg1', cap: 'B', flags: ['LIMIT_1_SERVING_WEEK'] });
    expect(mercuryTier(0.46, false).tier).toBe('Hg1');
    expect(mercuryTier(0.461, false)).toMatchObject({ tier: 'Hg2', cap: 'C' });
    expect(mercuryTier(1.0, false).tier).toBe('Hg2');
    expect(mercuryTier(1.01, false)).toMatchObject({ tier: 'Hg3', cap: 'D' });
    expect(mercuryTier(0.02, true).tier).toBe('Hg2');
    expect(mercuryTier(null, false)).toMatchObject({ tier: 'UNKNOWN', cap: 'A', flags: ['PROVISIONAL_HG_NOT_ASSESSED'] });
  });

  it('worseOf picks the lower grade', () => {
    expect(worseOf('A', 'C')).toBe('C');
    expect(worseOf('E', 'B')).toBe('E');
  });

  it('flags incomplete micronutrients when 2 or more are null', () => {
    const r = foodscope({ ...salmon, vit_d_ug: null, b12_ug: null });
    expect(r.status === 'RATED' && r.flags).toContain('PROVISIONAL_INCOMPLETE_MICRONUTRIENTS');
    const r1 = foodscope({ ...salmon, vit_d_ug: null });
    expect(r1.status === 'RATED' && r1.flags).not.toContain('PROVISIONAL_INCOMPLETE_MICRONUTRIENTS');
  });

  it('sodium and saturated fat penalties clamp at their anchors', () => {
    const r = foodscope({ ...salmon, sodium_mg: 600, sat_fat_g: 5 });
    expect(r.status === 'RATED' && r.components.Na).toBeCloseTo(15, 6);
    expect(r.status === 'RATED' && r.components.Sf).toBeCloseTo(5, 6);
    const r2 = foodscope({ ...salmon, sodium_mg: 2000, sat_fat_g: 20 });
    expect(r2.status === 'RATED' && r2.N).toBeCloseTo(20, 6);
  });
});
