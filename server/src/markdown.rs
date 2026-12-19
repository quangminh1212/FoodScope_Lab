//! Port of src/lib/markdown.ts: a small, dependency-free Markdown renderer for the
//! trusted methodology text in src/data/methodology.json. Supports headings,
//! paragraphs, ordered and unordered lists, pipe tables, **bold**, *italic* and
//! `code`. All text is HTML-escaped first. Heading levels are shifted so the page
//! keeps one <h1>.
//!
//! Deviation: a table row without a separator line loops forever in the TS
//! version. Here it is emitted as a paragraph and the parser advances one line.

use crate::format::base_letter;

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Splits on `` `code` `` spans. Each part is (is_code, text); code text keeps its backticks.
/// Mirrors `s.split(/(`[^`]+`)/g)`.
fn split_code(s: &str) -> Vec<(bool, &str)> {
    let b = s.as_bytes();
    let mut parts = Vec::new();
    let mut text_start = 0;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'`' {
            if let Some(off) = b[i + 1..].iter().position(|&c| c == b'`') {
                let q = i + 1 + off;
                if q > i + 1 {
                    if text_start < i {
                        parts.push((false, &s[text_start..i]));
                    }
                    parts.push((true, &s[i..=q]));
                    i = q + 1;
                    text_start = i;
                    continue;
                }
            }
        }
        i += 1;
    }
    if text_start < s.len() {
        parts.push((false, &s[text_start..]));
    }
    parts
}

/// `**x**` to `<strong>x</strong>`, where x is one or more non-asterisk characters.
fn replace_bold(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut last = 0;
    let mut i = 0;
    while i + 1 < b.len() {
        if b[i] == b'*' && b[i + 1] == b'*' {
            let start = i + 2;
            let len = b[start..].iter().take_while(|&&c| c != b'*').count();
            let end = start + len;
            if len > 0 && end + 1 < b.len() && b[end] == b'*' && b[end + 1] == b'*' {
                out.push_str(&s[last..i]);
                out.push_str("<strong>");
                out.push_str(&s[start..end]);
                out.push_str("</strong>");
                i = end + 2;
                last = i;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&s[last..]);
    out
}

/// Italic opener check for `\*([^*\s][^*]*?)\*(?!\*)` at byte index `o` (which holds `*`).
/// Returns the index of the closing asterisk when the opener matches.
fn italic_close(b: &[char], o: usize) -> Option<usize> {
    let n = b.len();
    if o + 1 >= n || b[o + 1] == '*' || b[o + 1].is_whitespace() {
        return None;
    }
    let q = (o + 2..n).find(|&k| b[k] == '*')?;
    if q + 1 < n && b[q + 1] == '*' {
        return None;
    }
    Some(q)
}

/// `(^|[^*\w])\*([^*\s][^*]*?)\*(?!\*)` replaced with `$1<em>$2</em>`.
fn replace_italic(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let n = b.len();
    let mut out = String::with_capacity(s.len());
    let mut k = 0;
    while k < n {
        // Alternative 1: `^` (start of string) followed by the opener.
        if k == 0 && b[0] == '*' {
            if let Some(q) = italic_close(&b, 0) {
                out.push_str("<em>");
                out.extend(&b[1..q]);
                out.push_str("</em>");
                k = q + 1;
                continue;
            }
        }
        // Alternative 2: one context character, then the opener.
        if k + 1 < n && b[k] != '*' && !(b[k].is_ascii() && is_word(b[k] as u8)) && b[k + 1] == '*'
        {
            if let Some(q) = italic_close(&b, k + 1) {
                out.push(b[k]);
                out.push_str("<em>");
                out.extend(&b[k + 2..q]);
                out.push_str("</em>");
                k = q + 1;
                continue;
            }
        }
        out.push(b[k]);
        k += 1;
    }
    out
}

/// Inline formatting: code spans are escaped as-is, all other text gets bold and italic.
pub fn inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (is_code, part) in split_code(s) {
        if is_code {
            let inner = &part[1..part.len() - 1];
            out.push_str("<code>");
            out.push_str(&escape_html(inner));
            out.push_str("</code>");
        } else {
            let escaped = escape_html(part);
            out.push_str(&replace_italic(&replace_bold(&escaped)));
        }
    }
    out
}

/// Heading id slug: lower case, diacritics folded to base letters, other punctuation dropped,
/// whitespace runs become "-", at most 60 characters.
fn slug(s: &str) -> String {
    let mut buf = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
            buf.push(c);
        } else if c.is_whitespace() {
            buf.push(' ');
        } else if !"đøłħŧ".contains(c) {
            // NFKD decomposes accented letters to a base letter plus combining marks, which
            // the JS regex drops. Letters with no decomposition (đ, ø, ł, ħ, ŧ) are dropped too.
            if let Some(base) = base_letter(c) {
                buf.push(base);
            }
        }
    }
    let mut out = String::new();
    let mut in_ws = false;
    for c in buf.trim().chars() {
        if c == ' ' {
            if !in_ws {
                out.push('-');
            }
            in_ws = true;
        } else {
            out.push(c);
            in_ws = false;
        }
    }
    out.chars().take(60).collect()
}

