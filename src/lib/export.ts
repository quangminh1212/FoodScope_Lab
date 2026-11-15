import type { FishRecord } from './data';
import { DATA_LICENSE_NAME, DATA_LICENSE_URL, DATA_RETRIEVED, LAST_MODIFIED, SCORE_VERSION, SITE_NAME, absUrl, withBase } from '../config';

/** Flat, machine-readable row. Nulls stay null (JSON) or empty (CSV); they are never zero. */
export function toRow(f: FishRecord) {
  const s = f.score;
  return {
    id: f.id,
    name_en: f.name_en,
    name_vi: f.name_vi,
    scientific_name: f.scientific_name_note ? `${f.scientific_name} (${f.scientific_name_note})` : f.scientific_name,
    form: f.form,
    production: f.production,
    water_type: f.water_type,
    ...f.per_100g,
    salt_g_derived: f.per_100g.sodium_mg == null ? null : Math.round(f.per_100g.sodium_mg * 2.5 * 10) / 10000, // g, 4 dp, avoids float noise
    hg_mean_mg_per_kg: f.mercury.mean_ppm,
    fda_epa_category: f.mercury.fda_epa_category,
    hg_source_row: f.mercury.species_match,
    score_status: s.status,
    score_S: s.status === 'RATED' ? s.S : null,
    nutrition_grade: s.status === 'RATED' ? s.nutrition_grade : null,
    hg_tier: s.status === 'RATED' ? s.hg_tier : null,
    final_grade: s.grade,
    flags: s.status === 'RATED' ? s.flags.join(';') : '',
    missing_required: s.status === 'NOT_RATED' ? s.missing.join(';') : '',
    score_version: SCORE_VERSION,
    source_name: f.source.name,
    source_id: f.source.id,
    source_url: f.source.url,
    source_description: f.source.description,
    retail_countries: f.countries.join(';'),
  };
}

export function toJson(records: FishRecord[]): string {
  return (
    JSON.stringify(
      {
        name: `${SITE_NAME} fish nutrition and mercury dataset`,
        url: absUrl(withBase('/en/data/')),
        license: { name: DATA_LICENSE_NAME, url: DATA_LICENSE_URL },
        version: SCORE_VERSION,
        date_modified: LAST_MODIFIED,
        retrieved: DATA_RETRIEVED,
        basis: 'per 100 g edible portion, in the form sold (see "form")',
        records: records.map(toRow),
      },
      null,
      2,
    ) + '\n'
  );
}

function csvCell(v: unknown): string {
  if (v == null) return '';
  const s = String(v);
  return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

export function toCsv(records: FishRecord[]): string {
  const rows = records.map(toRow);
  const first = rows[0];
  if (!first) return '';
  const header = Object.keys(first);
  const lines = [header.join(','), ...rows.map((r) => header.map((k) => csvCell((r as Record<string, unknown>)[k])).join(','))];
  // UTF-8 BOM so spreadsheet tools read Vietnamese names correctly.
  return '﻿' + lines.join('\r\n') + '\r\n';
}
