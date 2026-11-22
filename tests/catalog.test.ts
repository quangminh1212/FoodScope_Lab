import { describe, expect, it } from 'vitest';
import { acceptProduct, loadCatalog, mergeCatalog, rankBy } from '../src/lib/catalog-core.mjs';

const off = {
  code: '1234567890123',
  name: 'Sample biscuit',
  brands: 'Sample',
  categories: ['en:biscuits', 'en:snacks'],
  nutriments: { 'energy-kcal': 400, fat: 10, sugars: 20, carbohydrates: 60, proteins: 5, salt: 0.4 },
};

describe('packaged food catalog', () => {
  it('keeps a named product inside physical ranges and assigns a group', () => {
    const row = acceptProduct(off, 'open-food-facts');
    expect(row?.group).toBe('snacks');
    expect(row?.source_url).toBe('https://world.openfoodfacts.org/product/1234567890123');
  });

  it('drops impossible rows and rows with no nutrient', () => {
    expect(acceptProduct({ ...off, nutriments: { fat: 101 } }, 'open-food-facts')).toBeNull();
    expect(acceptProduct({ ...off, nutriments: { sugars: 30, carbohydrates: 10 } }, 'open-food-facts')).toBeNull();
    expect(acceptProduct({ ...off, nutriments: {} }, 'open-food-facts')).toBeNull();
    expect(acceptProduct({ ...off, name: ' ', name_vi: null }, 'open-food-facts')).toBeNull();
    expect(acceptProduct({ ...off, name: 'gg' }, 'open-food-facts')).toBeNull();
    expect(acceptProduct({ ...off, name: '7Up' }, 'open-food-facts')?.name).toBe('7Up');
  });

  it('keeps a photograph only from a checked host', () => {
    const ok = 'https://images.openfoodfacts.org/images/products/123/456/789/0123/front.400.jpg';
    expect(acceptProduct({ ...off, image_url: ok }, 'open-food-facts')?.image_url).toBe(ok);
    expect(acceptProduct({ ...off, image_url: 'https://evil.example/front.jpg' }, 'open-food-facts')?.image_url).toBeNull();
    expect(acceptProduct(off, 'open-food-facts')?.image_url).toBeNull();
  });

  it('lets a hand-checked row replace the same code', () => {
    const curated = {
      ...off,
      name: 'Checked biscuit',
      source_url: 'https://example.com/label',
      nutriments: { 'energy-kcal': 410, fat: 11 },
    };
    const rows = mergeCatalog([off], [curated]);
    expect(rows).toHaveLength(1);
    const first = rows[0];
    expect(first?.name).toBe('Checked biscuit');
    expect(first?.source).toBe('curated');
    expect(first?.nutriments.fat).toBe(11);
  });

  it('rejects a hand-checked row without an https source', () => {
    expect(() => mergeCatalog([], [{ ...off, source_url: 'http://example.com/label' }])).toThrow(/Invalid curated/);
  });

  it('loads the published table with unique codes and ranked nutrients', () => {
    const rows = loadCatalog();
    expect(rows.length).toBeGreaterThan(100);
    expect(new Set(rows.map((row) => row.code)).size).toBe(rows.length);
    expect(rows.every((row) => row.source_url.startsWith('https://'))).toBe(true);
    expect(rows.some((row) => row.source === 'curated')).toBe(true);
    expect(
      rows.every(
        (row) =>
          row.image_url == null ||
          row.image_url.startsWith('https://images.openfoodfacts.org/') ||
          row.image_url.startsWith('https://static.openfoodfacts.org/') ||
          row.image_url.startsWith('https://thmilk.vn/wp-content/uploads/'),
      ),
    ).toBe(true);
    const lowestSugar = rankBy(rows, 'sugars', 'asc');
    const low = lowestSugar[0]?.nutriments.sugars;
    const next = lowestSugar[1]?.nutriments.sugars;
    expect(typeof low).toBe('number');
    expect(typeof next).toBe('number');
    expect(low ?? 0).toBeLessThanOrEqual(next ?? 0);
  });
});