#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    /// Added to every heading level (1 becomes 1 + shift, capped at 6).
    pub heading_shift: usize,
    /// Drop the first level-1 heading (the page already has an h1).
    pub drop_first_h1: bool,
    /// Prefix for generated heading and table ids.
    pub id_prefix: &'static str,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            heading_shift: 1,
            drop_first_h1: true,
            id_prefix: "spec-",
        }
    }
}

/// `^(#{1,6})\s+(.*)$`: returns (level, text) for a heading line.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|&c| c == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some((level, rest.trim_start()))
}

fn is_table_row(line: &str) -> bool {
    let t = line.trim();
    t.len() >= 2 && t.starts_with('|') && t.ends_with('|')
}

/// `^\s*\|[\s:|-]+\|\s*$`
fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    if t.len() < 3 || !t.starts_with('|') || !t.ends_with('|') {
        return false;
    }
    t[1..t.len() - 1]
        .chars()
        .all(|c| c.is_whitespace() || c == ':' || c == '|' || c == '-')
}

fn table_cells(line: &str) -> Vec<&str> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(str::trim).collect()
}

/// `^\s*[-*]\s+`: returns the item text for an unordered list line.
fn unordered_item(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let rest = t.strip_prefix(['-', '*'])?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.trim_start())
}

/// `^\s*\d+\.\s+`: returns the item text for an ordered list line.
fn ordered_item(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = t[digits..].strip_prefix('.')?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(rest.trim_start())
}

/// `^\d+\.\s*` removed from a heading used as a table caption.
fn strip_caption_number(s: &str) -> &str {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return s;
    }
    match s[digits..].strip_prefix('.') {
        Some(rest) => rest.trim_start(),
        None => s,
    }
}

