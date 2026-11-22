import type { APIRoute } from 'astro';
import { DATA_RETRIEVED, LAST_MODIFIED, PRODUCT_LICENSE_NAME, PRODUCT_LICENSE_URL, SITE_NAME } from '../../config';
import { productRows, products } from '../../lib/catalog';

export const GET: APIRoute = () =>
  new Response(
    JSON.stringify(
      {
        name: `${SITE_NAME} Vietnam packaged-food nutrients`,
        license: { name: PRODUCT_LICENSE_NAME, url: PRODUCT_LICENSE_URL },
        date_modified: LAST_MODIFIED,
        retrieved: DATA_RETRIEVED,
        basis: 'per 100 g as published. Empty values were not reported and are not zero.',
        records: productRows(products),
      },
      null,
      2,
    ) + '\n',
    { headers: { 'Content-Type': 'application/json; charset=utf-8' } },
  );
