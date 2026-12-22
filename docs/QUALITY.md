# Kualitas nawala-core

Diukur 22 Des 2026 di cabang `feat/core-quality`. Dokumen ini mencatat cara mengukur ketepatan dan kecepatan inti Nawala, hasilnya, perubahan aturan yang dibuat berdasarkan hasil itu, dan apa yang masih salah.

Perintah untuk mengulang semua angka di sini:

```
cargo run -p nawala-core --example accuracy              # tabel akurasi
cargo run -p nawala-core --example accuracy -- --wrong   # daftar entri yang salah
cargo test -p nawala-core --test accuracy                # gerbang akurasi
cargo bench -p nawala-core                               # kinerja
```

## 1. Cara mengukur akurasi

**Set evaluasi.** `testdata/eval/jawa.tsv`, `sunda.tsv`, dan `bali.tsv`, berisi 181, 179, dan 175 entri. Semua ditulis tangan dari kata umum, nama tempat, nama orang yang lazim, kata serapan, angka, dan kalimat pendek. Tidak ada yang disalin dari korpus atau buku. Set ini terpisah dari set emas di `testdata/*.tsv`: set emas menjaga aturan di uji, set evaluasi mengukur seberapa sering keluaran bawaan benar. Uji `the_evaluation_sets_do_not_repeat_the_gold_sets` memastikan tidak ada entri yang sama.

Setiap baris berisi tiga kolom:

1. Latin seperti biasa diketik orang, tanpa aksen (`Denpasar`, bukan `Dénpasar`).
2. Aksara yang diharapkan, ditulis sebagai nama tanda (`da taling na adeg pa sa surang`), supaya bisa ditinjau tanpa huruf aksara. Tabel nama ada di `crates/nawala-core/tests/support/signs.rs`.
3. Kategori: `word`, `place`, `person`, `loan`, `number`, `sentence`.

**Ejaan yang diharapkan mengikuti lafal.** Setiap e ditulis sebagai pepet atau taling sesuai bunyinya. Kata serapan yang dieja gaya Inggris ditulis sesuai lafal Indonesia: `laundry` sebagai *londri*, `coffee` sebagai *kopi*, `Tommy` sebagai *Tomi*. Konvensi lain sama dengan set emas: aksara Jawa tanpa murda dan tanpa aksara swara, angka Bali tanpa pengapit, spasi antarkata tidak ditulis.

**Cara set dibuat.** Untuk tiap entri ditulis dulu ejaan acuan dengan semua e beraksen dan serapan dieja sesuai lafal. Nama tanda dibangkitkan dari ejaan acuan itu, lalu diperiksa satu per satu terhadap pedoman (pasangan, pa cerek dan nga lelet, sandhangan panyigeg, aksara swara Sunda, gantungan Bali). Pemeriksaan ini menemukan satu galat mesin, `Pelabuhanratu` (lihat bagian 3), yang diperbaiki di aturan, bukan di data.

**Metrik.**

- *Akurasi*: kecocokan persis. Seluruh teks aksara harus sama dengan yang diharapkan; satu tanda salah berarti entri salah. Mesin dijalankan dengan opsi bawaan (spasi menyatu, tanpa pilihan e dari pengguna).
- *Perlu cek*: bagian hasil yang ditandai perlu cek.
- *Pasti tapi salah*: hasil yang salah tetapi ditandai pasti. Ini kesalahan yang paling berbahaya, karena pengguna tidak diperingatkan.

**Batasan yang perlu diketahui.** Set evaluasi, aturan, dan leksikon e ditulis oleh tim yang sama dan belum ditinjau penyuluh bahasa. Leksikon ditulis sebelum set evaluasi, tetapi banyak katanya muncul di keduanya (kata seperti *saté* dan *Dénpasar* memang umum). Karena itu tabel juga memisahkan entri yang memakai leksikon dari yang tidak; baris "tanpa leksikon" lebih mendekati kinerja pada kata yang belum pernah dilihat.

## 2. Hasil akurasi

### 2.1 Sebelum dan sesudah

"Sebelum" adalah mesin di commit `1cb0aa6`. "Aturan saja" adalah mesin sesudah tiga perbaikan aturan dengan leksikon dikosongkan. "Sesudah" adalah keadaan akhir cabang ini.

