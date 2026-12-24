// Measured figures and sources for the landing report and #riset.
// Every number here is copied from docs/QUALITY.md (measured 22 Des 2026 on
// branch feat/core-quality) and every source from docs/RISET_PASAR.md.
// Re-run `cargo run -p nawala-core --example accuracy` and update both files
// together when the engine changes.

export type ScriptKey = 'jawa' | 'sunda' | 'bali';

export const MEASURED_ON = '22 Des 2026';

/** Exact-match accuracy, in percent, at three stages of the engine. */
export const ACCURACY: { script: ScriptKey; name: string; entries: number; before: number; rules: number; after: number; checkBefore: number; checkAfter: number; wrongSureBefore: number; wrongSureAfter: number }[] = [
  { script: 'jawa', name: 'Jawa', entries: 181, before: 78.5, rules: 80.1, after: 91.7, checkBefore: 49.2, checkAfter: 21.5, wrongSureBefore: 6, wrongSureAfter: 3 },
  { script: 'sunda', name: 'Sunda', entries: 179, before: 72.1, rules: 74.9, after: 88.3, checkBefore: 0, checkAfter: 21.2, wrongSureBefore: 50, wrongSureAfter: 2 },
  { script: 'bali', name: 'Bali', entries: 175, before: 79.4, rules: 82.9, after: 93.1, checkBefore: 48.0, checkAfter: 22.9, wrongSureBefore: 8, wrongSureAfter: 3 },
];

export const TOTAL = { entries: 535, before: 76.6, rules: 79.3, after: 91.0, checkBefore: 32.3, checkAfter: 21.9, wrongSureBefore: 64, wrongSureAfter: 8 };

/** Hand-written gold rows per script in testdata/*.tsv (guard the rules in tests). */
export const GOLD = { jawa: 42, sunda: 35, bali: 32 };
export const GOLD_ROWS = GOLD.jawa + GOLD.sunda + GOLD.bali;

/** Entries per category in each evaluation set (testdata/eval). */
export const EVAL_MIX: { category: string; jawa: number; sunda: number; bali: number }[] = [
  { category: 'Kata umum', jawa: 56, sunda: 64, bali: 56 },
  { category: 'Nama tempat', jawa: 44, sunda: 38, bali: 42 },
  { category: 'Nama orang', jawa: 27, sunda: 24, bali: 26 },
  { category: 'Kata serapan', jawa: 25, sunda: 25, bali: 24 },
  { category: 'Angka', jawa: 11, sunda: 11, bali: 11 },
  { category: 'Kalimat', jawa: 18, sunda: 17, bali: 16 },
];

/** Real rows from testdata/eval, as stored: Latin, expected signs, category. */
export const SAMPLE_ROWS: [string, string, string, string][] = [
  ['Jawa', 'banyu', 'ba nya suku', 'Kata umum'],
  ['Jawa', 'Semarang', 'sa pepet ma ra cecak', 'Nama tempat'],
  ['Jawa', 'Budi', 'ba suku da wulu', 'Nama orang'],
  ['Jawa', 'televisi', 'ta taling la taling pa cecaktelu wulu sa wulu', 'Kata serapan'],
  ['Jawa', 'Sugeng rawuh', 'sa suku ga pepet cecak ra wa suku wignyan', 'Kalimat'],
  ['Sunda', 'kasep', 'ka sa panaelaeng pa pamaeh', 'Kata umum'],
  ['Sunda', 'Lembang', 'la pamepet ma pamaeh ba panyecek', 'Nama tempat'],
  ['Sunda', 'Asep', 'swara-a sa panaelaeng pa pamaeh', 'Nama orang'],
  ['Sunda', 'televisi', 'ta panaelaeng la panaelaeng va panghulu sa panghulu', 'Kata serapan'],
  ['Sunda', 'Wilujeng sumping', 'wa panghulu la panyuku ja pamepet panyecek sa panyuku ma pamaeh pa panghulu panyecek', 'Kalimat'],
  ['Bali', 'bale', 'ba la taling', 'Kata umum'],
  ['Bali', 'Denpasar', 'da taling na adeg pa sa surang', 'Nama tempat'],
  ['Bali', 'Wayan', 'wa ya na adeg', 'Nama orang'],
  ['Bali', 'televisi', 'ta taling la taling pa rerekan ulu sa ulu', 'Kata serapan'],
  ['Bali', 'Rahajeng semeng', 'ra ha ja pepet cecek sa pepet ma pepet cecek', 'Kalimat'],
];

