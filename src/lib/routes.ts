import { products } from './catalog';

/** Every language-neutral page path, used by the sitemap. */
export function neutralPagePaths(): string[] {
  return [
    '/',
    '/products/',
    ...products.map((product) => `/products/${product.code}/`),
    '/compare/',
    '/search/',
    '/methodology/',
    '/sources/',
    '/data/',
    '/about/',
    '/privacy/',
    '/disclaimer/',
  ];
}
