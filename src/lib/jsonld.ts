import {
  DATA_LICENSE_URL,
  DATE_PUBLISHED,
  LAST_MODIFIED,
  SCORE_VERSION,
  SITE_NAME,
  SITE_URL,
} from '../config';
import { countries, fish } from './data';
import { localizePath, t, type Lang } from './i18n';

const pv = (name: string, unitText: string, unitCode?: string) => ({
  '@type': 'PropertyValue',
  name,
  unitText,
  ...(unitCode ? { unitCode } : {}),
});

/** Compact reference to the main Dataset, for report pages that show its values. */
export function datasetRef(lang: Lang): Record<string, unknown> {
  const d = t(lang);
  return {
    '@type': 'Dataset',
    name: `${SITE_NAME}: ${d.fishIndex.metaTitle}`,
    url: new URL(localizePath(lang, '/fish/'), SITE_URL).href,
    license: DATA_LICENSE_URL,
    version: SCORE_VERSION,
    distribution: [
      { '@type': 'DataDownload', encodingFormat: 'text/csv', contentUrl: new URL('/data/foodscope-fish-2026.csv', SITE_URL).href },
      { '@type': 'DataDownload', encodingFormat: 'application/json', contentUrl: new URL('/data/foodscope-fish-2026.json', SITE_URL).href },
    ],
  };
}

export function datasetJsonLd(lang: Lang): Record<string, unknown> {
  const d = t(lang);
  const sourceUrls = [...new Set(fish.map((f) => f.source.url).concat(fish.map((f) => f.mercury.source_url)))];
  return {
    '@context': 'https://schema.org',
    '@type': 'Dataset',
    name: `${SITE_NAME}: ${d.fishIndex.metaTitle}`,
    description: d.fishIndex.description,
    url: new URL(localizePath(lang, '/fish/'), SITE_URL).href,
    license: DATA_LICENSE_URL,
    isAccessibleForFree: true,
    creator: { '@type': 'Organization', name: SITE_NAME, url: SITE_URL + '/' },
    datePublished: DATE_PUBLISHED,
    dateModified: LAST_MODIFIED,
    version: SCORE_VERSION,
    inLanguage: lang,
    spatialCoverage: countries.map((c) => ({ '@type': 'Country', name: c.name_en, identifier: c.code })),
    temporalCoverage: '1990/2026',
    variableMeasured: [
      pv('Energy', 'kJ', 'KJO'),
      pv('Energy', 'kcal', 'E14'),
      pv('Protein', 'g', 'GRM'),
      pv('Fat', 'g', 'GRM'),
      pv('Saturated fat', 'g', 'GRM'),
      pv('Cholesterol', 'mg', 'MGM'),
      pv('Sodium', 'mg', 'MGM'),
      pv('EPA + DHA', 'mg', 'MGM'),
      pv('Vitamin D', 'µg', 'MC'),
      pv('Vitamin B12', 'µg', 'MC'),
      pv('Selenium', 'µg', 'MC'),
      pv('Mercury, mean', 'mg/kg'),
      pv('FoodScope Score S', 'points'),
    ],
    isBasedOn: sourceUrls,
    distribution: [
      {
        '@type': 'DataDownload',
        encodingFormat: 'text/csv',
        contentUrl: new URL('/data/foodscope-fish-2026.csv', SITE_URL).href,
      },
      {
        '@type': 'DataDownload',
        encodingFormat: 'application/json',
        contentUrl: new URL('/data/foodscope-fish-2026.json', SITE_URL).href,
      },
    ],
  };
}
