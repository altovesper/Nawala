// Periksa: checks existing aksara text and offers fixes.
import { Check, CircleAlert, ListChecks, RefreshCw, Undo2, Wrench } from 'lucide';
import { check, engineReady, fixAll, fixOne } from '../engine';
import { Editor, Linker } from '../highlight';
import { fill, fmt, h, icon, paginate } from '../dom';
import { scriptPicker } from '../picker';
import { currentScript, onScriptChange } from '../scripts';
import type { Finding, Segment } from '../types';

// "toko roti sari" with mistakes: toko typed in visual order (taling first),
// a doubled wulu, and a stray tarung with no taling at the end. Three safe
// fixes and one that needs a decision.
const SAMPLE_JAWA =
  '\uA9BA\uA9A0\uA9B4\uA9BA\uA98F\uA9B4 \uA9AB\uA9BA\uA9B4\uA9A0\uA9B6\uA9B6 \uA9B1\uA9AB\uA9B6 \uA98F\uA9B4';

export function periksaView(): { el: HTMLElement; focus: () => void } {
  let linker: Linker | null = null;
  let findings: Finding[] = [];
  let state: 'loading' | 'ready' | 'error' = 'loading';
  let errorText = '';
  let request = 0;
  let page = 1;
  let undo: { text: string; count: number } | null = null;

  const { picker, note } = scriptPicker();
  const editor = new Editor({
    label: 'Teks aksara yang diperiksa',
    placeholder: 'Tempel teks aksara dari papan atau dokumen',
    aksara: true,
    linker: () => linker,
  });
  const inLabel = h('span', { class: 'eyebrow' });
  const count = h('span', { class: 'mono' });
  const fixAllBtn = h('button', { class: 'btn btn-primary', type: 'button', disabled: true }, icon(Wrench, 16), 'Terapkan semua perbaikan aman');
  const inFoot = h('div', { class: 'panel-foot' });
  const outPanel = h('section', { class: 'panel', 'aria-label': 'Temuan' });

  const pair = h(
    'div',
    { class: 'pair' },
    h('section', { class: 'panel', 'aria-label': 'Teks aksara' }, h('div', { class: 'panel-head' }, inLabel, count), h('div', { class: 'panel-body' }, editor.el), inFoot),
    outPanel,
  );

  const el = h(
    'div',
    { class: 'view', id: 'view-periksa' },
    h(
      'header',
      { class: 'view-head' },
      h(
        'div',
        {},
        h('span', { class: 'eyebrow' }, 'Periksa'),
        h('h1', {}, 'Periksa tulisan aksara yang sudah ada.'),
        h('p', { class: 'lede' }, 'Untuk guru dan penyuluh: tempel teks aksara, lalu dapatkan daftar kesalahan dengan kode aturan, alasan, dan usulan perbaikan. Perbaikan aman tidak mengubah bunyi teks.'),
      ),
    ),
    h('div', { class: 'toolbar' }, picker, note),
    pair,
  );
  linker = new Linker(pair);

  const safeCount = () => findings.filter((f) => f.safe && f.fix).length;

  function setText(text: string): void {
    editor.value = text;
    void run();
  }

  function renderInput(): void {
    const script = currentScript();
    inLabel.textContent = script.label;
    editor.textarea.style.fontFamily = script.font;
    count.textContent = `${fmt([...editor.value].length)} karakter`;
    fixAllBtn.disabled = state !== 'ready' || safeCount() === 0;
    const restore = () => {
      if (!undo) return;
      const text = undo.text;
      undo = null;
      setText(text);
    };
    fill(
      inFoot,
      undo
        ? h(
            'span',
            { style: 'display:inline-flex;align-items:center;gap:8px' },
            h('span', { class: 'status-pasti' }, `${fmt(undo.count)} perbaikan diterapkan.`),
            h('button', { class: 'btn btn-quiet', type: 'button', onclick: restore }, icon(Undo2, 16), 'Urungkan'),
          )
        : h('span', {}, 'Teks dinormalkan (NFC) sebelum diperiksa.'),
      fixAllBtn,
    );
  }

  function renderFindings(): void {
    const script = currentScript();
    const head = (status: HTMLElement | null) => h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Temuan'), status);
    const body = (...children: (HTMLElement | null)[]) => h('div', { class: 'panel-body' }, ...children);
    if (state === 'loading') {
      fill(outPanel, head(null), body(h('div', { class: 'skeleton', 'aria-label': 'Memuat pemeriksa' }, h('span'), h('span'), h('span'))));
      return;
    }
    if (state === 'error') {
      fill(
        outPanel,
        head(null),
        body(
          h(
            'div',
            { class: 'state is-error', role: 'alert' },
            icon(CircleAlert, 28),
            h('h2', {}, 'Pemeriksa tidak bisa berjalan'),
            h('p', {}, `Mesin aksara mengembalikan galat: ${errorText}. Muat ulang halaman; jika tetap gagal, coba browser lain.`),
            h('div', { class: 'state-actions' }, h('button', { class: 'btn', type: 'button', onclick: () => location.reload() }, icon(RefreshCw, 16), 'Muat ulang')),
          ),
        ),
      );
      return;
    }
    if (!editor.value.trim()) {
      fill(
        outPanel,
        head(null),
        body(
          h(
            'div',
            { class: 'state' },
            icon(ListChecks, 28),
            h('h2', {}, 'Temuannya muncul di sini'),
            h('p', {}, `Tempel teks ${script.label.toLowerCase()} di sebelah kiri. Setiap kesalahan disorot di teks, lengkap dengan kode aturan, alasan, dan perbaikannya.`),
            script.id === 'jawa'
              ? h('div', { class: 'state-actions' }, h('button', { class: 'btn', type: 'button', onclick: () => setText(SAMPLE_JAWA) }, 'Pakai contoh yang salah tulis'))
              : null,
          ),
        ),
      );
      return;
    }
    if (findings.length === 0) {
      fill(
        outPanel,
        head(h('span', { class: 'status status-pasti' }, 'tidak ada temuan')),
        body(
          h(
            'div',
            { class: 'state' },
            icon(Check, 28),
            h('h2', {}, 'Tidak ada kesalahan yang ditemukan'),
            h('p', {}, `Teks ini sesuai dengan kaidah ${script.label} yang diperiksa Nawala. Untuk papan resmi, tinjauan penyuluh bahasa tetap disarankan.`),
          ),
        ),
      );
      return;
    }

    const indexed = findings.map((f, i) => ({ f, i }));
    const { slice, footer, pages } = paginate(indexed, page, (p) => {
      page = p;
      renderFindings();
    });
    const rows = slice.map(({ f, i }) => {
      const fixOneClick = async () => {
        const before = editor.value;
        const after = await fixOne(before, script.id, i);
        undo = { text: before, count: 1 };
        setText(after);
      };
      let note: HTMLElement | null = null;
      if (f.fix && !f.safe) {
        note = h(
          'p',
          { class: 'finding-note' },
          'Usulan: ',
          h('span', { class: 'finding-aksara', lang: script.lang, style: `font-family:${script.font}` }, f.fix.replacement || '(hapus)'),
          ' · perlu keputusan, tidak diterapkan otomatis',
        );
      } else if (!f.fix) {
        note = h('p', { class: 'finding-note' }, 'Tidak ada perbaikan otomatis; perbaiki secara manual.');
      }
      return h(
        'tr',
        { class: 'seg finding-row', 'data-seg': String(i) },
        h('td', { class: 'finding-code' }, h('code', {}, f.code)),
        h('td', {}, h('p', { class: 'finding-message' }, f.message), note),
        h('td', { class: 'finding-action' }, f.safe && f.fix ? h('button', { class: 'btn', type: 'button', onclick: fixOneClick }, 'Perbaiki') : null),
      );
    });
    const safe = safeCount();
    fill(
      outPanel,
      head(h('span', { class: 'status status-salah' }, `${fmt(findings.length)} temuan${safe ? `, ${fmt(safe)} bisa diperbaiki otomatis` : ''}`)),
      h('table', { class: 'table findings' }, h('tbody', {}, rows)),
      h('div', { style: 'flex:1' }),
      pages > 1 ? footer : null,
    );
    linker?.refresh();
  }

  function render(): void {
    const segments: Segment[] = findings.map((f) => ({ latin: f.range, aksara: f.range }));
    editor.paint(segments, 'aksara', () => ['finding']);
    renderInput();
    renderFindings();
  }

  async function run(): Promise<void> {
    const id = ++request;
    const text = editor.value;
    try {
      const out = text.trim() ? await check(text, currentScript().id) : [];
      if (id !== request) return;
      findings = out;
      state = 'ready';
    } catch (error) {
      if (id !== request) return;
      state = 'error';
      errorText = error instanceof Error ? error.message : String(error);
    }
    page = Math.min(page, Math.max(1, Math.ceil(findings.length / 5)));
    render();
  }

  fixAllBtn.addEventListener('click', async () => {
    const before = editor.value;
    const n = safeCount();
    const after = await fixAll(before, currentScript().id);
    undo = { text: before, count: n };
    setText(after);
  });
  editor.textarea.addEventListener('input', () => {
    undo = null;
    page = 1;
    void run();
  });
  onScriptChange(() => {
    page = 1;
    void run();
  });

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