export type Category = 'Kata umum' | 'Nama tempat' | 'Nama orang' | 'Kata serapan' | 'Angka' | 'Kalimat';

/** Correct / total per category after the changes. */
export const BY_CATEGORY: { category: Category; jawa: [number, number]; sunda: [number, number]; bali: [number, number] }[] = [
  { category: 'Kata umum', jawa: [55, 56], sunda: [59, 64], bali: [56, 56] },
  { category: 'Nama tempat', jawa: [44, 44], sunda: [37, 38], bali: [42, 42] },
  { category: 'Nama orang', jawa: [22, 27], sunda: [16, 24], bali: [21, 26] },
  { category: 'Kata serapan', jawa: [19, 25], sunda: [19, 25], bali: [17, 24] },
  { category: 'Angka', jawa: [11, 11], sunda: [11, 11], bali: [11, 11] },
  { category: 'Kalimat', jawa: [15, 18], sunda: [16, 17], bali: [16, 16] },
];

/** Share flagged "perlu cek" per category after the changes, in percent. */
export const CHECK_BY_CATEGORY: Record<Category, [number, number, number]> = {
  'Kata umum': [17.9, 21.9, 26.8],
  'Nama tempat': [11.4, 13.2, 21.4],
  'Nama orang': [33.3, 33.3, 19.2],
  'Kata serapan': [24.0, 24.0, 25.0],
  Angka: [0, 0, 0],
  Kalimat: [50.0, 29.4, 31.2],
};

/** With and without the e lexicon: correct / total. */
export const LEXICON: { name: string; with: [number, number]; without: [number, number] }[] = [
  { name: 'Jawa', with: [51, 52], without: [115, 129] },
  { name: 'Sunda', with: [24, 24], without: [134, 155] },
  { name: 'Bali', with: [44, 44], without: [119, 131] },
];

/** The rule changes made from the measurement, in order. */
export const CHANGES: { title: string; body: string; example: string }[] = [
  {
    title: 'Nasal di tengah kata menutup suku kata',
    body: 'Nasal (m, n, ng, ny) tidak pernah membentuk gugus dengan r, y, atau l di tengah kata, jadi nasal kini menutup suku kata sebelumnya.',
    example: 'Pelabuhanratu: ha-nra-tu menjadi han-ra-tu',
  },
  {
    title: 'Konsonan + y di akhir kata dibaca i',
    body: 'Tidak ada kata Jawa, Sunda, Bali, atau Indonesia yang berakhir dengan konsonan + y, jadi y di posisi itu dibaca i. Ini aturan pasti, bukan tebakan.',
    example: 'Rudy, Andy, Hendry, laundry',
  },
  {
    title: 'Tanda hubung di dalam kata tidak ditulis',
    body: 'Pedoman menulis kata ulang secara lengkap, sehingga tanda hubung di antara dua huruf dilebur bila spasi menyatu.',
    example: 'kupu-kupu ditulis seperti kupu kupu',
  },
  {
    title: 'Leksikon e untuk kata yang tidak diragukan',
    body: 'Kata umum dan nama tempat yang bunyi e-nya pasti ditulis dengan aksen. Kata di luar leksikon tetap perlu cek. Kata yang salah di set evaluasi tidak ditambahkan sesudah pengukuran.',
    example: 'saté, kowé, Dénpasar, sêkolah',
  },
];

