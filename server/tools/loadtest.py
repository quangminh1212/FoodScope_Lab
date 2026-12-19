#!/usr/bin/env python3
"""Mixed-path HTTP/1.1 load test for the FoodScope server. Standard library only.

usage: python -X utf8 tools/loadtest.py BASE_URL [--seconds 20] [--warmup 2] [--conns 64]
                                        [--procs 4] [--out result.json]

Paths come from the server's own /sitemap.xml plus the static and feed URLs, so the mix follows
the site. Each connection is keep-alive and sends a random Accept-Encoding. Some requests repeat
the ETag last seen for the same path and encoding, as a browser revalidating its cache would
(a server without ETags answers 200 to those). Reports req/s, p50/p90/p99/max latency, the status
histogram and the client's own CPU time, which shows whether the client was the bottleneck.

Requests are split over --procs worker processes, each running --conns / --procs connections.
"""
import argparse
import asyncio
import json
import multiprocessing as mp
import random
import re
import sys
import time
import urllib.request
from urllib.parse import urlsplit

ACCEPT_ENCODINGS = [
    ("gzip, deflate, br", 0.8),
    ("gzip", 0.1),
    ("identity", 0.1),
]
REVALIDATE_PROBABILITY = 0.3
LOC = re.compile(r"<loc>([^<]+)</loc>")
VERSIONED = re.compile(r"(/[A-Za-z0-9_./-]+\.(?:css|js|png))\?v=([0-9a-f]{8})")


def build_mix(base):
    """Weighted path groups: localized pages, product pages, assets, feeds and 404 probes."""
    sitemap = urllib.request.urlopen(base + "/sitemap.xml", timeout=10).read().decode("utf-8")
    locs = [urlsplit(u).path for u in LOC.findall(sitemap)]
    products = [p for p in locs if "/products/" in p and p.count("/") >= 4]
    pages = [p for p in locs if p not in products]
    home = urllib.request.urlopen(base + "/en/", timeout=10).read().decode("utf-8")
    assets = sorted({f"{path}?v={ver}" for path, ver in VERSIONED.findall(home)})
    assets += ["/logo.png", "/favicon.svg", "/manifest.webmanifest"]
    feeds = [
        "/robots.txt",
        "/sitemap.xml",
        "/search-index/en.json",
        "/search-index/vi.json",
        "/data/foodscope-products-2026.csv",
        "/data/foodscope-products-2026.json",
        "/data/retail-food-categories-vn.json",
    ]
    groups = [
        (products, 0.60),
        (pages, 0.20),
        (assets, 0.10),
        (feeds, 0.08),
        (["/en/no-such-page/", "/vi/products/no-such-code/"], 0.02),
    ]
    groups = [(paths, w) for paths, w in groups if paths]
    if not groups:
        raise SystemExit("no paths found")
    return groups, len(products), len(pages), len(assets)


def pick(rng, groups):
    paths = rng.choices([g[0] for g in groups], weights=[g[1] for g in groups])[0]
    return rng.choice(paths)


def pick_encoding(rng):
    return rng.choices([e[0] for e in ACCEPT_ENCODINGS], weights=[e[1] for e in ACCEPT_ENCODINGS])[0]


async def read_chunked(reader):
    total = 0
    while True:
        size_line = await reader.readuntil(b"\r\n")
        size = int(size_line.split(b";")[0].strip(), 16)
        if size == 0:
            while (await reader.readuntil(b"\r\n")) != b"\r\n":
                pass
            return total
        await reader.readexactly(size)
        await reader.readexactly(2)
        total += size


async def worker_conn(host, port, groups, deadline, rng, samples, state):
    etags = {}
    reader = writer = None
    while time.monotonic() < deadline:
        if writer is None:
            reader, writer = await asyncio.open_connection(host, port)
        path = pick(rng, groups)
        encoding = pick_encoding(rng)
        key = (path, encoding)
        inm = ""
        if key in etags and rng.random() < REVALIDATE_PROBABILITY:
            inm = f"If-None-Match: {etags[key]}\r\n"
        request = (
            f"GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: foodscope-loadtest/1\r\n"
            f"Accept: text/html,*/*;q=0.8\r\nAccept-Encoding: {encoding}\r\n{inm}Connection: keep-alive\r\n\r\n"
        ).encode("ascii")
        started = time.perf_counter()
        try:
            writer.write(request)
            await writer.drain()
            head = await reader.readuntil(b"\r\n\r\n")
            lines = head.decode("latin-1").split("\r\n")
            status = int(lines[0].split(" ")[1])
            headers = {}
            for line in lines[1:]:
                if ":" in line:
                    k, v = line.split(":", 1)
                    headers[k.strip().lower()] = v.strip()
            if status in (204, 304):
                size = 0
            elif "content-length" in headers:
                size = len(await reader.readexactly(int(headers["content-length"])))
            elif "chunked" in headers.get("transfer-encoding", "").lower():
                size = await read_chunked(reader)
            else:
                raise ConnectionError("response without a body length")
        except (ConnectionError, asyncio.IncompleteReadError, OSError, ValueError):
            state["errors"] += 1
            writer.close()
            writer = None
            continue
        elapsed = time.perf_counter() - started
        if "etag" in headers and status == 200:
            etags[key] = headers["etag"]
        if headers.get("connection", "").lower() == "close":
            writer.close()
            writer = None
        samples.append(elapsed)
        state["status"][str(status)] = state["status"].get(str(status), 0) + 1
        state["bytes"] += size
    if writer is not None:
        writer.close()


