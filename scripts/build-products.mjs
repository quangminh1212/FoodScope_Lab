// Normalises the Open Food Facts cache (.cache/off/page-*.json) from
// scripts/fetch-off.mjs into src/data/products-off.json.
//
//   node scripts/build-products.mjs
//
// Pure Node 22+, no dependencies. Keeps only fields FoodScope displays:
// identity, name (EN/VI), brands, categories, serving info, per-100 g
// nutriments, Nutri-Score grade, NOVA group, source and licence.
//
// OFF data is licensed ODbL (database) and DbCL (contents):
// https://world.openfoodfacts.org/terms-of-use

import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const cacheDir = join(root, '.cache', 'off');
const outPath = join(root, 'src', 'data', 'products-off.json');

// OFF per-100 g nutrient keys we keep. Missing values are stored as null.
const NUTRIENT_KEYS = [
  'energy-kj',
  'energy-kcal',
  'fat',
  'saturated-fat',
  'carbohydrates',
  'sugars',
  'proteins',
  'fiber',
  'salt',
  'sodium',
];

function num(v) {
  if (v === undefined || v === null) return null;
  const n = Number(v);
  return Number.isFinite(n) ? n : null;
}

function normaliseProduct(p) {
  const n = (p.nutriments || {});
  const nutriments = {};
  for (const k of NUTRIENT_KEYS) {
    // OFF publishes both <key> and <key>_100g; prefer the _100g form.
    nutriments[k] = num(n[`${k}_100g`] ?? n[k]);
  }

  const categories = Array.isArray(p.categories_tags)
    ? p.categories_tags.filter((t) => typeof t === 'string' && t.startsWith('en:'))
    : [];

  return {
    code: p.code ?? null,
    name: p.product_name_en || p.product_name || null,
    name_vi: p.product_name_vi || null,
    brands: p.brands ?? null,
    categories,
    countries: Array.isArray(p.countries_tags) ? p.countries_tags : [],
    serving_size: p.serving_size ?? null,
    quantity: p.quantity ?? null,
    nutriments,
    nutriscore_grade: p.nutriscore_grade ?? null,
    nova_group: num(p.nova_group),
    completeness: num(p.completeness),
    last_modified_t: num(p.last_modified_t),
  };
}

const IMAGE_HOSTS = new Set(['images.openfoodfacts.org', 'static.openfoodfacts.org']);

/** Keep a front photo only when Open Food Facts published an https image URL. */
function productImage(value) {
  if (typeof value !== 'string' || value.length > 400) return null;
  let url;
  try {
    url = new URL(value);
  } catch {
    return null;
  }
  if (url.protocol !== 'https:' || url.username || url.password) return null;
  if (!IMAGE_HOSTS.has(url.hostname)) return null;
  if (!/\.(jpe?g|png|webp)$/i.test(url.pathname)) return null;
  return url.href;
}

function writeImageSidecar() {
  const dir = join(root, '.cache', 'off-images');
  if (!existsSync(dir)) {
    throw new Error(`Image cache not found: ${dir}. Run scripts/fetch-off.mjs --images first.`);
  }
  const files = readdirSync(dir)
    .filter((f) => /^page-\d{3}\.json$/.test(f))
    .sort();
  const images = {};
  for (const f of files) {
    const j = JSON.parse(readFileSync(join(dir, f), 'utf8'));
    for (const p of j.products || []) {
      if (!p.code || images[p.code]) continue;
      const href = productImage(p.image_front_url) || productImage(p.image_url) || productImage(p.image_front_small_url);
      if (href) images[p.code] = href;
    }
  }
  const out = {
    schema: 'foodscope-product-images-v1',
    source: 'Open Food Facts',
    note: 'Front photograph published for that product. Products without a photograph are omitted.',
    images,
  };
  const imagePath = join(root, 'src', 'data', 'product-images.json');
  writeFileSync(imagePath, JSON.stringify(out, null, 2) + '\n');
  console.log(`OK: ${Object.keys(images).length} photographs written to ${imagePath}`);
}

function main() {
  if (process.argv.includes('--images')) {
    writeImageSidecar();
    return;
  }
  if (!existsSync(cacheDir)) {
    throw new Error(`Cache directory not found: ${cacheDir}. Run scripts/fetch-off.mjs first.`);
  }

  const files = readdirSync(cacheDir)
    .filter((f) => /^page-\d{3}\.json$/.test(f))
    .sort();

  if (files.length === 0) {
    throw new Error(`No cached pages in ${cacheDir}. Run scripts/fetch-off.mjs first.`);
  }

  const products = [];
  let total = 0;

  for (const f of files) {
    const j = JSON.parse(readFileSync(join(cacheDir, f), 'utf8'));
    total = j.count ?? total;
    for (const p of j.products || []) {
      if (!p.code) continue;
      products.push(normaliseProduct(p));
    }
  }

  // De-duplicate by code (a product can appear on adjacent pages if OFF
  // re-indexes while we fetch). Keep the most complete record.
  const byCode = new Map();
  for (const p of products) {
    const prev = byCode.get(p.code);
    if (!prev || (p.completeness ?? 0) > (prev.completeness ?? 0)) {
      byCode.set(p.code, p);
    }
  }
  const uniq = [...byCode.values()].sort((a, b) => {
    if (a.code === null || b.code === null) return 0;
    return String(a.code).localeCompare(String(b.code));
  });

  const out = {
    schema: 'foodscope-off-products-v1',
    source: 'Open Food Facts',
    source_url: 'https://world.openfoodfacts.org/',
    licence: 'ODbL (database) and DbCL (contents)',
    source_terms_url: 'https://world.openfoodfacts.org/terms-of-use',
    fetched_at: new Date().toISOString(),
    total_products_cached: total,
    products_returned: files.length * 100, // upper bound; actual count below
    products: uniq,
    meta: {
      pages_cached: files.length,
      unique_products: uniq.length,
    },
  };

  writeFileSync(outPath, JSON.stringify(out, null, 2) + '\n');
  console.log(`OK: ${uniq.length} unique products written to ${outPath}`);
}

main();