/** What is still wrong and why. */
export const ERRORS: { title: string; body: string; words: string[] }[] = [
  {
    title: 'E taling di luar leksikon',
    body: 'Mesin memakai pepet dan menandai hasilnya perlu cek. Disengaja: pengguna diminta memilih, bukan diberi tebakan.',
    words: ['Dewi', 'Hendra', 'Eko', 'festival', 'video'],
  },
  {
    title: 'E polos Sunda sekarang ditandai',
    body: 'Dulu selalu pepet dan pasti, sehingga 21 entri salah tanpa peringatan. Kini perlu cek kecuali ada di leksikon; pasti tapi salah turun dari 21 ke 2.',
    words: ['Asep', 'Dede', 'Neng', 'sanes', 'lotek'],
  },
  {
    title: 'Ejaan gaya Inggris',
    body: 'Huruf ganda tidak bisa dilebur otomatis karena bahasa Indonesia punya kk yang dilafalkan dua kali (masukkan). Usulan: tandai sebagai perlu cek.',
    words: ['coffee', 'mall', 'villa', 'Tommy', 'laundry'],
  },
  {
    title: 'Di luar cakupan set ini',
    body: 'Konvensinya belum diputuskan di set emas, jadi belum diukur dan tidak diklaim.',
    words: ['murda', 'aksara swara', 'singkatan', 'pengapit angka Bali'],
  },
];

/** Median time per call (µs) from criterion: name, sentence, 10 KB paragraph. */
export const BENCH: { op: string; script: string; name: number; sentence: number; paragraph: number; rate: string }[] = [
  { op: 'transliterate', script: 'Jawa', name: 4.4, sentence: 26.7, paragraph: 2380, rate: '4,1 MiB/s' },
  { op: 'transliterate', script: 'Sunda', name: 4.5, sentence: 33.9, paragraph: 1660, rate: '5,9 MiB/s' },
  { op: 'transliterate', script: 'Bali', name: 4.2, sentence: 31.1, paragraph: 1340, rate: '7,3 MiB/s' },
  { op: 'read', script: 'Jawa', name: 5.4, sentence: 19.3, paragraph: 650, rate: '36,6 MiB/s' },
  { op: 'read', script: 'Sunda', name: 6.2, sentence: 17.8, paragraph: 600, rate: '34,5 MiB/s' },
  { op: 'read', script: 'Bali', name: 5.9, sentence: 18.8, paragraph: 630, rate: '35,4 MiB/s' },
  { op: 'check', script: 'Jawa', name: 1.7, sentence: 17.4, paragraph: 910, rate: '26,1 MiB/s' },
  { op: 'check', script: 'Sunda', name: 1.7, sentence: 15.9, paragraph: 850, rate: '24,4 MiB/s' },
  { op: 'check', script: 'Bali', name: 2.4, sentence: 26.2, paragraph: 1440, rate: '16,5 MiB/s' },
  { op: 'fix_all', script: 'Jawa', name: 1.9, sentence: 36.7, paragraph: 1810, rate: '13,0 MiB/s' },
  { op: 'fix_all', script: 'Sunda', name: 1.9, sentence: 30.5, paragraph: 1670, rate: '12,4 MiB/s' },
  { op: 'fix_all', script: 'Bali', name: 4.8, sentence: 49.6, paragraph: 2350, rate: '10,1 MiB/s' },
];

export const BENCH_MACHINE = 'AMD Ryzen 5 240 (6 inti, 12 utas), RAM 15,3 GB, Windows 11, Rust 1.100.1, criterion 0.8.2';

export interface Source {
  id: number;
  label: string;
  note: string;
  href: string;
}

