// Riset: the full research report behind the landing figures. Every number
// comes from research.ts, which mirrors docs/QUALITY.md.
import { h, paginate, fill } from '../dom';
import { accuracyFigure, categoryHeatmap, wrongSureFigure } from '../charts';
import {
  ACCURACY,
  BENCH,
  BENCH_MACHINE,
  CHANGES,
  CHECK_BY_CATEGORY,
  ERRORS,
  EVAL_MIX,
  GOLD,
  GOLD_ROWS,
  LEXICON,
  MEASURED_ON,
  PIPELINE,
  REPRODUCE,
  SAMPLE_ROWS,
  SOURCES,
  TOTAL,
  percent,
  type Category,
} from '../research';

const SECTIONS: [string, string][] = [
  ['latar', 'Latar belakang'],
  ['pertanyaan', 'Pertanyaan penelitian'],
  ['metode', 'Metode'],
  ['data', 'Data'],
  ['hasil', 'Hasil'],
  ['perubahan', 'Perubahan aturan'],
  ['galat', 'Analisis galat'],
  ['banding', 'Perbandingan'],
  ['kinerja', 'Kinerja'],
  ['batasan', 'Batasan'],
  ['ulang', 'Mengulang pengukuran'],
  ['pustaka', 'Pustaka'],
];

/** A citation marker that jumps to the reference list. */
function cite(...ids: number[]): HTMLElement {
  return h('sup', { class: 'cite' }, ids.map((id, i) => [i ? ',' : '', h('a', { href: `#riset-pustaka`, 'data-local': 'true', title: SOURCES.find((s) => s.id === id)?.label ?? '' }, String(id))]).flat());
}

function note(text: string): HTMLElement {
  return h('aside', { class: 'margin-note' }, text);
}

const num = (n: number) => n.toLocaleString('id-ID', { maximumFractionDigits: 1 });
const us = (n: number) => (n >= 1000 ? `${num(n / 1000)} ms` : `${num(n)} µs`);