async def run_connections(host, port, groups, conns, seconds, seed, warmup):
    rng0 = random.Random(seed)
    samples, state = [], {"errors": 0, "status": {}, "bytes": 0}
    start = time.monotonic()
    warm_end = start + warmup
    deadline = warm_end + seconds
    tasks = [
        asyncio.create_task(worker_conn(host, port, groups, deadline, random.Random(rng0.random()), samples, state))
        for _ in range(conns)
    ]
    # Warmup samples are dropped: the first `warmup` seconds only fill caches and connections.
    while time.monotonic() < warm_end:
        await asyncio.sleep(0.05)
    samples.clear()
    state["status"].clear()
    state["bytes"] = 0
    state["errors"] = 0
    measured_start = time.monotonic()
    await asyncio.gather(*tasks)
    return samples, state, time.monotonic() - measured_start


def worker_main(args, conns, seed, queue):
    parsed = urlsplit(args["base"])
    groups = args["groups"]
    cpu0 = time.process_time()
    samples, state, wall = asyncio.run(
        run_connections(parsed.hostname, parsed.port or 80, groups, conns, args["seconds"], seed, args["warmup"])
    )
    queue.put({"samples": samples, "state": state, "wall": wall, "cpu": time.process_time() - cpu0})


def percentile(sorted_values, q):
    if not sorted_values:
        return 0.0
    index = min(len(sorted_values) - 1, max(0, round(q * (len(sorted_values) - 1))))
    return sorted_values[index]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("base", help="base URL, e.g. http://127.0.0.1:8810")
    ap.add_argument("--seconds", type=float, default=20.0)
    ap.add_argument("--warmup", type=float, default=2.0)
    ap.add_argument("--conns", type=int, default=64)
    ap.add_argument("--procs", type=int, default=4)
    ap.add_argument("--seed", type=int, default=7)
    ap.add_argument("--out", help="also write the JSON result to this file")
    args = ap.parse_args()

    groups, n_products, n_pages, n_assets = build_mix(args.base.rstrip("/"))
    procs = max(1, min(args.procs, args.conns))
    per_proc = [args.conns // procs + (1 if i < args.conns % procs else 0) for i in range(procs)]
    ctx = mp.get_context("spawn")
    queue = ctx.Queue()
    shared = {"base": args.base.rstrip("/"), "groups": groups, "seconds": args.seconds, "warmup": args.warmup}
    workers = [
        ctx.Process(target=worker_main, args=(shared, per_proc[i], args.seed + i, queue)) for i in range(procs)
    ]
    for w in workers:
        w.start()
    results = [queue.get() for _ in workers]
    for w in workers:
        w.join()

    samples = sorted(s for r in results for s in r["samples"])
    status, errors, size = {}, 0, 0
    for r in results:
        errors += r["state"]["errors"]
        size += r["state"]["bytes"]
        for code, n in r["state"]["status"].items():
            status[code] = status.get(code, 0) + n
    wall = max(r["wall"] for r in results)
    report = {
        "base": args.base,
        "connections": args.conns,
        "client_processes": procs,
        "seconds": args.seconds,
        "requests": len(samples),
        "requests_per_second": round(len(samples) / wall, 1) if wall else 0,
        "p50_ms": round(percentile(samples, 0.50) * 1000, 3),
        "p90_ms": round(percentile(samples, 0.90) * 1000, 3),
        "p99_ms": round(percentile(samples, 0.99) * 1000, 3),
        "max_ms": round((samples[-1] if samples else 0) * 1000, 3),
        "errors": errors,
        "status": dict(sorted(status.items())),
        "body_mb": round(size / 1e6, 2),
        "client_cpu_seconds": round(sum(r["cpu"] for r in results), 2),
        "mix": {"products": n_products, "pages": n_pages, "assets": n_assets},
    }
    text = json.dumps(report, indent=2)
    print(text)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as fh:
            fh.write(text + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
