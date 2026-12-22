// Periksa: checker for existing aksara text. The checker lands in the core
// next; until then this view says so plainly and shows what it will cover.
import { ListChecks, SpellCheck } from 'lucide';
import { CHECKER_AVAILABLE, check } from '../engine';
import { fill, fmt, h, icon, paginate } from '../dom';
import { scriptPicker } from '../picker';
import { currentScript, onScriptChange } from '../scripts';
import type { Finding } from '../types';

const PLANNED: [string, string][] = [
  ['JW-ORD', 'Urutan simpan sandhangan, misalnya taling yang tersimpan setelah konsonan.'],
  ['JW-PAS', 'Pasangan yang terpecah: pangkon dan huruf berikutnya tidak menyatu.'],
  ['JW-NUM', 'Angka yang belum diapit pada pangkat.'],
  ['JW-NFC', 'Teks yang belum dinormalkan, sehingga tampak sama tetapi tidak cocok saat dicari.'],
  ['JW-SND', 'Sandhangan ganda atau tidak pada tempatnya.'],
];

export function periksaView(): { el: HTMLElement; focus: () => void } {
  const { picker, note } = scriptPicker();
  const textarea = h('textarea', {
    'aria-label': 'Teks aksara yang akan diperiksa',
    placeholder: 'Tempel teks aksara dari papan atau dokumen',
    spellcheck: 'false',
  });
  const wrap = h('div', { class: 'editor is-aksara' }, textarea);
  const inLabel = h('span', { class: 'eyebrow' });
  const runBtn = h('button', { class: 'btn btn-primary', type: 'button', disabled: !CHECKER_AVAILABLE }, icon(SpellCheck, 16), 'Periksa');
  const outBody = h('div', { class: 'panel-body' });
  const outStatus = h('span', { class: 'status' });
  let findings: Finding[] = [];
  let page = 1;

  function renderWaiting(): void {
    outStatus.textContent = '';
    fill(outBody,
      h(
        'div',
        { class: 'state', style: 'max-width:none;align-content:start' },
        icon(ListChecks, 28),
        h('h2', {}, 'Pemeriksa menyusul'),
        h(
          'p',
          {},
          'Pemeriksa tata tulis sedang ditambahkan ke inti Nawala. Sampai siap, bagian ini sengaja kosong: tidak ada temuan contoh yang dikarang. Yang akan diperiksa:',
        ),
        h('ul', { class: 'plan' }, PLANNED.map(([code, text]) => h('li', {}, h('code', {}, code), h('span', {}, text)))),
      ),
    );
  }

  function renderFindings(): void {
    if (findings.length === 0) {
      outStatus.className = 'status status-pasti';
      outStatus.textContent = 'tidak ada temuan';
      fill(outBody, h('div', { class: 'state' }, h('h2', {}, 'Tidak ada kesalahan yang ditemukan'), h('p', {}, 'Teks ini sudah sesuai kaidah yang diperiksa.')));
      return;
    }
    outStatus.className = 'status status-salah';
    outStatus.textContent = `${fmt(findings.length)} temuan`;
    const { slice, footer, pages } = paginate(findings, page, (p) => {
      page = p;
      renderFindings();
    });
    fill(outBody,
      h(
        'table',
        { class: 'table' },
        h('tbody', {}, slice.map((f) => h('tr', {}, h('td', { class: 'mono' }, f.code), h('td', {}, f.message), h('td', { class: 'muted' }, f.safe ? 'perbaikan aman' : 'perlu keputusan')))),
      ),
      pages > 1 ? footer : null,
    );
  }

  runBtn.addEventListener('click', async () => {
    try {
      findings = await check(textarea.value, currentScript().id);
      page = 1;
      renderFindings();
    } catch {
      renderWaiting();
    }
  });

  const paint = () => {
    inLabel.textContent = currentScript().label;
    textarea.style.fontFamily = currentScript().font;
  };
  paint();
  onScriptChange(paint);
  renderWaiting();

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
        h('p', { class: 'lede' }, 'Untuk guru dan penyuluh: tempel teks aksara, lalu dapatkan daftar kesalahan dengan kode aturan, alasan, dan usulan perbaikan.'),
      ),
    ),
    h('div', { class: 'toolbar' }, picker, note),
    h(
      'div',
      { class: 'pair' },
      h(
        'section',
        { class: 'panel', 'aria-label': 'Teks aksara' },
        h('div', { class: 'panel-head' }, inLabel),
        h('div', { class: 'panel-body' }, wrap),
        h('div', { class: 'panel-foot' }, h('span', {}, CHECKER_AVAILABLE ? 'Teks dinormalkan (NFC) sebelum diperiksa.' : 'Tombol Periksa aktif setelah pemeriksa selesai.'), runBtn),
      ),
      h('section', { class: 'panel', 'aria-label': 'Temuan' }, h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Temuan'), outStatus), outBody),
    ),
  );

  return { el, focus: () => textarea.focus() };
}
