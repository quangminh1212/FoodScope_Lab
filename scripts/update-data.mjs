// Automated source check for FoodScope data. Plain Node 22+, no dependencies.
//
//   node scripts/update-data.mjs            report only (never edits data)
//   node scripts/update-data.mjs --write    apply USDA composition changes to src/data/species.json
//
// What it checks, all against the primary publishers named in the data:
//   1. USDA FoodData Central: re-fetches every record whose source is USDA FDC
//      (by FDC id) and compares per-100 g values. With --write, changed numbers
//      are updated in place (a human reviews the resulting pull request).
//   2. FDA "Mercury Levels in Commercial Fish and Shellfish (1990-2012)": parses
//      the public table and compares the mean (ppm) of every matched row.
//      Drift is reported, never written: the match notes need human judgement.
//   3. Every source URL in the datasets: HTTP status, to catch dead links.
//
// Writes data-update-report.md (for the PR body) and src/data/update-log.json
// (shown on the Data page). Retailer catalogs are only link-checked: their terms
// do not allow automated extraction, so category lists stay human-curated.
//
// Env: FDC_API_KEY (free key from api.data.gov; DEMO_KEY is used if unset and is
// heavily rate limited), UPDATE_TODAY (YYYY-MM-DD override for tests).

import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dataPath = (f) => join(root, 'src', 'data', f);
const readJson = (f) => JSON.parse(readFileSync(dataPath(f), 'utf8'));
const WRITE = process.argv.includes('--write');
const API_KEY = process.env.FDC_API_KEY || 'DEMO_KEY';
const TODAY = process.env.UPDATE_TODAY || new Date().toISOString().slice(0, 10);
const UA = 'FoodScopeLab-data-check (+https://github.com/quangminh1212/FoodScope_Lab)';
const FDA_URL =
  'https://www.fda.gov/food/environmental-contaminants-food/mercury-levels-commercial-fish-and-shellfish-1990-2012';

/** FDC nutrient number -> species.json per_100g field. EPA+DHA is the sum of 629 and 621. */
const NUTRIENTS = {
  energy_kcal: '208',
  energy_kj: '268',
  protein_g: '203',
  fat_g: '204',
  saturated_fat_g: '606',
  cholesterol_mg: '601',
  sodium_mg: '307',
  selenium_ug: '317',
  vitamin_b12_ug: '418',
  vitamin_d_ug: '328',
};

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const round = (n, d = 3) => Math.round(n * 10 ** d) / 10 ** d;
const same = (a, b) => (a == null && b == null) || (a != null && b != null && Math.abs(a - b) < 0.0005);

async function getJson(url, tries = 6) {
  for (let i = 0; i < tries; i++) {
    const res = await fetch(url, { headers: { 'user-agent': UA, accept: 'application/json' } });
    if (res.ok) return res.json();
    if (res.status === 429 || res.status >= 500) {
      await sleep(Math.min(3000 * 2 ** i, 30000));
      continue;
    }
    throw new Error(`${res.status} ${url}`);
  }
  throw new Error(`gave up after ${tries} tries: ${url}`);
}

function usdaValues(food) {
  const byNumber = new Map();
  for (const fn of food.foodNutrients ?? []) {
    if (fn.nutrient?.number && typeof fn.amount === 'number') byNumber.set(fn.nutrient.number, fn.amount);
  }
  const out = {};
  for (const [field, num] of Object.entries(NUTRIENTS)) if (byNumber.has(num)) out[field] = byNumber.get(num);
  if (byNumber.has('629') || byNumber.has('621')) {
    out.epa_dha_mg = round(((byNumber.get('629') ?? 0) + (byNumber.get('621') ?? 0)) * 1000, 0);
  }
  return out;
}

// ---------------------------------------------------------------- 1. USDA
async function checkUsda(species, report) {
  const changes = [];
  const targets = species.species.filter((s) => s.source.name.startsWith('USDA FoodData Central') && /^\d+$/.test(s.source.id));
  for (const sp of targets) {
    try {
      const food = await getJson(`https://api.nal.usda.gov/fdc/v1/food/${sp.source.id}?api_key=${API_KEY}`);
      const fresh = usdaValues(food);
      for (const [field, value] of Object.entries(fresh)) {
        const old = sp.per_100g[field];
        // Only compare fields the dataset already carries; never invent new ones.
        if (!(field in sp.per_100g)) continue;
        if (!same(old, value)) {
          changes.push({ id: sp.id, fdc: sp.source.id, field, old, value });
          if (WRITE) sp.per_100g[field] = value;
        }
      }
    } catch (err) {
      report.errors.push(`USDA ${sp.id} (FDC ${sp.source.id}): ${err.message}`);
    }
    await sleep(API_KEY === 'DEMO_KEY' ? 1200 : 150);
  }
  report.usda = { checked: targets.length, changes };
  return changes;
}

// ----------------------------------------------------------------- 2. FDA
function parseFdaTable(html) {
  const rows = [...html.matchAll(/<tr>\s*((?:<td>[\s\S]*?<\/td>\s*)+)<\/tr>/g)];
  const table = new Map();
  for (const [, body] of rows) {
    const cells = [...body.matchAll(/<td>([\s\S]*?)<\/td>/g)].map((m) => m[1].replace(/<[^>]+>/g, '').replace(/&amp;/g, '&').trim());
    const mean = Number(cells[1]);
    if (cells[0] && Number.isFinite(mean)) table.set(cells[0].toUpperCase(), { mean, n: Number(cells[6]) || null, source: cells[7] });
  }
  return table;
}

