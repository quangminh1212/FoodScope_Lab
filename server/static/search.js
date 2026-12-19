// Search page enhancement. Loads the per-language JSON index once, filters on every input event
// (accent-insensitive, all terms must match) and writes the result list with DOM APIs only (no
// innerHTML). The query is mirrored in ?q=.
(() => {
  const form = document.querySelector('#search-form');
  const input = document.querySelector('#search-q');
  const list = document.querySelector('#search-results');
  const statusEl = document.querySelector('#search-status');
  if (!form || !input || !list || !statusEl) return;

  const fold = (s) =>
    s
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/đ/g, 'd')
      .replace(/Đ/g, 'D')
      .toLowerCase();

  let index;
  const load = () => {
    if (!index) {
      index = fetch(form.dataset.index || '')
        .then((r) => r.json())
        .then((all) => all.map((entry) => ({ entry, hay: fold(`${entry.t} ${entry.x}`) })));
    }
    return index;
  };

  async function run() {
    const q = input.value.trim();
    list.replaceChildren();
    const terms = fold(q).split(/\s+/).filter(Boolean);
    const url = new URL(location.href);
    if (q) url.searchParams.set('q', q);
    else url.searchParams.delete('q');
    history.replaceState(null, '', url);
    if (!terms.length) {
      statusEl.textContent = '';
      return;
    }
    const hits = (await load())
      .filter(({ hay }) => terms.every((w) => hay.includes(w)))
      .slice(0, 50);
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
      list.append(li);
    }
    const tpl = hits.length ? form.dataset.results || '' : form.dataset.none || '';
    statusEl.textContent = tpl.replace('{n}', String(hits.length)).replace('{q}', q);
  }

  form.addEventListener('submit', (e) => {
    e.preventDefault();
    run();
  });
  input.addEventListener('input', () => run());
  const initial = new URLSearchParams(location.search).get('q');
  if (initial) {
    input.value = initial;
    run();
  }
})();
