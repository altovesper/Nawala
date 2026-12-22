// Baca: aksara to Latin.
import { BookOpen, CircleAlert, RefreshCw } from 'lucide';
import { engineReady, read, transliterate } from '../engine';
import { Editor, Linker, segmentSpans } from '../highlight';
import { fill, fmt, h, icon } from '../dom';
import { scriptPicker } from '../picker';
import { currentScript, onScriptChange } from '../scripts';
import type { Reading } from '../types';

export function bacaView(): { el: HTMLElement; focus: () => void } {
  let linker: Linker | null = null;
  let result: Reading | null = null;
  let state: 'loading' | 'ready' | 'error' = 'loading';
  let errorText = '';
  let request = 0;

  const editor = new Editor({
    label: 'Teks aksara',
    placeholder: 'Tempel teks aksara di sini',
    aksara: true,
    linker: () => linker,
  });
  const { picker, note } = scriptPicker();
  const inLabel = h('span', { class: 'eyebrow' });
  const count = h('span', { class: 'mono' });
  const outBody = h('div', { class: 'panel-body' });
  const outFoot = h('div', { class: 'panel-foot' });

  const pair = h(
    'div',
    { class: 'pair' },
    h(
      'section',
      { class: 'panel', 'aria-label': 'Aksara' },
      h('div', { class: 'panel-head' }, inLabel, count),
      h('div', { class: 'panel-body' }, editor.el),
      h('div', { class: 'panel-foot' }, h('span', {}, 'Teks dari papan lama, dokumen, atau hasil salin dari Tulis.')),
    ),
    h(
      'section',
      { class: 'panel', 'aria-label': 'Latin' },
      h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Latin')),
      outBody,
      outFoot,
    ),
  );

  const el = h(
    'div',
    { class: 'view', id: 'view-baca' },
    h(
      'header',
      { class: 'view-head' },
      h(
        'div',
        {},
        h('span', { class: 'eyebrow' }, 'Baca'),
        h('h1', {}, 'Tempel aksara, baca Latinnya.'),
        h('p', { class: 'lede' }, 'Untuk memastikan isi papan lama sebelum diganti, atau membaca ulang hasil Tulis. Setiap suku kata tetap tersambung ke aksaranya.'),
      ),
    ),
    h('div', { class: 'toolbar' }, picker, note),
    pair,
  );
  linker = new Linker(pair);

  async function sample(): Promise<void> {
    try {
      const out = await transliterate('Toko Roti Sari', { script: currentScript().id, spacing: 'keep', eChoices: [] });
      editor.value = out.text;
      void run();
    } catch {
      /* the error state already explains a failed engine */
    }
  }

  function render(): void {
    const script = currentScript();
    inLabel.textContent = script.label;
    editor.el.style.setProperty('font-family', script.font);
    editor.textarea.style.fontFamily = script.font;
    count.textContent = `${fmt([...editor.value].length)} karakter`;
    if (state === 'loading') {
      fill(outBody, h('div', { class: 'skeleton', 'aria-label': 'Memuat mesin aksara' }, h('span'), h('span'), h('span')));
      fill(outFoot, h('span', {}, 'Memuat mesin aksara di perangkat…'));
      return;
    }
    if (state === 'error') {
      fill(outBody,
        h(
          'div',
          { class: 'state is-error', role: 'alert' },
          icon(CircleAlert, 28),
          h('h2', {}, 'Teks ini belum bisa dibaca'),
          h('p', {}, `Mesin aksara mengembalikan galat: ${errorText}. Periksa aksara yang dipilih di atas, atau muat ulang halaman.`),
          h('div', { class: 'state-actions' }, h('button', { class: 'btn', type: 'button', onclick: () => location.reload() }, icon(RefreshCw, 16), 'Muat ulang')),
        ),
      );
      fill(outFoot, );
      return;
    }
    if (!editor.value.trim() || !result) {
      fill(outBody,
        h(
          'div',
          { class: 'state' },
          icon(BookOpen, 28),
          h('h2', {}, 'Latinnya muncul di sini'),
          h('p', {}, `Tempel teks ${script.label.toLowerCase()} di sebelah kiri. Tidak punya contoh? Pakai hasil Tulis untuk “Toko Roti Sari”.`),
          h('div', { class: 'state-actions' }, h('button', { class: 'btn', type: 'button', onclick: () => void sample() }, 'Pakai contoh')),
        ),
      );
      fill(outFoot, );
      return;
    }
    const out = h('div', { class: 'echo', style: 'font:400 24px/1.8 var(--sans);color:var(--ink);margin:0' });
    out.append(segmentSpans(result.text, result.segments, 'latin'));
    fill(outBody, out);
    const unread = [...editor.value].length > 0 && result.segments.length === 0;
    fill(outFoot,
      unread
        ? h('span', { class: 'status status-cek' }, 'Tidak ada aksara yang dikenali. Pastikan teksnya memang aksara yang dipilih.')
        : h('span', {}, 'Pepet dibaca e, taling dibaca é. Huruf kapital tidak dipulihkan.'),
      h('span', { class: 'mono' }, `${fmt(result.segments.length)} suku kata`),
    );
    linker?.refresh();
  }

  async function run(): Promise<void> {
    const id = ++request;
    try {
      const out = await read(editor.value, currentScript().id);
      if (id !== request) return;
      result = out;
      state = 'ready';
    } catch (error) {
      if (id !== request) return;
      state = 'error';
      errorText = error instanceof Error ? error.message : String(error);
    }
    editor.paint(result?.segments ?? [], 'aksara');
    render();
  }

  editor.textarea.addEventListener('input', () => void run());
  onScriptChange(() => void run());
  render();
  engineReady()
    .then(() => run())
    .catch((error: unknown) => {
      state = 'error';
      errorText = error instanceof Error ? error.message : String(error);
      render();
    });

  return { el, focus: () => editor.textarea.focus() };
}
