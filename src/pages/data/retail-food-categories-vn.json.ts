import type { APIRoute } from 'astro';
import { vietnamRetailFoodMarket } from '../../lib/data';

export const GET: APIRoute = () =>
  new Response(`${JSON.stringify(vietnamRetailFoodMarket, null, 2)}\n`, {
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
  });
