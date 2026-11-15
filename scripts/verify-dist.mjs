// Post-build checks for dist/: every expected page exists, no inline scripts
// (except JSON-LD and the external theme-init loader), no inline style
// attributes or <style> blocks (CSP style-src 'self'), and every page has the
// core head elements, a CSP <meta> matching public/_headers, and every internal
// href/src (HTML, sitemap, robots.txt, manifest) resolves to a built file under
// the configured base path. Exits non-zero on failure.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { CSP_DIRECTIVES, CSP_META, resolveSiteEnv } from '../src/site-env.mjs';
import { checkViLang } from './check-vi-lang.mjs';

const { siteUrl, base } = resolveSiteEnv(process.env);
const siteOrigin = new URL(siteUrl).origin;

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
  '.nojekyll',
  'data/foodscope-fish-2026.csv',
  'data/foodscope-fish-2026.json',
]) {
  if (!existsSync(join(dist, f))) errors.push(`missing file: ${f}`);
}

// ---- internal link resolution ------------------------------------------
const decodeEntities = (s) =>
  s.replace(/&amp;/g, '&').replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>');

/** Public URL of a dist file, e.g. "en/index.html" -> https://host/base/en/. */
function pageUrl(rel) {
  const path = rel.endsWith('index.html') ? rel.slice(0, -'index.html'.length) : rel;
  return new URL(`${base}/${path}`, siteOrigin);
}

function extractHtmlUrls(src) {
  const body = src.replace(/<script[^>]*type="application\/ld\+json"[^>]*>[\s\S]*?<\/script>/gi, '');
  const urls = [];
  for (const m of body.matchAll(/\s(?:href|src|action|content)="([^"]*)"/g)) {
    const v = decodeEntities(m[1]);
    // <meta content> only matters for refresh targets and URL-valued properties.
    if (m[0].trimStart().startsWith('content=')) {
      const refresh = /^\d+;\s*url=(.+)$/i.exec(v);
      if (refresh) urls.push(refresh[1]);
      else if (/^https?:\/\//.test(v)) urls.push(v);
      continue;
    }
    urls.push(v);
  }
  for (const m of body.matchAll(/\ssrcset="([^"]*)"/g)) {
    for (const part of decodeEntities(m[1]).split(',')) urls.push(part.trim().split(/\s+/)[0]);
  }
  // JSON-LD: every string value that points at this site.
  for (const m of src.matchAll(/<script[^>]*type="application\/ld\+json"[^>]*>([\s\S]*?)<\/script>/gi)) {
    try {
      const walkLd = (v) => {
        if (typeof v === 'string') {
          if (v.startsWith(siteOrigin)) urls.push(v);
        } else if (v && typeof v === 'object') Object.values(v).forEach(walkLd);
      };
      walkLd(JSON.parse(m[1]));
    } catch {
      /* reported as invalid JSON-LD below */
    }
  }
  return urls;
}

const fileExists = (p) => existsSync(p) && statSync(p).isFile();
let linksChecked = 0;

function checkLinks(rel, from, urls, { requireAbsolute = false } = {}) {
  for (const raw of urls) {
    if (!raw || raw.startsWith('#') || /^(mailto|tel|data|javascript):/i.test(raw)) continue;
    if (requireAbsolute && !/^https?:\/\//.test(raw)) {
      errors.push(`${rel}: URL must be absolute: ${raw}`);
      continue;
    }
    const url = new URL(raw, from);
    if (url.origin !== siteOrigin) continue; // external link
    linksChecked++;
    const path = decodeURIComponent(url.pathname);
    if (base && path !== `${base}/` && !path.startsWith(`${base}/`)) {
      errors.push(`${rel}: ${raw} is outside the base path ${base}/`);
      continue;
    }
    const inner = path.slice(base.length).replace(/^\//, '');
    const target = inner === '' || inner.endsWith('/') ? join(dist, inner, 'index.html') : join(dist, inner);
    if (!fileExists(target)) errors.push(`${rel}: broken internal link ${raw}`);
  }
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
  for (const m of src.matchAll(/(?:src|href)="((?:https?:)?\/\/[^"]*\.(?:js|css|woff2?))"/gi)) {
    if (new URL(m[1], siteOrigin).origin !== siteOrigin) errors.push(`${rel}: third-party asset ${m[1]}`);
  }
  const cspMeta = src.match(/<meta http-equiv="Content-Security-Policy" content="([^"]*)"/)?.[1];
  if (cspMeta === undefined) errors.push(`${rel}: missing CSP <meta> (GitHub Pages sends no headers)`);
  else if (decodeEntities(cspMeta) !== CSP_META) errors.push(`${rel}: CSP <meta> differs from src/site-env.mjs`);
  if (!/<meta name="referrer" content="strict-origin-when-cross-origin"/.test(src)) errors.push(`${rel}: missing referrer <meta>`);
  checkLinks(rel, pageUrl(rel), extractHtmlUrls(src));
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

// public/_headers must carry the same CSP as the <meta> fallback (plus header-only directives).
const headersCsp = readFileSync(join(dist, '_headers'), 'utf8').match(/Content-Security-Policy:\s*(.+)/)?.[1]?.trim();
if (headersCsp !== CSP_DIRECTIVES.join('; ')) errors.push('_headers: Content-Security-Policy differs from src/site-env.mjs');

// Non-HTML files that carry URLs.
const sitemap = readFileSync(join(dist, 'sitemap.xml'), 'utf8');
checkLinks(
  'sitemap.xml',
  pageUrl('sitemap.xml'),
  [...sitemap.matchAll(/<loc>([^<]+)<\/loc>|href="([^"]+)"/g)].map((m) => m[1] ?? m[2]).filter((u) => !u.includes('sitemaps.org') && !u.includes('w3.org')),
  { requireAbsolute: true },
);
const robots = readFileSync(join(dist, 'robots.txt'), 'utf8');
checkLinks('robots.txt', pageUrl('robots.txt'), [...robots.matchAll(/^Sitemap:\s*(\S+)/gm)].map((m) => m[1]), { requireAbsolute: true });
if (!/^Sitemap:/m.test(robots)) errors.push('robots.txt: missing Sitemap line');
const manifest = JSON.parse(readFileSync(join(dist, 'manifest.webmanifest'), 'utf8'));
checkLinks('manifest.webmanifest', pageUrl('manifest.webmanifest'), [
  manifest.start_url,
  manifest.scope,
  ...manifest.icons.map((i) => i.src),
]);

// /vi/ pages: no untranslated lang="en" text unless marked data-keep-en.
const viLang = checkViLang(dist);
if (viLang.pages === 0) errors.push('no HTML pages under dist/vi/');
errors.push(...viLang.errors);

const big = all.filter((f) => statSync(f).size > 10 * 1024 * 1024);
for (const f of big) errors.push(`file over 10 MB: ${relative(dist, f)}`);

if (errors.length) {
  console.error(`verify-dist: ${errors.length} problem(s)`);
  for (const e of errors.slice(0, 100)) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(
  `verify-dist: OK (${html.length} HTML pages, ${all.length} files, ${linksChecked} internal links resolved under "${base || '/'}")`,
);
