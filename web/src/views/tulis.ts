// Tulis: Latin to aksara with linked highlights and e choices.
import { Check, CircleAlert, Copy, PenLine, RefreshCw } from 'lucide';
import { engineReady, transliterate } from '../engine';
import { Linker, Editor, segmentSpans } from '../highlight';
import { fill, fmt, h, icon, paginate } from '../dom';
import { scriptPicker } from '../picker';
import { currentScript, onScriptChange } from '../scripts';
import type { Choice, EVowel, Segment, Transliteration } from '../types';

const SAMPLE = 'Warung Sate Pak Slamet';
const INPUT_KEY = 'nawala.tulis';
const SPACING_KEY = 'nawala.spasi';

/** Shifts choice offsets after an edit so earlier decisions stay on their e. */
function shiftChoices(choices: Map<number, EVowel>, before: string, after: string): Map<number, EVowel> {
  let prefix = 0;
  while (prefix < before.length && prefix < after.length && before[prefix] === after[prefix]) prefix++;
  let suffix = 0;
  while (
    suffix < before.length - prefix &&
    suffix < after.length - prefix &&
    before[before.length - 1 - suffix] === after[after.length - 1 - suffix]
  )
    suffix++;
  const removedEnd = before.length - suffix;
  const delta = after.length - before.length;
  const next = new Map<number, EVowel>();
  for (const [at, v] of choices) {
    if (at < prefix) next.set(at, v);
    else if (at >= removedEnd) next.set(at + delta, v);
  }
  return next;
}

