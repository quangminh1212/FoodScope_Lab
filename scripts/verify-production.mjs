// Release gate for a production deploy (not part of `npm run ci`, because the
// repository ships with reserved .example placeholders until the owner supplies
// real values). Run after `FOODSCOPE_PRODUCTION=1 npm run build`.
// Fails when dist/ still contains a placeholder host or an unfilled
// "[...]" legal placeholder (privacy controller, hosting provider, retention).
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';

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
const errors = [];
for (const file of files) {
  const rel = relative(dist, file).replace(/\\/g, '/');
  const src = readFileSync(file, 'utf8');
  for (const { re, why } of checks) {
    const m = src.match(re);
    if (m) errors.push(`${rel}: ${why}: "${m[0]}"`);
  }
}

if (errors.length) {
  console.error(`verify-production: ${errors.length} problem(s)`);
  for (const e of errors.slice(0, 50)) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-production: OK (${files.length} files scanned)`);