pub fn render_markdown(md: &str, opts: RenderOptions) -> String {
    let normalized = md.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    let mut dropped_h1 = false;
    let mut last_heading = String::new();
    let mut table_count = 0;

    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some((level, text)) = heading(line) {
            if level == 1 && opts.drop_first_h1 && !dropped_h1 {
                dropped_h1 = true;
                i += 1;
                continue;
            }
            last_heading = text.to_string();
            let lv = (level + opts.heading_shift).min(6);
            out.push(format!(
                "<h{lv} id=\"{}{}\">{}</h{lv}>",
                opts.id_prefix,
                slug(text),
                inline(text)
            ));
            i += 1;
            continue;
        }
        if is_table_row(line) && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
            let head = table_cells(line);
            i += 2;
            let mut rows: Vec<Vec<&str>> = Vec::new();
            while i < lines.len() && is_table_row(lines[i]) {
                rows.push(table_cells(lines[i]));
                i += 1;
            }
            table_count += 1;
            let cap_id = format!("{}table-{table_count}", opts.id_prefix);
            let cap_text = {
                let stripped = strip_caption_number(&last_heading);
                if stripped.is_empty() {
                    format!("Table {table_count}")
                } else {
                    stripped.to_string()
                }
            };
            let mut html = format!(
                "<section class=\"table-scroll\" tabindex=\"0\" aria-labelledby=\"{cap_id}\">\
                 <table><caption id=\"{cap_id}\">{}</caption><thead><tr>",
                inline(&cap_text)
            );
            for c in &head {
                html.push_str(&format!("<th scope=\"col\">{}</th>", inline(c)));
            }
            html.push_str("</tr></thead><tbody>");
            for r in &rows {
                html.push_str("<tr>");
                for (j, c) in r.iter().enumerate() {
                    if j == 0 {
                        html.push_str(&format!("<th scope=\"row\">{}</th>", inline(c)));
                    } else {
                        html.push_str(&format!("<td>{}</td>", inline(c)));
                    }
                }
                html.push_str("</tr>");
            }
            html.push_str("</tbody></table></section>");
            out.push(html);
            continue;
        }
        if unordered_item(line).is_some() {
            let mut items = String::new();
            while i < lines.len() {
                match unordered_item(lines[i]) {
                    Some(t) => items.push_str(&format!("<li>{}</li>", inline(t))),
                    None => break,
                }
                i += 1;
            }
            out.push(format!("<ul>{items}</ul>"));
            continue;
        }
        if ordered_item(line).is_some() {
            let mut items = String::new();
            while i < lines.len() {
                match ordered_item(lines[i]) {
                    Some(t) => items.push_str(&format!("<li>{}</li>", inline(t))),
                    None => break,
                }
                i += 1;
            }
            out.push(format!("<ol>{items}</ol>"));
            continue;
        }
        let mut para: Vec<&str> = Vec::new();
        while i < lines.len() {
            let l = lines[i];
            if l.trim().is_empty()
                || heading(l).is_some()
                || unordered_item(l).is_some()
                || ordered_item(l).is_some()
                || is_table_row(l)
            {
                break;
            }
            para.push(l);
            i += 1;
        }
        if para.is_empty() {
            // A table row without a separator: emit it as a paragraph and move on.
            para.push(line);
            i += 1;
        }
        out.push(format!("<p>{}</p>", inline(&para.join(" "))));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_entities() {
        assert_eq!(
            escape_html("<a href=\"x\">'&'</a>"),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
    }

    #[test]
    fn inline_code_bold_and_italic() {
        assert_eq!(inline("a `x<y` b"), "a <code>x&lt;y</code> b");
        assert_eq!(
            inline("**bold** and *it*"),
            "<strong>bold</strong> and <em>it</em>"
        );
        assert_eq!(inline("2 * 3 * 4"), "2 * 3 * 4");
    }

    #[test]
    fn slug_drops_diacritics_and_punctuation() {
        assert_eq!(slug("Tổng quan & phương pháp"), "tong-quan-phuong-phap");
        assert_eq!(slug("Đơn vị"), "on-vi");
        assert_eq!(slug("A  B"), "a-b");
    }

    #[test]
    fn headings_shift_and_drop_first_h1() {
        let html = render_markdown(
            "# Title\n\n## Section one\n\nText",
            RenderOptions::default(),
        );
        assert_eq!(
            html,
            "<h3 id=\"spec-section-one\">Section one</h3>\n<p>Text</p>"
        );
    }

    #[test]
    fn table_gets_caption_from_last_heading() {
        let md = "## 1. Grades\n| Grade | Score |\n|---|---|\n| A | 32 |";
        let html = render_markdown(md, RenderOptions::default());
        assert!(html.contains("<caption id=\"spec-table-1\">Grades</caption>"));
        assert!(html.contains("<th scope=\"row\">A</th><td>32</td>"));
    }

    #[test]
    fn lone_table_row_does_not_hang() {
        let html = render_markdown("| a | b |", RenderOptions::default());
        assert_eq!(html, "<p>| a | b |</p>");
    }

    #[test]
    fn lists_render() {
        let html = render_markdown(
            "- one\n- two\n\n1. first\n2. second",
            RenderOptions::default(),
        );
        assert_eq!(
            html,
            "<ul><li>one</li><li>two</li></ul>\n<ol><li>first</li><li>second</li></ol>"
        );
    }
}