| Aksara | Sebelum | Aturan saja | Sesudah | Perlu cek sebelum | Perlu cek sesudah | Pasti tapi salah sebelum | Pasti tapi salah sesudah |
|---|---:|---:|---:|---:|---:|---:|---:|
| Jawa (181) | 78,5% | 80,1% | **91,7%** | 49,2% | 21,5% | 6 | 3 |
| Sunda (179) | 72,1% | 74,9% | **88,3%** | 0,0% | 0,0% | 50 | 21 |
| Bali (175) | 79,4% | 82,9% | **93,1%** | 48,0% | 22,9% | 8 | 3 |
| Semua (535) | 76,6% | 79,3% | **91,0%** | 32,3% | 14,8% | 64 | 27 |

### 2.2 Per kategori (sesudah)

| Kategori | Jawa | Sunda | Bali |
|---|---:|---:|---:|
| Kata umum | 55/56 (98,2%) | 59/64 (92,2%) | 56/56 (100%) |
| Nama tempat | 44/44 (100%) | 37/38 (97,4%) | 42/42 (100%) |
| Nama orang | 22/27 (81,5%) | 16/24 (66,7%) | 21/26 (80,8%) |
| Kata serapan | 19/25 (76,0%) | 19/25 (76,0%) | 17/24 (70,8%) |
| Angka | 11/11 (100%) | 11/11 (100%) | 11/11 (100%) |
| Kalimat | 15/18 (83,3%) | 16/17 (94,1%) | 16/16 (100%) |

Bagian yang ditandai perlu cek per kategori (sesudah):

| Kategori | Jawa | Bali |
|---|---:|---:|
| Kata umum | 17,9% | 26,8% |
| Nama tempat | 11,4% | 21,4% |
| Nama orang | 33,3% | 19,2% |
| Kata serapan | 24,0% | 25,0% |
| Angka | 0,0% | 0,0% |
| Kalimat | 50,0% | 31,2% |

Sunda tidak punya kolom ini karena e polos di Sunda selalu pepet dan tidak pernah ditandai (lihat bagian 4.2).

### 2.3 Dengan dan tanpa leksikon (sesudah)

| Aksara | Memakai leksikon | Tanpa leksikon |
|---|---:|---:|
| Jawa | 51/52 (98,1%) | 115/129 (89,1%) |
| Sunda | 24/24 (100%) | 134/155 (86,5%) |
| Bali | 44/44 (100%) | 119/131 (90,8%) |

### 2.4 Gerbang

`crates/nawala-core/tests/accuracy.rs` gagal bila akurasi turun lebih dari dua poin di bawah angka di atas (batas bawah 89,5% Jawa, 86,0% Sunda, 91,0% Bali) atau bila jumlah "pasti tapi salah" bertambah (paling banyak 3 Jawa, 21 Sunda, 3 Bali). Naikkan batasnya setiap kali angka terukur naik.

## 3. Perubahan aturan

Setiap perubahan punya uji sendiri di `crates/nawala-core/tests/properties.rs`, dan semua uji set emas serta uji properti tetap lulus.

**3.1 Nasal di tengah kata menutup suku kata** (`fix(core)`, `transliterate.rs`, fungsi `syllables`). Sebelumnya `Pelabuhanratu` dipenggal *ha-nra-tu*, sehingga na mendapat panyakra. Nasal (m, n, ng, ny) tidak pernah membentuk gugus dengan r, y, atau l di tengah kata, jadi sekarang nasal menutup suku kata sebelumnya: *han-ra-tu*. Gugus di awal kata seperti *ngr-* tidak berubah.

**3.2 Konsonan + y di akhir kata dibaca i** (`feat(core)`, fungsi `final_y_as_i`). Nama dan serapan gaya Inggris (`Rudy`, `Andy`, `Hendry`, `laundry`) sebelumnya berakhir dengan ya mati. Tidak ada kata Jawa, Sunda, Bali, atau Indonesia yang berakhir dengan konsonan + y, jadi y di posisi itu dibaca i. Digraf `ny` dan `sy` di akhir kata (`Fany`) dipecah dengan cara yang sama. Ini dibuat sebagai aturan pasti, bukan pilihan yang ditanyakan, karena tidak ada bacaan lain yang masuk akal. Huruf y setelah vokal (`Sunday`) tidak berubah.

**3.3 Tanda hubung di dalam kata tidak ditulis** (`feat(core)`). Pedoman menulis kata ulang secara lengkap, jadi `kupu-kupu` ditulis seperti `kupu kupu` dengan spasi menyatu. Bila spasi dipertahankan (`Spacing::Keep`), tanda hubung tetap ditulis. Tanda hubung yang tidak berada di antara dua huruf tidak disentuh.

