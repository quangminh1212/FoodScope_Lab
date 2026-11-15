// @ts-check
import { defineConfig } from 'astro/config';
import { resolveSiteEnv } from './src/site-env.mjs';

// Defaults: https://quangminh1212.github.io + /FoodScope_Lab (GitHub Pages
// project site). Override with FOODSCOPE_SITE_URL / FOODSCOPE_BASE.
/** @type {Record<string, string | undefined>} */
const env = /** @type {any} */ (globalThis).process?.env ?? {};
const { siteUrl, base } = resolveSiteEnv(env);

export default defineConfig({
  site: siteUrl,
  base: base || '/',
  trailingSlash: 'always',
  build: {
    format: 'directory',
    // Keep every stylesheet external so the CSP can stay at style-src 'self'.
    inlineStylesheets: 'never',
  },
  vite: {
    build: {
      // Never inline assets as data: URIs (CSP and caching).
      assetsInlineLimit: 0,
    },
  },
  devToolbar: { enabled: false },
  compressHTML: true,
});
