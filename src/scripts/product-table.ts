/**
 * Sort and group filter for the packaged-food table. Missing numbers sort last.
 * The server-rendered order is by name and stays usable without this script.
 */
type Dir = 'ascending' | 'descending';

const table = document.querySelector<HTMLTableElement>('table[data-sortable="true"]');
const form = document.querySelector<HTMLFormElement>('#product-filters');
const status = document.querySelector<HTMLElement>('#product-status');
const noJs = document.querySelector<HTMLElement>('#product-nojs');

if (table) {
  const tbody = table.tBodies[0] as HTMLTableSectionElement;
  const headers = Array.from(table.tHead?.rows[0]?.cells ?? []) as HTMLTableCellElement[];
  const rows = Array.from(tbody.rows);
  const total = rows.length;
  const lang = document.documentElement.lang === 'vi' ? 'vi' : 'en';
  const collator = new Intl.Collator(lang === 'vi' ? 'vi' : 'en', { sensitivity: 'base' });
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
      if (va === '' && vb !== '') return 1;
      if (vb === '' && va !== '') return -1;
      if (va === '' && vb === '') return 0;
      const cmp = numeric ? Number(va) - Number(vb) : collator.compare(va, vb);
      return dir === 'ascending' ? cmp : -cmp;
    });
    tbody.append(...sorted);
    headers.forEach((header, i) => {
      if (i === index) header.setAttribute('aria-sort', dir);
      else header.removeAttribute('aria-sort');
    });
  }

  headers.forEach((th, index) => {
    const label = th.textContent?.trim() ?? '';
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'sort-btn';
    btn.append(...Array.from(th.childNodes));
    th.append(btn);
    btn.addEventListener('click', () => {
      const current = th.getAttribute('aria-sort');
      const numeric = th.classList.contains('num');
      const dir: Dir =
        current === 'descending' ? 'ascending' : current === 'ascending' ? 'descending' : numeric ? 'descending' : 'ascending';
      sortBy(index, dir);
      writeUrl();
      announce(`${label}: ${dir === 'ascending' ? labels.asc : labels.desc}`);
    });
  });

  function shownCount(): number {
    return rows.filter((row) => !row.hidden).length;
  }

  function applyFilter(): void {
    const group = form ? String(new FormData(form).get('group') ?? '') : '';
    for (const row of rows) row.hidden = Boolean(group) && row.dataset.group !== group;
  }

  function announce(extra?: string): void {
    if (!status) return;
    const msg = statusTemplate.replace('{n}', String(shownCount())).replace('{total}', String(total));
    status.textContent = extra ? `${msg}. ${extra}` : msg;
  }

  function writeUrl(): void {
    const url = new URL(window.location.href);
    url.search = '';
    const group = form ? String(new FormData(form).get('group') ?? '') : '';
    if (group) url.searchParams.set('group', group);
    const sorted = headers.find((header) => header.hasAttribute('aria-sort'));
    if (sorted) {
      url.searchParams.set('sort', sorted.dataset.key ?? '');
      url.searchParams.set('dir', sorted.getAttribute('aria-sort') === 'ascending' ? 'asc' : 'desc');
    }
    window.history.replaceState(null, '', url);
  }

  function readUrl(): void {
    const params = new URLSearchParams(window.location.search);
    if (form) {
      const select = form.elements.namedItem('group');
      const group = params.get('group');
      if (select instanceof HTMLSelectElement && group && Array.from(select.options).some((o) => o.value === group)) {
        select.value = group;
      }
    }
    const key = params.get('sort');
    const index = headers.findIndex((header) => header.dataset.key === key);
    if (index >= 0) sortBy(index, params.get('dir') === 'asc' ? 'ascending' : 'descending');
  }

  if (form) {
    form.hidden = false;
    const onChange = () => {
      applyFilter();
      writeUrl();
      announce();
    };
    form.addEventListener('change', onChange);
    form.addEventListener('reset', () => window.setTimeout(onChange, 0));
    form.addEventListener('submit', (event) => {
      event.preventDefault();
      onChange();
    });
  }
  if (noJs) noJs.hidden = true;
  readUrl();
  applyFilter();
  announce();
}

export {};
