const KEY = 'foodscope-theme';
const root = document.documentElement;
const media = window.matchMedia('(prefers-color-scheme: dark)');

function readStored(): 'light' | 'dark' | null {
  try {
    const v = window.localStorage.getItem(KEY);
    return v === 'light' || v === 'dark' ? v : null;
  } catch {
    return null;
  }
}

function store(v: 'light' | 'dark'): void {
  try {
    window.localStorage.setItem(KEY, v);
  } catch {
    /* ignore: the choice applies to this page view only */
  }
}

function isDark(): boolean {
  const explicit = root.getAttribute('data-theme');
  if (explicit === 'dark') return true;
  if (explicit === 'light') return false;
  return media.matches;
}

const toggle = document.querySelector<HTMLButtonElement>('[data-theme-toggle]');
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

export {};
