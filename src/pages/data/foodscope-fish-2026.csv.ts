import type { APIRoute } from 'astro';
import { fishSorted } from '../../lib/data';
import { toCsv } from '../../lib/export';

export const GET: APIRoute = () =>
  new Response(toCsv(fishSorted), { headers: { 'Content-Type': 'text/csv; charset=utf-8' } });
