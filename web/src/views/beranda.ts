// Beranda: the landing page. It tells the story before the tools, in the
// order every SCRIPTA product uses: offer, features, proof, how it works,
// closing.
import { ArrowRight, BookMarked, Camera, Cpu, PenLine, ShieldCheck, SpellCheck, WifiOff, type IconNode } from 'lucide';
import { engineReady, transliterate } from '../engine';
import { h, icon } from '../dom';
import { SCRIPTS } from '../scripts';

const DEMO_DEFAULT = 'Toko Roti Sari';

interface Feature {
  id: string;
  eyebrow: string;
  title: string;
  body: string;
  points: string[];
  link: { href: string; label: string; icon: IconNode };
  shot: { src: string; alt: string; phone?: boolean };
}

const FEATURES: Feature[] = [
  {
    id: 'tulis',
    eyebrow: '01 · Tulis',
    title: 'Ketik nama, aksaranya langsung jadi.',
    body: 'Setiap suku kata tersambung ke aksaranya. Kalau bunyi e tidak bisa ditentukan dari ejaan, Nawala tidak menebak diam-diam: kata itu ditandai perlu cek dan kamu yang memilih.',
    points: ['Aksara Jawa, Sunda, dan Bali', 'Pedoman yang diikuti tertulis di setiap hasil'],
    link: { href: '#tulis', label: 'Buka Tulis', icon: PenLine },
    shot: { src: './landing/web-tulis.webp', alt: 'Layar Tulis: Warung Sate Pak Slamet ditulis dalam aksara Jawa, satu kata ditandai perlu cek.' },
  },
  {
    id: 'kamera',
    eyebrow: '02 · Kamera',
    title: 'Arahkan ponsel ke papan, aksaranya menempel di atasnya.',
    body: 'Huruf Latin di papan dibaca langsung di ponsel, lalu aksaranya digambar tepat di posisi teks aslinya. Fotonya tidak pernah dikirim ke server.',
    points: ['Bisa dipasang sebagai aplikasi dari browser', 'Tetap jalan tanpa sinyal setelah dibuka sekali'],
    link: { href: '#kamera', label: 'Buka Kamera', icon: Camera },
    shot: { src: './landing/mobile-kamera.webp', alt: 'Layar Kamera di ponsel: papan Toko Roti Sari dengan aksara Jawa menempel di atasnya.', phone: true },
  },
  {
    id: 'periksa',
    eyebrow: '03 · Periksa',
    title: 'Tempel teks aksara, temukan yang salah urut.',
    body: 'Teks aksara dari dokumen lain sering tampak benar tetapi urutan kodenya salah, sehingga rusak saat dicari atau disalin. Periksa menunjukkan letaknya dan memperbaiki yang aman diperbaiki.',
    points: ['Setiap temuan punya kode dan penjelasan', 'Perbaikan aman tidak mengubah bacaan'],
    link: { href: '#periksa', label: 'Buka Periksa', icon: SpellCheck },
    shot: { src: './landing/web-periksa.webp', alt: 'Layar Periksa: empat temuan pada teks aksara Jawa, satu tersisa setelah perbaikan aman.' },
  },
];

const NUMBERS: [string, string, string][] = [
  ['91,7%', 'Jawa', 'cocok persis pada 181 kata uji'],
  ['88,3%', 'Sunda', 'cocok persis pada 179 kata uji'],
  ['93,1%', 'Bali', 'cocok persis pada 175 kata uji'],
  ['±4 µs', 'per nama', 'di laptop Ryzen 5, inti Rust'],
];

const STEPS: { icon: IconNode; title: string; body: string }[] = [
  { icon: Cpu, title: 'Inti Rust', body: 'Kaidah tiap aksara disimpan sebagai data, bukan ditanam di kode. Satu inti dipakai web, CLI, dan API.' },
  { icon: WifiOff, title: 'WebAssembly di perangkat', body: 'Inti yang sama berjalan di browser lewat WASM, sekitar 210 KB terkompresi. Teks tidak meninggalkan perangkatmu.' },
  { icon: Camera, title: 'OCR di ponsel', body: 'Tesseract membaca huruf Latin di Web Worker, lalu tiap baris diteruskan ke inti untuk ditulis ulang.' },
  { icon: ShieldCheck, title: 'API Papan', body: 'Untuk tim yang meninjau banyak papan: Postgres dengan Row-Level Security, setiap perubahan status tercatat.' },
];

