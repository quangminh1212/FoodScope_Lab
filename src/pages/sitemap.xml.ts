import type { APIRoute } from 'astro';
import { LAST_MODIFIED, SITE_URL } from '../config';
import { LANGS, localizePath } from '../lib/i18n';
import { neutralPagePaths } from '../lib/routes';

const abs = (p: string) => new URL(p, SITE_URL).href;

export const GET: APIRoute = () => {
  const urls = neutralPagePaths().flatMap((p) =>
    LANGS.map((lang) => {
      const links = [
        ...LANGS.map((l) => `    <xhtml:link rel="alternate" hreflang="${l}" href="${abs(localizePath(l, p))}"/>`),
        `    <xhtml:link rel="alternate" hreflang="x-default" href="${abs(localizePath('en', p))}"/>`,
      ].join('\n');
      return `  <url>\n    <loc>${abs(localizePath(lang, p))}</loc>\n    <lastmod>${LAST_MODIFIED}</lastmod>\n${links}\n  </url>`;
    }),
  );
  const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${urls.join('\n')}\n</urlset>\n`;
  return new Response(xml, { headers: { 'Content-Type': 'application/xml; charset=utf-8' } });
};
