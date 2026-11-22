import { NUTRIENT_KEYS, loadCatalog, productRows, productsToCsv, rankBy } from './catalog-core.mjs';
import type { Lang } from './i18n';

export const GROUP_IDS = ['noodles', 'dairy', 'drinks', 'snacks', 'sweets', 'sauces', 'cereal', 'other'] as const;
export type GroupId = (typeof GROUP_IDS)[number];

export { NUTRIENT_KEYS, productRows, productsToCsv, rankBy };

export type ProductSource = 'open-food-facts' | 'curated';

export interface Product {
  code: string;
  name: string;
  name_vi: string | null;
  brands: string | null;
  group: string;
  quantity: string | null;
  nutriments: Record<string, number | null>;
  nutriscore_grade: string | null;
  nova_group: number | null;
  source: ProductSource;
  source_url: string;
  image_url: string | null;
}

export const products: Product[] = loadCatalog();
export const productByCode = new Map(products.map((p) => [p.code, p]));

export function getProduct(code: string): Product {
  const product = productByCode.get(code);
  if (!product) throw new Error(`Unknown product ${code}`);
  return product;
}

export function productName(product: Pick<Product, 'name' | 'name_vi'>, lang: Lang): string {
  return lang === 'vi' && product.name_vi ? product.name_vi : product.name;
}
