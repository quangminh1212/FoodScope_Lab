import type { APIRoute } from 'astro';
import { products, productsToCsv } from '../../lib/catalog';

export const GET: APIRoute = () =>
  new Response(productsToCsv(products), { headers: { 'Content-Type': 'text/csv; charset=utf-8' } });
