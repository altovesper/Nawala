import '@fontsource/young-serif/latin-400.css';
import '@fontsource/hanken-grotesk/latin-400.css';
import '@fontsource/hanken-grotesk/latin-500.css';
import '@fontsource/hanken-grotesk/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import '@fontsource/noto-sans-javanese/javanese-400.css';
import '@fontsource/noto-sans-sundanese/sundanese-400.css';
import '@fontsource/noto-sans-balinese/balinese-400.css';
import './styles.css';

import { BookMarked, BookOpen, Camera, PenLine, SpellCheck, WifiOff, type IconNode } from 'lucide';
import { engineReady } from './engine';
import { h, icon } from './dom';
import { backdrop } from './backdrop';
import { refreshScripts, setAvailable } from './scripts';
import { berandaView } from './views/beranda';
import { bacaView } from './views/baca';
import { kameraView } from './views/kamera';
import { panduanView } from './views/panduan';
import { periksaView } from './views/periksa';
import { tulisView } from './views/tulis';

type Route = 'beranda' | 'tulis' | 'baca' | 'periksa' | 'kamera' | 'panduan';

const ROUTES: { id: Route; label: string; icon: IconNode }[] = [
  { id: 'tulis', label: 'Tulis', icon: PenLine },
  { id: 'baca', label: 'Baca', icon: BookOpen },
  { id: 'periksa', label: 'Periksa', icon: SpellCheck },
  { id: 'kamera', label: 'Kamera', icon: Camera },
  { id: 'panduan', label: 'Panduan', icon: BookMarked },
];

const TITLES: Record<Route, string> = {
  beranda: 'Aksara Nusantara tanpa menebak',
  tulis: 'Tulis',
  baca: 'Baca',
  periksa: 'Periksa',
  kamera: 'Kamera',
  panduan: 'Panduan',
};

const beranda = berandaView();
const tulis = tulisView();
const baca = bacaView();
const periksa = periksaView();
const kamera = kameraView((text) => {
  tulis.open(text);
  location.hash = '#tulis';
});
const panduan = panduanView();

const views: Record<Route, HTMLElement> = {
  beranda: beranda.el,
  tulis: tulis.el,
  baca: baca.el,
  periksa: periksa.el,
  kamera: kamera.el,
  panduan: panduan.el,
};
const focusers: Partial<Record<Route, () => void>> = { tulis: tulis.focus, baca: baca.focus, periksa: periksa.focus };

const mark = h('img', { class: 'brand-mark', src: './logo.svg', alt: '', width: 40, height: 40 });
mark.addEventListener('error', () => mark.remove());

const engineLine = h('span', { class: 'mono' }, 'inti memuat…');
const offline = h('span', { class: 'offline-note', hidden: true }, icon(WifiOff, 14), 'Luring, tetap jalan di perangkat.');

const nav = h('nav', { class: 'nav', 'aria-label': 'Bagian' });
const tabbar = h('nav', { class: 'tabbar', 'aria-label': 'Bagian' });
for (const r of ROUTES) {
  nav.append(h('a', { href: `#${r.id}`, 'data-route': r.id }, icon(r.icon, 17), r.label));
  tabbar.append(h('a', { href: `#${r.id}`, 'data-route': r.id }, icon(r.icon, 22), r.label));
}

const main = h('main', { class: 'main', id: 'main' }, ...Object.values(views));

const shell = h(
  'div',
  { class: 'shell' },
  backdrop(),
  h(
    'header',
    { class: 'topbar' },
    h(
      'div',
      { class: 'topbar-inner' },
      h(
        'a',
        { class: 'brand', href: '#', 'aria-label': 'Nawala, ke beranda' },
        mark,
        h(
          'span',
          { class: 'brand-text' },
          h('span', { class: 'brand-eyebrow' }, 'NUSANTARA SCRIPT ENGINE'),
          h('span', { class: 'brand-name' }, 'Nawala', h('span', { class: 'brand-aksara', lang: 'jv-Java', 'aria-hidden': 'true' }, '\uA9A4\uA9AE\uA9AD')),
        ),
      ),
      nav,
      h(
        'div',
        { class: 'topbar-meta' },
        h('div', { class: 'meta-team' }, h('span', { class: 'meta-long' }, 'Proyek '), h('strong', {}, 'SCRIPTA Team')),
        h('div', {}, offline, h('span', { class: 'meta-long' }, engineLine)),
      ),
    ),
  ),
  main,
  h(
    'footer',
    { class: 'footer' },
    h(
      'div',
      { class: 'footer-inner' },
      h('span', { class: 'scripta-tile', role: 'img', 'aria-label': 'SCRIPTA Team' }, h('img', { src: './scripta-logo.png', alt: '', width: 23, height: 23 })),
      h('span', {}, 'Proyek SCRIPTA Team. Teks dan fotomu diproses di perangkat ini, tidak dikirim ke mana-mana.'),
      h('a', { class: 'footer-right', href: 'https://scripta.web.id', rel: 'noopener' }, 'scripta.web.id'),
    ),
  ),
  tabbar,
);

document.getElementById('app')!.replaceWith(shell);

let current: Route | null = null;

function route(): void {
  const raw = location.hash.slice(1);
  if (raw.startsWith('panduan-')) {
    // In-page anchors of the guide keep the guide open.
    if (current !== 'panduan') show('panduan');
    document.getElementById(raw)?.scrollIntoView();
    return;
  }
  show((ROUTES.find((r) => r.id === raw)?.id ?? 'beranda') as Route);
}

function show(next: Route): void {
  if (current === 'kamera' && next !== 'kamera') kamera.leave();
  current = next;
  shell.classList.toggle('is-landing', next === 'beranda');
  for (const [id, el] of Object.entries(views)) el.hidden = id !== next;
  for (const a of document.querySelectorAll<HTMLAnchorElement>('[data-route]')) {
    if (a.dataset.route === next) a.setAttribute('aria-current', 'page');
    else a.removeAttribute('aria-current');
  }
  document.title = next === 'beranda' ? `Nawala · ${TITLES[next]}` : `${TITLES[next]} · Nawala`;
  if (next === 'beranda') beranda.enter();
  if (next === 'kamera') kamera.enter();
  window.scrollTo(0, 0);
}

window.addEventListener('hashchange', route);
route();

// "/" focuses the input of the current view.
document.addEventListener('keydown', (e) => {
  if (e.key !== '/' || e.ctrlKey || e.metaKey || e.altKey) return;
  const target = e.target as HTMLElement;
  if (target.closest('input, textarea, select, [contenteditable="true"]')) return;
  const focus = current ? focusers[current] : undefined;
  if (!focus) return;
  e.preventDefault();
  focus();
});

const syncOnline = () => {
  offline.hidden = navigator.onLine;
};
window.addEventListener('online', syncOnline);
window.addEventListener('offline', syncOnline);
syncOnline();

engineReady()
  .then((info) => {
    setAvailable(info.scripts);
    refreshScripts();
    engineLine.textContent = `inti v${info.version} · WASM`;
  })
  .catch(() => {
    engineLine.textContent = 'inti gagal dimuat';
  });

if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('./sw.js').catch(() => undefined);
  });
}