export function berandaView(): { el: HTMLElement; enter: () => void } {
  // ---------- Hero ----------
  // Filled by the engine on first visit, so the sign shows real output.
  const heroAksara = h('div', { class: 'hero-aksara', lang: 'jv-Java', 'aria-hidden': 'true' });
  const hero = h(
    'section',
    { class: 'hero', 'aria-labelledby': 'beranda-judul' },
    h(
      'div',
      { class: 'hero-copy' },
      h('span', { class: 'eyebrow eyebrow-diamond' }, 'Aksara Jawa · Sunda · Bali'),
      h('h1', { id: 'beranda-judul' }, 'Papan nama beraksara, ', h('em', {}, 'tanpa menebak'), '.'),
      h(
        'p',
        { class: 'hero-lede' },
        'Nawala menulis nama toko, jalan, dan kantor ke aksara Jawa, Sunda, atau Bali sesuai pedoman. Yang ragu ditandai, bukan ditebak.',
      ),
      h(
        'div',
        { class: 'hero-actions' },
        h('a', { class: 'btn btn-primary btn-lg', href: '#tulis' }, 'Mulai menulis', icon(ArrowRight, 18)),
        h('a', { class: 'btn btn-lg', href: '#panduan' }, icon(BookMarked, 18), 'Baca panduan'),
      ),
      h('p', { class: 'hero-note muted' }, 'Gratis dipakai di browser. Tanpa akun, tanpa server.'),
    ),
    h(
      'figure',
      { class: 'hero-sign', 'aria-label': 'Contoh papan nama Toko Roti Sari dengan aksara Jawa' },
      h(
        'div',
        { class: 'sign' },
        h('span', { class: 'sign-hole sign-hole-l' }),
        h('span', { class: 'sign-hole sign-hole-r' }),
        heroAksara,
        h('div', { class: 'sign-latin' }, 'TOKO ROTI SARI'),
        h('div', { class: 'sign-sub' }, 'Jalan Mawar 12, Yogyakarta'),
      ),
      h(
        'figcaption',
        { class: 'hero-caption' },
        h('span', { class: 'mono' }, 'Pedoman Penulisan Aksara Jawa (1996)'),
        h('span', { class: 'status status-pasti' }, 'pasti'),
      ),
    ),
  );

  // ---------- Features ----------
  const features = h(
    'section',
    { class: 'land-section', 'aria-labelledby': 'fitur-judul' },
    h(
      'header',
      { class: 'land-head' },
      h('span', { class: 'eyebrow eyebrow-diamond' }, 'Yang bisa kamu lakukan'),
      h('h2', { id: 'fitur-judul' }, 'Tiga alat, satu mesin aksara.'),
    ),
    ...FEATURES.map((f, i) =>
      h(
        'article',
        { class: `feature${i % 2 ? ' feature-flip' : ''}`, id: `fitur-${f.id}` },
        h(
          'div',
          { class: 'feature-copy' },
          h('span', { class: 'eyebrow' }, f.eyebrow),
          h('h3', {}, f.title),
          h('p', {}, f.body),
          h(
            'ul',
            { class: 'feature-points' },
            f.points.map((p) => h('li', {}, p)),
          ),
          h('a', { class: 'btn', href: f.link.href }, icon(f.link.icon, 17), f.link.label),
        ),
        h(
          'div',
          { class: `feature-shot${f.shot.phone ? ' is-phone' : ''}` },
          h('img', { src: f.shot.src, alt: f.shot.alt, loading: 'lazy', decoding: 'async', width: f.shot.phone ? 420 : 1200, height: f.shot.phone ? 909 : 750 }),
        ),
      ),
    ),
  );

  // ---------- Proof: a small live demo plus measured numbers ----------
  const demoInput = h('input', {
    class: 'demo-input',
    type: 'text',
    value: DEMO_DEFAULT,
    maxlength: 40,
    autocomplete: 'off',
    spellcheck: false,
    'aria-label': 'Nama untuk dicoba',
  }) as HTMLInputElement;
  const outputs = SCRIPTS.map((s) => {
    const text = h('div', { class: 'demo-aksara', lang: s.lang, style: `font-family:${s.font}` }, '…');
    const state = h('span', { class: 'demo-state muted' }, '');
    const row = h('div', { class: 'demo-row' }, h('div', { class: 'demo-label' }, h('span', { class: 'eyebrow' }, s.name), state), text);
    return { id: s.id, text, state, row };
  });
  const demoError = h('p', { class: 'demo-error', hidden: true }, 'Mesin aksara belum bisa dimuat di browser ini. Muat ulang halaman, atau buka Tulis untuk mencoba lagi.');

  let request = 0;
  async function runDemo(): Promise<void> {
    const mine = ++request;
    const input = demoInput.value.trim() || DEMO_DEFAULT;
    try {
      await engineReady();
      const results = await Promise.all(
        outputs.map((o) => transliterate(input, { script: o.id, spacing: 'continuous', eChoices: [] })),
      );
      if (mine !== request) return;
      demoError.hidden = true;
      results.forEach((r, i) => {
        const o = outputs[i]!;
        o.text.textContent = r.text;
        o.state.textContent = r.confidence === 'pasti' ? 'pasti' : 'perlu cek';
        o.state.className = `demo-state ${r.confidence === 'pasti' ? 'status-pasti' : 'status-cek'}`;
      });
    } catch {
      if (mine !== request) return;
      demoError.hidden = false;
    }
  }
  let timer = 0;
  demoInput.addEventListener('input', () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => void runDemo(), 120);
  });

  const proof = h(
    'section',
    { class: 'land-section', 'aria-labelledby': 'bukti-judul' },
    h(
      'header',
      { class: 'land-head' },
      h('span', { class: 'eyebrow eyebrow-diamond' }, 'Coba sendiri'),
      h('h2', { id: 'bukti-judul' }, 'Tulis namamu, lihat di tiga aksara.'),
    ),
    h(
      'div',
      { class: 'proof' },
      h(
        'div',
        { class: 'panel demo' },
        h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Nama'), h('span', { class: 'mono' }, 'maks. 40 huruf')),
        h('div', { class: 'panel-body demo-body' }, demoInput, ...outputs.map((o) => o.row), demoError),
        h('div', { class: 'panel-foot' }, h('span', {}, 'Dihitung di perangkatmu oleh inti yang sama dengan Tulis.'), h('a', { class: 'btn btn-quiet', href: '#tulis' }, 'Lanjut di Tulis', icon(ArrowRight, 16))),
      ),
      h(
        'div',
        { class: 'panel numbers' },
        h('div', { class: 'panel-head' }, h('span', { class: 'eyebrow' }, 'Angka dari uji'), h('span', { class: 'mono' }, 'Des 2026')),
        h(
          'dl',
          { class: 'panel-body number-grid' },
          NUMBERS.map(([value, label, note]) => h('div', { class: 'number' }, h('dt', {}, h('span', { class: 'number-label' }, label), h('span', { class: 'number-note' }, note)), h('dd', {}, value))),
        ),
        h('div', { class: 'panel-foot' }, h('span', {}, 'Set uji ditulis tangan; cara ukurnya ada di ', h('strong', {}, 'docs/QUALITY.md'), '.')),
      ),
    ),
  );

  // ---------- How it works ----------
  const how = h(
    'section',
    { class: 'land-section', 'aria-labelledby': 'cara-judul' },
    h(
      'header',
      { class: 'land-head' },
      h('span', { class: 'eyebrow eyebrow-diamond' }, 'Cara kerjanya'),
      h('h2', { id: 'cara-judul' }, 'Satu inti Rust, dari laptop sampai ponsel.'),
    ),
    h(
      'ol',
      { class: 'steps' },
      STEPS.map((s, i) => h('li', { class: 'step' }, h('span', { class: 'step-num mono' }, String(i + 1).padStart(2, '0')), h('span', { class: 'step-icon' }, icon(s.icon, 20)), h('h3', {}, s.title), h('p', {}, s.body))),
    ),
  );

  // ---------- Closing ----------
  const closing = h(
    'section',
    { class: 'closing', 'aria-labelledby': 'penutup-judul' },
    h('span', { class: 'scripta-tile scripta-tile-lg', role: 'img', 'aria-label': 'SCRIPTA Team' }, h('img', { src: './scripta-logo.png', alt: '', width: 36, height: 36 })),
    h(
      'div',
      { class: 'closing-copy' },
      h('span', { class: 'eyebrow' }, 'Proyek SCRIPTA Team'),
      h('h2', { id: 'penutup-judul' }, 'Punya papan yang perlu aksara?'),
      h('p', {}, 'Nawala dibuat SCRIPTA Team untuk menunjukkan cara kami membangun produk, dari kaidah bahasa sampai aplikasi di ponsel.'),
    ),
    h(
      'div',
      { class: 'closing-actions' },
      h('a', { class: 'btn btn-primary btn-lg', href: '#tulis' }, 'Mulai menulis', icon(ArrowRight, 18)),
      h('a', { class: 'btn btn-lg', href: 'https://scripta.web.id', rel: 'noopener' }, 'scripta.web.id'),
    ),
  );

  const el = h('div', { class: 'view landing', id: 'view-beranda' }, hero, features, proof, how, closing);

  let started = false;
  return {
    el,
    enter() {
      if (started) return;
      started = true;
      void runDemo();
      void engineReady()
        .then(() => transliterate(DEMO_DEFAULT, { script: 'jawa', spacing: 'continuous', eChoices: [] }))
        .then((r) => {
          heroAksara.textContent = r.text;
        })
        .catch(() => undefined);
    },
  };
}
