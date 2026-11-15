/**
 * Progressive enhancement for the server-rendered fish table: converts column
 * headers to sort buttons (aria-sort on the <th>), wires the filter form,
 * mirrors state in the URL (?sort=, ?dir=, filters) and announces results.
 */
type Dir = 'ascending' | 'descending';

const table = document.querySelector<HTMLTableElement>('table[data-sortable="true"]');
const form = document.querySelector<HTMLFormElement>('#fish-filters');
const status = document.querySelector<HTMLElement>('#fish-status');
const noJs = document.querySelector<HTMLElement>('#fish-nojs');

if (table) {
  const tbody = table.tBodies[0] as HTMLTableSectionElement;
  const headers = Array.from(table.tHead?.rows[0]?.cells ?? []) as HTMLTableCellElement[];
  const rows = Array.from(tbody.rows);
  const total = rows.length;
  const lang = document.documentElement.lang === 'vi' ? 'vi' : 'en';
  const collator = new Intl.Collator(lang === 'vi' ? 'vi' : 'en', { sensitivity: 'base' });
  const filterKeys = ['country', 'water', 'production', 'form', 'grade'] as const;

  const statusTemplate = status?.dataset.template ?? '{n} / {total}';
  const labels = { asc: table.dataset.sortedAsc ?? 'ascending', desc: table.dataset.sortedDesc ?? 'descending' };

  function cellValue(row: HTMLTableRowElement, index: number): string {
    return row.cells[index]?.getAttribute('data-sort') ?? '';
  }

  function sortBy(index: number, dir: Dir): void {
    const numeric = headers[index]?.classList.contains('num') ?? false;
    const sorted = [...rows].sort((a, b) => {
      const va = cellValue(a, index);
      const vb = cellValue(b, index);
      // Missing values always sort last, whatever the direction.
      if (va === '' && vb !== '') return 1;
      if (vb === '' && va !== '') return -1;
      if (va === '' && vb === '') return 0;
      const cmp = numeric ? Number(va) - Number(vb) : collator.compare(va, vb);
      return dir === 'ascending' ? cmp : -cmp;
    });
    tbody.append(...sorted);
    headers.forEach((h, i) => {
      if (i === index) h.setAttribute('aria-sort', dir);
      else h.removeAttribute('aria-sort');
    });
  }

  headers.forEach((th, index) => {
    const label = th.textContent?.trim() ?? '';
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'sort-btn';
    // Move the header's nodes (including any <abbr>) into the button.
    btn.append(...Array.from(th.childNodes));
    th.append(btn);
    btn.addEventListener('click', () => {
      const current = th.getAttribute('aria-sort');
      const numeric = th.classList.contains('num');
      const dir: Dir = current === 'descending' ? 'ascending' : current === 'ascending' ? 'descending' : numeric ? 'descending' : 'ascending';
      sortBy(index, dir);
      writeUrl();
      announce(`${label}: ${dir === 'ascending' ? labels.asc : labels.desc}`);
    });
  });

  function applyFilters(): number {
    const data = form ? new FormData(form) : new FormData();
    let shown = 0;
    for (const row of rows) {
      let ok = true;
      for (const k of filterKeys) {
        const v = String(data.get(k) ?? '');
        if (!v) continue;
        const rv = row.dataset[k] ?? '';
        if (k === 'country' ? !rv.split(' ').includes(v) : rv !== v) ok = false;
      }
      row.hidden = !ok;
      if (ok) shown++;
    }
    return shown;
  }

  function announce(extra?: string): void {
    if (!status) return;
    const shown = rows.filter((r) => !r.hidden).length;
    const msg = statusTemplate.replace('{n}', String(shown)).replace('{total}', String(total));
    status.textContent = extra ? `${msg}. ${extra}` : msg;
  }

  function writeUrl(): void {
    const url = new URL(window.location.href);
    url.search = '';
    if (form) {
      const data = new FormData(form);
      for (const k of filterKeys) {
        const v = String(data.get(k) ?? '');
        if (v) url.searchParams.set(k, v);
      }
    }
    const sorted = headers.find((h) => h.hasAttribute('aria-sort'));
    if (sorted && !(sorted.dataset.key === 'score' && sorted.getAttribute('aria-sort') === 'descending')) {
      url.searchParams.set('sort', sorted.dataset.key ?? '');
      url.searchParams.set('dir', sorted.getAttribute('aria-sort') === 'ascending' ? 'asc' : 'desc');
    }
    window.history.replaceState(null, '', url);
  }

  function readUrl(): void {
    const params = new URLSearchParams(window.location.search);
    if (form) {
      for (const k of filterKeys) {
        const el = form.elements.namedItem(k);
        const v = params.get(k);
        if (el instanceof HTMLSelectElement && v && Array.from(el.options).some((o) => o.value === v)) el.value = v;
      }
    }
    const key = params.get('sort');
    const idx = headers.findIndex((h) => h.dataset.key === key);
    if (idx >= 0) sortBy(idx, params.get('dir') === 'asc' ? 'ascending' : 'descending');
  }

  if (form) {
    form.hidden = false;
    form.addEventListener('change', () => {
      applyFilters();
      writeUrl();
      announce();
    });
    form.addEventListener('reset', () => {
      window.setTimeout(() => {
        applyFilters();
        writeUrl();
        announce();
      }, 0);
    });
    form.addEventListener('submit', (e) => {
      e.preventDefault();
      applyFilters();
      writeUrl();
      announce();
    });
  }
  if (noJs) noJs.hidden = true;
  readUrl();
  applyFilters();
  announce();
}

export {};
