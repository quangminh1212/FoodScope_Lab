// Compare up to four packaged foods. Names come from the datalist. Nutrient values are loaded
// from the public JSON file. The table is built with DOM APIs only (no innerHTML).
(() => {
  const form = document.querySelector('#compare-form');
  const input = document.querySelector('#compare-q');
  const statusNode = document.querySelector('#compare-status');
  const host = document.querySelector('#compare-mount');
  const noJs = document.querySelector('#compare-nojs');
  const list = document.querySelector('#compare-names');
  if (!form || !input || !statusNode || !host || !list) return;

  const limit = 4;
  const lang = form.dataset.lang === 'vi' ? 'vi' : 'en';
  const labels = JSON.parse(form.dataset.labels || '{}');
  const keys = Object.keys(labels);
  const selected = [];
  let rows = [];

  const fold = (s) =>
    s
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/đ/g, 'd')
      .replace(/Đ/g, 'D')
      .toLowerCase();

  const titleOf = (row) => (lang === 'vi' && row.name_vi ? row.name_vi : row.name);

  function findRow(query) {
    const q = fold(query.trim());
    if (!q) return undefined;
    return (
      rows.find((row) => fold(row.code) === q) ||
      rows.find((row) => fold(titleOf(row)) === q) ||
      rows.find((row) => fold(`${titleOf(row)} ${row.brands || ''} ${row.code}`).includes(q))
    );
  }

  function writeUrl() {
    const url = new URL(window.location.href);
    url.search = '';
    for (const code of selected) url.searchParams.append('p', code);
    history.replaceState(null, '', url);
  }

  function render() {
    host.replaceChildren();
    const picked = selected
      .map((code) => rows.find((row) => row.code === code))
      .filter((row) => Boolean(row));
    statusNode.textContent = (form.dataset.selected || '{n}').replace('{n}', String(picked.length));
    if (!picked.length) return;

    const wrap = document.createElement('div');
    wrap.className = 'table-scroll';
    wrap.tabIndex = 0;
    const table = document.createElement('table');
    const caption = document.createElement('caption');
    caption.textContent = form.dataset.caption || '';
    const thead = document.createElement('thead');
    const head = document.createElement('tr');
    const corner = document.createElement('th');
    corner.scope = 'col';
    corner.textContent = form.dataset.attribute || '';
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
      a.href = `${form.dataset.base || ''}${row.code}/`;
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
      th.textContent = labels[key] || key;
      tr.append(th);
      for (const row of picked) {
        const td = document.createElement('td');
        td.className = 'num';
        const value = row.nutriments[key];
        td.textContent = value == null ? '\u2014' : String(value);
        tr.append(td);
      }
      tbody.append(tr);
    }
    table.append(caption, thead, tbody);
    wrap.append(table);
    host.append(wrap);
  }

  function add(query) {
    const row = findRow(query);
    if (!row) {
      statusNode.textContent = form.dataset.missing || '';
      return;
    }
    if (selected.includes(row.code)) return;
    if (selected.length >= limit) {
      statusNode.textContent = form.dataset.limit || '';
      return;
    }
    selected.push(row.code);
    input.value = '';
    writeUrl();
    render();
  }

  form.hidden = false;
  if (noJs) noJs.hidden = true;
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    add(input.value);
  });
  const clearButton = document.querySelector('#compare-clear');
  if (clearButton) {
    clearButton.addEventListener('click', () => {
      selected.splice(0, selected.length);
      writeUrl();
      render();
    });
  }

  fetch(form.dataset.data || '')
    .then((response) => response.json())
    .then((payload) => {
      rows = (payload.records || []).map((row) => {
        const nutriments = {};
        for (const key of keys) {
          nutriments[key] = typeof row[key] === 'number' ? row[key] : null;
        }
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
      for (const code of wanted) {
        if (rows.some((row) => row.code === code)) selected.push(code);
      }
      render();
    })
    .catch(() => {
      statusNode.textContent = form.dataset.missing || '';
    });
})();
