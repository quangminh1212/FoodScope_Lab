// Packaged foods sold in Vietnam, per 100 g as published.
// Open Food Facts rows are filtered. A hand-checked row with the same record id replaces them.
// Plain Node, no dependencies, so verify-dist and Vitest can import it.

import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

export const NUTRIENT_KEYS = [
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

const LIMITS = {
  'energy-kj': [0, 4000],
  'energy-kcal': [0, 1000],
  fat: [0, 100],
  'saturated-fat': [0, 100],
  carbohydrates: [0, 100],
  sugars: [0, 100],
  proteins: [0, 100],
  fiber: [0, 100],
  salt: [0, 100],
  sodium: [0, 40],
};

export const GROUP_IDS = ['noodles', 'dairy', 'drinks', 'snacks', 'sweets', 'sauces', 'cereal', 'other'];

const GROUP_TAGS = [
  ['noodles', ['en:instant-noodles', 'en:noodles']],
  ['dairy', ['en:yogurts', 'en:fermented-milks', 'en:milks', 'en:cheeses', 'en:dairies']],
  ['drinks', ['en:sodas', 'en:carbonated-drinks', 'en:waters', 'en:fruit-juices', 'en:beverages']],
  ['snacks', ['en:crisps', 'en:chips-and-fries', 'en:biscuits', 'en:salty-snacks', 'en:sweet-snacks', 'en:snacks']],
  ['sweets', ['en:chocolates', 'en:confectioneries']],
  ['sauces', ['en:sauces', 'en:condiments']],
  ['cereal', ['en:breakfast-cereals', 'en:breads', 'en:pastas']],
];

/**
 * @typedef {{
 *   code: string,
 *   name: string,
 *   name_vi: string | null,
 *   brands: string | null,
 *   group: string,
 *   quantity: string | null,
 *   nutriments: Record<string, number | null>,
 *   nutriscore_grade: string | null,
 *   nova_group: number | null,
 *   source: 'open-food-facts' | 'curated',
 *   source_url: string,
 *   image_url: string | null,
 * }} CatalogProduct
 */

function cleanText(v) {
  if (typeof v !== 'string') return null;
  const s = v.replace(/\s+/g, ' ').trim();
  if (s.length < 2 || s.length > 180) return null;
  return s;
}

/** A real label, not a placeholder such as "gg". Short names like "7Up" stay. */
function usableName(s) {
  if (!s) return false;
  const letters = [...s].filter((ch) => /\p{L}/u.test(ch));
  if (letters.length >= 3) return true;
  if (letters.length < 2) return false;
  return new Set(letters.map((ch) => ch.toLowerCase())).size > 1;
}

function httpsUrl(v) {
  if (typeof v !== 'string') return null;
  const s = v.trim();
  if (!/^https:\/\/\S{8,300}$/.test(s)) return null;
  return s;
}

/** A photograph of this product, only from a host we have actually checked. */
function productImage(v) {
  if (typeof v !== 'string' || v.length > 400) return null;
  let url;
  try {
    url = new URL(v);
  } catch {
    return null;
  }
  if (url.protocol !== 'https:' || url.username || url.password) return null;
  if (!/\.(jpe?g|png|webp)$/i.test(url.pathname)) return null;
  if (url.hostname === 'images.openfoodfacts.org' || url.hostname === 'static.openfoodfacts.org') return url.href;
  if (url.hostname === 'thmilk.vn' && url.pathname.startsWith('/wp-content/uploads/')) return url.href;
  return null;
}

function groupOf(categories, explicit) {
  if (typeof explicit === 'string' && GROUP_IDS.includes(explicit)) return explicit;
  const tags = new Set(Array.isArray(categories) ? categories : []);
  for (const [id, list] of GROUP_TAGS) {
    if (list.some((tag) => tags.has(tag))) return id;
  }
  return 'other';
}

function nutriment(raw, key) {
  const v = raw?.nutriments?.[key];
  if (v === null || v === undefined || v === '') return null;
  const n = Number(v);
  if (!Number.isFinite(n)) return undefined;
  const [lo, hi] = LIMITS[key];
  if (n < lo || n > hi) return undefined;
  return n;
}

/** @returns {CatalogProduct | null} */
export function acceptProduct(raw, source) {
  if (!raw || typeof raw !== 'object') return null;
  const code = String(raw.code ?? '').trim();
  if (!/^[0-9A-Za-z][0-9A-Za-z._-]{2,40}$/.test(code)) return null;
  const name = cleanText(raw.name);
  const nameVi = cleanText(raw.name_vi);
  const display = usableName(name) ? name : usableName(nameVi) ? nameVi : null;
  if (!display) return null;
  const nutriments = {};
  for (const key of NUTRIENT_KEYS) {
    const n = nutriment(raw, key);
    if (n === undefined) return null;
    nutriments[key] = n;
  }
  if (!NUTRIENT_KEYS.some((key) => nutriments[key] !== null)) return null;
  if (
    nutriments.sugars != null &&
    nutriments.carbohydrates != null &&
    nutriments.sugars > nutriments.carbohydrates + 1
  ) {
    return null;
  }
  if (
    nutriments['saturated-fat'] != null &&
    nutriments.fat != null &&
    nutriments['saturated-fat'] > nutriments.fat + 1
  ) {
    return null;
  }
  if (nutriments['energy-kcal'] != null && nutriments['energy-kj'] != null) {
    const expect = nutriments['energy-kj'] / 4.184;
    if (Math.abs(nutriments['energy-kcal'] - expect) > Math.max(20, expect * 0.25)) return null;
  }
  const sourceUrl = source === 'curated' ? httpsUrl(raw.source_url) : `https://world.openfoodfacts.org/product/${code}`;
  if (!sourceUrl) return null;
  return {
    code,
    name: display,
    name_vi: usableName(nameVi) ? nameVi : null,
    brands: cleanText(raw.brands),
    group: groupOf(raw.categories, raw.group),
    quantity: cleanText(raw.quantity),
    nutriments,
    nutriscore_grade: ['a', 'b', 'c', 'd', 'e'].includes(String(raw.nutriscore_grade ?? '').toLowerCase())
      ? String(raw.nutriscore_grade).toLowerCase()
      : null,
    nova_group: [1, 2, 3, 4].includes(Number(raw.nova_group)) ? Number(raw.nova_group) : null,
    source,
    source_url: sourceUrl,
    image_url: productImage(raw.image_url),
  };
}

function withImage(raw, images) {
  if (!raw || typeof raw !== 'object' || raw.image_url) return raw;
  const href = images?.[String(raw.code ?? '').trim()];
  return href ? { ...raw, image_url: href } : raw;
}

/** @returns {CatalogProduct[]} */
export function mergeCatalog(offProducts, curatedProducts, images = {}) {
  const byCode = new Map();
  for (const raw of offProducts ?? []) {
    const row = acceptProduct(withImage(raw, images), 'open-food-facts');
    if (row) byCode.set(row.code, row);
  }
  for (const raw of curatedProducts ?? []) {
    const row = acceptProduct(withImage(raw, images), 'curated');
    if (!row) throw new Error(`Invalid curated product: ${raw?.code ?? '(no code)'}`);
    byCode.set(row.code, row);
  }
  return [...byCode.values()].sort((a, b) => a.name.localeCompare(b.name, 'en') || a.code.localeCompare(b.code));
}

/** @param {CatalogProduct[]} products @returns {CatalogProduct[]} */
export function rankBy(products, key, direction) {
  const dir = direction === 'desc' ? -1 : 1;
  return products
    .filter((p) => p.nutriments[key] != null)
    .sort((a, b) => (a.nutriments[key] - b.nutriments[key]) * dir || a.code.localeCompare(b.code));
}

export function productRows(products) {
  return products.map((p) => ({
    code: p.code,
    name: p.name,
    name_vi: p.name_vi,
    brands: p.brands,
    group: p.group,
    quantity: p.quantity,
    ...p.nutriments,
    nutriscore_grade: p.nutriscore_grade,
    nova_group: p.nova_group,
    source: p.source,
    source_url: p.source_url,
    image_url: p.image_url,
  }));
}

function csvCell(v) {
  if (v == null) return '';
  const s = String(v);
  return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

export function productsToCsv(products) {
  const rows = productRows(products);
  const header = Object.keys(rows[0] ?? { code: '' });
  const lines = [header.join(','), ...rows.map((row) => header.map((key) => csvCell(row[key])).join(','))];
  return `\uFEFF${lines.join('\r\n')}\r\n`;
}

function readJson(name) {
  return JSON.parse(readFileSync(join(root, 'src', 'data', name), 'utf8'));
}

/** @type {CatalogProduct[] | undefined} */
let cached;
/** @returns {CatalogProduct[]} */
export function loadCatalog() {
  if (!cached) {
    const off = readJson('products-off.json');
    const curated = readJson('products-curated.json');
    const imageFile = join(root, 'src', 'data', 'product-images.json');
    const images = existsSync(imageFile) ? readJson('product-images.json').images ?? {} : {};
    cached = mergeCatalog(off.products, curated.products, images);
  }
  return cached;
}
