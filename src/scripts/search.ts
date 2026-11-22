/**
 * Search page enhancement. Loads the per-language JSON index once, filters on
 * every input event (accent-insensitive, all terms must match) and writes the
 * result list with DOM APIs only (no innerHTML). The query is mirrored in ?q=.
 */
interface Entry {
  k: string;
  t: string;
  x: string;
  u: string;
  i?: string;
}

const form = document.querySelector<HTMLFormElement>('#search-form');
const input = document.querySelector<HTMLInputElement>('#search-q');
const list = document.querySelector<HTMLUListElement>('#search-results');
const statusEl = document.querySelector<HTMLElement>('#search-status');

const fold = (s: string): string =>
  s
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D')
    .toLowerCase();

if (form && input && list && statusEl) {
  let index: Promise<{ entry: Entry; hay: string }[]> | undefined;
  const load = () =>
    (index ??= fetch(form.dataset.index ?? '')
      .then((r) => r.json() as Promise<Entry[]>)
      .then((all) => all.map((entry) => ({ entry, hay: fold(`${entry.t} ${entry.x}`) }))));

  async function run(): Promise<void> {
    const q = input!.value.trim();
    list!.replaceChildren();
    const terms = fold(q).split(/\s+/).filter(Boolean);
    const url = new URL(location.href);
    if (q) url.searchParams.set('q', q);
    else url.searchParams.delete('q');
    history.replaceState(null, '', url);
    if (!terms.length) {
      statusEl!.textContent = '';
      return;
    }
    const hits = (await load()).filter(({ hay }) => terms.every((w) => hay.includes(w))).slice(0, 50);
    for (const { entry } of hits) {
      const li = document.createElement('li');
      li.className = 'search-hit';
      if (entry.i) {
        const img = document.createElement('img');
        img.className = 'thumb';
        img.src = entry.i;
        img.alt = '';
        img.width = 40;
        img.height = 40;
        img.loading = 'lazy';
        img.decoding = 'async';
        li.append(img);
      }
      const a = document.createElement('a');
      a.href = entry.u;
      a.textContent = entry.t;
      li.append(a, ` (${entry.k})`);
      list!.append(li);
    }
    const tpl = hits.length ? (form!.dataset.results ?? '') : (form!.dataset.none ?? '');
    statusEl!.textContent = tpl.replace('{n}', String(hits.length)).replace('{q}', q);
  }

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    void run();
  });
  input.addEventListener('input', () => void run());
  const initial = new URLSearchParams(location.search).get('q');
  if (initial) {
    input.value = initial;
    void run();
  }
}
