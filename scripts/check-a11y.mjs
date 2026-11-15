// Accessibility check for dist/: serves the built site under the configured
// base path on a loopback port, opens every HTML page in headless Chromium
// (Playwright) in both the light and the dark color scheme, and runs axe-core
// with the WCAG 2.0/2.1/2.2 level A and AA rule tags. Exits non-zero on any
// violation. Requires `npx playwright install chromium` once (CI adds
// `--with-deps`).
import { createServer } from 'node:http';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, extname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { resolveSiteEnv } from '../src/site-env.mjs';

const WCAG_TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'];
const SCHEMES = /** @type {const} */ (['light', 'dark']);

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const dist = join(root, 'dist');
const { base } = resolveSiteEnv(process.env);
const axeSource = readFileSync(createRequire(import.meta.url).resolve('axe-core/axe.min.js'), 'utf8');

if (!existsSync(dist)) {
  console.error('dist/ not found. Run "npm run build" first.');
  process.exit(1);
}

const walk = (dir) =>
  readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
const pages = walk(dist)
  .filter((f) => f.endsWith('.html'))
  .map((f) => relative(dist, f).split(sep).join('/'))
  .sort();

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2',
  '.csv': 'text/csv; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml',
};

const server = createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url ?? '/', 'http://localhost').pathname);
  let file = null;
  if (path === `${base}/` || path.startsWith(`${base}/`)) {
    const inner = path.slice(base.length);
    const candidate = resolve(dist, `.${inner.endsWith('/') ? `${inner}index.html` : inner}`);
    if (candidate.startsWith(dist) && existsSync(candidate) && statSync(candidate).isFile()) file = candidate;
  }
  const status = file ? 200 : 404;
  file ??= join(dist, '404.html');
  res.writeHead(status, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' });
  res.end(readFileSync(file));
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));
const address = server.address();
const origin = `http://127.0.0.1:${typeof address === 'object' && address ? address.port : 0}`;

let browser;
try {
  browser = await chromium.launch({ headless: true });
} catch (err) {
  server.close();
  console.error(String(err?.message ?? err).split('\n')[0]);
  console.error('Chromium for Playwright is missing. Run "npx playwright install chromium" (CI: --with-deps).');
  process.exit(1);
}

const failures = [];
let runs = 0;
try {
  for (const scheme of SCHEMES) {
    // bypassCSP: the pages ship script-src 'self'; axe is injected as an inline script.
    const context = await browser.newContext({ colorScheme: scheme, bypassCSP: true, reducedMotion: 'reduce' });
    const page = await context.newPage();
    let target = '';
    // Keep each page under test: a 204 answer to any other document request (the
    // root language chooser's meta refresh) leaves the current document in place.
    await page.route('**/*', (route) =>
      route.request().resourceType() === 'document' && route.request().url() !== target
        ? route.fulfill({ status: 204 })
        : route.continue(),
    );
    for (const rel of pages) {
      const path = rel.endsWith('index.html') ? rel.slice(0, -'index.html'.length) : rel;
      target = `${origin}${base}/${path}`;
      await page.goto(target, { waitUntil: 'load' });
      await page.addScriptTag({ content: axeSource });
      const result = await page.evaluate(
        (tags) => /** @type {any} */ (window).axe.run(document, { runOnly: { type: 'tag', values: tags }, resultTypes: ['violations'] }),
        WCAG_TAGS,
      );
      runs++;
      for (const v of result.violations) {
        failures.push({
          page: rel,
          scheme,
          id: v.id,
          impact: v.impact,
          help: v.help,
          targets: v.nodes.slice(0, 3).map((n) => n.target.join(' ')),
          nodes: v.nodes.length,
        });
      }
    }
    await context.close();
  }
} finally {
  await browser.close();
  server.close();
}

if (failures.length) {
  console.error(`check-a11y: ${failures.length} violation(s) across ${runs} page runs`);
  for (const f of failures.slice(0, 100)) {
    console.error(`  - [${f.scheme}] ${f.page}: ${f.id} (${f.impact}, ${f.nodes} node(s)) ${f.help}`);
    for (const t of f.targets) console.error(`      ${t}`);
  }
  process.exit(1);
}
console.log(
  `check-a11y: OK (${pages.length} pages x ${SCHEMES.length} color schemes = ${runs} runs, axe-core tags ${WCAG_TAGS.join(', ')})`,
);
