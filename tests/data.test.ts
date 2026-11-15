import { describe, expect, it } from 'vitest';
import speciesJson from '../src/data/species.json';
import { countries, fish, findMercuryRow, getFish, MERCURY_MATCH, speciesFile } from '../src/lib/data';
import { speciesIdsForRetailString } from '../src/lib/retail';
import { toCsv, toJson } from '../src/lib/export';
import { renderMarkdown } from '../src/lib/markdown';
import { methodologyFile } from '../src/lib/data';
import { ui } from '../src/lib/i18n';

describe('data files', () => {
  it('parse against the schemas and have unique ids', () => {
    expect(speciesFile.species.length).toBe(27);
    const ids = speciesFile.species.map((s) => s.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(countries.map((c) => c.code)).toEqual(['VN', 'US', 'JP', 'KR', 'GB', 'DE', 'FR', 'AU']);
  });

  it('every species maps to exactly one mercury row', () => {
    for (const s of speciesFile.species) {
      expect(MERCURY_MATCH[s.id], s.id).toBeDefined();
      expect(() => findMercuryRow(s.id)).not.toThrow();
    }
  });

  it('numeric values are passed through unchanged from the JSON', () => {
    const raw = (speciesJson as { species: { id: string; per_100g: Record<string, number | null> }[] }).species;
    for (const r of raw) expect(getFish(r.id).per_100g).toEqual(r.per_100g);
  });

  it('expected grades for anchor species', () => {
    expect(getFish('atlantic-salmon-farmed').score.grade).toBe('A');
    const sword = getFish('swordfish');
    expect(sword.fdaAvoidListed).toBe(true);
    expect(['C', 'D', 'E']).toContain(sword.score.grade);
    expect(sword.score.status === 'RATED' && sword.score.hg_tier).toBe('Hg2');
    expect(getFish('snakehead').score.status).toBe('NOT_RATED');
    const pang = getFish('pangasius');
    expect(pang.mercury.mean_ppm).toBeNull();
    expect(pang.score.status === 'RATED' && pang.score.flags).toContain('PROVISIONAL_HG_NOT_ASSESSED');
  });

  it('every record has a final grade or a NOT_RATED status', () => {
    for (const f of fish) {
      if (f.score.status === 'RATED') expect(['A', 'B', 'C', 'D', 'E']).toContain(f.score.grade);
      else expect(f.score.missing.length).toBeGreaterThan(0);
    }
  });
});

describe('retail linking', () => {
  it('links only explicit names', () => {
    expect(speciesIdsForRetailString("Canned tuna (skipjack 'light', albacore 'white')").sort()).toEqual(
      ['canned-albacore-in-water', 'canned-light-tuna-in-water'].sort(),
    );
    expect(speciesIdsForRetailString('Canned tuna')).toEqual([]);
    expect(speciesIdsForRetailString('Canned sardines in tomato sauce')).toEqual([]);
    expect(speciesIdsForRetailString('Canned tuna (skipjack, yellowfin)')).toEqual(['canned-light-tuna-in-water']);
    expect(speciesIdsForRetailString('Kippers / herring')).toEqual([]);
  });

  it('salmon is sold in every country', () => {
    expect(getFish('atlantic-salmon-farmed').countries.length).toBe(8);
  });
});

describe('exports and rendering', () => {
  it('CSV keeps nulls empty and has one row per species', () => {
    const csv = toCsv(fish);
    const lines = csv.trim().split('\r\n');
    expect(lines.length).toBe(fish.length + 1);
    const json = JSON.parse(toJson(fish));
    expect(json.records.find((r: { id: string }) => r.id === 'snakehead').sodium_mg).toBeNull();
  });

  it('renders the methodology markdown without raw markup', () => {
    const html = renderMarkdown(methodologyFile.score_method_markdown);
    expect(html).not.toContain('<h1');
    expect(html).toContain('<table>');
    expect(html).not.toMatch(/\*\*/);
  });

  it('Vietnamese dictionary has the same keys as English', () => {
    const keys = (o: unknown, p = ''): string[] =>
      o && typeof o === 'object' && !Array.isArray(o)
        ? Object.entries(o).flatMap(([k, v]) => keys(v, `${p}.${k}`))
        : [p];
    expect(keys(ui.vi)).toEqual(keys(ui.en));
  });
});