async function checkFda(safety, report) {
  const res = await fetch(FDA_URL, { headers: { 'user-agent': UA } });
  if (!res.ok) throw new Error(`FDA mercury page returned ${res.status}`);
  const table = parseFdaTable(await res.text());
  if (table.size < 50) throw new Error(`FDA table parse found only ${table.size} rows; page layout may have changed`);
  const drift = [];
  const unmatched = [];
  let compared = 0;
  for (const row of safety.mercury) {
    if (row.mean_ppm == null) continue;
    const name = row.species_match.split(/\s*[\[|]/)[0].trim().toUpperCase();
    const live = table.get(name);
    if (!live) {
      unmatched.push(row.species_match);
      continue;
    }
    compared++;
    if (!same(row.mean_ppm, live.mean)) drift.push({ species: name, ours: row.mean_ppm, fda: live.mean });
  }
  report.fda = { rowsOnPage: table.size, compared, drift, unmatched };
}

// ------------------------------------------------------------- 3. links
// fdc.nal.usda.gov/food-details pages are a JavaScript app that answers bots with
// 404; the FDC API check in step 1 already proves those records exist.
const SKIP_LINK = /^https:\/\/fdc\.nal\.usda\.gov\/food-details\//;

function collectUrls(...docs) {
  const urls = new Set();
  const walk = (v) => {
    if (typeof v === 'string') {
      for (const m of v.matchAll(/https?:\/\/[^\s"'<>)\]]+/g)) urls.add(m[0].replace(/[.,;]+$/, ''));
    } else if (Array.isArray(v)) v.forEach(walk);
    else if (v && typeof v === 'object') Object.values(v).forEach(walk);
  };
  docs.forEach(walk);
  return [...urls].filter((u) => !SKIP_LINK.test(u));
}

async function checkLinks(urls, report) {
  const dead = [];
  const queue = [...urls];
  async function worker() {
    for (let url = queue.pop(); url; url = queue.pop()) {
      let status = 0;
      for (const method of ['HEAD', 'GET']) {
        try {
          const res = await fetch(url, { method, redirect: 'follow', headers: { 'user-agent': UA }, signal: AbortSignal.timeout(15000) });
          status = res.status;
          if (res.ok) break;
        } catch (err) {
          status = err.name === 'TimeoutError' ? -1 : 0;
        }
      }
      // 401/403/429 mean the publisher blocks bots, not that the page is gone.
      // 404/410 = gone. 5xx or no answer = unreachable this run (reported, may be transient).
      if (!(status >= 200 && status < 400) && ![401, 403, 429].includes(status)) dead.push({ url, status });
    }
  }
  await Promise.all(Array.from({ length: 6 }, worker));
  report.links = { checked: urls.length, dead: dead.sort((a, b) => a.url.localeCompare(b.url)) };
}

// ----------------------------------------------------------------- main
const report = { date: TODAY, errors: [] };
const species = readJson('species.json');
const safety = readJson('safety.json');
const countries = readJson('countries.json');
const retail = readJson('retail-food-categories-vn.json');

await checkUsda(species, report);
await checkFda(safety, report).catch((e) => report.errors.push(`FDA: ${e.message}`));
await checkLinks(collectUrls(species, safety, countries, retail), report);

if (WRITE && report.usda.changes.length) writeFileSync(dataPath('species.json'), JSON.stringify(species, null, 2) + '\n');

const lines = [`# FoodScope automated source check (${TODAY})`, ''];
const usdaFailed = report.errors.filter((e) => e.startsWith('USDA')).length;
lines.push(`- USDA FoodData Central: ${report.usda.checked - usdaFailed} of ${report.usda.checked} records verified, **${report.usda.changes.length}** value changes${WRITE ? ' (applied)' : ''}${usdaFailed ? `; ${usdaFailed} could not be fetched (rate limit or API outage: set FDC_API_KEY)` : ''}.`);
if (report.fda) lines.push(`- FDA mercury table: ${report.fda.compared} rows compared, **${report.fda.drift.length}** differ; ${report.fda.unmatched.length} rows have no exact FDA name match (checked by hand).`);
lines.push(`- Source links: ${report.links.checked} checked, **${report.links.dead.length}** unreachable.`);
if (report.errors.length) lines.push(`- Errors: ${report.errors.length}`);
for (const c of report.usda.changes) lines.push('', `  - USDA \`${c.id}\` (FDC ${c.fdc}) \`${c.field}\`: ${c.old} -> ${c.value}`);
for (const d of report.fda?.drift ?? []) lines.push(`  - FDA ${d.species}: ours ${d.ours} ppm, FDA now ${d.fda} ppm (NOT applied, review \`safety.json\`)`);
for (const d of report.links.dead) lines.push(`  - Dead link (${d.status}): ${d.url}`);
for (const e of report.errors) lines.push(`  - ERROR ${e}`);
writeFileSync(join(root, 'data-update-report.md'), lines.join('\n') + '\n');

const log = {
  last_checked: TODAY,
  usda_records_checked: report.usda.checked - report.errors.filter((e) => e.startsWith('USDA')).length,
  usda_changes: report.usda.changes.length,
  fda_rows_compared: report.fda?.compared ?? 0,
  fda_drift: report.fda?.drift.length ?? 0,
  links_checked: report.links.checked,
  links_unreachable: report.links.dead.length,
};
writeFileSync(dataPath('update-log.json'), JSON.stringify(log, null, 2) + '\n');

console.log(lines.join('\n'));
// Errors from a source being down should not fail the schedule silently, but a
// changed value is a normal outcome, not a failure.
// Fail only when a whole source is unusable; single transient record errors are
// listed in the report as "not verified" instead.
process.exitCode = report.usda.checked && report.usda.checked === report.errors.filter((e) => e.startsWith('USDA')).length ? 1 : report.errors.some((e) => e.startsWith('FDA')) ? 1 : 0;
