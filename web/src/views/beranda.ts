// Beranda: the landing page, written as a short open research report. Order
// follows every SCRIPTA product: offer, features, proof, how it works; the
// composed footer in main.ts closes it.
import { Camera, PenLine, ScrollText, SpellCheck, type IconNode } from 'lucide';
import { check, engineReady, transliterate } from '../engine';
import { h, icon } from '../dom';
import { SCRIPTS } from '../scripts';
import { accuracyFigure, categoryHeatmap, wrongSureFigure } from '../charts';
import { ACCURACY, ERRORS, GOLD_ROWS, MEASURED_ON, PIPELINE, REPRODUCE, TOTAL, percent } from '../research';

const DEMO_DEFAULT = 'Toko Roti Sari';
const PIPE_WORD = 'Pelabuhanratu';

interface Feature {
  id: string;
  kicker: string;
  title: string;
  body: string;
  points: string[];
  link: { href: string; label: string; icon: IconNode };
  shot: { src: string; alt: string; phone?: boolean };
}

const FEATURES: Feature[] = [
  {
    id: 'kamera',
    kicker: 'Kamera di ponsel',
    title: 'Arahkan ponsel ke papan, aksaranya menempel di atasnya.',
    body: 'Huruf Latin di papan dibaca langsung di ponsel, lalu aksaranya digambar tepat di posisi teks aslinya. Ketuk satu baris untuk membukanya di Tulis. Fotonya tidak pernah dikirim ke server.',
    points: ['Bisa dipasang sebagai aplikasi dari browser', 'Tetap jalan tanpa sinyal setelah dibuka sekali'],
    link: { href: '#kamera', label: 'Buka Kamera', icon: Camera },
    shot: { src: './landing/mobile-kamera.webp', alt: 'Layar Kamera di ponsel: papan Toko Roti Sari dengan aksara Jawa menempel di atasnya.', phone: true },
  },
  {
    id: 'tulis',
    kicker: 'Tulis',
    title: 'Ketik nama, aksaranya langsung jadi.',
    body: 'Setiap suku kata tersambung ke aksaranya. Kalau bunyi e tidak bisa ditentukan dari ejaan, Nawala tidak menebak diam-diam: kata itu ditandai perlu cek dan kamu yang memilih.',
    points: ['Aksara Jawa, Sunda, dan Bali', 'Pedoman yang diikuti tertulis di setiap hasil'],
    link: { href: '#tulis', label: 'Buka Tulis', icon: PenLine },
    shot: { src: './landing/web-tulis.webp', alt: 'Layar Tulis: Warung Sate Pak Slamet ditulis dalam aksara Jawa, satu kata ditandai perlu cek.' },
  },
  {
    id: 'periksa',
    kicker: 'Periksa',
    title: 'Tempel teks aksara, temukan yang salah urut.',
    body: 'Teks aksara dari dokumen lain sering tampak benar tetapi urutan kodenya salah, sehingga rusak saat dicari atau disalin. Periksa menunjukkan letaknya dan memperbaiki yang aman diperbaiki.',
    points: ['Setiap temuan punya kode dan penjelasan', 'Perbaikan aman tidak mengubah bacaan'],
    link: { href: '#periksa', label: 'Buka Periksa', icon: SpellCheck },
    shot: { src: './landing/web-periksa.webp', alt: 'Layar Periksa: empat temuan pada teks aksara Jawa, satu tersisa setelah perbaikan aman.' },
  },
];

const QUESTIONS: [string, string][] = [
  ['Seberapa sering keluaran bawaan benar?', 'Diukur sebagai kecocokan persis per entri: satu tanda salah berarti entri salah.'],
  ['Seberapa sering mesin yakin padahal salah?', 'Ini kesalahan paling berbahaya, karena pengguna tidak diperingatkan.'],
  ['Bagian mana yang sulit, dan kenapa?', 'Dipecah per kategori, lalu setiap entri yang salah dibaca satu per satu.'],
];

