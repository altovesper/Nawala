// Gambar 0: the landing hero. A name is written by the engine, and every
// Latin syllable is linked to its aksara cluster through the engine's
// source map, the way alignment figures are drawn in linguistics papers.
// The aksara stay one shaped text run (so pasangan render correctly); the
// links are measured from text ranges after layout.
import { engineReady, transliterate } from './engine';
import { h } from './dom';
import { SCRIPTS, type ScriptInfo } from './scripts';
import { SIGN_NAMES } from './signs';
import type { Transliteration } from './types';

const NS = 'http://www.w3.org/2000/svg';
const EXAMPLES = ['Toko Roti Sari', 'Warung Sate Pak Slamet', 'Pelabuhanratu', 'Denpasar', 'Kantor Desa Sukamaju'];
// A phone is too narrow for a long name at a readable size; start short there.
const DEFAULT = typeof window !== 'undefined' && window.matchMedia('(max-width: 599px)').matches ? 'Denpasar' : EXAMPLES[0]!;

interface Seg {
  latin: string;
  aksara: string;
  start: number;
  end: number;
  btn: HTMLButtonElement;
  e: 'none' | 'default' | 'lexicon' | 'caller';
}

function signNames(script: ScriptInfo['id'], cluster: string): string {
  const table = SIGN_NAMES[script];
  return [...cluster].map((ch) => table[ch] ?? `U+${ch.codePointAt(0)!.toString(16).toUpperCase()}`).join(' + ');
}

