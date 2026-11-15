// Post-build checks for dist/: every expected page exists, no inline scripts
// (except JSON-LD and the external theme-init loader), no inline style
// attributes or <style> blocks (CSP style-src 'self'), and every page has the
// core head elements. Exits non-zero on failure.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(root, 'dist');
const errors = [];

if (!existsSync(dist)) {
  console.error('dist/ not found. Run "npm run build" first.');
  process.exit(1);
}

function walk(dir) {
  return readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

const all = walk(dist);
const html = all.filter((f) => f.endsWith('.html'));

// Expected pages, derived from the datasets.
const species = JSON.parse(readFileSync(join(root, 'src/data/species.json'), 'utf8')).species;
const countries = JSON.parse(readFileSync(join(root, 'src/data/countries.json'), 'utf8')).countries;
const neutral = [
  '',
  'fish/',
  ...species.map((s) => `fish/${s.id}/`),
  'compare/',
  'countries/',
  ...countries.map((c) => `countries/${c.code.toLowerCase()}/`),
  'methodology/',
  'sources/',
  'data/',
  'about/',
  'privacy/',
  'disclaimer/',
];
const expected = [
  'index.html',
  '404.html',
  ...['en', 'vi'].flatMap((l) => neutral.map((p) => `${l}/${p}index.html`)),
];
for (const e of expected) if (!existsSync(join(dist, e))) errors.push(`missing page: ${e}`);
for (const f of [
  'robots.txt',
  'sitemap.xml',
  'favicon.svg',
  'favicon-32.png',
  'apple-touch-icon.png',
  'icon-192.png',
  'icon-512.png',
  'og-image.png',
  'manifest.webmanifest',
  '_headers',
  'data/foodscope-fish-2026.csv',
  'data/foodscope-fish-2026.json',
]) {
  if (!existsSync(join(dist, f))) errors.push(`missing file: ${f}`);
}

const hreflangPages = new Map();
const scriptRe = /<script\b([^>]*)>([\s\S]*?)<\/script>/gi;
for (const file of html) {
  const rel = relative(dist, file).replace(/\\/g, '/');
  const src = readFileSync(file, 'utf8');
  for (const m of src.matchAll(scriptRe)) {
    const attrs = m[1] ?? '';
    const body = (m[2] ?? '').trim();
    if (/type="application\/ld\+json"/.test(attrs)) {
      try {
        JSON.parse(body);
      } catch {
        errors.push(`${rel}: invalid JSON-LD`);
      }
      continue;
    }
    if (/\bsrc=/.test(attrs) && body === '') continue;
    errors.push(`${rel}: inline script`);
  }
  if (/<style\b/i.test(src)) errors.push(`${rel}: <style> block`);
  if (/\sstyle=/i.test(src)) errors.push(`${rel}: inline style attribute`);
  if (/\son[a-z]+=/i.test(src.replace(scriptRe, ''))) errors.push(`${rel}: inline event handler`);
  if (/(src|href)="(https?:)?\/\/(?!foodscope-lab\.example)[^"]*\.(js|css|woff2?)"/i.test(src)) errors.push(`${rel}: third-party asset`);
  if (!/<html lang="(en|vi)"/.test(src)) errors.push(`${rel}: missing html lang`);
  if (!/<title>[^<]+<\/title>/.test(src)) errors.push(`${rel}: missing title`);
  if (!/<meta name="viewport"/.test(src)) errors.push(`${rel}: missing viewport`);
  if (rel === '404.html') {
    if (/<link rel="canonical"/.test(src)) errors.push(`${rel}: error page must not declare a canonical`);
    if (/<link rel="alternate" hreflang=/.test(src)) errors.push(`${rel}: error page must not declare hreflang`);
    if (!/<meta name="robots" content="noindex/.test(src)) errors.push(`${rel}: missing robots noindex`);
  } else if (!/<link rel="canonical"/.test(src)) errors.push(`${rel}: missing canonical`);
  // hreflang reciprocity: record each page's canonical and alternates.
  const canonical = src.match(/<link rel="canonical" href="([^"]+)"/)?.[1];
  const alternates = [...src.matchAll(/<link rel="alternate" hreflang="([^"]+)" href="([^"]+)"/g)].map((m) => ({
    lang: m[1],
    href: m[2],
  }));
  if (canonical && alternates.length) hreflangPages.set(canonical, { rel, alternates });
  if (rel.startsWith('en/') || rel.startsWith('vi/') || rel === '404.html') {
    const h1 = src.match(/<h1\b/g)?.length ?? 0;
    if (h1 !== 1) errors.push(`${rel}: expected one <h1>, found ${h1}`);
    if (!/<main\b[^>]*id="main"/.test(src)) errors.push(`${rel}: missing <main id="main">`);
    if (!/<meta name="description" content="[^"]{50,}"/.test(src)) errors.push(`${rel}: description shorter than 50 chars`);
  }
  // Duplicate ids.
  const ids = [...src.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]);
  const dup = ids.filter((id, i) => ids.indexOf(id) !== i);
  if (dup.length) errors.push(`${rel}: duplicate id(s) ${[...new Set(dup)].join(', ')}`);
}

for (const [url, { rel, alternates }] of hreflangPages) {
  if (!alternates.some((a) => a.href === url)) errors.push(`${rel}: hreflang set does not include the page itself`);
  for (const a of alternates) {
    if (a.href === url || a.lang === 'x-default') continue;
    const target = hreflangPages.get(a.href);
    if (!target) errors.push(`${rel}: hreflang ${a.lang} -> ${a.href} is not a built page with hreflang`);
    else if (!target.alternates.some((b) => b.href === url)) errors.push(`${rel}: hreflang ${a.lang} -> ${a.href} is not reciprocal`);
  }
}

const big = all.filter((f) => statSync(f).size > 10 * 1024 * 1024);
for (const f of big) errors.push(`file over 10 MB: ${relative(dist, f)}`);

if (errors.length) {
  console.error(`verify-dist: ${errors.length} problem(s)`);
  for (const e of errors.slice(0, 100)) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-dist: OK (${html.length} HTML pages, ${all.length} files)`);
