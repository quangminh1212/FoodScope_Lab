# FoodScope server

Rust port of the FoodScope Lab static site (the Astro project one level up). One `foodscope`
binary (axum 0.8, askama 0.16, tokio, tower-http) renders every page on request from data and
assets compiled into the binary. Nothing is read from disk at runtime.

- Same URLs as the Astro build: `/` is the language chooser, page paths end in a slash
  (`/en/products/<code>/`), and unknown paths get the localized 404 page with status 404.
- Same markup and text. The Astro build output is the reference, checked by the parity oracle
  (see [Parity oracle](#parity-oracle)).
- The data files in `../src/data` are the source of truth. The server embeds them at build time.
- Client-side behaviour is plain ES2020 in `static/*.js` with no build step. There are no inline
  scripts, because the CSP is `script-src 'self'`.

## Layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Router, fallback (slash redirects and 404), security headers, graceful shutdown |
| `src/pages/` | One module per route |
| `src/data.rs`, `src/catalog*.rs`, `src/schema.rs`, `src/score.rs` | Embedded data, validation, FoodScope score |
| `src/feeds.rs` | `robots.txt`, `sitemap.xml`, `/data/*` downloads, `/search-index/*` |
| `src/assets.rs` | Embedded static files, served under content-hash URLs |
| `src/config.rs`, `src/site_env.rs` | Deployment settings read from the environment, CSP |
| `templates/` | askama templates |
| `static/` | `app.css` (copy of `../src/styles/global.css` plus component styles) and client scripts |
| `scripts/parity.py` | Parity oracle against a reference build |
| `scripts/ci.sh` | Format check, clippy with `-D warnings`, tests, release build |

## Routes

| Route | Response |
| --- | --- |
| `/` | Language chooser |
| `/{lang}/` | Home (`en` or `vi`) |
| `/{lang}/products/`, `/{lang}/products/{code}/` | Product table, product detail |
| `/{lang}/compare/`, `/{lang}/search/` | Compare, search |
| `/{lang}/methodology/`, `/{lang}/sources/`, `/{lang}/data/`, `/{lang}/about/`, `/{lang}/privacy/`, `/{lang}/disclaimer/` | Content pages |
| `/data/foodscope-products-2026.csv`, `/data/foodscope-products-2026.json`, `/data/retail-food-categories-vn.json` | Downloads (CORS `*`, cached 1 hour) |
| `/search-index/{file}`, `/robots.txt`, `/sitemap.xml` | Search index, robots, sitemap |
| `/healthz` | Liveness probe, returns `ok` |

A page path without its trailing slash (`/en/about`) gets a 308 redirect to the slash form.
Any other unknown path gets the 404 page with status 404.

## Requirements

- Rust stable toolchain (tested with rustc 1.98), edition 2021.
- Python 3 (standard library only) for `scripts/parity.py`.
- Node.js 22+ and `npm ci` in the Astro project, only when building the reference output.

## Run

```bash
cd server
cargo run --release                    # listens on http://127.0.0.1:8810
PORT=8820 cargo run --release          # another port
curl -s http://127.0.0.1:8820/healthz  # prints: ok
```

In PowerShell, set the variable with `$env:PORT = "8820"` before running.

The server binds to 127.0.0.1 only. Put a TLS reverse proxy or tunnel in front of it for public
access (see [Deploy](#deploy)).

## Test

```bash
bash scripts/ci.sh                     # full gate: fmt check, clippy, tests, release build
cargo test --locked                    # unit tests
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all -- --check
```

`ci.sh` passes `--locked` to clippy, test and build, so an out-of-date `Cargo.lock` fails the run.
Startup validates every embedded data file before the listener binds, and the process exits
if one is invalid.

## Parity oracle

`scripts/parity.py` checks that the Rust server returns the same pages as the Astro build,
comparing normalized HTML token streams.

1. Build the reference from the Astro project root, with the root base path and the default
   site URL:

   ```bash
   cd ..
   FOODSCOPE_SITE_URL=https://foodscope.xlabrnd.com FOODSCOPE_BASE="" npm run build
   cd server
   ```

   The reference lands in `../dist/`. Keep `FOODSCOPE_BASE` empty: the oracle only covers the
   root deployment, so do not set `BASE_PATH` when running the server for it.

2. Start the server on a spare port and stop it when the run finishes (see [Run](#run)):

   ```bash
   PORT=8830 cargo run --release
   ```

3. Compare against it:

   ```bash
   python -X utf8 scripts/parity.py ../dist http://127.0.0.1:8830
   python -X utf8 scripts/parity.py ../dist http://127.0.0.1:8830 --only /en/products/ --max 50
   python -X utf8 scripts/parity.py ../dist http://127.0.0.1:8830 --json tmp/parity.json
   ```

   Usage: `parity.py <ref_dir> <base_url> [--only SUBSTR] [--max N] [--json OUT]`.
   `--only` keeps paths that contain `SUBSTR`, `--max` caps the number of pages, and `--json`
   writes every mismatch (the console shows only the first 40 failing pages).

What is compared:

- Every `.html` page in the reference. `index.html` maps to its directory URL. `404.html` is
  requested at a path that does not exist and must return 404. Every other page must return 200.
- `data/*`, `search-index/*`, `sitemap.xml` and `robots.txt`. JSON is compared as parsed values,
  other text line by line.
- HTML is normalized first: attributes sorted, `class` sorted with `astro-*` classes dropped,
  `data-astro*` attributes dropped, whitespace collapsed, hashed `/_astro/` names reduced to
  their stem, `?v=` query strings removed, stylesheets and scripts reduced to `STYLESHEET` or
  `SCRIPT:<stem>`, and inline script or style bodies reduced to their length.

The output is a summary line, then the first differing token with three tokens of context on
each side for every failing page. The exit status is 0 when every page matches and 1 otherwise.

## Environment variables

| Variable | Default | Meaning |
| --- | --- | --- |
| `PORT` | `8810` | TCP port on 127.0.0.1. An invalid value falls back to the default. |
| `SITE_URL` | `https://foodscope.xlabrnd.com` | Public origin (`http(s)://host[:port]`, no path). Used for canonical links, sitemap, Open Graph and JSON-LD. |
| `BASE_PATH` | empty (domain root) | Path prefix such as `/foodscope`. Must be a URL path: no spaces, colons or backslashes. |
| `CONTACT_URL` | `https://github.com/quangminh1212/FoodScope_Lab/issues` | Corrections and contact link. |
| `PRODUCTION` | unset | Set to `1` to reject a placeholder host in `SITE_URL` (`example`, `invalid`, `test`, `localhost`), or a `CONTACT_URL` that is not https or is a placeholder. |

Empty `SITE_URL` and `CONTACT_URL` values count as unset.

**Known issue:** these settings are resolved lazily, on the first page request, not at startup.
A bad value lets the process start, answer `/healthz`, and then abort on the first page request.
Until `main` resolves the site settings before it binds the port, check the values before deploying.

## Data update flow

The data is compiled into the binary, and there is no runtime reload. Every data change ships
as a new binary.

1. Update the data in the Astro project (`../src/data/*.json`) with the same tools the static
   site uses: `node scripts/update-data.mjs --write` for USDA composition (review the diff),
   `node scripts/fetch-off.mjs` then `node scripts/build-products.mjs` for Open Food Facts
   products, or edit the JSON by hand for curated rows and category lists.
2. Update the dates in both projects together: `LAST_MODIFIED` and `DATA_RETRIEVED` in
   `../src/config.ts` and in `src/config.rs`, and `DATE_PUBLISHED` when the release date moves.
3. Check which files the server embeds. `src/data.rs` embeds species, safety, countries, retail
   categories and methodology. `src/catalog.rs` embeds Open Food Facts products, curated rows
   and product images. A new data file needs an `include_str!` in one of those modules plus a
   loader and validator in `src/schema.rs`.
4. Rebuild with `cargo build --release --locked`. rustc records `include_str!` inputs, so cargo
   rebuilds the binary when a data file changes.
5. Verify with `bash scripts/ci.sh`, then rebuild the reference (`npm run build` in the Astro
   project) and run the parity oracle. A data change should appear in the diff only where you
   expect it.
6. Deploy the new binary (see [Deploy](#deploy)).

The weekly `update-data.yml` workflow in the Astro project opens a pull request that changes
only `src/data`. Merging that pull request does not update this server. Rebuild and redeploy
after the merge.

## Deploy

1. Gate the commit: `bash scripts/ci.sh`, then the parity oracle against a fresh reference build.
2. Build with `cargo build --release --locked`. The output is `target/release/foodscope`
   (`foodscope.exe` on Windows). The release profile uses `opt-level = "z"`, LTO,
   `codegen-units = 1`, `panic = "abort"` and strips symbols.
3. Copy the single binary to the host. It needs no templates, data or static directory at
   runtime.
4. Run it with the production settings:

   ```bash
   SITE_URL=https://foodscope.xlabrnd.com PRODUCTION=1 PORT=8810 ./foodscope
   ```

5. Serve it over HTTPS. The process speaks plain HTTP on 127.0.0.1 and sends
   `Strict-Transport-Security`, so expose it only through a reverse proxy or tunnel that
   forwards to `127.0.0.1:$PORT`.
6. Check `GET /healthz` (returns `ok`). Stop the process with SIGTERM or Ctrl+C. In-flight
   requests finish first. On Windows only Ctrl+C is handled.

Caching: HTML is sent with `max-age=300`, `/data/*` with `max-age=3600`, and versioned asset
URLs (`?v=...`) with `immutable` for one year.

Example systemd unit on Linux:

```ini
[Unit]
Description=FoodScope server
After=network-online.target

[Service]
ExecStart=/opt/foodscope/foodscope
Environment=SITE_URL=https://foodscope.xlabrnd.com PRODUCTION=1 PORT=8810
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

To roll back, keep the previous binary and swap it back in.
