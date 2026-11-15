import { describe, expect, it } from 'vitest';
import { checkViLang, findUnmarkedEnglish, hasViBuild } from '../scripts/check-vi-lang.mjs';

describe('lang="en" checker', () => {
  it('flags unmarked English elements and accepts data-keep-en', () => {
    expect(findUnmarkedEnglish('<p lang="en">x</p><a hreflang="en" href="/">y</a>')).toHaveLength(1);
    expect(findUnmarkedEnglish('<cite lang="en" data-keep-en="source-title">T</cite>')).toHaveLength(0);
    expect(findUnmarkedEnglish('<html lang="vi"><i lang="la">Salmo</i>')).toHaveLength(0);
  });
});

// npm test runs before the build in CI; verify-dist runs the same check after it.
describe.skipIf(!hasViBuild())('built /vi/ pages', () => {
  it('contain no lang="en" element except marked source titles and citations', () => {
    const { pages, errors } = checkViLang();
    expect(pages).toBeGreaterThan(0);
    expect(errors).toEqual([]);
  });
});
