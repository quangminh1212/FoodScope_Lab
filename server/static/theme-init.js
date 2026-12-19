// Applies a saved theme before first paint to avoid a flash. No storage = follow the OS.
(function () {
  try {
    var t = window.localStorage.getItem('foodscope-theme');
    if (t === 'light' || t === 'dark') document.documentElement.setAttribute('data-theme', t);
  } catch (e) {
    /* storage unavailable: follow prefers-color-scheme */
  }
})();
