// Sort and group filter for the packaged-food table. Missing numbers sort last.
// The server-rendered order is by name and stays usable without this script.

const table = document.querySelector('table[data-sortable="true"]');
const form = document.querySelector("#product-filters");
const statusEl = document.querySelector("#product-status");
const noJs = document.querySelector("#product-nojs");

if (table) {
  const tbody = table.tBodies[0];
  const headers = Array.from(table.tHead?.rows[0]?.cells ?? []);
  const rows = Array.from(tbody.rows);
  const total = rows.length;
  const lang = document.documentElement.lang === "vi" ? "vi" : "en";
  const collator = new Intl.Collator(lang, { sensitivity: "base" });
  const statusTemplate = statusEl?.dataset.template ?? "{n} / {total}";
  const labels = {
    asc: table.dataset.sortedAsc ?? "ascending",
    desc: table.dataset.sortedDesc ?? "descending",
  };

  function cellValue(row, index) {
    return row.cells[index]?.getAttribute("data-sort") ?? "";
  }

  function sortBy(index, dir) {
    const numeric = headers[index]?.classList.contains("num") ?? false;
    const sorted = [...rows].sort((a, b) => {
      const va = cellValue(a, index);
      const vb = cellValue(b, index);
      if (va === "" && vb !== "") return 1;
      if (vb === "" && va !== "") return -1;
      if (va === "" && vb === "") return 0;
      const cmp = numeric ? Number(va) - Number(vb) : collator.compare(va, vb);
      return dir === "ascending" ? cmp : -cmp;
    });
    tbody.append(...sorted);
    headers.forEach((header, i) => {
      if (i === index) header.setAttribute("aria-sort", dir);
      else header.removeAttribute("aria-sort");
    });
  }

  function currentGroup() {
    return form ? String(new FormData(form).get("group") ?? "") : "";
  }

  function shownCount() {
    return rows.filter((row) => !row.hidden).length;
  }

  function applyFilter() {
    const group = currentGroup();
    for (const row of rows) {
      row.hidden = Boolean(group) && row.dataset.group !== group;
    }
  }

  function announce(extra) {
    if (!statusEl) return;
    const msg = statusTemplate
      .replace("{n}", String(shownCount()))
      .replace("{total}", String(total));
    statusEl.textContent = extra ? `${msg}. ${extra}` : msg;
  }

  function writeUrl() {
    const url = new URL(window.location.href);
    url.search = "";
    const group = currentGroup();
    if (group) url.searchParams.set("group", group);
    const sorted = headers.find((header) => header.hasAttribute("aria-sort"));
    if (sorted) {
      url.searchParams.set("sort", sorted.dataset.key ?? "");
      url.searchParams.set("dir", sorted.getAttribute("aria-sort") === "ascending" ? "asc" : "desc");
    }
    window.history.replaceState(null, "", url);
  }

  function readUrl() {
    const params = new URLSearchParams(window.location.search);
    if (form) {
      const select = form.elements.namedItem("group");
      const group = params.get("group");
      if (
        select instanceof HTMLSelectElement &&
        group &&
        Array.from(select.options).some((option) => option.value === group)
      ) {
        select.value = group;
      }
    }
    const key = params.get("sort");
    const index = headers.findIndex((header) => header.dataset.key === key);
    if (index >= 0) {
      sortBy(index, params.get("dir") === "asc" ? "ascending" : "descending");
    }
  }

  headers.forEach((th, index) => {
    const label = th.textContent?.trim() ?? "";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "sort-btn";
    btn.append(...Array.from(th.childNodes));
    th.append(btn);
    btn.addEventListener("click", () => {
      const current = th.getAttribute("aria-sort");
      const numeric = th.classList.contains("num");
      let dir;
      if (current === "descending") dir = "ascending";
      else if (current === "ascending") dir = "descending";
      else dir = numeric ? "descending" : "ascending";
      sortBy(index, dir);
      writeUrl();
      announce(`${label}: ${dir === "ascending" ? labels.asc : labels.desc}`);
    });
  });

  if (form) {
    form.hidden = false;
    const onChange = () => {
      applyFilter();
      writeUrl();
      announce();
    };
    form.addEventListener("change", onChange);
    form.addEventListener("reset", () => window.setTimeout(onChange, 0));
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      onChange();
    });
  }
  if (noJs) noJs.hidden = true;
  readUrl();
  applyFilter();
  announce();
}
