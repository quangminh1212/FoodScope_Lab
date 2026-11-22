// Downloads every Vietnam product from Open Food Facts (OFF) into .cache/off/.
// Plain Node 22+, no dependencies. Resumable: pages already cached are skipped,
// so a run that hits the (frequent) 503s can simply be started again.
//
//   node scripts/fetch-off.mjs            fetch missing pages
//   node scripts/fetch-off.mjs --refresh  ignore the cache and fetch everything
//   node scripts/fetch-off.mjs --images   fetch front-photo URLs into .cache/off-images
//
// Then run `node scripts/build-products.mjs` to normalise the cache into
// src/data/products-off.json. OFF data is licensed ODbL (database) and DbCL
// (contents); see https://world.openfoodfacts.org/terms-of-use.
// Be polite: OFF asks for a descriptive User-Agent and <= 10 search requests/min.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const cacheDir = join(root, '.cache', 'off');
mkdirSync(cacheDir, { recursive: true });

const REFRESH = process.argv.includes('--refresh');
const PAGE_SIZE = 100;
const UA = 'FoodScopeLab/1.0 (Vietnam packaged-food nutrition ranking; https://github.com/quangminh1212/FoodScope_Lab)';
const FIELDS = [
  'code', 'product_name', 'product_name_vi', 'product_name_en', 'brands', 'categories_tags', 'quantity',
  'serving_size', 'serving_quantity', 'nutriments', 'nutriscore_grade', 'nova_group', 'last_modified_t',
  'completeness', 'countries_tags',
].join(',');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function fetchPage(page, fields) {
  const url =
    `https://world.openfoodfacts.org/api/v2/search?countries_tags_en=vietnam&sort_by=code` +
    `&page_size=${PAGE_SIZE}&page=${page}&fields=${fields}`;
  for (let attempt = 0; attempt < 8; attempt++) {
    try {
      const res = await fetch(url, { headers: { 'user-agent': UA }, signal: AbortSignal.timeout(60000) });
      const text = await res.text();
      if (res.ok) return JSON.parse(text);
      console.log(`page ${page}: HTTP ${res.status}, retry ${attempt + 1}`);
    } catch (err) {
      console.log(`page ${page}: ${err.message}, retry ${attempt + 1}`);
    }
    await sleep(Math.min(10000 * 2 ** attempt, 90000));
  }
  return null;
}

async function cachePages(dir, fields) {
  mkdirSync(dir, { recursive: true });
  const missing = [];
  let total = Infinity;
  for (let page = 1; (page - 1) * PAGE_SIZE < total; page++) {
    const file = join(dir, `page-${String(page).padStart(3, '0')}.json`);
    if (!REFRESH && existsSync(file)) {
      total = JSON.parse(readFileSync(file, 'utf8')).count;
      continue;
    }
    const j = await fetchPage(page, fields);
    if (!j) {
      missing.push(page);
      if (total === Infinity) total = page * PAGE_SIZE; // unknown count: stop after this page
      continue;
    }
    total = j.count;
    writeFileSync(file, JSON.stringify(j));
    console.log(`page ${page}: ${j.products.length} products (${total} total)`);
    await sleep(7000);
  }
  if (missing.length) {
    console.error(`Missing pages: ${missing.join(', ')}. Run again to resume.`);
    process.exitCode = 1;
  } else {
    console.log(`OK: ${total} products cached in ${dir}`);
  }
}

const imagesOnly = process.argv.includes('--images');
if (imagesOnly) {
  // Front photos only. Nutrient pages stay in .cache/off.
  await cachePages(
    join(root, '.cache', 'off-images'),
    'code,image_front_url,image_front_small_url,image_url',
  );
} else {
  await cachePages(cacheDir, FIELDS);
}
