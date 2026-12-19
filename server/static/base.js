// Theme toggle for the site header. Loaded as a module at the end of <body>.
// The saved choice lives in localStorage under KEY; without one the OS setting applies.
const KEY = 'foodscope-theme';
const root = document.documentElement;
const media = window.matchMedia('(prefers-color-scheme: dark)');

function readStored() {
  try {
    const v = window.localStorage.getItem(KEY);
    return v === 'light' || v === 'dark' ? v : null;
  } catch {
    return null;
  }
}

function store(v) {
  try {
    window.localStorage.setItem(KEY, v);
  } catch {
    // Storage is unavailable: the choice applies to this page view only.
  }
}

function isDark() {
  const explicit = root.getAttribute('data-theme');
  if (explicit === 'dark') return true;
  if (explicit === 'light') return false;
  return media.matches;
}

const toggle = document.querySelector('[data-theme-toggle]');
if (toggle) {
  const stored = readStored();
  if (stored) root.setAttribute('data-theme', stored);
  const sync = () => toggle.setAttribute('aria-pressed', String(isDark()));
  sync();
  toggle.hidden = false;
  toggle.addEventListener('click', () => {
    const next = isDark() ? 'light' : 'dark';
    root.setAttribute('data-theme', next);
    store(next);
    sync();
  });
  media.addEventListener('change', sync);
}
