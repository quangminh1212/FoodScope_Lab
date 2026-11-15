/**
 * Minimal, dependency-free Markdown renderer for the trusted methodology text
 * in src/data/methodology.json. Supports headings, paragraphs, ordered and
 * unordered lists, pipe tables, **bold**, *italic* and `code`. All text is
 * HTML-escaped first. Heading levels are shifted so the page keeps one <h1>.
 */
export function escapeHtml(s: string): string {
  return s
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function inline(s: string): string {
  const parts = s.split(/(`[^`]+`)/g);
  return parts
    .map((part) => {
      if (/^`[^`]+`$/.test(part)) return `<code>${escapeHtml(part.slice(1, -1))}</code>`;
      return escapeHtml(part)
        .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
        .replace(/(^|[^*\w])\*([^*\s][^*]*?)\*(?!\*)/g, '$1<em>$2</em>');
    })
    .join('');
}

function slug(s: string): string {
  return s
    .toLowerCase()
    .normalize('NFKD')
    .replace(/[^\w\s-]/g, '')
    .trim()
    .replace(/\s+/g, '-')
    .slice(0, 60);
}

export interface RenderOptions {
  /** Added to every heading level (1 -> 1 + shift). */
  headingShift?: number;
  /** Drop the first level-1 heading (the page already has an <h1>). */
  dropFirstH1?: boolean;
  /** Prefix for generated heading ids. */
  idPrefix?: string;
}

export function renderMarkdown(md: string, opts: RenderOptions = {}): string {
  const { headingShift = 1, dropFirstH1 = true, idPrefix = 'spec-' } = opts;
  const lines = md.replace(/\r\n/g, '\n').split('\n');
  const out: string[] = [];
  let i = 0;
  let droppedH1 = false;
  let lastHeading = '';
  let tableCount = 0;

  const isTableRow = (l: string) => /^\s*\|.*\|\s*$/.test(l);
  const cells = (l: string) =>
    l
      .trim()
      .replace(/^\|/, '')
      .replace(/\|$/, '')
      .split('|')
      .map((c) => c.trim());

  while (i < lines.length) {
    const line = lines[i] as string;
    if (/^\s*$/.test(line)) {
      i++;
      continue;
    }
    const h = /^(#{1,6})\s+(.*)$/.exec(line);
    if (h) {
      const level = (h[1] as string).length;
      const text = h[2] as string;
      if (level === 1 && dropFirstH1 && !droppedH1) {
        droppedH1 = true;
        i++;
        continue;
      }
      lastHeading = text;
      const lv = Math.min(6, level + headingShift);
      out.push(`<h${lv} id="${idPrefix}${slug(text)}">${inline(text)}</h${lv}>`);
      i++;
      continue;
    }
    if (isTableRow(line) && i + 1 < lines.length && /^\s*\|[\s:|-]+\|\s*$/.test(lines[i + 1] as string)) {
      const head = cells(line);
      i += 2;
      const rows: string[][] = [];
      while (i < lines.length && isTableRow(lines[i] as string)) {
        rows.push(cells(lines[i] as string));
        i++;
      }
      tableCount++;
      const capId = `${idPrefix}table-${tableCount}`;
      const capText = lastHeading.replace(/^\d+\.\s*/, '') || `Table ${tableCount}`;
      out.push(
        `<div class="table-scroll" role="region" tabindex="0" aria-labelledby="${capId}">` +
          `<table><caption id="${capId}">${inline(capText)}</caption><thead><tr>` +
          head.map((c) => `<th scope="col">${inline(c)}</th>`).join('') +
          '</tr></thead><tbody>' +
          rows
            .map((r) => '<tr>' + r.map((c, j) => (j === 0 ? `<th scope="row">${inline(c)}</th>` : `<td>${inline(c)}</td>`)).join('') + '</tr>')
            .join('') +
          '</tbody></table></div>',
      );
      continue;
    }
    if (/^\s*[-*]\s+/.test(line)) {
      const items: string[] = [];
      while (i < lines.length && /^\s*[-*]\s+/.test(lines[i] as string)) {
        items.push((lines[i] as string).replace(/^\s*[-*]\s+/, ''));
        i++;
      }
      out.push('<ul>' + items.map((t) => `<li>${inline(t)}</li>`).join('') + '</ul>');
      continue;
    }
    if (/^\s*\d+\.\s+/.test(line)) {
      const items: string[] = [];
      while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i] as string)) {
        items.push((lines[i] as string).replace(/^\s*\d+\.\s+/, ''));
        i++;
      }
      out.push('<ol>' + items.map((t) => `<li>${inline(t)}</li>`).join('') + '</ol>');
      continue;
    }
    const para: string[] = [];
    while (
      i < lines.length &&
      !/^\s*$/.test(lines[i] as string) &&
      !/^(#{1,6})\s/.test(lines[i] as string) &&
      !/^\s*[-*]\s+/.test(lines[i] as string) &&
      !/^\s*\d+\.\s+/.test(lines[i] as string) &&
      !isTableRow(lines[i] as string)
    ) {
      para.push(lines[i] as string);
      i++;
    }
    out.push(`<p>${inline(para.join(' '))}</p>`);
  }
  return out.join('\n');
}
