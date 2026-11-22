/**
 * Site-wide constants.
 *
 * Deployment settings (origin, base path, contact URL) come from
 * src/site-env.mjs: they default to the GitHub Pages project site
 * https://quangminh1212.github.io/FoodScope_Lab/ and can be overridden with
 * FOODSCOPE_SITE_URL, FOODSCOPE_BASE and FOODSCOPE_CONTACT_URL. A build with
 * FOODSCOPE_PRODUCTION=1 fails while the site or contact URL is a placeholder.
 */
import { productionProblems, resolveSiteEnv } from './site-env.mjs';

const env: Record<string, string | undefined> =
  (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env ?? {};
const site = resolveSiteEnv(env);

/** Origin without a trailing slash, e.g. "https://quangminh1212.github.io". */
export const SITE_URL: string = site.siteUrl;
/** Base path without a trailing slash, e.g. "/FoodScope_Lab" ("" at the domain root). */
export const BASE_PATH: string = site.base;
/** Public corrections and contact page (GitHub Issues). */
export const CONTACT_URL: string = site.contactUrl;
export const SITE_NAME = 'FoodScope Lab';
export const REPORT_TITLE = 'Vietnam packaged foods 2026';
export const DATE_PUBLISHED = '2026-11-15';
export const LAST_MODIFIED = '2026-11-22';
export const DATA_RETRIEVED = '2026-11-22';
export const SCORE_VERSION = '1.0';
export const PRODUCT_LICENSE_NAME = 'ODbL 1.0';
export const PRODUCT_LICENSE_URL = 'https://opendatacommons.org/licenses/odbl/1.0/';
export const GITHUB_PRIVACY_URL =
  'https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement';
export const DATASET_SLUG = 'foodscope-products-2026';
export const DATA_LICENSE_NAME = 'CC BY 4.0';
export const DATA_LICENSE_URL = 'https://creativecommons.org/licenses/by/4.0/';

/** Prefixes a root-relative path ("/data/x.csv") with the base path. */
export function withBase(path = '/'): string {
  const clean = path.startsWith('/') ? path : `/${path}`;
  return `${BASE_PATH}${clean}`;
}

/** Absolute URL for a path that already includes the base (output of withBase/localizePath). */
export function absUrl(basedPath: string): string {
  return `${SITE_URL}${basedPath}`;
}

/** Absolute URL of the site home (the language chooser). */
export const HOME_URL = absUrl(withBase('/'));

export const IS_PRODUCTION_BUILD = env.FOODSCOPE_PRODUCTION === '1';
if (IS_PRODUCTION_BUILD) {
  const problems = productionProblems(site);
  if (problems.length) throw new Error(`FOODSCOPE_PRODUCTION=1 but ${problems.join('; ')}.`);
}
