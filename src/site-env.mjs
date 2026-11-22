// Deployment settings shared by src/config.ts, astro.config.mjs and the
// post-build scripts (plain Node, no TypeScript). Defaults target the GitHub
// Pages project site; override with environment variables for another host.
//
//   FOODSCOPE_SITE_URL     origin only, e.g. https://quangminh1212.github.io
//   FOODSCOPE_BASE         path prefix, e.g. /FoodScope_Lab ("" or "/" = root)
//   FOODSCOPE_CONTACT_URL  public corrections/contact page (https URL)

export const DEFAULT_SITE_URL = 'https://quangminh1212.github.io';
export const DEFAULT_BASE = '/FoodScope_Lab';
export const DEFAULT_CONTACT_URL = 'https://github.com/quangminh1212/FoodScope_Lab/issues';

/** Content-Security-Policy shared by public/_headers and the <meta> fallback. */
export const CSP_DIRECTIVES = [
  "default-src 'self'",
  "script-src 'self'",
  "style-src 'self'",
  "img-src 'self' https://images.openfoodfacts.org https://static.openfoodfacts.org https://thmilk.vn",
  "font-src 'self'",
  "connect-src 'self'",
  "manifest-src 'self'",
  "object-src 'none'",
  "base-uri 'self'",
  "form-action 'self'",
  "frame-ancestors 'none'",
  'upgrade-insecure-requests',
];
/** Directives browsers ignore in a <meta http-equiv> CSP (header-only). */
const HEADER_ONLY_DIRECTIVES = ['frame-ancestors', 'report-uri', 'sandbox'];
export const CSP_META = CSP_DIRECTIVES.filter((d) => !HEADER_ONLY_DIRECTIVES.includes(d.split(' ')[0])).join('; ');
export const REFERRER_POLICY = 'strict-origin-when-cross-origin';

/** Normalises a base path to "" (root) or "/segment[/segment]" without a trailing slash. */
export function normalizeBase(raw) {
  const trimmed = String(raw ?? '').trim().replace(/^\/+|\/+$/g, '');
  // A drive letter, space or backslash means the shell rewrote the value, e.g.
  // Git Bash (MSYS) turns "/FoodScope_Lab" into "C:/Program Files/Git/FoodScope_Lab".
  if (/[:\s\\]/.test(trimmed)) {
    throw new Error(
      `FOODSCOPE_BASE must be a URL path such as /FoodScope_Lab, got "${raw}". ` +
        'In Git Bash set MSYS_NO_PATHCONV=1 or build from PowerShell.',
    );
  }
  return trimmed ? `/${trimmed}` : '';
}

/**
 * @param {Record<string, string | undefined>} env
 * @returns {{ siteUrl: string, base: string, contactUrl: string }}
 */
export function resolveSiteEnv(env = {}) {
  const siteUrl = new URL(env.FOODSCOPE_SITE_URL || DEFAULT_SITE_URL).origin;
  const base = normalizeBase(env.FOODSCOPE_BASE === undefined ? DEFAULT_BASE : env.FOODSCOPE_BASE);
  const contactUrl = env.FOODSCOPE_CONTACT_URL || DEFAULT_CONTACT_URL;
  return { siteUrl, base, contactUrl };
}

const PLACEHOLDER_HOST = /(^|\.)(example|invalid|test|localhost)$/i;

/** Returns the release-gate problems for a production build (empty = OK). */
export function productionProblems({ siteUrl, contactUrl }) {
  const problems = [];
  if (PLACEHOLDER_HOST.test(new URL(siteUrl).hostname)) {
    problems.push(`site URL is a placeholder (${siteUrl}); set FOODSCOPE_SITE_URL`);
  }
  let contact;
  try {
    contact = new URL(contactUrl);
  } catch {
    problems.push(`contact URL is not a URL (${contactUrl}); set FOODSCOPE_CONTACT_URL`);
  }
  if (contact) {
    if (contact.protocol !== 'https:') problems.push(`contact URL must be https (${contactUrl})`);
    else if (PLACEHOLDER_HOST.test(contact.hostname)) {
      problems.push(`contact URL is a placeholder (${contactUrl}); set FOODSCOPE_CONTACT_URL`);
    }
  }
  return problems;
}
