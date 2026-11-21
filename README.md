# FoodScope Lab

Independent nutrition analysis of supermarket food, country by country. The first
report grades **27 supermarket fish** sold in **8 countries** (VN, US, JP, KR, GB,
DE, FR, AU) with the versioned **FoodScope Score v1.0**: nutrient points plus a
mercury safety cap. Every value links back to a cited public source.

The site is a static, bilingual (English and Vietnamese) website built with
[Astro](https://astro.build). It has no cookies, no tracking, no third-party
requests and no inline scripts or styles, so it runs under a strict
Content-Security-Policy.

Live site (GitHub Pages project site): <https://quangminh1212.github.io/FoodScope_Lab/>.
Corrections and contact: [GitHub Issues](https://github.com/quangminh1212/FoodScope_Lab/issues).

## Pages

Paths below are relative to the base path (`/FoodScope_Lab` on GitHub Pages).

| Path (`/en/…` and `/vi/…`) | Content |
| --- | --- |
| `/` | Report summary, key findings, top-graded fish |
| `/fish/` | Sortable and filterable table of all fish (works without JS, server-sorted by score) |
| `/fish/<id>/` | Nutrition label, score breakdown, mercury panel, sources (27 pages) |
| `/search/` | Client-side search over fish (EN/VI/Latin names), countries and Vietnam food categories (accent-insensitive) |
| `/compare/` | Side-by-side comparison of up to four fish (`?fish=a,b,c`) |
| `/countries/` and `/countries/<code>/` | Retail species, labelling rules and national advice; Vietnam also has a source-linked snapshot of supermarket food categories |
| `/methodology/` | Full score specification, pseudocode, reference values |
| `/sources/` | Bibliography: composition records, FDA mercury rows, advice, caveats |
| `/data/` | CSV and JSON downloads (CC BY 4.0), citation, field notes |
| `/about/`, `/privacy/`, `/disclaimer/` | Independence, corrections, changelog, privacy notice, disclaimer |

Also generated: `/` (language chooser that redirects to `/en/`), `404.html`,
`robots.txt`, `sitemap.xml` (with `hreflang` alternates),
`/data/foodscope-fish-2026.csv`, `/data/foodscope-fish-2026.json` and
`/data/retail-food-categories-vn.json`.

## Stack and layout

- Astro 5 static output, TypeScript (strict), zod for data validation, Vitest.
- `src/data/*.json`: source datasets (species composition, mercury and advice,
  country rules, methodology). Validated by `src/lib/schema.ts` at build time.
  Every English source passage shown on a page has a Vietnamese counterpart in
  a sibling `*_vi` field (for example `notes_vi`, `summary_vi`,
  `score_method_markdown_vi`); `/vi/` pages render it via `pick()` in
  `src/lib/i18n.ts`. Numeric fields are shared. Source titles and citations stay
  in English and carry `lang="en" data-keep-en="source-title"`.
- `src/lib/score.ts`: the FoodScope Score. `src/lib/data.ts` joins datasets.
- `src/lib/i18n.ts`: English and Vietnamese UI strings.
- `src/pages/[lang]/…`: localized pages. `src/components/`: shared components.
- `src/site-env.mjs`: deployment settings (origin, base path, contact URL, CSP)
  shared by `astro.config.mjs`, `src/config.ts` and the post-build scripts.
  `src/config.ts` exposes `withBase()`, `absUrl()` and `localizePath()` lives in
  `src/lib/i18n.ts`; every internal link goes through them.
- `public/`: favicon, generated PNG icons, web manifest (relative URLs),
  `_headers`, `_redirects`, `.nojekyll`.
- `scripts/generate-icons.mjs`: regenerates PNG icons and the OG image (pure Node).
- `scripts/check-vi-lang.mjs`: fails when a page under `dist/vi/` has a
  `lang="en"` element without `data-keep-en` (run by `verify-dist` and
  `tests/vi-lang.test.ts`).
- `scripts/verify-dist.mjs`: post-build checks (pages present, no inline
  script/style, one `h1`, canonical, valid JSON-LD, no duplicate ids, CSP
  `<meta>` matching `_headers`, and every internal `href`/`src`/refresh/JSON-LD/
  sitemap/robots/manifest URL resolving to a file in `dist/` under the base path).
- `scripts/check-a11y.mjs`: axe-core WCAG 2.2 A/AA run over every built page in
  headless Chromium, light and dark color schemes (`npm run test:a11y`).
- `.htmlvalidate.json`: html-validate config for `npm run validate:html`.

## Scripts

```sh
npm ci                 # install
npm run dev            # local dev server
npm run check          # astro check (types + templates)
npm test               # unit tests (score, data integrity)
npm run build          # static build into dist/
npm run verify-dist    # post-build checks (incl. hreflang reciprocity and internal links)
npm run validate:html  # html-validate over dist/**/*.html
npm run test:a11y      # axe-core WCAG 2.2 A/AA in headless Chromium, light + dark
npm run ci             # all of the above in order (also run by .github/workflows/ci.yml)
npm run verify-production # release gate: placeholder hosts, [..] placeholders, mailto:, missing contact link
npm run generate-icons # after changing the logo geometry
```

Requires Node 22 or newer (tested with Node 24).

## Data provenance

- Composition: USDA FoodData Central (SR Legacy / Foundation Foods), with national
  tables named per record. Values are per 100 g edible portion in the form sold.
- Mercury: US FDA “Mercury Levels in Commercial Fish and Shellfish (1990–2012)”;
  tiers follow FDA/EPA fish advice.
- Labelling and advice: national authorities, linked per country.
- Vietnam supermarket categories: a dated, source-linked sample from the public online catalogs of Co.op Online, Bách Hóa Xanh and AEONESHOP, which operate in Vietnam. Retailer labels and short product names are preserved in Vietnamese; the categories are normalized for comparison. This is not a complete store or SKU census, and catalog listings are not used to infer nutrition values or grades.
- All values were retrieved or checked on 2026-11-15. `null` means “not reported
  in source”; it is never treated as zero and never imputed.

## Automated source updates

`.github/workflows/update-data.yml` runs weekly (and on demand) `scripts/update-data.mjs --write`:

1. Re-fetches every USDA FoodData Central record by FDC id and applies changed per-100 g values.
2. Parses the FDA mercury table and reports any mean (ppm) that differs from `safety.json` (reported only: the species matching needs human judgement).
3. Link-checks every cited source URL.

Changes are proposed in a pull request (branch `automation/data-update`, body = `data-update-report.md`) and go live only after a person merges it. Retailer catalogs are link-checked only; their terms do not allow automated extraction, so the Vietnam category list stays human-curated. The latest run summary is shown on the Data page (`src/data/update-log.json`). One-time setup: secret `FDC_API_KEY` (free, <https://api.data.gov/signup/>) and Settings > Actions > General > allow Actions to create pull requests. Run locally: `node scripts/update-data.mjs` (report only).

## Updating data

1. Edit the JSON in `src/data/`; keep every value traceable to its source URL.
2. Run `npm test`: schema, uniqueness and mercury-row matching are checked.
3. If the score rules change, bump `SCORE_VERSION` in `src/config.ts`, update
   `methodology.json` and add a changelog entry in `src/lib/i18n.ts` (`about`).
4. Update `LAST_MODIFIED` / `DATA_RETRIEVED` in `src/config.ts`.

The Vietnam supermarket category snapshot is maintained in
`src/data/retail-food-categories-vn.json`. Refresh its snapshot date when the
catalog pages are checked; keep retailer category labels and product examples
linked to the public listing that supports them. Do not treat this sample as a
complete inventory or as nutrition data.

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
- Security and privacy: strict CSP and security headers in `public/_headers`
  (repeated as `<meta>` tags where headers are unavailable, see Deployment),
  no cookies, no analytics, GDPR-style privacy notice.
- Data: open formats (CSV with UTF-8 BOM, JSON), CC BY 4.0, explicit citation.

### Automated standards checks

Run after `npm run build`; each exits non-zero on the first failing page set.
`npm run ci` runs them all in order, and both `.github/workflows/ci.yml` and
`.github/workflows/deploy-pages.yml` run them before anything is published.

| Script | Standard | What it checks |
| --- | --- | --- |
| `npm run validate:html` | WHATWG HTML conformance | [html-validate](https://html-validate.org/) with `html-validate:recommended` over every `dist/**/*.html` (config: `.htmlvalidate.json`; only `no-trailing-whitespace` is off, because it reports whitespace inside Astro's compressed output, not a conformance error). |
| `npm run test:a11y` | WCAG 2.0/2.1/2.2 level A and AA | [axe-core](https://github.com/dequelabs/axe-core) rules tagged `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22a`, `wcag22aa`, run in headless Chromium (Playwright) on every built page, once with `prefers-color-scheme: light` and once with `dark`, so colour contrast is checked in both themes (`scripts/check-a11y.mjs`). |
| `npm run verify-dist` | Site integrity | Expected pages, CSP and head metadata, hreflang reciprocity, and every internal `href`/`src` in HTML, sitemap, robots.txt and the manifest resolving to a built file under the base path. |

`test:a11y` needs Playwright's Chromium once per machine:
`npx playwright install chromium` (Linux CI: `npx playwright install --with-deps chromium`).
It serves `dist/` on a loopback port under the configured base path and shuts
the server down when it finishes. Automated rules cover only part of WCAG;
keyboard, screen reader and zoom checks remain manual.

## Deployment

### GitHub Pages (default)

The defaults in `src/site-env.mjs` build for the project site
<https://quangminh1212.github.io/FoodScope_Lab/>:

| Variable | Default | Meaning |
| --- | --- | --- |
| `FOODSCOPE_SITE_URL` | `https://quangminh1212.github.io` | Origin (Astro `site`) |
| `FOODSCOPE_BASE` | `/FoodScope_Lab` | Base path (Astro `base`); `""` for a domain root |
| `FOODSCOPE_CONTACT_URL` | `https://github.com/quangminh1212/FoodScope_Lab/issues` | Public corrections/contact page |
| `FOODSCOPE_PRODUCTION` | unset | `1` turns on the release gate |

On Windows, run local production builds from PowerShell, or set
`MSYS_NO_PATHCONV=1` in Git Bash: MSYS rewrites `FOODSCOPE_BASE=/FoodScope_Lab`
to a Windows path, which the build now rejects.

`.github/workflows/deploy-pages.yml` runs on every push to `main` (and on
demand): `npm ci`, `check`, `test`, `FOODSCOPE_PRODUCTION=1 npm run build`,
`verify-dist`, `verify-production`, then uploads `dist/` with
`actions/upload-pages-artifact` and publishes it with `actions/deploy-pages`.
Enable it once in the repository: Settings > Pages > Build and deployment >
Source = **GitHub Actions**. `.github/workflows/ci.yml` keeps testing pushes
and pull requests on Node 22 and 24.

A production build (`FOODSCOPE_PRODUCTION=1`) fails while the site URL is a
placeholder host (`.example`, `.invalid`, `.test`, `localhost`) or the contact
URL is not a non-placeholder `https` URL. No e-mail address is published:
corrections and privacy requests go through GitHub Issues.

GitHub Pages limitations:

- **No custom headers.** GitHub Pages ignores `public/_headers`. The
  Content-Security-Policy (minus `frame-ancestors`, which browsers ignore in a
  `<meta>`) and the referrer policy are therefore emitted as
  `<meta http-equiv="Content-Security-Policy">` and `<meta name="referrer">` on
  every page of the production build. HSTS (GitHub enforces HTTPS on
  `github.io`), `X-Content-Type-Options`, `Permissions-Policy`, COOP,
  `X-Frame-Options`/`frame-ancestors` (clickjacking protection) and the cache
  rules cannot be set on GitHub Pages; use a host that reads `_headers` if you
  need them.
- **No redirects.** `public/_redirects` is ignored; the root page is a language
  chooser that forwards to `/FoodScope_Lab/en/` with a `<meta>` refresh.
- **robots.txt** is published at `/FoodScope_Lab/robots.txt`, but crawlers only
  read `robots.txt` at the domain root, so submit `sitemap.xml` to search
  consoles directly.
- `404.html` is served by GitHub Pages for unknown paths under the project.

### Other static hosts

`npm run build` writes a static site to `dist/`. For a host at a domain root
(Netlify, Cloudflare Pages, …), build with `FOODSCOPE_BASE=""` and
`FOODSCOPE_SITE_URL=https://your.domain`; `public/_headers` and
`public/_redirects` (Netlify / Cloudflare Pages format, root paths) then apply.
Keep the CSP in `public/_headers` and `CSP_DIRECTIVES` in `src/site-env.mjs`
identical: `verify-dist` fails when they differ.

## Licences

- Code and text: MIT, see [LICENSE](LICENSE).
- Data: CC BY 4.0, see [LICENSE-DATA](LICENSE-DATA). Source values remain
  subject to their original publishers' terms.

FoodScope grades are an informational nutrient profile, not medical advice, and
not an official label. Not affiliated with USDA, FDA, EPA, EFSA, Nutri-Score or
any retailer.
