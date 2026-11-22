import { DATA_RETRIEVED, LAST_MODIFIED, PRODUCT_LICENSE_URL, SITE_NAME, HOME_URL, absUrl, withBase } from '../config';
import { NUTRIENT_KEYS } from './catalog';
import { localizePath, t, type Lang } from './i18n';

export function datasetJsonLd(lang: Lang): Record<string, unknown> {
  const d = t(lang);
  return {
    '@context': 'https://schema.org',
    '@type': 'Dataset',
    name: `${SITE_NAME}: ${d.catalog.indexMeta}`,
    description: d.catalog.indexDescription,
    url: absUrl(localizePath(lang, '/products/')),
    license: PRODUCT_LICENSE_URL,
    isAccessibleForFree: true,
    creator: { '@type': 'Organization', name: SITE_NAME, url: HOME_URL },
    dateModified: LAST_MODIFIED,
    temporalCoverage: DATA_RETRIEVED,
    inLanguage: lang,
    variableMeasured: NUTRIENT_KEYS.map((name) => ({ '@type': 'PropertyValue', name })),
    isBasedOn: 'https://world.openfoodfacts.org/',
    distribution: [
      {
        '@type': 'DataDownload',
        encodingFormat: 'text/csv',
        contentUrl: absUrl(withBase('/data/foodscope-products-2026.csv')),
      },
      {
        '@type': 'DataDownload',
        encodingFormat: 'application/json',
        contentUrl: absUrl(withBase('/data/foodscope-products-2026.json')),
      },
    ],
  };
}
