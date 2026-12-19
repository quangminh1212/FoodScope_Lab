"""Parity oracle: compare every page of a reference static build against a running server.

usage: python -X utf8 parity.py <ref_dist_dir> <base_url> [--only SUBSTR] [--max N] [--json out.json]

For each .html file in the reference build (and each data/*.csv|json), fetch the same path from the
server and compare a normalized token stream:
  - tags with sorted attributes, text with collapsed whitespace
  - hashed asset URLs (/_astro/name.HASH.ext, ?v=...) reduced to their kind (css/js/img name)
  - <link rel=stylesheet> and <script src> are reduced to "STYLESHEET"/"SCRIPT:<stem>"
Prints a summary and, per failing page, the first differing token with context.
"""
import json
import re
import sys
import urllib.request
from html.parser import HTMLParser
from pathlib import Path

ASSET = re.compile(r"/_astro/([A-Za-z0-9_-]+?)\.[A-Za-z0-9_-]{6,}\.(css|js|png|svg|webp|woff2?)")
QUERYV = re.compile(r"\?v=[A-Za-z0-9._-]+")
WS = re.compile(r"\s+")
# Astro bundle stems -> the server's plain script names
SCRIPT_ALIAS = {"base-layout": "base", "index": "product-table"}


def norm_url(v):
    v = ASSET.sub(lambda m: f"/_astro/{m.group(1)}.{m.group(2)}", v)
    return QUERYV.sub("", v)


class Tok(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.out = []
        self.skip = 0

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "link" and (a.get("rel") or "").lower() == "stylesheet":
            self.out.append("<STYLESHEET>")
            return
        if tag == "script" and a.get("src"):
            stem = Path(norm_url(a["src"]).split("?")[0]).name.split(".")[0]
            stem = SCRIPT_ALIAS.get(stem, stem)
            self.out.append(f"<SCRIPT:{stem}>")
            self.skip += 1
            return
        if tag == "script" or tag == "style":
            self.skip += 1
        parts = []
        for k, val in sorted(attrs, key=lambda kv: kv[0]):
            if val is None:
                parts.append(k)
                continue
            if k in ("href", "src", "content", "srcset", "action", "poster"):
                val = norm_url(val)
            if k == "class":
                val = " ".join(sorted(c for c in val.split() if not c.startswith("astro-")))
                if not val:
                    continue
            if k.startswith("data-astro"):
                continue
            parts.append(f'{k}="{WS.sub(" ", val).strip()}"')
        self.out.append(f"<{tag}{(' ' + ' '.join(parts)) if parts else ''}>")

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)

    def handle_endtag(self, tag):
        if tag in ("script", "style") and self.skip:
            self.skip -= 1
            if tag == "script":
                return
        if tag in ("link", "meta", "img", "br", "hr", "input", "source"):
            return
        self.out.append(f"</{tag}>")

    def handle_data(self, data):
        if self.skip:
            t = WS.sub(" ", data).strip()
            if t:
                self.out.append(f"[inline:{len(t)}]")
            return
        t = WS.sub(" ", data).strip()
        if t:
            self.out.append(t)


def tokens(html):
    p = Tok()
    p.feed(html)
    # merge adjacent text tokens so whitespace-only differences in splitting vanish
    merged = []
    for t in p.out:
        if merged and not t.startswith("<") and not merged[-1].startswith("<"):
            merged[-1] += " " + t
        else:
            merged.append(t)
    return merged


def fetch(url):
    try:
        with urllib.request.urlopen(url, timeout=15) as r:
            return r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")
    except Exception as e:  # noqa: BLE001
        return 0, str(e)


def main():
    args = sys.argv[1:]
    ref = Path(args[0])
    base = args[1].rstrip("/")
    only = args[args.index("--only") + 1] if "--only" in args else None
    maxn = int(args[args.index("--max") + 1]) if "--max" in args else 10**9
    jout = args[args.index("--json") + 1] if "--json" in args else None
    pages = []
    for f in sorted(ref.rglob("*")):
        if not f.is_file():
            continue
        rel = f.relative_to(ref).as_posix()
        if rel.endswith(".html"):
            if rel == "404.html":
                path = "/this-page-does-not-exist/"
            elif rel.endswith("index.html"):
                path = "/" + rel[: -len("index.html")]
            else:
                path = "/" + rel
        elif rel.startswith(("data/", "search-index/")) or rel in ("sitemap.xml", "robots.txt", "sitemap-index.xml"):
            path = "/" + rel
        else:
            continue
        if only and only not in path:
            continue
        pages.append((path, f))
    pages = pages[:maxn]
    fails = []
    for path, f in pages:
        want_raw = f.read_text(encoding="utf-8", errors="replace")
        status, got_raw = fetch(base + path)
        want_status = 404 if f.name == "404.html" else 200
        if status != want_status:
            fails.append({"path": path, "why": f"status {status} != {want_status}", "ctx": got_raw[:200]})
            continue
        if f.suffix == ".html":
            w, g = tokens(want_raw), tokens(got_raw)
        else:
            w = [l.strip() for l in want_raw.strip().splitlines()]
            g = [l.strip() for l in got_raw.strip().splitlines()]
            if f.suffix == ".json":
                try:
                    if json.loads(want_raw) == json.loads(got_raw):
                        continue
                except Exception:  # noqa: BLE001
                    pass
        if w == g:
            continue
        i = next((k for k in range(min(len(w), len(g))) if w[k] != g[k]), min(len(w), len(g)))
        fails.append({
            "path": path,
            "why": f"token {i}/{len(w)} (got {len(g)})",
            "want": w[max(0, i - 3): i + 4],
            "got": g[max(0, i - 3): i + 4],
        })
    print(f"checked {len(pages)} pages, {len(pages) - len(fails)} identical, {len(fails)} differ")
    for x in fails[:40]:
        print("\n==", x["path"], "--", x["why"])
        if "want" in x:
            print("  want:", x["want"])
            print("  got: ", x["got"])
        else:
            print("  ", x.get("ctx", ""))
    if jout:
        Path(jout).write_text(json.dumps(fails, ensure_ascii=False, indent=1), encoding="utf-8")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
