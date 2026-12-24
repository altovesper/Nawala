<div align="center">

<img src="docs/brand/app-icon.svg" alt="Logo Nawala" width="88" />

# Nawala

**Papan nama beraksara, tanpa menebak.**

Mesin aksara Jawa, Sunda, dan Bali yang menandai setiap bagian yang ragu, bukan menebaknya diam-diam.<br />
Proyek [SCRIPTA Team](https://scripta.web.id). Coba langsung di **[nawala.scripta.web.id](https://nawala.scripta.web.id)**.

![Rust](https://img.shields.io/badge/Rust-2024-b7410e?logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-di%20perangkat-654ff0?logo=webassembly&logoColor=white)
![Postgres](https://img.shields.io/badge/Postgres-RLS-336791?logo=postgresql&logoColor=white)
![PWA](https://img.shields.io/badge/PWA-luring-1f4e79)
![Lisensi](https://img.shields.io/badge/lisensi-MIT-7b4a26)

</div>

![Nawala di web dan di ponsel](docs/readme/hero.png)

| | |
|---|---|
| **Masalah** | Daerah mewajibkan aksara di papan nama, tetapi yang menulisnya jarang menguasai kaidahnya, dan alat yang ada menebak tanpa memberi tahu. |
| **Untuk siapa** | Pemilik usaha, percetakan papan nama, dan penyuluh bahasa yang meninjau ajuan. |
| **Yang kami bawakan** | Satu mesin Rust yang menulis, membaca, dan memeriksa aksara sesuai pedoman, dari kamera ponsel sampai API tinjauan. |
| **Teknologi** | Rust, WebAssembly di Web Worker, Tesseract di perangkat, PWA, axum, Postgres dengan Row-Level Security. |

## Masalah yang dihadapi

1. **Wajib, tetapi tidak ada yang bisa menulisnya.** Bali mewajibkan aksara Bali di papan nama usaha dan kantor dengan tenggat April 2027 (Pergub Bali 80/2018). Yogyakarta dan Jawa Barat punya aturan serupa untuk aksara Jawa dan Sunda.
2. **Papan yang salah sudah terpasang.** Kajian di Tabanan menemukan 14 dari 20 papan nama sekolah salah tulis.
3. **Alat yang ada menebak diam-diam.** Huruf `e` di Latin bisa dibaca pepet (*emas*) atau taling (*sate*), dan aksaranya berbeda. Pengubah aksara biasa memilih salah satu tanpa memberi tahu.
4. **Teks aksara lama tidak bisa diperiksa.** Teks yang tampak benar di layar sering salah urutan kodenya, sehingga rusak saat dicari, disalin, atau dicetak ulang.
5. **Tinjauan berantakan.** Percetakan menerima puluhan nama dalam Excel, penyuluh meninjau satu per satu lewat pesan, dan tidak ada catatan siapa menyetujui apa.

## Untuk siapa

| Persona | Konteks | Memakai |
|---|---|---|
| **Bu Ketut**, pemilik laundry di Denpasar | Ponsel Android di sela kerja, tidak bisa membaca aksara Bali | Tulis dan Kamera di ponsel |
| **Mas Dimas**, pemilik percetakan papan nama | Laptop di meja produksi, daftar 40 nama dari kantor | CLI dan API Papan |
| **Pak Gede**, penyuluh bahasa di dinas kebudayaan | Laptop kantor, meninjau ajuan dari banyak usaha | Periksa dan API Papan (peran peninjau) |

## Yang kami bawakan

| Masalah | Jawaban di Nawala |
|---|---|
| Tidak ada yang bisa menulisnya | **Tulis**: Latin ke aksara Jawa, Sunda, atau Bali sesuai pedoman resmi, dan pedomannya disebut di setiap hasil |
| Alat menebak diam-diam | Setiap bunyi e yang tidak pasti ditandai **perlu cek** dan bisa dipilih; kata yang sudah jelas diambil dari kamus e yang ditulis tangan |
| Papan lama sudah terpasang | **Kamera**: arahkan ponsel ke papan, aksaranya menempel di atas tulisan aslinya |
| Teks aksara lama tidak bisa diperiksa | **Periksa**: temuan berkode, penjelasan dalam bahasa Indonesia, dan perbaikan yang aman |
| Tinjauan berantakan | **API Papan**: unggah CSV, tinjau per papan, setujui, lalu ekspor dengan pratinjau SVG; setiap perubahan status tercatat |

## Kamera: aksara menempel di atas papan

![Alur Kamera: baca, tulis, tempel](docs/readme/kamera.png)

Arahkan ponsel ke papan Latin. Nawala membaca hurufnya dengan Tesseract di Web Worker, menulis ulang tiap baris lewat inti Rust yang sama dengan Tulis, lalu menggambar aksaranya tepat di posisi baris aslinya seperti stiker lontar. Ketuk satu baris untuk membukanya di Tulis. Foto tidak pernah meninggalkan perangkat, dan aplikasi tetap jalan tanpa sinyal setelah dibuka sekali.

## Tampilan

### Web

<table>
  <tr>
    <td width="50%"><img src="docs/showcase/web-beranda.png" alt="Beranda Nawala" /></td>
    <td width="50%"><img src="docs/showcase/web-tulis.png" alt="Tulis aksara Jawa" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Beranda: nama yang sama ditulis di tiga daun lontar oleh mesin di browser</sub></td>
    <td align="center"><sub>Tulis: suku kata tersambung, satu kata masih perlu cek</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/showcase/web-periksa.png" alt="Periksa teks aksara" /></td>
    <td width="50%"><img src="docs/showcase/web-tulis-bali.png" alt="Tulis aksara Bali" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Periksa: empat temuan, tiga diperbaiki otomatis</sub></td>
    <td align="center"><sub>Aksara Bali dengan pedoman papan nama Bali</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/showcase/web-bukti.png" alt="Cara kami mengukur di beranda" /></td>
    <td width="50%"><img src="docs/showcase/web-riset-hasil.png" alt="Laporan penelitian" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Beranda: metode, ketepatan per tahap, galat yang ditandai pasti, per kategori</sub></td>
    <td align="center"><sub>Laporan penelitian lengkap: metode, data, hasil, galat, kinerja, batasan, pustaka</sub></td>
  </tr>
</table>

### Ponsel

<table>
  <tr>
    <td width="25%"><img src="docs/showcase/mobile-beranda.png" alt="Beranda di ponsel" /></td>
    <td width="25%"><img src="docs/showcase/mobile-kamera.png" alt="Kamera di ponsel" /></td>
    <td width="25%"><img src="docs/showcase/mobile-tulis.png" alt="Tulis di ponsel" /></td>
    <td width="25%"><img src="docs/showcase/mobile-panduan.png" alt="Panduan di ponsel" /></td>
  </tr>
  <tr>
    <td align="center"><sub>Beranda</sub></td>
    <td align="center"><sub>Kamera</sub></td>
    <td align="center"><sub>Tulis</sub></td>
    <td align="center"><sub>Panduan</sub></td>
  </tr>
</table>

Web dan ponsel adalah satu PWA. Di laptop ia menjadi meja kerja dengan dua panel berdampingan; di ponsel ia menjadi aplikasi dengan tab bawah yang bisa dipasang dari browser.

## Fitur

**Web dan ponsel (PWA)**
- Tulis: Latin ke aksara Jawa, Sunda, atau Bali; arahkan kursor ke satu suku kata dan pasangannya di sisi lain ikut menyala.
- Baca: aksara kembali ke Latin dengan sorotan yang sama.
- Periksa: urutan sandhangan, pasangan terpecah, angka belum diapit, normalisasi NFC; perbaikan satu per satu atau sekaligus.
- Kamera: kamera langsung atau unggah foto, aksara di atas tiap baris, ketuk untuk membuka di Tulis.
- Panduan di dalam aplikasi: untuk apa, siapa memakai apa, cara kerja, dan yang belum ada.
- Pintasan `/` untuk mulai mengetik; tetap jalan tanpa sinyal lewat service worker.

**CLI `nawala`**
- `tulis`, `baca`, `periksa`, dan `papan` (CSV ke SVG papan nama, diproses paralel), dalam satu berkas biner sekitar 1 MB.

**API Papan**
- Proyek, unggah CSV, pilihan bunyi e per papan, ajukan, tinjau, setujui, revisi, dan ekspor JSON dengan pratinjau SVG.
- Kunci API Argon2id, Row-Level Security per organisasi, riwayat status tambah-saja, dan dokumentasi OpenAPI di `/docs`.

**Tahap berikutnya:** layar Papan di web untuk API yang sudah ada, ekspor PDF, kamera untuk teks aksara (butuh model OCR aksara berlisensi terbuka), serta aksara Lontara, Batak, dan Rejang sebagai data aturan baru.

## Angka nyata

Diukur 22 Des 2026. Cara ukurnya ada di [docs/QUALITY.md](docs/QUALITY.md).

| Ukuran | Hasil |
|---|---|
| Akurasi Jawa | **91,7%** cocok persis pada 181 kata dan kalimat uji |
| Akurasi Sunda | **88,3%** pada 179 entri |
| Akurasi Bali | **93,1%** pada 175 entri |
| Kecepatan | sekitar 4 µs per nama; paragraf 10 KB sekitar 2 ms (Ryzen 5 240) |
| WASM | 642 KB, 204 KB terkompresi gzip |
| Skrip halaman | 57 KB, 20 KB terkompresi gzip |
| Uji | 145 uji Rust lulus, termasuk uji properti dan snapshot SVG; uji API terhadap Postgres membuktikan satu organisasi tidak bisa membaca data organisasi lain |

Set uji ditulis tangan dari kata umum, nama tempat, nama orang, kata serapan, angka, dan kalimat. Uji akurasi gagal kalau angkanya turun lebih dari 2 poin.

## Teknologi

| Lapisan | Pilihan | Alasan |
|---|---|---|
| Inti | Rust 2024, kaidah aksara dalam berkas TOML | Satu inti cepat untuk CLI, server, dan browser; kaidah bisa ditinjau ahli bahasa tanpa membaca kode |
| Unicode | ICU4X `icu_normalizer` | NFC wajib untuk aksara Bali, jalan di WASM tanpa data sistem |
| Browser | wasm-bindgen di Web Worker, Vite, TypeScript | Mengetik tidak pernah tersendat; teks tidak dikirim ke server |
| Kamera | getUserMedia, Tesseract.js di perangkat | OCR Latin tanpa server; berkas model disimpan untuk luring |
| Ponsel | PWA: manifest dan service worker | Satu basis kode, bisa dipasang, jalan tanpa sinyal |
| Papan nama | `nawala-render`, SVG murni | Aksara minimal 1,6 kali Latin sesuai pedoman Bali, diuji dengan snapshot |
| CLI | clap, csv, rayon | Daftar papan diproses paralel |
| API | axum, sqlx, utoipa, argon2 | Kueri diperiksa saat kompilasi, OpenAPI dari kode |
| Data | Postgres, Row-Level Security | Isolasi per organisasi dijaga basis data, bukan hanya kode aplikasi |
| Uji | proptest, insta, criterion | Round-trip, snapshot keluaran, dan gerbang kinerja |
| Huruf | Young Serif, Hanken Grotesk, IBM Plex Mono, Noto Sans Javanese/Sundanese/Balinese | Semua berlisensi OFL dan dihosting sendiri |

## Menjalankan

Butuh Rust 1.100 dan Node 24. Postgres hanya untuk API.

```bash
cargo test --workspace                          # inti, CLI, render, WASM, API
cargo run -p nawala-cli -- tulis "Toko Roti Sari"
cargo run -p nawala-cli -- papan daftar.csv --keluaran papan/

cd web
npm ci
npm run dev                                     # beranda, playground, kamera, PWA
npm run build && npm run shots                  # build produksi dan tangkapan layar
```

Untuk API Papan, lihat [crates/nawala-api/README.md](crates/nawala-api/README.md): migrasi, data awal, dan daftar endpoint.

## Struktur

```
crates/nawala-core     mesin aturan, kamus e, pemeriksa, peta asal (+ rules/*.toml)
crates/nawala-cli      perintah nawala: tulis, baca, periksa, papan
crates/nawala-render   SVG papan nama
crates/nawala-wasm     binding browser
crates/nawala-api      API Papan: axum, Postgres, RLS
web/                   beranda, playground, kamera, PWA
testdata/              set emas dan set evaluasi buatan sendiri
docs/                  riset, fondasi, ERD, kualitas, brand, showcase
```

| Dokumen | Isi |
|---|---|
| [docs/RISET_PASAR.md](docs/RISET_PASAR.md) | Masalah, regulasi, pembanding, matriks fitur |
| [docs/FONDASI.md](docs/FONDASI.md) | Persona, alur, mesin aturan, bahasa, dan base design |
| [docs/ERD.md](docs/ERD.md) | Model data API Papan |
| [docs/QUALITY.md](docs/QUALITY.md) | Cara mengukur akurasi, hasil, dan benchmark |
| [docs/brand/](docs/brand/README.md) | Logo kawung, lockup, ikon aplikasi |
| [docs/showcase/](docs/showcase/README.md) | Tangkapan layar web dan ponsel |

## Dibuat oleh

<a href="https://scripta.web.id"><img src="web/public/scripta-logo.png" alt="SCRIPTA Team" width="44" align="left" /></a>

Nawala adalah proyek **SCRIPTA Team**: riset kaidah, mesin Rust, desain, sampai aplikasi di ponsel. Punya kebutuhan aksara atau ide aplikasi yang mirip?<br />
[scripta.web.id](https://scripta.web.id) · works.scripta@gmail.com

## Lisensi

[MIT](LICENSE). Huruf Noto Sans Javanese, Sundanese, dan Balinese, Young Serif, Hanken Grotesk, dan IBM Plex Mono berlisensi SIL Open Font License 1.1. Motif kawung adalah motif tradisional; gambarnya dibuat sendiri.