function wordAround(text: string, at: number): { start: number; end: number } {
  let start = at;
  let end = at + 1;
  while (start > 0 && /[\p{L}\p{M}'’-]/u.test(text[start - 1])) start--;
  while (end < text.length && /[\p{L}\p{M}'’-]/u.test(text[end])) end++;
  return { start, end };
}

function aksaraFor(result: Transliteration, start: number, end: number): string {
  return result.segments
    .filter((s: Segment) => s.latin.start >= start && s.latin.end <= end)
    .map((s) => result.text.slice(s.aksara.start, s.aksara.end))
    .join('');
}

export function tulisView(): { el: HTMLElement; focus: () => void; open: (text: string) => void } {
  let choices = new Map<number, EVowel>();
  let last = localStorage.getItem(INPUT_KEY) ?? SAMPLE;
  let result: Transliteration | null = null;
  let request = 0;
  let page = 1;
  let state: 'loading' | 'ready' | 'error' = 'loading';
  let errorText = '';
  let lastAksara = '';

  let linker: Linker | null = null;
  const editor = new Editor({
    label: 'Teks Latin',
    placeholder: 'Ketik di sini, misalnya Toko Roti Sari',
    value: last,
    linker: () => linker,
  });

  const spacing = h('input', { type: 'checkbox', id: 'spasi' });
  spacing.checked = localStorage.getItem(SPACING_KEY) === 'keep';
  const { picker, note } = scriptPicker();

  const aksaraLabel = h('span', { class: 'eyebrow' });
  const status = h('span', { class: 'status', 'aria-live': 'polite' });
  const copyLabel = () => [icon(Copy, 16), h('span', { class: 'hide-phone' }, 'Salin aksara')];
  const copyBtn = h('button', { class: 'btn btn-quiet copy-btn', type: 'button', disabled: true, 'aria-label': 'Salin aksara' }, ...copyLabel());
  const outBody = h('div', { class: 'panel-body' });
  const outFoot = h('div', { class: 'panel-foot' });
  const count = h('span', { class: 'mono' });

  const latinPanel = h(
    'section',
    { class: 'panel', 'aria-label': 'Latin' },
    h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Latin'), count),
    h('div', { class: 'panel-body' }, editor.el),
    h(
      'div',
      { class: 'panel-foot' },
      h('span', {}, 'Ketik ', h('kbd', {}, 'ê'), ' untuk pepet atau ', h('kbd', {}, 'é'), ' untuk taling agar hasilnya pasti.'),
      h('span', { class: 'hide-phone kbd-hint' }, h('kbd', {}, '/'), ' untuk mengetik'),
    ),
  );
  const aksaraPanel = h(
    'section',
    { class: 'panel', 'aria-label': 'Aksara' },
    h('div', { class: 'panel-head' }, h('span', { class: 'panel-title' }, aksaraLabel, status), copyBtn),
    outBody,
    outFoot,
  );
  const pair = h('div', { class: 'pair' }, latinPanel, aksaraPanel);
  const choicePanel = h('section', { class: 'panel section', 'aria-label': 'Pilihan e' });

  const el = h(
    'div',
    { class: 'view', id: 'view-tulis' },
    h(
      'header',
      { class: 'view-head' },
      h(
        'div',
        {},
        h('span', { class: 'eyebrow' }, 'Tulis · Latin ke aksara'),
        h('h1', {}, 'Tulis namamu, lihat ', h('em', {}, 'aksaranya'), '.'),
        h('p', { class: 'lede' }, 'Nama toko, nama jalan, atau namamu sendiri. Arahkan kursor ke satu suku kata, pasangannya di sisi lain ikut menyala. Kalau bunyi e-nya ragu, kamu yang memilih.'),
      ),
    ),
    h('div', { class: 'toolbar' }, picker, h('label', { class: 'check', for: 'spasi' }, spacing, 'Spasi antarkata'), note),
    pair,
    choicePanel,
  );
  linker = new Linker(pair, (i) => {
    for (const row of choicePanel.querySelectorAll('tr[data-word]')) row.classList.remove('is-active');
    if (i === null || !result) return;
    const seg = result.segments[i];
    for (const row of choicePanel.querySelectorAll<HTMLElement>('tr[data-word]')) {
      const [s, e] = row.dataset.word!.split('-').map(Number);
      if (seg && seg.latin.start >= s && seg.latin.end <= e) row.classList.add('is-active');
    }
  });

  /** Choices nobody has decided yet; only these keep the result at perlu cek. */
  function undecided(r: Transliteration): Choice[] {
    return r.choices.filter((c) => c.source === 'default' && !choices.has(c.latin.start));
  }

  function isChoice(choicesList: Choice[]) {
    return (span: { start: number; end: number }) =>
      choicesList.some((c) => c.latin.start >= span.start && c.latin.end <= span.end) ? ['is-choice'] : [];
  }

  function renderOutput(): void {
    const script = currentScript();
    aksaraLabel.textContent = script.label;
    count.textContent = `${fmt(editor.value.length)} karakter`;
    copyBtn.disabled = !result || result.text.length === 0;

    if (state === 'loading') {
      status.textContent = '';
      fill(outBody,
        h('div', { class: 'skeleton', 'aria-label': 'Memuat mesin aksara' }, h('span'), h('span'), h('span')),
      );
      fill(outFoot, h('span', {}, 'Menyiapkan mesin aksara di perangkatmu…'));
      return;
    }
    if (state === 'error') {
      status.textContent = '';
      fill(outBody,
        h(
          'div',
          { class: 'state is-error', role: 'alert' },
          icon(CircleAlert, 28),
          h('h2', {}, 'Mesin aksaranya belum mau jalan'),
          h('p', {}, `Muat ulang halaman. Kalau tetap gagal, browser ini mungkin belum mendukung WebAssembly; coba Chrome, Firefox, atau Safari terbaru. (${errorText})`),
          h('div', { class: 'state-actions' }, h('button', { class: 'btn btn-primary', type: 'button', onclick: () => location.reload() }, icon(RefreshCw, 16), 'Muat ulang')),
        ),
      );
      fill(outFoot, );
      return;
    }
    if (!editor.value.trim()) {
      status.textContent = '';
      lastAksara = '';
      const sample = h('div', { class: 'sample', 'aria-hidden': 'true' });
      fill(outBody,
        h(
          'div',
          { class: 'state' },
          sample,
          h('h2', {}, 'Aksaranya muncul di sini'),
          h('p', {}, 'Ketik apa saja di kolom Latin. Hasilnya tampil langsung, suku kata demi suku kata.'),
          h(
            'div',
            { class: 'state-actions' },
            h('button', { class: 'btn', type: 'button', onclick: () => open(script.sample) }, icon(PenLine, 16), `Tulis “${script.sample}”`),
          ),
        ),
      );
      // The sample name writes itself onto the leaf, left to right.
      transliterate(script.sample, { script: script.id, spacing: 'continuous', eChoices: [] })
        .then((r) => {
          if (!sample.isConnected) return;
          fill(sample,
            h('span', { class: 'sample-aksara', lang: script.lang, style: `font-family:${script.font}` }, r.text),
            h('span', { class: 'sample-latin' }, script.sample),
          );
        })
        .catch(() => undefined);
      fill(outFoot, h('span', {}, result?.guideline ? `Pedoman: ${result.guideline}` : ''));
      return;
    }
    if (!result) return;

    const total = result.choices.length;
    const n = undecided(result).length;
    status.className = `status ${n ? 'status-cek' : 'status-pasti'}`;
    status.textContent = n ? `perlu cek (${fmt(n)} pilihan)` : total ? `pasti (${fmt(total)} dipilih)` : 'pasti';

    // Only a change after the first result settles in; the first paint stays still.
    const changed = lastAksara !== '' && result.text !== lastAksara;
    lastAksara = result.text;
    const lontar = h('div', { class: changed ? 'lontar is-new' : 'lontar', lang: script.lang, style: `font-family:${script.font}` });
    lontar.append(segmentSpans(result.text, result.segments, 'aksara'));
    const echo = h('div', { class: 'echo', 'aria-hidden': 'true' });
    echo.append(segmentSpans(editor.value, result.segments, 'latin', isChoice(result.choices)));
    fill(outBody, lontar, echo);
    fill(outFoot, h('span', {}, 'Pedoman: ', h('strong', {}, result.guideline)), h('span', { class: 'mono' }, `${fmt(result.segments.length)} suku kata`));
    linker?.refresh();
  }

  function renderChoices(): void {
    if (state !== 'ready' || !result || !editor.value.trim()) {
      choicePanel.hidden = true;
      return;
    }
    choicePanel.hidden = false;
    const text = editor.value;
    const list = result.choices;
    const head = h(
      'div',
      { class: 'panel-head' },
      h('span', { class: 'eyebrow' }, 'Pilihan bunyi e'),
      (() => {
        const left = undecided(result!).length;
        if (!list.length) return h('span', { class: 'status status-pasti' }, 'tidak ada');
        return h('span', { class: `status ${left ? 'status-cek' : 'status-pasti'}` }, left ? `${fmt(left)} belum dipilih` : 'semua sudah dipilih');
      })(),
    );
    if (list.length === 0) {
      fill(choicePanel,
        head,
        h(
          'p',
          { class: 'panel-body panel-text' },
          currentScript().id === 'sunda'
            ? 'Di aksara Sunda, e tanpa aksen selalu dibaca pepet, jadi tidak ada yang perlu dipilih. Tulis é kalau bunyinya taling.'
            : 'Tidak ada e yang perlu dipilih. Bunyinya sudah jelas dari ejaan, atau sudah kamu tulis dengan ê dan é.',
        ),
      );
      return;
    }
    const { slice, footer, pages } = paginate(list, page, (p) => {
      page = p;
      renderChoices();
    });
    const rows = slice.map((c) => {
      const w = wordAround(text, c.latin.start);
      const word = h(
        'span',
        { class: 'word' },
        text.slice(w.start, c.latin.start),
        h('mark', {}, text.slice(c.latin.start, c.latin.end)),
        text.slice(c.latin.end, w.end),
      );
      const toggle = h('div', { class: 'segmented', role: 'radiogroup', 'aria-label': `Bunyi e pada ${text.slice(w.start, w.end)}` });
      for (const v of ['pepet', 'taling'] as const) {
        toggle.append(
          h(
            'button',
            {
              type: 'button',
              role: 'radio',
              'aria-checked': String(c.chosen === v),
              onclick: () => {
                choices.set(c.latin.start, v);
                void run();
              },
            },
            v,
          ),
        );
      }
      return h(
        'tr',
        { 'data-word': `${w.start}-${w.end}` },
        h('td', {}, word),
        h('td', {}, toggle),
        h(
          'td',
          { class: 'hide-phone muted reads-as' },
          c.chosen === 'pepet' ? 'ê seperti pada “emas”' : 'é seperti pada “sate”',
          choices.has(c.latin.start)
            ? null
            : c.source === 'lexicon'
              ? h('span', { class: 'status-pasti' }, ' · dari kamus')
              : h('span', { class: 'status-cek' }, ' · bawaan, belum dipilih'),
        ),
        h('td', { class: 'word-aksara', lang: currentScript().lang, style: `font-family:${currentScript().font}` }, aksaraFor(result!, w.start, w.end)),
      );
    });
    const table = h(
      'table',
      { class: 'table' },
      h('thead', {}, h('tr', {}, h('th', {}, 'Kata'), h('th', {}, 'Bunyi e'), h('th', { class: 'hide-phone' }, 'Dibaca'), h('th', { style: 'text-align:right' }, 'Aksara kata'))),
      h('tbody', {}, rows),
    );
    fill(choicePanel, head, table, pages > 1 ? footer : null);
  }

  async function run(): Promise<void> {
    const text = editor.value;
    localStorage.setItem(INPUT_KEY, text);
    const id = ++request;
    try {
      const out = await transliterate(text, {
        script: currentScript().id,
        spacing: spacing.checked ? 'keep' : 'continuous',
        eChoices: [...choices].map(([at, vowel]) => ({ at, vowel })),
      });
      if (id !== request) return;
      result = out;
      state = 'ready';
    } catch (error) {
      if (id !== request) return;
      state = 'error';
      errorText = error instanceof Error ? error.message : String(error);
    }
    editor.paint(result?.segments ?? [], 'latin', isChoice(result?.choices ?? []));
    renderOutput();
    renderChoices();
  }

  editor.textarea.addEventListener('input', () => {
    choices = shiftChoices(choices, last, editor.value);
    last = editor.value;
    page = 1;
    void run();
  });
  spacing.addEventListener('change', () => {
    localStorage.setItem(SPACING_KEY, spacing.checked ? 'keep' : 'continuous');
    void run();
  });
  onScriptChange(() => void run());

  copyBtn.addEventListener('click', async () => {
    if (!result) return;
    try {
      await navigator.clipboard.writeText(result.text);
      fill(copyBtn, icon(Check, 16), 'Tersalin');
      copyBtn.dataset.done = 'true';
    } catch {
      fill(copyBtn, icon(CircleAlert, 16), 'Pilih teks lalu Ctrl+C');
    }
    setTimeout(() => {
      fill(copyBtn, ...copyLabel());
      delete copyBtn.dataset.done;
    }, 2000);
  });

  renderOutput();
  renderChoices();
  engineReady()
    .then(() => run())
    .catch((error: unknown) => {
      state = 'error';
      errorText = error instanceof Error ? error.message : String(error);
      renderOutput();
      renderChoices();
    });

  function open(text: string): void {
    editor.value = text;
    last = text;
    choices = new Map();
    page = 1;
    void run();
  }

  return { el, focus: () => editor.textarea.focus(), open };
}
