/**
 * Site-wide constants.
 *
 * SITE_URL and CONTACT_EMAIL default to reserved .example placeholders. Before
 * deploying, set FOODSCOPE_SITE_URL and FOODSCOPE_CONTACT_EMAIL (a monitored
 * mailbox), and build with FOODSCOPE_PRODUCTION=1: that build fails while either
 * value is still a placeholder. `npm run verify-production` also checks dist/.
 */
const env: Record<string, string | undefined> =
  (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env ?? {};

export const SITE_URL = (env.FOODSCOPE_SITE_URL || 'https://foodscope-lab.example').replace(/\/+$/, '');
export const SITE_NAME = 'FoodScope Lab';
export const REPORT_TITLE = 'Supermarket Fish Report 2026';
export const DATE_PUBLISHED = '2026-11-15';
export const LAST_MODIFIED = '2026-11-15';
export const DATA_RETRIEVED = '2026-11-15';
export const SCORE_VERSION = '1.0';
export const CONTACT_EMAIL = env.FOODSCOPE_CONTACT_EMAIL || 'corrections@foodscope-lab.example';
export const DATASET_SLUG = 'foodscope-fish-2026';
export const DATA_LICENSE_NAME = 'CC BY 4.0';
export const DATA_LICENSE_URL = 'https://creativecommons.org/licenses/by/4.0/';

export const IS_PRODUCTION_BUILD = env.FOODSCOPE_PRODUCTION === '1';
const isPlaceholderHost = (host: string) => /\.(example|invalid|test|localhost)$/i.test(host);
if (IS_PRODUCTION_BUILD) {
  if (isPlaceholderHost(new URL(SITE_URL).hostname)) {
    throw new Error(`FOODSCOPE_PRODUCTION=1 but SITE_URL is a placeholder (${SITE_URL}). Set FOODSCOPE_SITE_URL.`);
  }
  if (isPlaceholderHost(CONTACT_EMAIL.split('@')[1] ?? '')) {
    throw new Error(`FOODSCOPE_PRODUCTION=1 but CONTACT_EMAIL is a placeholder (${CONTACT_EMAIL}). Set FOODSCOPE_CONTACT_EMAIL.`);
  }
}
