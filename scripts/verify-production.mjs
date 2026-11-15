// Release gate for a production deploy. Run after
// `FOODSCOPE_PRODUCTION=1 npm run build` (the build itself already refuses a
// placeholder site or contact URL, see src/site-env.mjs). Fails when dist/
// still contains a placeholder host, an unfilled "[...]" legal placeholder, a
// mailto: link (contact goes through the public contact URL), or no link to
// the configured contact URL.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { resolveSiteEnv } from '../src/site-env.mjs';

const dist = new URL('../dist/', import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1');

function walk(dir) {
  return readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

let files;
try {
  files = walk(dist).filter((f) => /\.(html|xml|txt|json|webmanifest|csv)$/.test(f) || f.endsWith('_headers'));
} catch {
  console.error('verify-production: dist/ not found; run the production build first');
  process.exit(1);
}

const checks = [
  { re: /[a-z0-9-]+\.(example|invalid|test)\b/i, why: 'placeholder host (.example/.invalid/.test)' },
  {
    re: /\[[^\]<>]*(?:TODO|TBD|placeholder|production launch|hosting provider|phát hành chính thức|nhà cung cấp lưu trữ)[^\]<>]*\]/i,
    why: 'unfilled [placeholder]',
  },
];
const { contactUrl } = resolveSiteEnv(process.env);
const errors = [];
let contactLinks = 0;
for (const file of files) {
  const rel = relative(dist, file).replace(/\\/g, '/');
  const src = readFileSync(file, 'utf8');
  for (const { re, why } of checks) {
    const m = src.match(re);
    if (m) errors.push(`${rel}: ${why}: "${m[0]}"`);
  }
  // The root language chooser redirects at once and has no footer.
  if (rel.endsWith('.html')) {
    if (/href="mailto:/i.test(src)) errors.push(`${rel}: mailto: link (use the contact URL)`);
    if (src.includes(`href="${contactUrl}"`)) contactLinks++;
    else if (rel !== 'index.html') errors.push(`${rel}: no link to the contact URL ${contactUrl}`);
  }
}

if (errors.length) {
  console.error(`verify-production: ${errors.length} problem(s)`);
  for (const e of errors.slice(0, 50)) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-production: OK (${files.length} files scanned, contact link on ${contactLinks} pages)`);
