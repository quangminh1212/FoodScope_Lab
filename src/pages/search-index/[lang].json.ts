import type { APIRoute } from 'astro';
import { countries, fish, vietnamRetailFoodMarket } from '../../lib/data';
import { countryName, fishName, localizePath, LANGS, t, type Lang } from '../../lib/i18n';

export function getStaticPaths() {
  return LANGS.map((lang) => ({ params: { lang } }));
}

/** Small per-language search index: kind, title, extra searchable text, URL. */
export const GET: APIRoute = ({ params }) => {
  const lang = params.lang as Lang;
  const k = t(lang).search.kinds;
  const entries = [
    ...fish.map((f) => ({
      k: k.fish,
      t: fishName(f, lang),
      x: [f.name_en, f.name_vi, f.scientific_name].join(' '),
      u: localizePath(lang, `/fish/${f.id}/`),
    })),
    ...countries.map((c) => ({
      k: k.country,
      t: countryName(c, lang),
      x: [c.name_en, c.name_vi, c.code].join(' '),
      u: localizePath(lang, `/countries/${c.code.toLowerCase()}/`),
    })),
    ...vietnamRetailFoodMarket.categories.map((c) => ({
      k: k.category,
      t: lang === 'vi' ? c.name_vi : c.name_en,
      x: [c.name_en, c.name_vi, ...c.retailer_labels.map((l) => l.label_vi), ...c.examples.map((e) => e.name_vi)].join(' '),
      u: `${localizePath(lang, '/countries/vn/')}#food-categories-h`,
    })),
  ];
  return new Response(JSON.stringify(entries), { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
};
