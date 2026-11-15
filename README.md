# FoodScope Lab

Independent nutrition analysis of supermarket food, country by country. The first
report grades **27 supermarket fish** sold in **8 countries** (VN, US, JP, KR, GB,
DE, FR, AU) with the versioned **FoodScope Score v1.0**: nutrient points plus a
mercury safety cap. Every value links back to a cited public source.

The site is a static, bilingual (English and Vietnamese) website built with
[Astro](https://astro.build). It has no cookies, no tracking, no third-party
requests and no inline scripts or styles, so it runs under a strict
Content-Security-Policy.

## Pages

| Path (`/en/…` and `/vi/…`) | Content |
| --- | --- |
| `/` | Report summary, key findings, top-graded fish |
| `/fish/` | Sortable and filterable table of all fish (works without JS, server-sorted by score) |
| `/fish/<id>/` | Nutrition label, score breakdown, mercury panel, sources (27 pages) |
| `/compare/` | Side-by-side comparison of up to four fish (`?fish=a,b,c`) |
| `/countries/` and `/countries/<code>/` | Retail species, labelling rules and national advice per country |
| `/methodology/` | Full score specification, pseudocode, reference values, standards checklist |
| `/sources/` | Bibliography: composition records, FDA mercury rows, advice, caveats |
| `/data/` | CSV and JSON downloads (CC BY 4.0), citation, field notes |
| `/about/`, `/privacy/`, `/disclaimer/` | Independence, corrections, changelog, privacy notice, disclaimer |

Also generated: `/` (language chooser that redirects to `/en/`), `404.html`,
`robots.txt`, `sitemap.xml` (with `hreflang` alternates),
`/data/foodscope-fish-2026.csv` and `/data/foodscope-fish-2026.json`.

## Stack and layout

- Astro 5 static output, TypeScript (strict), zod for data validation, Vitest.
- `src/data/*.json`: source datasets (species composition, mercury and advice,
  country rules, methodology). Validated by `src/lib/schema.ts` at build time.
- `src/lib/score.ts`: the FoodScope Score. `src/lib/data.ts` joins datasets.
- `src/lib/i18n.ts`: English and Vietnamese UI strings.
- `src/pages/[lang]/…`: localized pages. `src/components/`: shared components.
- `public/`: favicon, generated PNG icons, web manifest, `_headers`, `_redirects`.
- `scripts/generate-icons.mjs`: regenerates PNG icons and the OG image (pure Node).
- `scripts/verify-dist.mjs`: post-build checks (pages present, no inline
  script/style, one `h1`, canonical, valid JSON-LD, no duplicate ids).

## Scripts

```sh
npm ci                 # install
npm run dev            # local dev server
npm run check          # astro check (types + templates)
npm test               # unit tests (score, data integrity)
npm run build          # static build into dist/
npm run verify-dist    # post-build checks (incl. hreflang reciprocity)
npm run ci             # all of the above in order (also run by .github/workflows/ci.yml)
npm run verify-production # release gate: fails on placeholder hosts or [..] legal placeholders
npm run generate-icons # after changing the logo geometry
```

Requires Node 20 or newer (tested with Node 24).

## Data provenance

- Composition: USDA FoodData Central (SR Legacy / Foundation Foods), with national
  tables named per record. Values are per 100 g edible portion in the form sold.
- Mercury: US FDA “Mercury Levels in Commercial Fish and Shellfish (1990–2012)”;
  tiers follow FDA/EPA fish advice.
- Labelling and advice: national authorities, linked per country.
- All values were retrieved or checked on 2026-11-15. `null` means “not reported
  in source”; it is never treated as zero and never imputed.

## Updating data

1. Edit the JSON in `src/data/`; keep every value traceable to its source URL.
2. Run `npm test`: schema, uniqueness and mercury-row matching are checked.
3. If the score rules change, bump `SCORE_VERSION` in `src/config.ts`, update
   `methodology.json` and add a changelog entry in `src/lib/i18n.ts` (`about`).
4. Update `LAST_MODIFIED` / `DATA_RETRIEVED` in `src/config.ts`.

## Standards

- Accessibility: WCAG 2.2 AA target: semantic landmarks, skip link, one `h1`,
  table captions and scoped headers, `aria-sort`, live status for filters,
  44 px targets, visible focus, reduced motion, light/dark contrast tokens.
- Internationalisation: `lang` on every page and on English source passages in
  Vietnamese pages, `hreflang` plus `x-default`, locale-aware number and date
  formatting, SI units with non-breaking spaces.
- SEO and metadata: canonical URLs, sitemap, robots.txt, Open Graph and Twitter
  cards, schema.org JSON-LD (WebSite, Organization, Dataset, TechArticle,
  BreadcrumbList).
- Security and privacy: strict CSP and security headers in `public/_headers`,
  no cookies, no analytics, GDPR-style privacy notice.
- Data: open formats (CSV with UTF-8 BOM, JSON), CC BY 4.0, explicit citation.

The full checklist is published on the methodology page.

## Deployment

`npm run build` writes a static site to `dist/`. Any static host works.
`public/_headers` and `public/_redirects` use the Netlify / Cloudflare Pages
format; translate them for other hosts. Before launch:

- set `FOODSCOPE_SITE_URL` to the real origin and `FOODSCOPE_CONTACT_EMAIL`
  to a monitored corrections mailbox (defaults in `src/config.ts` are reserved
  `.example` placeholders);
- fill in the hosting provider, retention period and postal address on the
  privacy page (`src/lib/i18n.ts`, both languages);
- build with `FOODSCOPE_PRODUCTION=1 npm run build` (fails while the URL or
  mailbox is a placeholder), then run `npm run verify-production`.

## Licences

- Code and text: MIT, see [LICENSE](LICENSE).
- Data: CC BY 4.0, see [LICENSE-DATA](LICENSE-DATA). Source values remain
  subject to their original publishers' terms.

FoodScope grades are an informational nutrient profile, not medical advice, and
not an official label. Not affiliated with USDA, FDA, EPA, EFSA, Nutri-Score or
any retailer.
