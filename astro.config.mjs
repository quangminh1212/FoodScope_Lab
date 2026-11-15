// @ts-check
import { defineConfig } from 'astro/config';
import { SITE_URL } from './src/config.ts';

export default defineConfig({
  site: SITE_URL,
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
