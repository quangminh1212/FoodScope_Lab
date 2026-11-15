import { describe, expect, it } from 'vitest';
import {
  CSP_DIRECTIVES,
  CSP_META,
  DEFAULT_BASE,
  DEFAULT_CONTACT_URL,
  DEFAULT_SITE_URL,
  normalizeBase,
  productionProblems,
  resolveSiteEnv,
} from '../src/site-env.mjs';

describe('resolveSiteEnv', () => {
  it('defaults to the GitHub Pages project site', () => {
    expect(resolveSiteEnv({})).toEqual({
      siteUrl: DEFAULT_SITE_URL,
      base: DEFAULT_BASE,
      contactUrl: DEFAULT_CONTACT_URL,
    });
    expect(DEFAULT_SITE_URL).toBe('https://quangminh1212.github.io');
    expect(DEFAULT_BASE).toBe('/FoodScope_Lab');
    expect(DEFAULT_CONTACT_URL).toBe('https://github.com/quangminh1212/FoodScope_Lab/issues');
  });

  it('reads overrides and keeps only the origin of the site URL', () => {
    const r = resolveSiteEnv({
      FOODSCOPE_SITE_URL: 'https://foodscope.org/ignored/',
      FOODSCOPE_BASE: 'reports/',
      FOODSCOPE_CONTACT_URL: 'https://foodscope.org/contact/',
    });
    expect(r).toEqual({ siteUrl: 'https://foodscope.org', base: '/reports', contactUrl: 'https://foodscope.org/contact/' });
  });

  it('treats an empty base as the domain root', () => {
    expect(resolveSiteEnv({ FOODSCOPE_BASE: '' }).base).toBe('');
    expect(normalizeBase('/')).toBe('');
    expect(normalizeBase('//a/b//')).toBe('/a/b');
  });

  it('rejects a base path rewritten by the shell (Git Bash/MSYS)', () => {
    expect(() => normalizeBase('/C:/Program Files/Git/FoodScope_Lab')).toThrow(/FOODSCOPE_BASE/);
    expect(() => normalizeBase('a b')).toThrow();
    expect(() => normalizeBase('\\FoodScope_Lab')).toThrow();
  });
});

describe('productionProblems', () => {
  it('accepts the defaults', () => {
    expect(productionProblems(resolveSiteEnv({}))).toEqual([]);
  });

  it('rejects placeholder site and contact URLs and non-https contacts', () => {
    expect(productionProblems({ siteUrl: 'https://foodscope-lab.example', contactUrl: DEFAULT_CONTACT_URL })).toHaveLength(1);
    expect(productionProblems({ siteUrl: DEFAULT_SITE_URL, contactUrl: 'https://issues.invalid/x' })).toHaveLength(1);
    expect(productionProblems({ siteUrl: DEFAULT_SITE_URL, contactUrl: 'mailto:someone@example.com' })).toHaveLength(1);
    expect(productionProblems({ siteUrl: DEFAULT_SITE_URL, contactUrl: 'not a url' })).toHaveLength(1);
  });
});

describe('CSP', () => {
  it('drops header-only directives from the <meta> policy', () => {
    expect(CSP_DIRECTIVES.join('; ')).toContain("frame-ancestors 'none'");
    expect(CSP_META).not.toContain('frame-ancestors');
    expect(CSP_META).toContain("script-src 'self'");
  });
});
