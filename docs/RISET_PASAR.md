# Riset pasar Nawala

Dicek 22 Des 2026. Setiap klaim punya sumber; yang belum terverifikasi ditandai.

## 1. Masalah

**Ada kewajiban hukum yang tenggatnya dekat.**
- Pergub Bali 80/2018 mewajibkan aksara Bali di papan nama kantor, fasilitas publik, dan usaha, ditempatkan di atas huruf Latin. Gubernur memberi waktu sampai April 2027 ([Antara Bali](https://bali.antaranews.com/berita/414277/koster-saya-beri-waktu-sampai-april-2027-semua-pihak-harus-gunakan-aksara-bali), [Antara Bali](https://bali.antaranews.com/berita/397482/gubernur-koster-papan-nama-usaha-harus-gunakan-aksara-bali)).
- DIY punya Perda 2/2021 tentang bahasa, sastra, dan aksara Jawa ([peraturan.go.id](https://peraturan.go.id/files/perda-provinsi-di-yogyakarta-no-2-tahun-2021.pdf)) dan Pergub 43/2023 sebagai pelaksananya ([BPK](https://peraturan.bpk.go.id/Download/328042/Pergub%20DIY%2043%202023.pdf)). Bunyi pasal soal papan nama belum diverifikasi.
- Jawa Barat menetapkan Aksara Sunda Baku (1997) dan menguatkannya lewat Perda 5/2003. Kota Bandung punya Perda 9/2012 ([BPK](https://peraturan.bpk.go.id/Home/Details/202983/perda-)).
- Bahasa Jawa adalah muatan lokal wajib di Jawa Tengah (Pergub 57/2013, [JDIH Jateng](https://jdih.jatengprov.go.id/produk_hukum/pergub/pergub_57_th_2013.pdf)) dan DIY (Pergub 64/2013, [BPK](https://peraturan.bpk.go.id/Details/21626)).

**Papan yang sudah terpasang banyak yang salah.**
- Di Tabanan, 14 dari 20 papan nama sekolah yang dikaji salah tulis ([Undiksha](https://ejournal.undiksha.ac.id/index.php/JJPBB/article/view/44310/23477)).
- Papan di Malioboro, Tugu, dan stasiun di Yogyakarta masih melanggar kaidah ([UNS](https://jurnal.uns.ac.id/sab/article/download/103274/54080)). Ada pula kajian khusus aksara swara dan rekan di papan jalan DIY ([Unnes](https://journal.unnes.ac.id/sju/sutasoma/article/view/61576)).
- Di Surakarta ditemukan salah carakan, sandhangan, murda, dan swara ([UNS](https://jurnal.uns.ac.id/sab/article/download/61367/40125)).
- Di Jawa Barat, kajian Unpad mencatat salah tulis aksara Sunda di papan jalan beberapa kabupaten/kota ([Unpad](https://jurnal.fib.unpad.ac.id/index.php/metahumaniora/article/view/23327/11594); halaman gagal dimuat saat dicek, isinya dari cuplikan pencarian).

**Teknisnya memang sulit.**
- Pasangan Jawa di-encode sebagai pangkon + huruf. Orang yang tidak tahu urutan ini mengira pasangan "tidak didukung" ([UTN #47](https://www.unicode.org/notes/tn47/UTN47-Implementing-Javanese-1.pdf)).
- Tabel struktur suku kata di Unicode 14 dan sebelumnya ternyata salah, dan dihapus di Unicode 15 (UTN #47).
- Vokal bertedung Bali punya dekomposisi kanonik. Tanpa NFC, teks yang tampak sama tidak cocok saat dicari ([r12a](https://r12a.github.io/scripts/bali/ban)).
- Unicode 18 (16 Sep 2026) merevisi aturan GB9c pemecahan grapheme khusus untuk Bali ([Unicode](https://www.unicode.org/versions/Unicode18.0.0/)).

## 2. Pembanding

| Alat | Teknologi, lisensi | Cakupan | Celah |
|---|---|---|---|
| [Aksharamukha](https://github.com/virtualvinodh/aksharamukha) | Python/JS; README menyebut AGPL-3.0, repo memuat GPL-3.0 | 120 aksara, termasuk Jawa, Bali, Sunda; dua arah | Lisensi menyulitkan penyematan; 104 issue terbuka; tidak ada pemeriksa dengan penjelasan |
| [vidyut-lipi](https://github.com/ambuda-org/vidyut/blob/main/vidyut-lipi/README.md) | Rust, MIT | Jawa dan Bali (contohnya teks Sanskerta) | Berorientasi Sanskerta, bukan ejaan Jawa atau Bali modern; Sunda tidak terkonfirmasi |
| [Carakan.js](https://carakan.js.org) | JavaScript, lisensi tidak tertulis | Jawa dua arah, murda, rekan, pasangan | Pepet diketik "x"; swara dirga dan sebagian pada belum ada |
| [sunda.js](https://github.com/masnormen/sunda.js) | JavaScript, MIT | Sunda dua arah | Proyek kecil; tanda baca Sunda Kuno belum ada |
| [honocoroko](https://unpkg.com/@naandalist/honocoroko@1.2.0/README.md) | TypeScript, MIT | Jawa dua arah | f/v/z/q/x hanya didekati |
| [Gboard](https://support.google.com/gboard/answer/6380730), keyboard Pemprov Bali ([rilis 2021](https://www.baliprov.go.id/web/wp-content/uploads/2021/09/RILIS-GUBERNUR-BALI-LUNCURKAN-KEYBOARD-BERAKSARA-BALI-11-SEPTEMBER-2021.pdf)) | Keyboard | Input saja | Tidak mentransliterasi dan tidak memeriksa |

Konverter resmi dari pemerintah atau Kemendikbud tidak ditemukan.

**Angka akurasi yang dipublikasikan:**
- Model aturan Latin → Jawa mencapai 96,44%; ukuran data ujinya tidak disebut ([UAJY](https://ojs.uajy.ac.id/index.php/jbi/article/view/6526)).
- Latin → Bali pada 151 kasus uji: aplikasi TAB 68% dan BAB 39% ([IJECE](https://ijece.iaescore.com/index.php/IJECE/article/download/9642/8719)).

## 3. Matriks fitur

| Fitur | Aksharamukha | vidyut-lipi | Carakan.js | sunda.js | **Nawala** |
|---|---|---|---|---|---|
| Jawa, Sunda, Bali dalam satu inti | ya | sebagian | Jawa | Sunda | ya |
| Ejaan daerah modern (bukan Sanskerta) | belum pasti | tidak | ya | ya | ya |
| Ambiguitas ditandai, bukan ditebak | tidak | tidak | sebagian ("x") | tidak | ya |
| Pemeriksa teks aksara dengan penjelasan | tidak | tidak | tidak | tidak | ya |
| Normalisasi NFC dan batas grapheme Unicode 18 | tidak diketahui | sebagian | tidak | tidak | ya |
| Peta asal untuk sorotan | tidak | tidak | tidak | tidak | ya |
| Render papan nama (aksara di atas Latin) | tidak | tidak | tidak | tidak | ya |
| Batch CSV | tidak | tidak | tidak | tidak | ya |
| Luring di browser | sebagian | bisa (Rust) | ya | ya | ya (WASM) |
| Lisensi permisif | tidak (AGPL/GPL) | ya | tidak jelas | ya | ya (MIT) |

## 4. Keputusan

**Ditiru**
- Kelengkapan aksara dari Aksharamukha sebagai target jangka panjang.
- Pendekatan Rust berbasis tabel dari vidyut-lipi.
- Murda dan rekan seperti Carakan.js.

**Tidak ditiru**
- Pemetaan berbasis Sanskerta untuk teks Indonesia.
- Huruf "x" untuk pepet. Nawala memakai aksen (`ê` pepet, `é` taling) atau kamus, dan menandai sisanya sebagai "perlu cek".
- Lisensi copyleft yang menghalangi penyematan.

**Pembeda**
- Pemeriksa yang menjelaskan kesalahan dalam bahasa Indonesia.
- Ambiguitas yang terlihat oleh pengguna.
- Render papan nama.
- Satu inti untuk CLI, web, dan API.

**Data uji.** Korpus [NusaAksara/OCRData](https://huggingface.co/datasets/NusaAksara/OCRData) berlisensi CC BY-NC dan buku pedoman berhak cipta. Karena itu set emas Nawala dibuat sendiri dari kata umum dan nama tempat, lalu ditinjau ulang dengan kaidah pedoman.