const METHOD: [string, string][] = [
  ['Tulis set evaluasi terpisah', `${TOTAL.entries} entri ditulis tangan dalam enam kategori, tidak ada yang sama dengan ${GOLD_ROWS} baris set emas. Sebuah uji menjaga keduanya tetap terpisah.`],
  ['Tentukan ejaan acuan dari lafal', 'Setiap e ditulis pepet atau taling sesuai bunyinya, serapan dieja seperti dilafalkan (laundry menjadi londri), lalu diperiksa tanda demi tanda terhadap pedoman.'],
  ['Jalankan dengan opsi bawaan', 'Spasi menyatu, tanpa pilihan e dari pengguna. Yang dihitung: cocok persis, bagian yang ditandai perlu cek, dan pasti tapi salah.'],
  ['Perbaiki aturan, bukan data', 'Tiga aturan dan satu leksikon e ditambahkan, masing-masing dengan uji sendiri. Kata yang salah di set evaluasi tidak dimasukkan ke leksikon sesudah pengukuran.'],
];

export function berandaView(): { el: HTMLElement; enter: () => void } {
  // ---------- Hero: an indigo band with a bound lontar bundle ----------
  const leaves = SCRIPTS.map((s, i) => {
    const text = h('div', { class: 'leaf-aksara', lang: s.lang, style: `font-family:${s.font}` }, '\u00a0');
    const state = h('span', { class: 'leaf-state' }, '');
    const el = h(
      'div',
      { class: 'leaf', style: `--i:${i}` },
      h('span', { class: 'leaf-hole leaf-hole-l', 'aria-hidden': 'true' }),
      h('span', { class: 'leaf-hole leaf-hole-r', 'aria-hidden': 'true' }),
      text,
      h('div', { class: 'leaf-foot' }, h('span', { class: 'leaf-name' }, s.label), state),
    );
    return { id: s.id, el, text, state };
  });

  const demoInput = h('input', {
    class: 'hero-input',
    id: 'hero-input',
    type: 'text',
    value: DEMO_DEFAULT,
    maxlength: 40,
    autocomplete: 'off',
    spellcheck: false,
  }) as HTMLInputElement;
  const demoError = h('p', { class: 'hero-error', hidden: true }, 'Mesin aksara belum bisa dimuat di browser ini. Muat ulang halaman, atau buka Tulis untuk mencoba lagi.');

  let request = 0;
  async function runDemo(): Promise<void> {
    const mine = ++request;
    const input = demoInput.value.trim() || DEMO_DEFAULT;
    try {
      await engineReady();
      const results = await Promise.all(leaves.map((l) => transliterate(input, { script: l.id, spacing: 'continuous', eChoices: [] })));
      if (mine !== request) return;
      demoError.hidden = true;
      results.forEach((r, i) => {
        const l = leaves[i]!;
        l.text.textContent = r.text || '\u00a0';
        l.state.textContent = r.confidence === 'pasti' ? 'pasti' : 'perlu cek';
        l.state.className = `leaf-state ${r.confidence === 'pasti' ? 'is-pasti' : 'is-cek'}`;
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

  const hero = h(
    'section',
    { class: 'hero band', 'aria-labelledby': 'beranda-judul' },
    h(
      'div',
      { class: 'wrap hero-grid' },
      h(
        'div',
        { class: 'hero-copy' },
        h('p', { class: 'hero-kicker' }, 'Laporan terbuka tentang mesin aksara Jawa, Sunda, dan Bali'),
        h('h1', { id: 'beranda-judul' }, 'Papan nama beraksara, tanpa menebak.'),
        h('p', { class: 'hero-lede' }, 'Nawala menulis nama toko, jalan, dan kantor ke aksara sesuai pedoman resmi. Bunyi yang tidak bisa dipastikan dari ejaan ditandai untuk dicek, bukan ditebak diam-diam. Cara kami mengukurnya ditulis lengkap di bawah.'),
        h(
          'div',
          { class: 'hero-actions' },
          h('a', { class: 'btn btn-sun btn-lg', href: '#tulis' }, icon(PenLine, 18), 'Coba tulis namamu'),
          h('a', { class: 'btn btn-ghost btn-lg', href: '#riset' }, icon(ScrollText, 18), 'Baca laporan penelitian'),
        ),
        h('label', { class: 'hero-try', for: 'hero-input' }, h('span', {}, 'Ganti nama di daun lontar'), demoInput),
        demoError,
      ),
      h(
        'figure',
        { class: 'bundle', 'aria-label': 'Satu nama ditulis dalam aksara Jawa, Sunda, dan Bali oleh mesin Nawala di perangkat ini' },
        h('div', { class: 'kropak', 'aria-hidden': 'true' }, h('span', { lang: 'jv-Java' }, '\uA9A4\uA9AE\uA9AD'), h('span', { class: 'kropak-label' }, 'Nawala')),
        h('span', { class: 'cord cord-l', 'aria-hidden': 'true' }),
        h('span', { class: 'cord cord-r', 'aria-hidden': 'true' }),
        h('div', { class: 'leaves' }, leaves.map((l) => l.el)),
        h('figcaption', {}, 'Ditulis langsung di perangkatmu oleh inti Rust yang sama dengan Tulis.'),
      ),
    ),
    h(
      'div',
      { class: 'wrap' },
      h(
        'aside',
        { class: 'abstract', 'aria-labelledby': 'abstrak-judul' },
        h('h2', { id: 'abstrak-judul' }, 'Abstrak'),
        h(
          'p',
          {},
          'Kami menulis ',
          h('strong', {}, `${TOTAL.entries} entri uji`),
          ' dengan tangan, terpisah dari set emas, mencakup kata umum, nama tempat, nama orang, kata serapan, angka, dan kalimat. Dengan opsi bawaan, mesin cocok persis pada ',
          h('strong', {}, percent(TOTAL.after)),
          ` entri (Jawa ${percent(ACCURACY[0]!.after)}, Sunda ${percent(ACCURACY[1]!.after)}, Bali ${percent(ACCURACY[2]!.after)}). Yang lebih penting, hasil salah yang ditandai pasti turun dari `,
          h('strong', {}, `${TOTAL.wrongSureBefore} ke ${TOTAL.wrongSureAfter}`),
          ', karena bunyi e yang tidak bisa ditentukan dari ejaan kini ditandai, bukan ditebak. Satu nama papan selesai dalam sekitar ',
          h('strong', {}, '4 µs'),
          ' di laptop.',
        ),
        h('p', { class: 'abstract-keys' }, h('span', {}, 'Kata kunci'), 'transliterasi berbasis aturan, aksara Jawa, aksara Sunda, aksara Bali, pepet dan taling, kecocokan persis'),
      ),
    ),
  );

  // ---------- Features ----------
  const features = h(
    'section',
    { class: 'l-section wrap', 'aria-labelledby': 'fitur-judul' },
    h('header', { class: 'l-head' }, h('h2', { id: 'fitur-judul' }, 'Yang bisa kamu lakukan'), h('p', {}, 'Tiga alat di atas satu mesin aksara. Kamera untuk di lapangan, Tulis dan Periksa untuk di meja.')),
    ...FEATURES.map((f, i) =>
      h(
        'article',
        { class: `feature${i % 2 ? ' feature-flip' : ''}${f.shot.phone ? ' feature-phone' : ''}`, id: `fitur-${f.id}` },
        h(
          'div',
          { class: 'feature-copy' },
          h('p', { class: 'feature-kicker' }, f.kicker),
          h('h3', {}, f.title),
          h('p', {}, f.body),
          h('ul', { class: 'feature-points' }, f.points.map((p) => h('li', {}, p))),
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

  // ---------- Proof: how we measured ----------
  const proof = h(
    'section',
    { class: 'l-section report', id: 'bukti', 'aria-labelledby': 'bukti-judul' },
    h(
      'div',
      { class: 'wrap' },
      h(
        'header',
        { class: 'l-head' },
        h('h2', { id: 'bukti-judul' }, 'Bagaimana kami tahu hasilnya benar'),
        h('p', {}, `Angka di halaman ini diukur pada ${MEASURED_ON} dan bisa diulang dengan satu perintah. Set uji, aturan, dan alat ukurnya terbuka di repo.`),
      ),
      h(
        'div',
        { class: 'report-intro' },
        h(
          'div',
          { class: 'rq' },
          h('h3', {}, 'Tiga pertanyaan yang dijawab'),
          h('ol', {}, QUESTIONS.map(([q, note]) => h('li', {}, h('strong', {}, q), h('span', {}, note)))),
        ),
        h(
          'div',
          { class: 'method' },
          h('h3', {}, 'Metode, empat langkah'),
          h('ol', { class: 'method-steps' }, METHOD.map(([t, b]) => h('li', {}, h('strong', {}, t), h('span', {}, b)))),
        ),
      ),
      h(
        'div',
        { class: 'report-figs' },
        h(
          'figure',
          { class: 'sheet sheet-wide' },
          h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 1'), 'Ketepatan cocok persis per aksara, pada tiga tahap mesin'),
          accuracyFigure(),
          h('p', { class: 'fig-note' }, 'Sumbu dimulai di 60% agar beda antartahap terbaca. Perbaikan aturan saja menambah sekitar tiga poin; leksikon e menambah sebelas sampai tiga belas poin lagi.'),
        ),
        h(
          'figure',
          { class: 'sheet' },
          h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 2'), 'Hasil salah yang ditandai pasti'),
          wrongSureFigure(),
          h('p', { class: 'fig-note' }, 'Sunda turun paling jauh, dari 50 ke 2, setelah e polos Sunda ikut ditandai perlu cek kecuali katanya ada di leksikon.'),
        ),
        h(
          'figure',
          { class: 'sheet' },
          h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 1'), 'Benar per kategori, sesudah perbaikan'),
          categoryHeatmap(),
          h('p', { class: 'fig-note' }, 'Nama orang dan kata serapan paling sulit: bunyi e dan ejaan gaya Inggris tidak terbaca dari huruf.'),
        ),
      ),
      h(
        'div',
        { class: 'errors' },
        h('h3', {}, 'Yang masih salah, dan kenapa'),
        h(
          'div',
          { class: 'error-grid' },
          ERRORS.map((e) =>
            h(
              'article',
              { class: 'error' },
              h('h4', {}, e.title),
              h('p', {}, e.body),
              h('p', { class: 'error-words' }, e.words.map((w) => h('code', {}, w))),
            ),
          ),
        ),
      ),
      h(
        'div',
        { class: 'compare' },
        h(
          'div',
          {},
          h('h3', {}, 'Dibandingkan dengan penelitian lain'),
          h('p', {}, 'Penelitian UAJY melaporkan 96,44% untuk model aturan Latin ke aksara Jawa, tanpa menyebut ukuran data ujinya. Untuk Bali, penelitian di IJECE melaporkan 68% dan 39% untuk dua aplikasi pada 151 kasus uji.'),
          h('p', {}, 'Angka itu tidak bisa dibandingkan langsung dengan angka Nawala: set ujinya berbeda, metriknya mungkin per kata atau per aksara, dan set Nawala sengaja memuat nama orang, serapan, dan kalimat. Nawala tidak mengklaim lebih baik dari penelitian mana pun.'),
        ),
        h(
          'div',
          { class: 'compare-figure' },
          h('p', { class: 'compare-big' }, '110 dari 111'),
          h('p', {}, 'Entri Jawa yang paling mirip kamus kata (kata umum, nama tempat, angka) yang ditulis benar: 99,1%.'),
          h('a', { class: 'btn', href: '#riset' }, icon(ScrollText, 17), 'Baca laporan lengkap'),
        ),
      ),
    ),
  );

  // ---------- How it works ----------
  const pipeValues = PIPELINE.map(() => h('code', { class: 'pipe-value' }, '…'));
  pipeValues[0]!.textContent = PIPE_WORD;
  pipeValues[1]!.textContent = `NFC, ${PIPE_WORD.length} grapheme`;
  pipeValues[2]!.textContent = 'pe-la-bu-han-ra-tu';
  pipeValues[3]!.textContent = 'jawa.toml';

  const how = h(
    'section',
    { class: 'l-section wrap', id: 'cara', 'aria-labelledby': 'cara-judul' },
    h(
      'header',
      { class: 'l-head' },
      h('h2', { id: 'cara-judul' }, 'Cara kerjanya'),
      h('p', {}, `Satu kata, ${PIPE_WORD}, dibawa melewati tujuh tahap mesin. Nilai di tiga tahap terakhir dihitung langsung oleh inti di browser ini.`),
    ),
    h(
      'ol',
      { class: 'pipe' },
      PIPELINE.map((p, i) =>
        h('li', { class: 'pipe-step' }, h('span', { class: 'pipe-no' }, String(i + 1)), h('h3', {}, p.step), h('p', { class: 'pipe-what' }, p.what), pipeValues[i]!, h('p', { class: 'pipe-detail' }, p.detail)),
      ),
    ),
    h(
      'div',
      { class: 'arch' },
      h(
        'div',
        { class: 'arch-copy' },
        h('h3', {}, 'Satu inti, empat tempat'),
        h(
          'ul',
          { class: 'arch-list' },
          h('li', {}, h('strong', {}, 'Browser.'), ' Inti dikompilasi ke WebAssembly, sekitar 210 KB terkompresi, dan berjalan di Web Worker agar halaman tidak tersendat. Teks tidak dikirim ke mana pun.'),
          h('li', {}, h('strong', {}, 'Ponsel.'), ' Kamera membaca huruf Latin dengan OCR di perangkat, lalu setiap baris diteruskan ke inti yang sama.'),
          h('li', {}, h('strong', {}, 'Baris perintah.'), ' Daftar nama dari CSV ditulis paralel dan di-stream, untuk ribuan papan sekaligus.'),
          h('li', {}, h('strong', {}, 'API Papan.'), ' Postgres dengan Row-Level Security; setiap hasil mencatat versi aturan yang dipakai.'),
        ),
      ),
      h(
        'div',
        { class: 'terminal', 'aria-label': 'Perintah untuk mengulang semua angka' },
        h('p', { class: 'terminal-title' }, 'Ulangi semua angka di halaman ini'),
        REPRODUCE.map(([cmd, what]) => h('div', { class: 'terminal-line' }, h('code', {}, cmd), h('span', {}, what))),
      ),
    ),
  );

  const el = h('div', { class: 'view landing', id: 'view-beranda' }, hero, features, proof, how);

  async function runPipeline(): Promise<void> {
    await engineReady();
    const r = await transliterate(PIPE_WORD, { script: 'jawa', spacing: 'continuous', eChoices: [] });
    const findings = await check(r.text, 'jawa');
    const fromLexicon = r.choices.some((c) => c.source === 'lexicon');
    pipeValues[4]!.textContent = r.choices.length === 0 ? 'tidak ada e yang ragu' : fromLexicon ? 'dari leksikon, pasti' : 'pepet, perlu cek';
    pipeValues[5]!.textContent = r.text;
    pipeValues[5]!.setAttribute('lang', 'jv-Java');
    pipeValues[5]!.classList.add('is-aksara');
    pipeValues[6]!.textContent = findings.length === 0 ? '0 temuan' : `${findings.length} temuan`;
  }

  let started = false;
  return {
    el,
    enter() {
      if (started) return;
      started = true;
      void runDemo();
      void runPipeline().catch(() => undefined);
    },
  };
}

