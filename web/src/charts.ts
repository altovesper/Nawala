// Figures for the landing report and #riset, drawn as plain HTML so the
// numbers stay selectable text and print cleanly. Data comes from research.ts.
import { h } from './dom';
import { ACCURACY, BY_CATEGORY, TOTAL, percent } from './research';

const STAGES = [
  { key: 'before', label: 'Sebelum perbaikan', cls: 'st-0' },
  { key: 'rules', label: 'Aturan saja', cls: 'st-1' },
  { key: 'after', label: 'Sesudah, dengan leksikon', cls: 'st-2' },
] as const;

// One tooltip for every figure on the page.
let tip: HTMLElement | null = null;
function tooltip(): HTMLElement {
  if (!tip) {
    tip = h('div', { class: 'fig-tip', role: 'status', hidden: true });
    document.body.append(tip);
  }
  return tip;
}

/** Shows `text` next to the mark on hover and keyboard focus. */
function hover(el: HTMLElement, text: string): HTMLElement {
  el.tabIndex = 0;
  el.setAttribute('aria-label', text);
  const show = () => {
    const t = tooltip();
    t.textContent = text;
    t.hidden = false;
    const r = el.getBoundingClientRect();
    const w = t.offsetWidth;
    const x = Math.min(Math.max(8, r.left + r.width / 2 - w / 2), window.innerWidth - w - 8);
    t.style.left = `${x}px`;
    t.style.top = `${r.top + window.scrollY - t.offsetHeight - 8}px`;
  };
  const hide = () => {
    if (tip) tip.hidden = true;
  };
  el.addEventListener('pointerenter', show);
  el.addEventListener('focus', show);
  el.addEventListener('pointerleave', hide);
  el.addEventListener('blur', hide);
  return el;
}

function legend(): HTMLElement {
  return h(
    'ul',
    { class: 'fig-legend' },
    STAGES.map((s) => h('li', {}, h('span', { class: `fig-key ${s.cls}` }), s.label)),
  );
}

/** Gambar 1: exact-match accuracy per script at three stages. Axis 60 to 100. */
export function accuracyFigure(): HTMLElement {
  const min = 60;
  const rows = [...ACCURACY.map((a) => ({ name: `${a.name}`, n: a.entries, v: a })), { name: 'Semua', n: TOTAL.entries, v: TOTAL }];
  const ticks = [60, 70, 80, 90, 100];
  return h(
    'div',
    { class: 'fig fig-bars' },
    legend(),
    h(
      'div',
      { class: 'bars' },
      h('div', { class: 'bars-axis', 'aria-hidden': 'true' }, ticks.map((t) => h('span', { style: `left:${((t - min) / (100 - min)) * 100}%` }, `${t}%`))),
      rows.map((r) =>
        h(
          'div',
          { class: `bars-row${r.name === 'Semua' ? ' is-total' : ''}` },
          h('div', { class: 'bars-name' }, h('strong', {}, r.name), h('span', {}, `${r.n} entri`)),
          h(
            'div',
            { class: 'bars-track' },
            ticks.map((t) => h('i', { class: 'bars-grid', style: `left:${((t - min) / (100 - min)) * 100}%` })),
            STAGES.map((s) => {
              const value = r.v[s.key];
              const bar = h(
                'div',
                { class: `bar ${s.cls}`, style: `--w:${((value - min) / (100 - min)) * 100}%` },
                h('span', { class: 'bar-val' }, percent(value)),
              );
              return hover(bar, `${r.name}, ${s.label.toLowerCase()}: ${percent(value)} cocok persis`);
            }),
          ),
        ),
      ),
    ),
  );
}

/** Gambar 2: wrong results the engine called "pasti", before and after. */
export function wrongSureFigure(): HTMLElement {
  const max = 64;
  const rows = [...ACCURACY.map((a) => ({ name: a.name, b: a.wrongSureBefore, a: a.wrongSureAfter })), { name: 'Semua', b: TOTAL.wrongSureBefore, a: TOTAL.wrongSureAfter }];
  const pos = (n: number) => `${(n / max) * 100}%`;
  return h(
    'div',
    { class: 'fig fig-dumbbell' },
    h('ul', { class: 'fig-legend' }, h('li', {}, h('span', { class: 'fig-dot is-before' }), 'Sebelum'), h('li', {}, h('span', { class: 'fig-dot is-after' }), 'Sesudah')),
    rows.map((r) =>
      h(
        'div',
        { class: `db-row${r.name === 'Semua' ? ' is-total' : ''}` },
        h('div', { class: 'bars-name' }, h('strong', {}, r.name)),
        h(
          'div',
          { class: 'db-track' },
          h('i', { class: 'db-line', style: `left:${pos(r.a)};width:calc(${pos(r.b)} - ${pos(r.a)})` }),
          hover(h('span', { class: 'db-dot is-before', style: `left:${pos(r.b)}` }, h('b', {}, String(r.b))), `${r.name}: ${r.b} hasil salah ditandai pasti sebelum perbaikan`),
          hover(h('span', { class: 'db-dot is-after', style: `left:${pos(r.a)}` }, h('b', {}, String(r.a))), `${r.name}: ${r.a} hasil salah ditandai pasti sesudah perbaikan`),
        ),
      ),
    ),
    h('div', { class: 'db-axis', 'aria-hidden': 'true' }, [0, 16, 32, 48, 64].map((t) => h('span', { style: `left:${pos(t)}` }, String(t)))),
  );
}

/** Tabel: correct / total per category, shaded by accuracy (one hue). */
export function categoryHeatmap(): HTMLElement {
  const cols: ['jawa' | 'sunda' | 'bali', string][] = [
    ['jawa', 'Jawa'],
    ['sunda', 'Sunda'],
    ['bali', 'Bali'],
  ];
  return h(
    'div',
    { class: 'fig heat', role: 'table', 'aria-label': 'Ketepatan per kategori' },
    h('div', { class: 'heat-row heat-head', role: 'row' }, h('span', { role: 'columnheader' }, 'Kategori'), cols.map(([, n]) => h('span', { role: 'columnheader' }, n))),
    BY_CATEGORY.map((row) =>
      h(
        'div',
        { class: 'heat-row', role: 'row' },
        h('span', { class: 'heat-cat', role: 'rowheader' }, row.category),
        cols.map(([key, name]) => {
          const [ok, all] = row[key];
          const p = (ok / all) * 100;
          // 60% and below is the lightest step, 100% the darkest.
          const step = Math.max(0, Math.min(4, Math.round(((p - 60) / 40) * 4)));
          const cell = h(
            'span',
            { class: `heat-cell hs-${step}`, role: 'cell' },
            h('strong', {}, percent(p).replace(',0%', '%')),
            h('small', {}, `${ok}/${all}`),
          );
          return hover(cell, `${row.category}, ${name}: ${ok} dari ${all} benar`);
        }),
      ),
    ),
  );
}
