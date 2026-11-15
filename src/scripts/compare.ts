/**
 * Compare page enhancement. All species columns are server-rendered; columns
 * not selected carry the `hidden` attribute. Selection is read from and
 * written to ?fish=a&fish=b (max 4). The picker is server-rendered hidden,
 * with a no-JS notice, because without this script it cannot work.
 */
const MAX = 4;
const form = document.querySelector<HTMLFormElement>('#compare-form');
const table = document.querySelector<HTMLTableElement>('#compare-table');
const status = document.querySelector<HTMLElement>('#compare-status');

if (form && table) {
  const boxes = Array.from(form.querySelectorAll<HTMLInputElement>('input[name="fish"]'));
  const limitMsg = form.dataset.limit ?? '';
  const selectedTpl = form.dataset.selected ?? '{list}';

  function selected(): string[] {
    return boxes.filter((b) => b.checked).map((b) => b.value);
  }

  function render(announceIt: boolean): void {
    const ids = selected();
    const cells = table!.querySelectorAll<HTMLElement>('[data-col]');
    cells.forEach((c) => {
      c.hidden = !ids.includes(c.dataset.col ?? '');
    });
    const atMax = ids.length >= MAX;
    boxes.forEach((b) => {
      b.disabled = !b.checked && atMax;
    });
    if (status && announceIt) {
      const names = boxes.filter((b) => b.checked).map((b) => b.dataset.name ?? b.value);
      status.textContent = selectedTpl.replace('{list}', names.join(', ')) + (atMax ? ` ${limitMsg}` : '');
    }
  }

  function writeUrl(): void {
    const url = new URL(window.location.href);
    url.searchParams.delete('fish');
    for (const id of selected()) url.searchParams.append('fish', id);
    window.history.replaceState(null, '', url);
  }

  const fromUrl = new URLSearchParams(window.location.search).getAll('fish');
  const valid = fromUrl.filter((id) => boxes.some((b) => b.value === id)).slice(0, MAX);
  if (valid.length > 0) boxes.forEach((b) => (b.checked = valid.includes(b.value)));

  form.addEventListener('change', () => {
    render(true);
    writeUrl();
  });
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    render(true);
    writeUrl();
  });
  form.hidden = false;
  const nojs = document.querySelector<HTMLElement>('#compare-nojs');
  if (nojs) nojs.hidden = true;
  const submit = form.querySelector<HTMLElement>('[data-compare-submit]');
  if (submit) submit.hidden = true;
  render(false);
}

export {};
