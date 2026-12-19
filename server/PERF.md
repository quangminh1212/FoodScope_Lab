# FoodScope server performance

Date: 2026-12-19. Build: `cargo build --release` (opt-level z, LTO, strip, panic abort), Windows 11, 8 logical cores.

## What changed

Every response the server can give is rendered once at startup, through the real router, and kept in memory in three forms: identity, gzip and brotli. Each form has a strong ETag (`"<hash>"`, `"<hash>-gzip"`, `"<hash>-br"`). A request is a hash lookup, an Accept-Encoding choice (br, then gzip, then identity, honouring `q=0`), and a 304 when If-None-Match already names that representation.

- `src/prerender.rs`: the cache, the build (1272 responses: `/`, both languages' neutral pages, feeds, `/healthz`, every asset at its plain and `?v=` paths, and one 404 probe), parallel compression (one worker per core), the serve middleware and unit tests.
- `src/lib.rs`: `pub mod prerender;` and `app_with_cache(cache)`. The cache sits inside the existing `secure_with` layers, so cached replies keep the request limits, the path guard and the security headers.
- `src/main.rs`: builds the cache before binding the port, exits with status 1 if any route answers unexpectedly, and prints one summary line.
- `Cargo.toml`: adds `brotli = "9.1.6"` and `flate2 = "1.1.11"` (both already in the lock file through tower-http), moves `tower` (util) to `[dependencies]`, and sets `opt-level = 3` for the `brotli` and `miniz_oxide` packages only, because they run over about 24 MB at every start.

Boot compression settings (`prerender::BOOT`): gzip level 9, brotli quality 5, brotli window 2^20.

## Results

Load test: `tools/loadtest.py`, 20 s measured after a 2 s warmup, 64 keep-alive connections across 4 client processes, mixed paths (products 60%, other pages 20%, assets 10%, feeds 8%, 404 probes 2%), random Accept-Encoding, 30% of requests send If-None-Match.

| | Before (render per request) | After (pre-rendered) |
|---|---|---|
| Startup, process start to /healthz 200 | 820 ms | 767 ms (pre-render 443 ms) |
| Requests per second | 634.2 | 17,151.6 |
| p50 latency | 92.85 ms | 3.44 ms |
| p90 latency | 148.3 ms | 4.96 ms |
| p99 latency | 269.2 ms | 8.31 ms |
| max latency | 501.9 ms | 29.4 ms |
| Requests / errors | 12,802 / 0 | 342,831 / 0 |
| Status counts | 200: 12,525, 404: 277 | 200: 262,680, 304: 73,226, 404: 6,925 |
| RSS idle after start | 11.1 MB | 48.0 MB |
| RSS after load test | 12.8 MB | 46.5 MB |
| Release binary (bytes) | 3,259,904 | 3,356,672 (+96,768, +3.0%) |

RSS is `tasklist` "Mem Usage". The after figure is mostly the stored bodies: identity 16.53 MB, gzip 4.00 MB, brotli 3.68 MB, for 1272 responses.

The before run was against the server as it stood before this change. The "body" totals are not comparable across runs, because the client sends a random Accept-Encoding and the two servers compress different shares of responses.

## Compression tuning (startup budget 2 s)

Measured with the release build on this machine. "Pre-render" is the time from the start of the build to the stored cache. It includes rendering (about 120 to 145 ms, unaffected by these settings) and compression.

| Setting | Compression | Pre-render total | /healthz ready | brotli stored |
|---|---|---|---|---|
| brotli 9, gzip 9, brotli crate at opt-level z | not split | 1983 ms | 2281 ms | about 3.7 MB |
| brotli 9, gzip 9, brotli and miniz_oxide at opt-level 3 | 1568 ms | 1713 ms | 2267 ms | 3.7 MB |
| brotli 5, gzip 6 | 308 ms | about 450 ms | 703 ms | about 3.7 MB |
| brotli 7, gzip 9 | 930 ms | 1049 ms | 1201 ms | 3.66 MB |
| **brotli 5, gzip 9 (shipped)** | **322 ms** | **443 ms** | **767 ms** | **3.68 MB** |

Brotli quality 9 would exceed the 2 s budget. Quality 5 keeps the brotli output within about 1% of quality 7. Compression runs on as many threads as the machine has, so on a machine with fewer cores the compression time grows roughly in proportion to the core count. The 2 s budget was measured here with 8 cores.

## Verification

- `cargo test --no-fail-fast`: 118 library tests and 29 integration tests pass. The new prerender tests check negotiation, If-None-Match, the version parameter, and an end-to-end comparison of cached responses against the router (identity bodies and headers, gzip and brotli round-trip decodes, 304 with an empty body, the cached 404 with its security headers, and the 308 for `/en`).
- `cargo clippy --all-targets -- -D warnings`: no warnings.
- Parity against the Astro reference build: 1243 pages checked, 1243 identical, 0 different.
- Live checks on the release binary: `Accept-Encoding: br` returns `Content-Encoding: br`, an `-br` ETag, `Vary: accept-encoding` and the CSP header. `If-None-Match` returns 304 with no body. An unknown path returns 404. `/en` returns 308 to `/en/`. HEAD returns 200.
- Window check (Windows): the server has no top-level window (`MainWindowHandle` is 0). It has one `conhost.exe` child, which Windows creates for any console program. It was launched with `CREATE_NO_WINDOW`, and no visible top-level window was found for it.

## Limits of these numbers

- The load generator is a Python asyncio client on the same machine, so it shares CPU with the server. The server runs a single-threaded tokio runtime (`current_thread`), which is the likely bottleneck at about 17k req/s. Server CPU use was not measured.
- Figures are for one run per configuration on loopback. Rerun `tools/loadtest.py` to check variance.

## Reproduce

```
cd server
cargo build --release
PORT=8832 target/release/foodscope.exe          # prints the pre-render summary
python -X utf8 tools/loadtest.py http://127.0.0.1:8832 --seconds 20 --warmup 2 --conns 64 --procs 4
```
