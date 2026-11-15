import type { Lang } from './i18n';

const LOCALE: Record<Lang, string> = { en: 'en-US', vi: 'vi-VN' };
const NBSP = ' ';

const cache = new Map<string, Intl.NumberFormat>();
function nf(lang: Lang, min: number, max: number): Intl.NumberFormat {
  const key = `${lang}:${min}:${max}`;
  let f = cache.get(key);
  if (!f) {
    f = new Intl.NumberFormat(LOCALE[lang], { minimumFractionDigits: min, maximumFractionDigits: max });
    cache.set(key, f);
  }
  return f;
}

/** Formats a number keeping up to `max` decimals (source precision is preserved by default). */
export function fmtNumber(value: number, lang: Lang, max = 3, min = 0): string {
  return nf(lang, min, max).format(value);
}

/** Value plus unit separated by a non-breaking space, e.g. "20.42 g". */
export function fmtUnit(value: number, unit: string, lang: Lang, max = 3, min = 0): string {
  return `${fmtNumber(value, lang, max, min)}${NBSP}${unit}`;
}

export function fmtPercent(fraction: number, lang: Lang): string {
  return new Intl.NumberFormat(LOCALE[lang], { style: 'percent', maximumFractionDigits: 0 }).format(fraction);
}

export function fmtDate(iso: string, lang: Lang): string {
  if (lang === 'vi') {
    // Intl vi-VN gives "15 tháng 11, 2026"; Vietnamese prose writes "15 tháng 11 năm 2026".
    const [y, m, d] = iso.split('-').map(Number);
    return `${d} tháng ${m} năm ${y}`;
  }
  return new Intl.DateTimeFormat(LOCALE[lang], { year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' }).format(
    new Date(`${iso}T00:00:00Z`),
  );
}

export const htmlLang: Record<Lang, string> = { en: 'en', vi: 'vi' };
export const ogLocale: Record<Lang, string> = { en: 'en_US', vi: 'vi_VN' };