**3.4 Leksikon e** (`feat(core)`, `rules/lexicon.toml`, `src/lexicon.rs`). Sebelumnya setiap e polos ditandai perlu cek, sehingga hampir setiap nama membawa label itu dan label kehilangan arti. Leksikon berisi kata umum dan nama tempat yang e-nya tidak diragukan, ditulis dengan semua e beraksen (`saté`, `kowé`, `Dénpasar`, `sêkolah`). Aturannya:

- Ada satu daftar bersama (`[common]`) dan satu daftar per aksara; daftar aksara menang bila keduanya memuat kata yang sama.
- Kata yang ada di leksikon menjadi pasti, dan pilihannya mencatat sumbernya (`ChoiceSource::Lexicon`, diserialisasi sebagai `"lexicon"`). Hasil hanya pasti bila semua pilihannya berasal dari leksikon.
- Kata yang tidak ada di leksikon tetap perlu cek. Mesin tidak pernah menebak diam-diam.
- Pilihan eksplisit dari pengguna (`Options::e_choices`) selalu menang atas leksikon.
- Untuk Sunda, e polos sudah pepet menurut aturan, jadi hanya entri taling yang mengubah hasil.
- Kata yang penuturnya berbeda pendapat tidak dimasukkan. Uji memastikan setiap entri menandai semua e-nya dan tidak ada entri ganda.
- Kata yang salah di set evaluasi **tidak** ditambahkan ke leksikon sesudah pengukuran, supaya angka tidak disetel ke data ujinya sendiri.

Yang tidak berubah: pilihan dari pengguna tetap membuat hasil perlu cek, seperti sebelumnya. Tampilan web boleh memperlakukannya sebagai sudah ditinjau.

## 4. Yang masih salah dan kenapa

**4.1 E taling di luar leksikon (Jawa dan Bali).** `Dewi`, `Hendra`, `Eko`, `Eka`, `Dewa`, `ngombe`, `video`, `festival`, `elektronik`, dan kalimat dengan *badhé*, *Jawané*, *jahé*. Mesin memakai pepet dan menandai hasilnya perlu cek. Ini disengaja: pengguna diminta memilih, bukan diberi tebakan. Pada `video`, luncuran sesudah e (ya atau ha) ikut salah karena bergantung pada e; begitu e dipilih taling, hasilnya benar.

**4.2 E polos Sunda selalu pepet dan selalu pasti.** Ini sumber terbesar "pasti tapi salah": 21 entri, misalnya `Asep`, `Cecep`, `Dede`, `Neng`, `Ade`, `sanes`, `rampes`, `pare`, `gehu`, `lotek`, `Kadipaten`. Ejaan Latin Sunda memang menulis é untuk taling, tetapi masukan nyata (nama orang, papan toko) jarang beraksen. Ini bertentangan dengan aturan produk "hasil yang ambigu tidak pernah disajikan sebagai pasti". Usulan: e polos di Sunda tetap pepet sebagai bawaan, tetapi ditandai perlu cek kecuali kata ada di leksikon. Belum diubah karena mengubah perilaku yang sudah diuji (`sundanese_e_is_pepet_without_asking`) dan dipakai CLI; perlu keputusan pemilik proyek.

**4.3 Ejaan gaya Inggris.** `coffee`, `mall`, `villa`, `Tommy`, dan vokal `au` pada `laundry` ditulis huruf demi huruf, padahal lafalnya *kopi*, *mol*, *vila*, *Tomi*, *londri*. Empat di antaranya keluar sebagai pasti padahal salah (`Tommy`, `laundry`, `mall`, `villa`). Huruf ganda tidak bisa dilebur otomatis karena bahasa Indonesia punya kk yang dilafalkan dua kali (*masukkan*, *letakkan*). Usulan berikutnya: tandai huruf ganda dan pola *au*, *ee*, *oo* pada kata asing sebagai perlu cek, bukan diubah diam-diam.

**4.4 Di luar cakupan set ini.** Murda untuk nama yang dihormati, aksara swara Jawa untuk kata asing, singkatan (SD, RT, Jl.), tanda baca selain koma dan titik, dan pengapit angka Bali belum diukur, karena konvensinya belum diputuskan di set emas.

## 5. Perbandingan dengan angka 96,44% (UAJY, Jawa)

Penelitian UAJY melaporkan model aturan Latin ke aksara Jawa dengan akurasi 96,44%, tanpa menyebut ukuran data ujinya (sumber di `docs/RISET_PASAR.md`). Angka Nawala **tidak bisa dibandingkan langsung** dengan angka itu:

- Set ujinya berbeda. Set Nawala sengaja memuat nama orang, serapan gaya Inggris, dan kalimat, dan menuntut e yang benar dari masukan tanpa aksen.
- Metriknya mungkin berbeda. Nawala memakai kecocokan persis per entri; tidak diketahui apakah UAJY menghitung per entri, per kata, atau per aksara.
- Konvensinya mungkin berbeda (murda, aksara swara, pasangan untuk kata ulang).

