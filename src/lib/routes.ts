import { countries, fish } from './data';

/** Every language-neutral page path, used by the sitemap and dist verification. */
export function neutralPagePaths(): string[] {
  return [
    '/',
    '/fish/',
    ...fish.map((f) => `/fish/${f.id}/`),
    '/compare/',
    '/countries/',
    ...countries.map((c) => `/countries/${c.code.toLowerCase()}/`),
    '/methodology/',
    '/sources/',
    '/data/',
    '/about/',
    '/privacy/',
    '/disclaimer/',
  ];
}
