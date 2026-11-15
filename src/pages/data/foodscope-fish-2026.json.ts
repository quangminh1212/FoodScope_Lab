import type { APIRoute } from 'astro';
import { fishSorted } from '../../lib/data';
import { toJson } from '../../lib/export';

export const GET: APIRoute = () =>
  new Response(toJson(fishSorted), { headers: { 'Content-Type': 'application/json; charset=utf-8' } });