export const SOURCES: Source[] = [
  { id: 1, label: 'Pedoman Penulisan Aksara Jawa (1996)', note: 'Acuan kaidah Jawa: pasangan, sandhangan, pepet dan taling. Buku cetak, tidak disalin.', href: '' },
  { id: 2, label: 'Aksara Sunda Baku (1997); Perda Kota Bandung 9/2012', note: 'Acuan kaidah Sunda dan dasar penggunaannya di Bandung.', href: 'https://peraturan.bpk.go.id/Home/Details/202983/perda-' },
  { id: 3, label: 'Pergub Bali 80/2018 dan tenggat April 2027', note: 'Aksara Bali wajib di atas huruf Latin pada papan nama.', href: 'https://bali.antaranews.com/berita/414277/koster-saya-beri-waktu-sampai-april-2027-semua-pihak-harus-gunakan-aksara-bali' },
  { id: 4, label: 'Perda DIY 2/2021 tentang bahasa, sastra, dan aksara Jawa', note: 'Dasar penggunaan aksara Jawa di DIY.', href: 'https://peraturan.go.id/files/perda-provinsi-di-yogyakarta-no-2-tahun-2021.pdf' },
  { id: 5, label: 'Kajian papan nama sekolah di Tabanan (Undiksha)', note: '14 dari 20 papan yang dikaji salah tulis.', href: 'https://ejournal.undiksha.ac.id/index.php/JJPBB/article/view/44310/23477' },
  { id: 6, label: 'Kajian papan di Malioboro, Tugu, dan stasiun Yogyakarta (UNS)', note: 'Papan di ruang publik masih melanggar kaidah.', href: 'https://jurnal.uns.ac.id/sab/article/download/103274/54080' },
  { id: 7, label: 'Unicode Technical Note #47: Implementing Javanese', note: 'Tata bahasa klaster yang dipakai pemeriksa Jawa.', href: 'https://www.unicode.org/notes/tn47/UTN47-Implementing-Javanese-1.pdf' },
  { id: 8, label: 'r12a, catatan aksara Bali', note: 'Dekomposisi kanonik vokal bertedung; dasar normalisasi NFC.', href: 'https://r12a.github.io/scripts/bali/ban' },
  { id: 9, label: 'Unicode 18.0 (16 Sep 2026)', note: 'Revisi aturan GB9c pemecahan grapheme untuk Bali.', href: 'https://www.unicode.org/versions/Unicode18.0.0/' },
  { id: 10, label: 'Model aturan Latin ke aksara Jawa (UAJY)', note: 'Melaporkan 96,44%; ukuran data uji tidak disebut.', href: 'https://ojs.uajy.ac.id/index.php/jbi/article/view/6526' },
  { id: 11, label: 'Transliterasi Latin ke Bali pada 151 kasus uji (IJECE)', note: 'Aplikasi TAB 68% dan BAB 39%.', href: 'https://ijece.iaescore.com/index.php/IJECE/article/download/9642/8719' },
];

/** The engine pipeline, in order; shown as Gambar on both pages. */
export const PIPELINE: { step: string; what: string; detail: string }[] = [
  { step: 'Masukan Latin', what: 'Teks seperti biasa diketik orang', detail: 'Tanpa aksen: Denpasar, bukan Dénpasar.' },
  { step: 'Normalisasi', what: 'Unicode NFC dan batas grapheme', detail: 'icu_normalizer dan icu_segmenter, mengikuti GB9c Unicode 18.' },
  { step: 'Suku kata', what: 'Penyusun suku kata satu mesin keadaan', detail: 'Nasal menutup suku kata; konsonan + y akhir dibaca i.' },
  { step: 'Aturan TOML', what: 'Satu berkas data per aksara', detail: 'jawa.toml, sunda.toml, bali.toml: bisa ditinjau ahli bahasa tanpa membaca kode.' },
  { step: 'Leksikon e', what: 'Pepet atau taling dari daftar yang pasti', detail: 'Di luar leksikon: pepet sebagai bawaan, ditandai perlu cek.' },
  { step: 'Aksara + peta asal', what: 'Setiap klaster tahu rentang Latin asalnya', detail: 'Menyorot satu suku kata menyorot pasangannya di sisi lain.' },
  { step: 'Pemeriksa', what: 'Tata bahasa klaster UTN #47 dan r12a', detail: 'Kode aturan, penjelasan berbahasa Indonesia, perbaikan aman.' },
];

export const REPRODUCE: [string, string][] = [
  ['cargo run -p nawala-core --example accuracy', 'tabel akurasi'],
  ['cargo run -p nawala-core --example accuracy -- --wrong', 'daftar entri yang salah'],
  ['cargo test -p nawala-core --test accuracy', 'gerbang akurasi'],
  ['cargo bench -p nawala-core', 'kinerja'],
];

const pct = new Intl.NumberFormat('id-ID', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
/** "91,7%" */
export function percent(n: number): string {
  return `${pct.format(n)}%`;
}