export function specimen(): { el: HTMLElement; start: () => void } {
  let script: ScriptInfo = SCRIPTS[0]!;
  let result: Transliteration | null = null;
  let segs: Seg[] = [];
  let active = -1;

  // ---------- Controls ----------
  const tabs = SCRIPTS.map((s) =>
    h('button', { type: 'button', role: 'radio', class: 'spec-tab', 'aria-checked': String(s.id === script.id), onclick: () => setScript(s) }, s.name),
  );
  const input = h('input', {
    class: 'spec-input',
    id: 'spec-input',
    type: 'text',
    value: DEFAULT,
    maxlength: 28,
    autocomplete: 'off',
    spellcheck: false,
  }) as HTMLInputElement;
  const examples = EXAMPLES.map((x) =>
    h('button', { type: 'button', class: 'spec-example', onclick: () => {
      input.value = x;
      void run(true);
    } }, x),
  );

  // ---------- Figure ----------
  const latinRow = h('div', { class: 'spec-latin' });
  const aksaraText = document.createTextNode('\u00a0');
  const aksaraRow = h('div', { class: 'spec-aksara' }, aksaraText);
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('class', 'spec-links');
  svg.setAttribute('aria-hidden', 'true');
  latinRow.dataset.label = 'Latin, per suku kata';
  const stage = h('div', { class: 'spec-stage' }, latinRow, aksaraRow);
  stage.prepend(svg);

  const glossLatin = h('span', { class: 'gloss-latin' });
  const glossAksara = h('span', { class: 'gloss-aksara' });
  const glossSigns = h('span', { class: 'gloss-signs' });
  const glossNote = h('p', { class: 'gloss-note' });
  const gloss = h(
    'div',
    { class: 'spec-gloss', 'aria-live': 'polite' },
    h('div', { class: 'gloss-pair' }, glossLatin, h('span', { class: 'gloss-arrow', 'aria-hidden': 'true' }), glossAksara, glossSigns),
    glossNote,
  );
  const status = h('p', { class: 'spec-status' });
  const error = h('p', { class: 'spec-error', hidden: true }, 'Mesin aksara belum bisa dimuat di browser ini. Muat ulang halaman, atau buka Tulis untuk mencoba lagi.');

  const el = h(
    'section',
    { class: 'spec', 'aria-labelledby': 'beranda-judul' },
    h(
      'div',
      { class: 'wrap spec-tools' },
      h('div', { class: 'spec-tabs', role: 'radiogroup', 'aria-label': 'Aksara' }, tabs),
      h('label', { class: 'spec-field', for: 'spec-input' }, h('span', {}, 'Nama'), input),
      h('div', { class: 'spec-examples' }, h('span', {}, 'Contoh'), examples),
    ),
    h('figure', { class: 'wrap spec-figure', 'aria-describedby': 'spec-caption' }, stage, gloss, error),
    h(
      'div',
      { class: 'wrap spec-caption', id: 'spec-caption' },
      h('p', { class: 'spec-figno' }, 'Gambar 0'),
      h('h1', { id: 'beranda-judul' }, 'Papan nama beraksara, tanpa menebak.'),
      h(
        'div',
        { class: 'spec-aside' },
        h('p', {}, 'Nawala menulis nama toko, jalan, dan kantor ke aksara Jawa, Sunda, dan Bali sesuai pedoman resmi. Setiap suku kata tersambung ke aksaranya; bunyi yang tidak bisa dipastikan dari ejaan ditandai, bukan ditebak.'),
        status,
        h(
          'div',
          { class: 'spec-actions' },
          h('a', { class: 'btn btn-sun btn-lg', href: '#tulis' }, 'Tulis nama sendiri'),
          h('a', { class: 'btn btn-lg', href: '#riset' }, 'Baca laporan penelitian'),
        ),
      ),
    ),
  );

  function setScript(s: ScriptInfo): void {
    script = s;
    tabs.forEach((t, i) => t.setAttribute('aria-checked', String(SCRIPTS[i]!.id === s.id)));
    void run(true);
  }

  let request = 0;
  async function run(animate: boolean): Promise<void> {
    const mine = ++request;
    const text = input.value.trim() || DEFAULT;
    try {
      await engineReady();
      const r = await transliterate(text, { script: script.id, spacing: 'continuous', eChoices: [] });
      // Measure only after the aksara font is in, or the links land in the wrong place.
      await document.fonts.load(`100px ${script.font}`, r.text).catch(() => undefined);
      if (mine !== request) return;
      error.hidden = true;
      render(text, r, animate);
    } catch {
      if (mine !== request) return;
      error.hidden = false;
    }
  }

  function render(text: string, r: Transliteration, animate: boolean): void {
    result = r;
    aksaraRow.lang = script.lang;
    aksaraRow.style.fontFamily = script.font;
    aksaraText.textContent = r.text || '\u00a0';
    latinRow.replaceChildren();
    segs = [];
    let cursor = 0;
    r.segments.forEach((s, i) => {
      if (s.latin.start > cursor) latinRow.append(h('span', { class: 'syl-gap' }, text.slice(cursor, s.latin.start).replace(/\s+/g, ' ')));
      const latin = text.slice(s.latin.start, s.latin.end);
      const choice = r.choices.find((c) => c.latin.start < s.latin.end && c.latin.end > s.latin.start);
      const btn = h('button', { type: 'button', class: `syl${choice?.source === 'default' ? ' is-cek' : ''}`, 'data-i': String(i) }, latin) as HTMLButtonElement;
      btn.addEventListener('pointerenter', () => setActive(i));
      btn.addEventListener('focus', () => setActive(i));
      latinRow.append(btn);
      segs.push({ latin, aksara: r.text.slice(s.aksara.start, s.aksara.end), start: s.aksara.start, end: s.aksara.end, btn, e: choice ? choice.source : 'none' });
      cursor = s.latin.end;
    });
    const firstCek = segs.findIndex((s) => s.e === 'default');
    status.replaceChildren(
      h('strong', { class: r.confidence === 'pasti' ? 'is-pasti' : 'is-cek' }, r.confidence === 'pasti' ? 'Pasti.' : 'Perlu cek.'),
      ` ${segs.length} suku kata, ditulis di perangkatmu menurut ${r.guideline}.`,
    );
    layout(animate);
    setActive(firstCek >= 0 ? firstCek : 0);
  }

  // Sizes the figure to the stage, then measures and draws the links.
  function layout(animate: boolean): void {
    const width = stage.clientWidth;
    if (!width || !segs.length) return;
    let size = Math.min(136, Math.max(52, width * 0.088));
    stage.style.setProperty('--aks', `${size}px`);
    const latinNeed = segs.reduce((sum, sg) => sum + sg.btn.getBoundingClientRect().width, 0) + size * 0.2 * Math.max(0, segs.length - 1);
    const need = Math.max(aksaraWidth(), latinNeed);
    if (need > width * 0.96) {
      size = Math.max(32, size * ((width * 0.96) / need));
      stage.style.setProperty('--aks', `${size}px`);
    }
    // Place each syllable straight above its aksara cluster, then push
    // neighbours apart until none overlap, so the links run nearly vertical.
    const base = stage.getBoundingClientRect().left;
    const min = size * 0.12;
    const items = segs.map((sg) => {
      const r = rangeRect(sg.start, sg.end);
      const w = sg.btn.getBoundingClientRect().width;
      const centre = r ? r.left + r.width / 2 - base : 0;
      return { sg, w, x: centre - w / 2, word: sg.btn.previousElementSibling?.classList.contains('syl-gap') ?? false };
    });
    for (let i = 1; i < items.length; i++) {
      const prev = items[i - 1]!;
      const it = items[i]!;
      const gap = it.word ? size * 0.3 : min;
      if (it.x < prev.x + prev.w + gap) it.x = prev.x + prev.w + gap;
    }
    const over = items.length ? items[items.length - 1]!.x + items[items.length - 1]!.w - width : 0;
    if (over > 0) for (const it of items) it.x -= over;
    if (items.length && items[0]!.x < 0) {
      const shift = -items[0]!.x;
      for (const it of items) it.x += shift;
    }
    for (const it of items) it.sg.btn.style.left = `${it.x}px`;
    draw(animate);
  }

  function aksaraWidth(): number {
    return rangeRect(0, aksaraText.length)?.width ?? 0;
  }

  function rangeRect(start: number, end: number): DOMRect | null {
    const range = document.createRange();
    const len = aksaraText.length;
    range.setStart(aksaraText, Math.min(start, len));
    range.setEnd(aksaraText, Math.min(end, len));
    const rects = [...range.getClientRects()].filter((r) => r.width > 0);
    if (!rects.length) return null;
    const left = Math.min(...rects.map((r) => r.left));
    const right = Math.max(...rects.map((r) => r.right));
    const top = Math.min(...rects.map((r) => r.top));
    const bottom = Math.max(...rects.map((r) => r.bottom));
    return new DOMRect(left, top, right - left, bottom - top);
  }

  const paths: SVGPathElement[] = [];
  const boxes: SVGRectElement[] = [];

  function draw(animate: boolean): void {
    const base = stage.getBoundingClientRect();
    svg.setAttribute('viewBox', `0 0 ${base.width} ${base.height}`);
    svg.replaceChildren();
    paths.length = 0;
    boxes.length = 0;
    const aksTop = aksaraRow.getBoundingClientRect().top - base.top;
    const size = parseFloat(stage.style.getPropertyValue('--aks')) || 120;
    segs.forEach((s, i) => {
      const l = s.btn.getBoundingClientRect();
      const a = rangeRect(s.start, s.end);
      if (!a) return;
      const x1 = l.left + l.width / 2 - base.left;
      const y1 = l.bottom - base.top + 6;
      const x2 = a.left + a.width / 2 - base.left;
      // Aim at the top of the letters, not the top of the line box.
      const y2 = aksTop + size * 0.42;
      const mid = (y1 + y2) / 2;
      const box = document.createElementNS(NS, 'rect');
      box.setAttribute('x', String(a.left - base.left - 4));
      box.setAttribute('y', String(aksTop + size * 0.32));
      box.setAttribute('width', String(a.width + 8));
      box.setAttribute('height', String(size * 1.08));
      box.setAttribute('rx', '4');
      box.setAttribute('class', 'link-box');
      const p = document.createElementNS(NS, 'path');
      p.setAttribute('d', `M${x1} ${y1} C${x1} ${mid}, ${x2} ${mid}, ${x2} ${y2}`);
      p.setAttribute('class', `link${s.e === 'default' ? ' is-cek' : ''}`);
      p.setAttribute('pathLength', '1');
      if (animate) p.style.animationDelay = `${120 + i * 70}ms`;
      else p.classList.add('is-static');
      const dot = document.createElementNS(NS, 'circle');
      dot.setAttribute('cx', String(x2));
      dot.setAttribute('cy', String(y2));
      dot.setAttribute('r', '3.5');
      dot.setAttribute('class', 'link-dot');
      svg.append(box, p, dot);
      paths[i] = p;
      boxes[i] = box;
    });
    if (active >= 0) mark(active);
  }

  function mark(i: number): void {
    segs.forEach((s, k) => {
      s.btn.classList.toggle('is-active', k === i);
      paths[k]?.classList.toggle('is-active', k === i);
      boxes[k]?.classList.toggle('is-active', k === i);
    });
  }

  function setActive(i: number): void {
    const s = segs[i];
    if (!s || !result) return;
    active = i;
    mark(i);
    glossLatin.textContent = s.latin;
    glossAksara.textContent = s.aksara;
    glossAksara.lang = script.lang;
    glossAksara.style.fontFamily = script.font;
    glossSigns.textContent = signNames(script.id, s.aksara);
    const notes: string[] = [];
    if (s.e === 'default') notes.push('Huruf e di sini bisa pepet atau taling, dan ejaannya tidak memberi tahu. Nawala memakai pepet dan menandainya perlu cek; kamu yang memilih di Tulis.');
    if (s.e === 'lexicon') notes.push('Bunyi e di kata ini diambil dari leksikon e, daftar kata yang lafalnya tidak diragukan.');
    if (/\uA9C0./u.test(s.aksara) || /\u1B44./u.test(s.aksara)) notes.push('Konsonan mati di tengah kata ditulis dengan pasangan di bawah aksara berikutnya.');
    if (!notes.length) notes.push('Arahkan kursor atau tekan Tab untuk membaca suku kata lain.');
    glossNote.textContent = notes.join(' ');
  }

  // Pointer over the aksara row picks the cluster under it.
  aksaraRow.addEventListener('pointermove', (e) => {
    const i = segs.findIndex((s) => {
      const r = rangeRect(s.start, s.end);
      return r && e.clientX >= r.left && e.clientX <= r.right;
    });
    if (i >= 0 && i !== active) setActive(i);
  });

  let timer = 0;
  input.addEventListener('input', () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void run(false), 140);
  });

  let frame = 0;
  new ResizeObserver(() => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => layout(false));
  }).observe(stage);

  let started = false;
  return {
    el,
    start() {
      if (started) return;
      started = true;
      void document.fonts.ready.then(() => run(true));
    },
  };
}