Sebagai gambaran saja: pada kategori yang paling mirip kamus kata, Nawala Jawa benar 110 dari 111 entri (kata umum, nama tempat, angka: 99,1%), dan 91,7% pada seluruh set. Untuk Bali, penelitian di IJECE melaporkan 68% dan 39% untuk dua aplikasi pada 151 kasus uji; itu juga set yang berbeda. Nawala tidak mengklaim lebih baik dari penelitian mana pun. Klaim yang bisa dipegang adalah: set uji, aturan, dan alat ukurnya terbuka, bisa dijalankan ulang dengan satu perintah, dan dijaga oleh uji.

## 6. Kinerja

Diukur dengan criterion 0.8.2 (`crates/nawala-core/benches/engine.rs`), pemanasan 2 detik dan pengukuran 5 detik per kasus, profil `bench` (rilis, LTO penuh, satu unit kode).

Mesin: AMD Ryzen 5 240 w/ Radeon 760M Graphics (6 inti, 12 utas), RAM 15,3 GB, Windows 11 Pro, Rust 1.100.1 (`x86_64-pc-windows-gnu`).

Tiga ukuran masukan: nama papan pendek (`Kantor Desa Sukamaju`, 20 karakter), satu kalimat 196 karakter, dan kalimat itu diulang sampai sekitar 10 KB. Laju untuk `transliterate` dihitung dari byte Latin masukan; untuk `read`, `check`, dan `fix_all` dari byte aksara masukan (setiap aksara 3 byte UTF-8). Masukan `check` dan `fix_all` diberi kesalahan yang bisa diperbaiki aman di hampir setiap kata (tanda panyigeg sebelum vokal untuk Jawa dan Sunda, taling tedung terurai untuk Bali).

Waktu median per panggilan:

| Operasi | Aksara | Nama | Kalimat | Paragraf 10 KB | Laju paragraf |
|---|---|---:|---:|---:|---:|
| transliterate | Jawa | 4,4 µs | 26,7 µs | 2,38 ms | 4,1 MiB/s |
| transliterate | Sunda | 4,5 µs | 33,9 µs | 1,66 ms | 5,9 MiB/s |
| transliterate | Bali | 4,2 µs | 31,1 µs | 1,34 ms | 7,3 MiB/s |
| read | Jawa | 5,4 µs | 19,3 µs | 0,65 ms | 36,6 MiB/s |
| read | Sunda | 6,2 µs | 17,8 µs | 0,60 ms | 34,5 MiB/s |
| read | Bali | 5,9 µs | 18,8 µs | 0,63 ms | 35,4 MiB/s |
| check | Jawa | 1,7 µs | 17,4 µs | 0,91 ms | 26,1 MiB/s |
| check | Sunda | 1,7 µs | 15,9 µs | 0,85 ms | 24,4 MiB/s |
| check | Bali | 2,4 µs | 26,2 µs | 1,44 ms | 16,5 MiB/s |
| fix_all | Jawa | 1,9 µs | 36,7 µs | 1,81 ms | 13,0 MiB/s |
| fix_all | Sunda | 1,9 µs | 30,5 µs | 1,67 ms | 12,4 MiB/s |
| fix_all | Bali | 4,8 µs | 49,6 µs | 2,35 ms | 10,1 MiB/s |

Artinya untuk pemakaian nyata: satu nama papan selesai dalam sekitar 4 µs, atau lebih dari 200.000 nama per detik pada satu utas, jauh di atas yang dibutuhkan playground maupun batch CSV.

Catatan pengukuran:

- Laptop ini mengatur frekuensi CPU sendiri, sehingga hasil antarputaran bisa berbeda sampai sekitar 30% (paragraf Jawa terukur antara 1,6 dan 2,4 ms pada putaran berbeda). Bandingkan angka hanya dari putaran yang sama.
- Leksikon dan aturan baru menambah waktu `transliterate`. Pada pengukuran berurutan di mesin yang sama, paragraf Jawa butuh 1,36 sampai 1,43 ms sebelum perubahan dan 1,51 sampai 1,76 ms sesudahnya. Pencarian leksikon hanya dilakukan untuk kata yang punya e polos, dan kuncinya ditulis ke penyangga yang dipakai ulang.
- `transliterate` masih menyalin string huruf dari tabel aturan untuk setiap suku kata. Itu kandidat pertama bila kinerja perlu dinaikkan.
