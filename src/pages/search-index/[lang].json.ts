import type { APIRoute } from 'astro';
import { productName, products } from '../../lib/catalog';
import { LANGS, localizePath, t, type Lang } from '../../lib/i18n';

export function getStaticPaths() {
  return LANGS.map((lang) => ({ params: { lang } }));
}

export const GET: APIRoute = ({ params }) => {
  const lang = params.lang as Lang;
  const kind = t(lang).search.kinds.product;
  const entries = products.map((product) => ({
    k: kind,
    t: productName(product, lang),
    x: [product.name, product.name_vi, product.brands, product.code].filter(Boolean).join(' '),
    u: localizePath(lang, `/products/${product.code}/`),
    ...(product.image_url ? { i: product.image_url } : {}),
  }));
  return new Response(JSON.stringify(entries), { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
};
