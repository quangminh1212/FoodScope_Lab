/**
 * Compare up to four packaged foods. Names come from the datalist. Nutrient
 * values are loaded from the public JSON file. The table is built with DOM
 * APIs only.
 */
interface Row {
  code: string;
  name: string;
  name_vi: string | null;
  brands: string | null;
  image_url: string | null;
  nutriments: Record<string, number | null>;
}

const form = document.querySelector<HTMLFormElement>('#compare-form');
const input = document.querySelector<HTMLInputElement>('#compare-q');
const statusEl = document.querySelector<HTMLElement>('#compare-status');
const mount = document.querySelector<HTMLElement>('#compare-mount');
const noJs = document.querySelector<HTMLElement>('#compare-nojs');
const list = document.querySelector<HTMLDataListElement>('#compare-names');

if (form && input && statusEl && mount && list) {
  const formEl = form;
  const inputEl = input;
  const statusNode = statusEl;
  const host = mount;
  const limit = 4;
  const lang = formEl.dataset.lang === 'vi' ? 'vi' : 'en';
  const labels = JSON.parse(formEl.dataset.labels ?? '{}') as Record<string, string>;
  const keys = Object.keys(labels);
  const selected: string[] = [];
  let rows: Row[] = [];

  const fold = (s: string) =>
    s
      .normalize('NFD')
      .replace(/[̀-ͯ]/g, '')
      .replace(/đ/g, 'd')
      .replace(/Đ/g, 'D')
      .toLowerCase();

  const titleOf = (row: Row) => (lang === 'vi' && row.name_vi ? row.name_vi : row.name);

  function findRow(query: string): Row | undefined {
    const q = fold(query.trim());
    if (!q) return undefined;
    return (
      rows.find((row) => fold(row.code) === q) ??
      rows.find((row) => fold(titleOf(row)) === q) ??
      rows.find((row) => fold(`${titleOf(row)} ${row.brands ?? ''} ${row.code}`).includes(q))
    );
  }

  function writeUrl(): void {
    const url = new URL(window.location.href);
    url.search = '';
    for (const code of selected) url.searchParams.append('p', code);
    history.replaceState(null, '', url);
  }

  function render(): void {
    host.replaceChildren();
    const picked = selected
      .map((code) => rows.find((row) => row.code === code))
      .filter((row): row is Row => Boolean(row));
    statusNode.textContent = (formEl.dataset.selected ?? '{n}').replace('{n}', String(picked.length));
    if (!picked.length) return;
    const wrap = document.createElement('div');
    wrap.className = 'table-scroll';
    wrap.tabIndex = 0;
    const table = document.createElement('table');
    const caption = document.createElement('caption');
    caption.textContent = formEl.dataset.caption ?? '';
    const thead = document.createElement('thead');
    const head = document.createElement('tr');
    const corner = document.createElement('th');
    corner.scope = 'col';
    corner.textContent = formEl.dataset.attribute ?? '';
    head.append(corner);
    for (const row of picked) {
      const th = document.createElement('th');
      th.scope = 'col';
      if (row.image_url) {
        const img = document.createElement('img');
        img.className = 'thumb';
        img.src = row.image_url;
        img.alt = '';
        img.width = 48;
        img.height = 48;
        img.decoding = 'async';
        th.append(img);
      }
      const a = document.createElement('a');
      a.href = `${formEl.dataset.base ?? ''}${row.code}/`;
      a.textContent = titleOf(row);
      th.append(a);
      head.append(th);
    }
    thead.append(head);
    const tbody = document.createElement('tbody');
    for (const key of keys) {
      const tr = document.createElement('tr');
      const th = document.createElement('th');
      th.scope = 'row';
      th.textContent = labels[key] ?? key;
      tr.append(th);
      for (const row of picked) {
        const td = document.createElement('td');
        td.className = 'num';
        const value = row.nutriments[key];
        td.textContent = value == null ? '—' : String(value);
        tr.append(td);
      }
      tbody.append(tr);
    }
    table.append(caption, thead, tbody);
    wrap.append(table);
    host.append(wrap);
  }

  function add(query: string): void {
    const row = findRow(query);
    if (!row) {
      statusNode.textContent = formEl.dataset.missing ?? '';
      return;
    }
    if (selected.includes(row.code)) return;
    if (selected.length >= limit) {
      statusNode.textContent = formEl.dataset.limit ?? '';
      return;
    }
    selected.push(row.code);
    inputEl.value = '';
    writeUrl();
    render();
  }

  formEl.hidden = false;
  if (noJs) noJs.hidden = true;
  formEl.addEventListener('submit', (event) => {
    event.preventDefault();
    add(inputEl.value);
  });
  document.querySelector('#compare-clear')?.addEventListener('click', () => {
    selected.splice(0, selected.length);
    writeUrl();
    render();
  });

  const dataUrl = formEl.dataset.data ?? '';
  void fetch(dataUrl)
    .then((response) => response.json())
    .then((payload: { records?: Array<Row & Record<string, unknown>> }) => {
      rows = (payload.records ?? []).map((row) => {
        const nutriments: Record<string, number | null> = {};
        for (const key of keys) nutriments[key] = typeof row[key] === 'number' ? (row[key] as number) : null;
        return {
          code: row.code,
          name: row.name,
          name_vi: row.name_vi,
          brands: row.brands,
          image_url: typeof row.image_url === 'string' ? row.image_url : null,
          nutriments,
        };
      });
      const wanted = new URLSearchParams(location.search).getAll('p').slice(0, limit);
      for (const code of wanted) if (rows.some((row) => row.code === code)) selected.push(code);
      render();
    })
    .catch(() => {
      statusNode.textContent = formEl.dataset.missing ?? '';
    });
}

export {};
