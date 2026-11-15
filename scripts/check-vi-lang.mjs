// Checks that Vietnamese pages under dist/vi/ contain no element marked
// lang="en", except deliberately kept English text (source titles, citations,
// the English species name, the language switcher), which must carry a
// data-keep-en="<reason>" attribute. Used by verify-dist.mjs and tests.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

/** The project's dist/ directory. */
export const DIST = join(dirname(fileURLToPath(import.meta.url)), '..', 'dist');

/** True when a build with Vietnamese pages exists. */
export function hasViBuild(dist = DIST) {
  return existsSync(join(dist, 'vi'));
}

const TAG = /<([a-zA-Z][\w-]*)(\s[^>]*?)?>/g;
const LANG_EN = /\slang\s*=\s*(["']?)en(?:-[A-Za-z]+)?\1(?=[\s/>]|$)/i;
const KEEP = /\sdata-keep-en\s*=\s*(["'])[^"']+\1/i;

function walk(dir) {
  return readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
}

/** Returns the unmarked lang="en" opening tags found in one HTML string. */
export function findUnmarkedEnglish(html) {
  const out = [];
  for (const m of html.matchAll(TAG)) {
    const attrs = m[2] ?? '';
    if (LANG_EN.test(attrs) && !KEEP.test(attrs)) out.push(m[0].slice(0, 160));
  }
  return out;
}

/** Scans every HTML file under dist/vi; returns { pages, kept, errors }. */
export function checkViLang(dist = DIST) {
  const viDir = join(dist, 'vi');
  if (!existsSync(viDir)) return { pages: 0, kept: 0, errors: [`${viDir} not found`] };
  const pages = walk(viDir).filter((f) => f.endsWith('.html'));
  const errors = [];
  let kept = 0;
  for (const file of pages) {
    const html = readFileSync(file, 'utf8');
    for (const m of html.matchAll(TAG)) {
      const attrs = m[2] ?? '';
      if (LANG_EN.test(attrs) && KEEP.test(attrs)) kept++;
    }
    const rel = relative(dist, file).split(sep).join('/');
    for (const tag of findUnmarkedEnglish(html)) errors.push(`${rel}: unmarked lang="en" element ${tag}`);
  }
  return { pages: pages.length, kept, errors };
}