export function risetView(): { el: HTMLElement } {
  let n = 0;
  const section = (id: string, ...children: (Node | string | null)[]) => {
    n += 1;
    const title = SECTIONS.find(([k]) => k === id)![1];
    return h('section', { id: `riset-${id}`, class: 'paper-sec', 'aria-labelledby': `rh-${id}` }, h('h2', { id: `rh-${id}` }, h('span', { class: 'sec-no' }, String(n)), title), ...children);
  };

  // Sample rows, paginated five at a time.
  const sampleHost = h('div', { class: 'sample' });
  let samplePage = 1;
  const drawSamples = () => {
    const { slice, footer } = paginate(SAMPLE_ROWS, samplePage, (p) => {
      samplePage = p;
      drawSamples();
    });
    fill(
      sampleHost,
      h(
        'table',
        { class: 'ptable' },
        h('thead', {}, h('tr', {}, h('th', {}, 'Aksara'), h('th', {}, 'Latin'), h('th', {}, 'Aksara yang diharapkan, sebagai nama tanda'), h('th', {}, 'Kategori'))),
        h('tbody', {}, slice.map(([s, l, signs, c]) => h('tr', {}, h('td', {}, s), h('td', {}, h('strong', {}, l)), h('td', { class: 'mono-cell' }, signs), h('td', {}, c)))),
      ),
      footer,
    );
  };
  drawSamples();

  // Benchmark table, paginated five at a time.
  const benchHost = h('div', { class: 'bench' });
  let benchPage = 1;
  const drawBench = () => {
    const { slice, footer } = paginate(BENCH, benchPage, (p) => {
      benchPage = p;
      drawBench();
    });
    fill(
      benchHost,
      h(
        'table',
        { class: 'ptable ptable-num' },
        h('thead', {}, h('tr', {}, h('th', {}, 'Operasi'), h('th', {}, 'Aksara'), h('th', {}, 'Nama'), h('th', {}, 'Kalimat'), h('th', {}, 'Paragraf 10 KB'), h('th', {}, 'Laju'))),
        h('tbody', {}, slice.map((b) => h('tr', {}, h('td', {}, h('code', {}, b.op)), h('td', {}, b.script), h('td', {}, us(b.name)), h('td', {}, us(b.sentence)), h('td', {}, us(b.paragraph)), h('td', {}, b.rate)))),
      ),
      footer,
    );
  };
  drawBench();

  const cats = Object.keys(CHECK_BY_CATEGORY) as Category[];

  const el = h(
    'div',
    { class: 'view paper', id: 'view-riset' },
    h(
      'header',
      { class: 'paper-head' },
      h('p', { class: 'paper-kicker' }, 'Laporan penelitian, proyek contoh SCRIPTA Team'),
      h('h1', {}, 'Menulis aksara tanpa menebak: evaluasi mesin aturan Latin ke aksara Jawa, Sunda, dan Bali'),
      h('p', { class: 'paper-byline' }, `SCRIPTA Team. Diukur ${MEASURED_ON} pada cabang feat/core-quality. Sumber angka: docs/QUALITY.md di repo Nawala.`),
      h(
        'div',
        { class: 'abstract abstract-paper' },
        h('h2', {}, 'Abstrak'),
        h(
          'p',
          {},
          `Daerah yang mewajibkan aksara di papan nama membutuhkan alat yang menulis sesuai pedoman dan jujur saat ragu. Kami mengevaluasi mesin aturan Nawala pada ${TOTAL.entries} entri yang ditulis tangan dalam enam kategori, terpisah dari ${GOLD_ROWS} baris set emas. Dengan opsi bawaan, ketepatan cocok persis naik dari ${percent(TOTAL.before)} ke ${percent(TOTAL.after)} setelah tiga perbaikan aturan dan satu leksikon e, sementara hasil salah yang ditandai pasti turun dari ${TOTAL.wrongSureBefore} ke ${TOTAL.wrongSureAfter}. Galat yang tersisa terpusat pada bunyi e di luar leksikon dan ejaan gaya Inggris; keduanya kini ditandai perlu cek. Seluruh set uji, aturan, dan alat ukur terbuka dan bisa diulang dengan satu perintah.`,
        ),
        h('p', { class: 'abstract-keys' }, h('span', {}, 'Kata kunci'), 'transliterasi berbasis aturan, aksara Jawa, aksara Sunda, aksara Bali, pepet dan taling, evaluasi kecocokan persis, keyakinan keluaran'),
      ),
    ),
    h(
      'div',
      { class: 'paper-grid' },
      h('nav', { class: 'paper-toc', 'aria-label': 'Isi laporan' }, h('p', {}, 'Isi laporan'), h('ol', {}, SECTIONS.map(([id, t]) => h('li', {}, h('a', { href: `#riset-${id}`, 'data-local': 'true' }, t))))),
      h(
        'article',
        { class: 'paper-body' },
        section(
          'latar',
          h('p', {}, 'Bali mewajibkan aksara Bali di papan nama kantor, fasilitas publik, dan usaha, ditempatkan di atas huruf Latin, dengan tenggat April 2027', cite(3), '. DIY punya Perda tentang bahasa, sastra, dan aksara Jawa', cite(4), ', dan Jawa Barat menetapkan Aksara Sunda Baku', cite(2), '.'),
          note('Tenggat Bali: April 2027. Setiap papan usaha baru sejak itu butuh aksara yang benar.'),
          h('p', {}, 'Kewajiban itu belum diikuti ketepatan. Di Tabanan, 14 dari 20 papan nama sekolah yang dikaji salah tulis', cite(5), '; papan di Malioboro, Tugu, dan stasiun Yogyakarta masih melanggar kaidah', cite(6), '. Sumber galatnya berulang: urutan sandhangan, pasangan yang terpecah, dan bunyi e yang ditebak.'),
          h('p', {}, 'Alat yang ada umumnya menebak diam-diam. Pertanyaan yang kami ajukan bukan hanya seberapa sering hasilnya benar, tetapi seberapa sering alat yakin padahal salah.'),
        ),
        section(
          'pertanyaan',
          h(
            'ol',
            { class: 'rq-list' },
            h('li', {}, h('strong', {}, 'P1. '), 'Seberapa sering keluaran bawaan cocok persis dengan ejaan acuan, per aksara?'),
            h('li', {}, h('strong', {}, 'P2. '), 'Seberapa sering mesin menandai hasil yang salah sebagai pasti?'),
            h('li', {}, h('strong', {}, 'P3. '), 'Kategori masukan mana yang paling sulit, dan apa sebab galatnya?'),
          ),
        ),
        section(
          'metode',
          h('h3', {}, 'Ejaan acuan'),
          h('p', {}, 'Untuk tiap entri ditulis dulu ejaan acuan dengan semua e beraksen dan serapan dieja sesuai lafal Indonesia: laundry sebagai londri, coffee sebagai kopi. Nama tanda dibangkitkan dari ejaan acuan itu, lalu diperiksa satu per satu terhadap pedoman: pasangan, pa cerek dan nga lelet, sandhangan panyigeg, aksara swara Sunda, gantungan Bali', cite(1, 2), '.'),
          note('Pemeriksaan tanda demi tanda ini menemukan satu galat mesin, Pelabuhanratu, yang diperbaiki di aturan, bukan di data.'),
          h('h3', {}, 'Konvensi'),
          h('p', {}, 'Aksara Jawa ditulis tanpa murda dan tanpa aksara swara, angka Bali tanpa pengapit, dan spasi antarkata tidak ditulis. Konvensi ini sama dengan set emas.'),
          h('h3', {}, 'Metrik'),
          h(
            'dl',
            { class: 'defs' },
            h('dt', {}, 'Akurasi'),
            h('dd', {}, 'Kecocokan persis per entri. Seluruh teks aksara harus sama; satu tanda salah berarti entri salah.'),
            h('dt', {}, 'Perlu cek'),
            h('dd', {}, 'Bagian hasil yang ditandai perlu cek oleh mesin.'),
            h('dt', {}, 'Pasti tapi salah'),
            h('dd', {}, 'Hasil salah yang ditandai pasti. Kesalahan paling berbahaya, karena pengguna tidak diperingatkan.'),
          ),
          h('h3', {}, 'Tahap mesin'),
          h('p', {}, 'Mesin yang diukur menyusun masukan melalui tujuh tahap berikut. Aturan tiap aksara adalah data TOML, sehingga bisa ditinjau ahli bahasa tanpa membaca kode.'),
          h('ol', { class: 'pipe-list' }, PIPELINE.map((p) => h('li', {}, h('strong', {}, p.step), ': ', p.what, '. ', h('span', { class: 'muted' }, p.detail)))),
        ),
        section(
          'data',
          h('p', {}, `Set evaluasi (testdata/eval) ditulis tangan dari kata umum, nama tempat, nama orang yang lazim, kata serapan, angka, dan kalimat pendek. Tidak ada yang disalin dari korpus atau buku. Set ini terpisah dari set emas (${GOLD.jawa} baris Jawa, ${GOLD.sunda} Sunda, ${GOLD.bali} Bali) yang menjaga aturan di uji; sebuah uji memastikan tidak ada entri yang sama.`),
          note('Korpus aksara yang tersedia berlisensi non-komersial dan buku pedoman berhak cipta, jadi keduanya tidak disalin.'),
          h(
            'figure',
            { class: 'ptable-fig' },
            h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 1'), 'Komposisi set evaluasi per kategori'),
            h(
              'table',
              { class: 'ptable ptable-num' },
              h('thead', {}, h('tr', {}, h('th', {}, 'Kategori'), h('th', {}, 'Jawa'), h('th', {}, 'Sunda'), h('th', {}, 'Bali'))),
              h('tbody', {}, EVAL_MIX.map((r) => h('tr', {}, h('td', {}, r.category), h('td', {}, String(r.jawa)), h('td', {}, String(r.sunda)), h('td', {}, String(r.bali))))),
              h('tfoot', {}, h('tr', {}, h('td', {}, 'Jumlah'), ...ACCURACY.map((a) => h('td', {}, String(a.entries))))),
            ),
          ),
          h('figure', { class: 'ptable-fig' }, h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 2'), 'Contoh baris dari set evaluasi, seperti disimpan'), sampleHost),
        ),
        section(
          'hasil',
          h('p', {}, `Gambar 1 menjawab P1. Perbaikan aturan saja menaikkan akurasi gabungan dari ${percent(TOTAL.before)} ke ${percent(TOTAL.rules)}; leksikon e menaikkannya ke ${percent(TOTAL.after)}.`),
          h('figure', { class: 'sheet' }, h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 1'), 'Ketepatan cocok persis per aksara, pada tiga tahap mesin'), accuracyFigure()),
          h(
            'figure',
            { class: 'ptable-fig' },
            h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 3'), 'Angka di balik Gambar 1 dan 2'),
            h(
              'table',
              { class: 'ptable ptable-num' },
              h('thead', {}, h('tr', {}, h('th', {}, 'Aksara'), h('th', {}, 'Sebelum'), h('th', {}, 'Aturan saja'), h('th', {}, 'Sesudah'), h('th', {}, 'Perlu cek, sesudah'), h('th', {}, 'Pasti tapi salah'))),
              h(
                'tbody',
                {},
                [...ACCURACY.map((a) => ({ ...a, label: `${a.name} (${a.entries})` })), { ...TOTAL, label: `Semua (${TOTAL.entries})` }].map((a) =>
                  h('tr', {}, h('td', {}, a.label), h('td', {}, percent(a.before)), h('td', {}, percent(a.rules)), h('td', {}, h('strong', {}, percent(a.after))), h('td', {}, percent(a.checkAfter)), h('td', {}, `${a.wrongSureBefore} ke ${a.wrongSureAfter}`)),
                ),
              ),
            ),
          ),
          h('p', {}, 'Gambar 2 menjawab P2. Sebelum perbaikan, e polos Sunda selalu pepet dan selalu pasti, sehingga 50 entri salah tanpa peringatan. Kini e polos ditandai perlu cek kecuali katanya ada di leksikon.'),
          h('figure', { class: 'sheet' }, h('figcaption', {}, h('span', { class: 'fig-no' }, 'Gambar 2'), 'Hasil salah yang ditandai pasti, sebelum dan sesudah'), wrongSureFigure()),
          h('p', {}, 'Tabel 4 dan 5 menjawab P3. Kata umum, nama tempat, dan angka hampir selalu benar; nama orang dan kata serapan paling sulit.'),
          h('figure', { class: 'sheet' }, h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 4'), 'Benar per kategori, sesudah perbaikan'), categoryHeatmap()),
          h(
            'figure',
            { class: 'ptable-fig' },
            h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 5'), 'Bagian yang ditandai perlu cek per kategori, sesudah'),
            h(
              'table',
              { class: 'ptable ptable-num' },
              h('thead', {}, h('tr', {}, h('th', {}, 'Kategori'), h('th', {}, 'Jawa'), h('th', {}, 'Sunda'), h('th', {}, 'Bali'))),
              h('tbody', {}, cats.map((c) => h('tr', {}, h('td', {}, c), ...CHECK_BY_CATEGORY[c].map((v) => h('td', {}, percent(v)))))),
            ),
          ),
          h(
            'figure',
            { class: 'ptable-fig' },
            h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 6'), 'Dengan dan tanpa leksikon e'),
            h(
              'table',
              { class: 'ptable ptable-num' },
              h('thead', {}, h('tr', {}, h('th', {}, 'Aksara'), h('th', {}, 'Memakai leksikon'), h('th', {}, 'Tanpa leksikon'))),
              h('tbody', {}, LEXICON.map((l) => h('tr', {}, h('td', {}, l.name), h('td', {}, `${l.with[0]}/${l.with[1]} (${percent((l.with[0] / l.with[1]) * 100)})`), h('td', {}, `${l.without[0]}/${l.without[1]} (${percent((l.without[0] / l.without[1]) * 100)})`)))),
            ),
          ),
          note('Baris tanpa leksikon lebih mendekati kinerja pada kata yang belum pernah dilihat mesin.'),
        ),
        section(
          'perubahan',
          h('p', {}, 'Setiap perubahan punya uji sendiri, dan semua uji set emas serta uji properti tetap lulus.'),
          h('ol', { class: 'change-list' }, CHANGES.map((c) => h('li', {}, h('strong', {}, c.title), h('p', {}, c.body), h('code', {}, c.example)))),
        ),
        section(
          'galat',
          h('div', { class: 'error-grid error-grid-paper' }, ERRORS.map((e) => h('article', { class: 'error' }, h('h4', {}, e.title), h('p', {}, e.body), h('p', { class: 'error-words' }, e.words.map((w) => h('code', {}, w)))))),
        ),
        section(
          'banding',
          h('p', {}, 'Penelitian UAJY melaporkan model aturan Latin ke aksara Jawa dengan akurasi 96,44%, tanpa menyebut ukuran data ujinya', cite(10), '. Untuk Bali, penelitian di IJECE melaporkan 68% dan 39% untuk dua aplikasi pada 151 kasus uji', cite(11), '.'),
          h('p', {}, 'Angka-angka itu tidak bisa dibandingkan langsung dengan angka Nawala. Set ujinya berbeda; set Nawala sengaja memuat nama orang, serapan gaya Inggris, dan kalimat, dan menuntut e yang benar dari masukan tanpa aksen. Metriknya mungkin berbeda: tidak diketahui apakah UAJY menghitung per entri, per kata, atau per aksara. Konvensinya pun mungkin berbeda (murda, aksara swara, pasangan untuk kata ulang).'),
          h('p', {}, 'Sebagai gambaran saja: pada kategori yang paling mirip kamus kata, Nawala Jawa benar 110 dari 111 entri (99,1%), dan 91,7% pada seluruh set. Klaim yang kami pegang bukan "lebih baik", melainkan bahwa set uji, aturan, dan alat ukurnya terbuka dan bisa dijalankan ulang.'),
        ),
        section(
          'kinerja',
          h('p', {}, `Diukur dengan criterion, pemanasan 2 detik dan pengukuran 5 detik per kasus, profil rilis dengan LTO penuh. Mesin: ${BENCH_MACHINE}. Waktu median per panggilan:`),
          h('figure', { class: 'ptable-fig' }, h('figcaption', {}, h('span', { class: 'fig-no' }, 'Tabel 7'), 'Waktu median per panggilan, tiga ukuran masukan'), benchHost),
          h('p', {}, 'Satu nama papan selesai dalam sekitar 4 µs, atau lebih dari 200.000 nama per detik pada satu utas. Laptop ini mengatur frekuensi CPU sendiri, sehingga hasil antarputaran bisa berbeda sampai sekitar 30%.'),
        ),
        section(
          'batasan',
          h(
            'ul',
            { class: 'limits' },
            h('li', {}, 'Set evaluasi, aturan, dan leksikon e ditulis oleh tim yang sama dan belum ditinjau penyuluh bahasa. Ini ancaman validitas terbesar.'),
            h('li', {}, 'Leksikon ditulis sebelum set evaluasi, tetapi banyak kata umum muncul di keduanya. Karena itu hasil dipisah menjadi dengan dan tanpa leksikon (Tabel 6).'),
            h('li', {}, 'Murda, aksara swara Jawa, singkatan, tanda baca selain koma dan titik, dan pengapit angka Bali belum diukur karena konvensinya belum diputuskan.'),
            h('li', {}, 'Ukuran set (175 sampai 181 entri per aksara) cukup untuk melihat pola galat, belum cukup untuk memisahkan beda satu atau dua poin.'),
          ),
        ),
        section(
          'ulang',
          h('p', {}, 'Semua angka di laporan ini dihasilkan ulang dari repo dengan perintah berikut. Gerbang akurasi gagal bila akurasi turun lebih dari dua poin atau bila jumlah pasti tapi salah bertambah.'),
          h('div', { class: 'terminal' }, REPRODUCE.map(([cmd, what]) => h('div', { class: 'terminal-line' }, h('code', {}, cmd), h('span', {}, what)))),
        ),
        section(
          'pustaka',
          h(
            'ol',
            { class: 'refs' },
            SOURCES.map((s) => h('li', {}, s.href ? h('a', { href: s.href, rel: 'noopener', target: '_blank' }, s.label) : h('span', {}, s.label), h('span', { class: 'muted' }, ` ${s.note}`))),
          ),
        ),
      ),
    ),
  );

  return { el };
}
