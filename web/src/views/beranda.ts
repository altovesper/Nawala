// Beranda: the landing page, written as a short open research report. Order
// follows every SCRIPTA product: offer, features, proof, how it works; the
// composed footer in main.ts closes it.
import { Camera, PenLine, ScrollText, SpellCheck } from 'lucide';
import { check, engineReady, transliterate } from '../engine';
import { h, icon } from '../dom';
import { specimen } from '../specimen';
import { accuracyFigure, categoryHeatmap, wrongSureFigure } from '../charts';
import { ACCURACY, ERRORS, GOLD_ROWS, MEASURED_ON, PIPELINE, REPRODUCE, TOTAL, percent } from '../research';

const PIPE_WORD = 'Pelabuhanratu';

// Bali's deadline for aksara on signs: "sampai April 2027" (Antara Bali,
// see SOURCES). Counted to the end of April, Bali time.
const DEADLINE = Date.parse('2027-04-30T23:59:59+08:00');

const CALLOUTS: { side: 'l' | 'r'; at: number; title: string; body: string }[] = [
  { side: 'l', at: 22, title: 'Dibaca di ponsel', body: 'OCR Latin berjalan di Web Worker. Foto tidak pernah dikirim ke server.' },
  { side: 'l', at: 62, title: 'Tetap jalan luring', body: 'Pasang dari browser sebagai aplikasi; setelah dibuka sekali, tidak butuh sinyal.' },
  { side: 'r', at: 34, title: 'Aksara menempel di barisnya', body: 'Setiap baris Latin diganti aksara tepat di posisi aslinya pada foto.' },
  { side: 'r', at: 74, title: 'Ketuk untuk membuka di Tulis', body: 'Satu ketukan membawa baris itu ke Tulis, lengkap dengan pilihan bunyi e.' },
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
  // ---------- Hero: Gambar 0, the alignment specimen ----------
  const spec = specimen();

  // ---------- The problem: why this exists ----------
  const countdown = h('span', { class: 'count-value' });
  const tick = () => {
    const left = Math.max(0, DEADLINE - Date.now());
    const d = Math.floor(left / 86400000);
    const hh = Math.floor((left % 86400000) / 3600000);
    const mm = Math.floor((left % 3600000) / 60000);
    const ss = Math.floor((left % 60000) / 1000);
    const two = (n: number) => String(n).padStart(2, '0');
    countdown.replaceChildren(h('strong', {}, String(d)), ' hari ', h('strong', {}, two(hh)), ' jam ', h('strong', {}, two(mm)), ' menit ', h('strong', {}, two(ss)), ' detik');
  };
  tick();
  window.setInterval(tick, 1000);

  const signs = Array.from({ length: 20 }, (_, i) => h('span', { class: `unit${i < 14 ? ' is-wrong' : ''}`, 'aria-hidden': 'true' }));
  const problem = h(
    'section',
    { class: 'l-section wrap problem', 'aria-labelledby': 'masalah-judul' },
    h(
      'div',
      { class: 'problem-copy' },
      h('h2', { id: 'masalah-judul' }, 'Aksara sudah diwajibkan. Ketepatannya belum.'),
      h('p', {}, 'Bali mewajibkan aksara Bali di papan nama kantor, fasilitas publik, dan usaha, ditempatkan di atas huruf Latin. DIY dan Jawa Barat punya peraturan serupa untuk aksara Jawa dan Sunda. Orang yang menulis papan, seperti pemilik usaha, percetakan, dan guru, jarang menguasai kaidahnya, dan alat yang ada menebak diam-diam.'),
      h(
        'div',
        { class: 'count' },
        h('p', { class: 'count-label' }, 'Sisa waktu sampai tenggat papan nama beraksara Bali'),
        countdown,
        h('p', { class: 'count-note' }, 'Gubernur Bali memberi waktu sampai April 2027; dihitung sampai akhir April, WITA.'),
      ),
    ),
    h(
      'figure',
      { class: 'units' },
      h('div', { class: 'unit-grid', role: 'img', 'aria-label': '14 dari 20 papan nama sekolah salah tulis' }, signs),
      h('ul', { class: 'fig-legend' }, h('li', {}, h('span', { class: 'unit-key is-wrong' }), '14 salah tulis'), h('li', {}, h('span', { class: 'unit-key' }), '6 benar')),
      h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 1'), 'Dari 20 papan nama sekolah di Tabanan yang dikaji, 14 salah tulis aksara Bali. Papan di Malioboro, Tugu, dan stasiun Yogyakarta pun masih melanggar kaidah. Sumber: kajian Undiksha dan UNS, tertera di laporan.'),
    ),
  );

  // ---------- Features: Kamera band with callouts, then Tulis and Periksa ----------
  const callout = (c: (typeof CALLOUTS)[number]) =>
    h('li', { class: `callout callout-${c.side}`, style: `--at:${c.at}%` }, h('strong', {}, c.title), h('span', {}, c.body));
  const kamera = h(
    'section',
    { class: 'kam band', 'aria-labelledby': 'kamera-judul' },
    h(
      'div',
      { class: 'wrap' },
      h(
        'header',
        { class: 'kam-head' },
        h('h2', { id: 'kamera-judul' }, 'Arahkan ponsel ke papan, aksaranya menempel di atasnya.'),
        h('a', { class: 'btn btn-sun btn-lg', href: '#kamera' }, icon(Camera, 18), 'Buka Kamera'),
      ),
      h(
        'figure',
        { class: 'kam-figure' },
        h('ul', { class: 'callouts callouts-l' }, CALLOUTS.filter((c) => c.side === 'l').map(callout)),
        h('img', { class: 'kam-phone', src: './landing/mobile-kamera.webp', alt: 'Layar Kamera di ponsel: papan Toko Roti Sari dengan aksara Jawa menempel di atas dua baris tulisannya.', width: 420, height: 909, loading: 'lazy', decoding: 'async' }),
        h('ul', { class: 'callouts callouts-r' }, CALLOUTS.filter((c) => c.side === 'r').map(callout)),
        h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 2'), 'Kamera di ponsel memotret papan Toko Roti Sari. Papannya digambar sendiri; nama usahanya karangan.'),
      ),
    ),
  );

  const desk = h(
    'section',
    { class: 'l-section wrap desk', 'aria-labelledby': 'meja-judul' },
    h('header', { class: 'l-head' }, h('h2', { id: 'meja-judul' }, 'Di meja: tulis, lalu periksa'), h('p', {}, 'Untuk penyuluh, guru, dan percetakan yang menyiapkan banyak papan. Keduanya memakai inti yang sama dengan Kamera.')),
    h(
      'div',
      { class: 'desk-grid' },
      h(
        'figure',
        { class: 'desk-fig' },
        h('img', { src: './landing/web-tulis.webp', alt: 'Layar Tulis: Warung Sate Pak Slamet ditulis dalam aksara Jawa, satu kata ditandai perlu cek.', width: 1200, height: 750, loading: 'lazy', decoding: 'async' }),
        h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 3a'), h('strong', {}, 'Tulis.'), ' Ketik nama, aksaranya langsung jadi. Kata yang bunyi e-nya tidak pasti ditandai, dan kamu memilih pepet atau taling.'),
        h('a', { class: 'btn', href: '#tulis' }, icon(PenLine, 17), 'Buka Tulis'),
      ),
      h(
        'figure',
        { class: 'desk-fig' },
        h('img', { src: './landing/web-periksa.webp', alt: 'Layar Periksa: empat temuan pada teks aksara Jawa, satu tersisa setelah perbaikan aman.', width: 1200, height: 750, loading: 'lazy', decoding: 'async' }),
        h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 3b'), h('strong', {}, 'Periksa.'), ' Tempel teks aksara dari papan lama. Setiap kesalahan urutan disorot dengan kode, alasan, dan perbaikan yang tidak mengubah bacaan.'),
        h('a', { class: 'btn', href: '#periksa' }, icon(SpellCheck, 17), 'Buka Periksa'),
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
        h(
          'p',
          {},
          `Pada ${TOTAL.entries} entri uji yang ditulis tangan, mesin cocok persis pada `,
          h('strong', {}, percent(TOTAL.after)),
          ` entri (Jawa ${percent(ACCURACY[0]!.after)}, Sunda ${percent(ACCURACY[1]!.after)}, Bali ${percent(ACCURACY[2]!.after)}), dan hasil salah yang ditandai pasti turun dari `,
          h('strong', {}, `${TOTAL.wrongSureBefore} ke ${TOTAL.wrongSureAfter}`),
          `. Diukur ${MEASURED_ON}; set uji, aturan, dan alat ukurnya terbuka dan bisa diulang dengan satu perintah.`,
        ),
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
          h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 4'), 'Ketepatan cocok persis per aksara, pada tiga tahap mesin'),
          accuracyFigure(),
          h('p', { class: 'fig-note' }, 'Sumbu dimulai di 60% agar beda antartahap terbaca. Perbaikan aturan saja menambah sekitar tiga poin; leksikon e menambah sebelas sampai tiga belas poin lagi.'),
        ),
        h(
          'figure',
          { class: 'sheet' },
          h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 5'), 'Hasil salah yang ditandai pasti'),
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

  const el = h('div', { class: 'view landing', id: 'view-beranda' }, spec.el, problem, kamera, desk, proof, how);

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
      spec.start();
      void runPipeline().catch(() => undefined);
    },
  };
}

