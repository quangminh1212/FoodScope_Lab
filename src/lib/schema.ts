import { z } from 'zod';

const nullableNumber = z.number().finite().nonnegative().nullable();

export const per100gSchema = z
  .object({
    energy_kcal: nullableNumber,
    energy_kj: nullableNumber,
    protein_g: nullableNumber,
    fat_g: nullableNumber,
    saturated_fat_g: nullableNumber,
    cholesterol_mg: nullableNumber,
    sodium_mg: nullableNumber,
    selenium_ug: nullableNumber,
    vitamin_b12_ug: nullableNumber,
    vitamin_d_ug: nullableNumber,
    epa_dha_mg: nullableNumber,
  })
  .strict();

export const speciesSchema = z
  .object({
    id: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
    name_en: z.string().min(1),
    name_vi: z.string().min(1),
    /** Latin name(s) only; any explanatory note goes in scientific_name_note(_vi). */
    scientific_name: z.string().regex(/^[^()]+$/, 'scientific_name holds Latin names only'),
    scientific_name_note: z.string().min(1).optional(),
    scientific_name_note_vi: z.string().min(1).optional(),
    form: z.string().min(1),
    form_vi: z.string().min(1),
    production: z.enum(['farmed', 'wild', 'mixed']),
    water_type: z.enum(['marine', 'freshwater', 'diadromous']),
    per_100g: per100gSchema,
    source: z
      .object({
        name: z.string().min(1),
        id: z.string().min(1),
        url: z.string().url(),
        description: z.string().min(1),
      })
      .strict(),
    notes: z.string(),
    notes_vi: z.string(),
  })
  .strict();

export const speciesFileSchema = z
  .object({
    species: z.array(speciesSchema).min(1),
    caveats: z.array(z.string()),
    caveats_vi: z.array(z.string()),
  })
  .strict()
  .refine((f) => f.caveats_vi.length === f.caveats.length, 'caveats_vi must match caveats')
  .refine((f) => f.species.every((s) => (s.notes === '') === (s.notes_vi === '')), 'notes_vi must be present when notes is')
  .refine(
    (f) => f.species.every((s) => (s.scientific_name_note === undefined) === (s.scientific_name_note_vi === undefined)),
    'scientific_name_note and scientific_name_note_vi must be set together',
  );

export const mercurySchema = z
  .object({
    species_match: z.string().min(1),
    species_match_vi: z.string().min(1),
    mean_ppm: z.number().finite().nonnegative().nullable(),
    fda_epa_category: z.enum(['best-choice', 'good-choice', 'choices-to-avoid']).nullable(),
    source_url: z.string().url(),
  })
  .strict();

export const guidanceSchema = z
  .object({
    authority: z.string().min(1),
    authority_vi: z.string().min(1),
    summary: z.string().min(1),
    summary_vi: z.string().min(1),
    url: z.string().url(),
  })
  .strict();

export const safetyFileSchema = z
  .object({
    mercury: z.array(mercurySchema).min(1),
    guidance: z.array(guidanceSchema),
    sustainability_notes: z.array(z.string()),
    sustainability_notes_vi: z.array(z.string()),
  })
  .strict()
  .refine((f) => f.sustainability_notes_vi.length === f.sustainability_notes.length, 'sustainability_notes_vi must match');

export const countrySchema = z
  .object({
    code: z.string().regex(/^[A-Z]{2}$/),
    name_en: z.string().min(1),
    name_vi: z.string().min(1),
    major_retailers: z.array(z.string()),
    commonly_retailed_species: z.array(z.string()),
    commonly_retailed_species_vi: z.array(z.string().min(1)),
    national_composition_table: z
      .object({ name: z.string(), name_vi: z.string().min(1), url: z.string().url() })
      .strict(),
    national_fish_advice: z
      .object({
        authority: z.string(),
        authority_vi: z.string().min(1),
        summary: z.string(),
        summary_vi: z.string().min(1),
        url: z.string().url(),
      })
      .strict(),
    labeling_rules: z.string(),
    labeling_rules_vi: z.string().min(1),
    sources: z.array(z.string().url()),
  })
  .strict()
  .refine((c) => c.commonly_retailed_species_vi.length === c.commonly_retailed_species.length, {
    message: 'commonly_retailed_species_vi must match commonly_retailed_species',
  });

export const countriesFileSchema = z.object({ countries: z.array(countrySchema).min(1) }).strict();

const retailFoodRetailerSchema = z
  .object({
    id: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
    name: z.string().min(1),
    source_url: z.string().url(),
  })
  .strict();

const retailFoodLabelSchema = z
  .object({
    retailer_id: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
    label_vi: z.string().min(1),
    source_url: z.string().url(),
  })
  .strict();

const retailFoodExampleSchema = z
  .object({
    retailer_id: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
    name_vi: z.string().min(1),
    source_url: z.string().url(),
  })
  .strict();

const retailFoodCategorySchema = z
  .object({
    id: z.string().regex(/^[a-z0-9]+(?:-[a-z0-9]+)*$/),
    name_en: z.string().min(1),
    name_vi: z.string().min(1),
    retailer_labels: z.array(retailFoodLabelSchema).min(1),
    examples: z.array(retailFoodExampleSchema).min(1),
  })
  .strict();

export const retailFoodMarketSchema = z
  .object({
    country_code: z.string().regex(/^[A-Z]{2}$/),
    snapshot_date: z.string().regex(/^\d{4}-\d{2}-\d{2}$/),
    scope_en: z.string().min(1),
    scope_vi: z.string().min(1),
    retailers: z.array(retailFoodRetailerSchema).min(2),
    categories: z.array(retailFoodCategorySchema).min(1),
  })
  .strict()
  .refine((market) => new Set(market.retailers.map((r) => r.id)).size === market.retailers.length, {
    message: 'retailer ids must be unique',
  })
  .refine((market) => new Set(market.categories.map((c) => c.id)).size === market.categories.length, {
    message: 'food category ids must be unique',
  })
  .refine((market) => {
    const retailerIds = new Set(market.retailers.map((r) => r.id));
    return market.categories.every((category) =>
      [...category.retailer_labels, ...category.examples].every((item) => retailerIds.has(item.retailer_id)),
    );
  }, 'each category label and example must refer to a listed retailer');

export type RetailFoodMarket = z.infer<typeof retailFoodMarketSchema>;

export const methodologyFileSchema = z
  .object({
    score_method_markdown: z.string().min(1),
    score_method_markdown_vi: z.string().min(1),
    score_pseudocode: z.string().min(1),
    score_pseudocode_vi: z.string().min(1),
    reference_values: z.array(
      z
        .object({
          name: z.string(),
          name_vi: z.string().min(1),
          value: z.string(),
          value_vi: z.string().min(1),
          source: z.string(),
          /** Localized source line, for entries that describe rather than title a source. */
          source_vi: z.string().min(1).optional(),
          url: z.string().url(),
        })
        .strict(),
    ),
    web_standards_checklist: z.array(z.string()),
  })
  .strict();

export type Species = z.infer<typeof speciesSchema>;
export type Per100g = z.infer<typeof per100gSchema>;
export type MercuryRow = z.infer<typeof mercurySchema>;
export type Guidance = z.infer<typeof guidanceSchema>;
export type Country = z.infer<typeof countrySchema>;
export type ReferenceValue = z.infer<typeof methodologyFileSchema>['reference_values'][number];
