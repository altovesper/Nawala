// Page loader: covers the shell while the app boots, then for a moment on
// each page change so switching views reads as turning to another leaf.
const root = document.documentElement;
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const start = performance.now();
let timer = 0;

function cover(): HTMLElement | null {
  return document.getElementById('pl');
}

/** Uncover once the first view is on screen, after the writing has been seen. */
export function booted(): void {
  const wait = reduce ? 0 : Math.max(0, 650 - (performance.now() - start));
  window.setTimeout(() => root.classList.remove('pl-on'), wait);
}

/** Cover, swap the page once covered, then uncover. */
export function turning(swap: () => void): void {
  const el = cover();
  if (!el || reduce || root.classList.contains('pl-on')) {
    swap();
    return;
  }
  el.classList.add('is-on');
  window.clearTimeout(timer);
  timer = window.setTimeout(() => {
    swap();
    timer = window.setTimeout(() => el.classList.remove('is-on'), 420);
  }, 220);
}
