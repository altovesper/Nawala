# Fondasi Nawala

## 1. Posisi

Nawala adalah alat menulis dan memeriksa aksara Nusantara bagi orang yang **harus** menulis aksara tetapi tidak menguasai kaidahnya: pemilik usaha yang dikejar aturan papan nama, percetakan yang menerima puluhan pesanan, dan guru yang memeriksa tugas siswa.

Janjinya: **"Tulis namanya, dapatkan aksara yang benar beserta alasannya."**

Nawala tidak menggantikan penyuluh bahasa. Nawala mengurangi kesalahan sebelum tinjauan dan membuat tinjauan lebih cepat.

## 2. Persona

| Persona | Konteks | Takut akan | Permukaan |
|---|---|---|---|
| **Bu Ketut Sari**, 46, pemilik usaha laundry di Denpasar | Ponsel Android, di sela kerja, tidak bisa membaca aksara Bali | Papan dicetak mahal lalu ditegur karena salah | Web di ponsel (playground, mode papan) |
| **Mas Dimas Prakoso**, 31, pemilik percetakan papan nama di Yogyakarta | Laptop di meja produksi, menerima daftar nama dari kantor dalam Excel | Salah satu dari 40 papan salah dan harus cetak ulang | Aplikasi Papan di web, CLI |
| **Pak Gede Arya Wiguna**, 54, penyuluh bahasa Bali di dinas kebudayaan kabupaten | Laptop kantor, meninjau ajuan dari banyak usaha | Menyetujui papan yang ternyata salah | Aplikasi Papan (peran peninjau) |

Guru dan siswa memakai playground yang sama dengan Bu Ketut.

## 3. Alur utama

### 3.1 Playground: tulis (Bu Ketut)
1. Pilih aksara (Bali, Jawa, Sunda); pilihan terakhir diingat.
2. Ketik "Laundry Sari Bersih". Hasil aksara muncul langsung di atas teks Latin, seperti tata letak papan.
3. Kata yang ambigu diberi garis bawah putus-putus. Mengetuknya membuka *sheet* berisi pilihan dan alasannya ("*e* pada *bersih* dibaca pepet, ditulis pepet").
4. Kata serapan ("laundry") ditandai "perlu cek" dengan saran penulisan menurut lafal.
5. Tombol **Unduh pratinjau papan** menghasilkan SVG dan PNG. Tombol **Ajukan untuk ditinjau** membuka aplikasi Papan.

### 3.2 Playground: periksa (guru, Pak Gede)
1. Tempel teks aksara.
2. Teks dinormalkan dulu (NFC), lalu diperiksa per klaster.
3. Setiap temuan berisi kode aturan, letak (disorot di teks), penjelasan, dan perbaikan. Contoh: `JW-ORD-02: taling diketik sebelum konsonan; di urutan simpan Unicode, taling disimpan sesudah konsonan walau tampil di depannya`.
4. **Terapkan semua perbaikan aman** menerapkan perbaikan yang tidak mengubah makna. Sisanya menunggu keputusan pengguna.

### 3.3 Aplikasi Papan (Mas Dimas, Pak Gede)
1. Mas Dimas membuat proyek "Kantor Kecamatan, 40 papan" dan mengunggah CSV berisi nama dan jenis papan.
2. Nawala mentransliterasi semuanya. Butir berstatus "perlu cek" berada di atas daftar (5 baris per halaman).
3. Mas Dimas menyelesaikan pilihan ambigu, lalu mengajukan proyek.
4. Pak Gede meninjau per butir: **Setujui** atau **Minta revisi** dengan catatan. Setiap perubahan status tercatat.
5. Proyek yang semua butirnya disetujui bisa diekspor menjadi PDF lembar cetak. Setiap butir mencantumkan versi aturan dan nama peninjau.

### 3.4 CLI (Mas Dimas, pengembang)
`nawala tulis --aksara bali "Pura Desa"`, `nawala baca berkas.txt`, `nawala periksa berkas.txt`, `nawala papan daftar.csv --keluaran papan/`.

## 4. Mesin inti

```
Latin -> normalisasi (NFC, huruf kecil, aksen) -> pemenggal suku kata
      -> pemilih bentuk (pasangan / sandhangan panyigeg / pangkon, murda, rekan, angka)
      -> penyusun klaster sesuai urutan simpan -> teks aksara + peta asal + daftar ambiguitas

Aksara -> NFC -> pemecah klaster (icu_segmenter) -> pemeriksa tata bahasa klaster
       -> pembaca ke Latin + temuan (kode, rentang, penjelasan, perbaikan)
```

- Aturan setiap aksara disimpan di `crates/nawala-core/rules/<aksara>.toml`: inventaris huruf, sandhangan, pasangan, urutan simpan, angka dan pembungkusnya, serta pengecualian.
- Ambiguitas punya jenis (`vokal_e`, `murda`, `rekan`, `gugus`, `serapan`), pilihan bawaan, dan alasan. Masukan beraksen (`ê`, `é`) membuat hasil pasti.
- Peta asal menghubungkan setiap klaster aksara dengan rentang byte Latin, dan sebaliknya.
- Kode aturan pemeriksa diawali aksaranya (`JW-`, `SD-`, `BL-`), lalu jenisnya (`ORD` urutan, `PAS` pasangan, `NUM` angka, `NFC` normalisasi, `SND` sandhangan).

## 5. Bahasa

- Sapaan "kamu" di playground. Aplikasi Papan memakai bahasa kerja yang netral dan menghindari sapaan langsung.
- Istilah aksara mengikuti pedoman dan tidak diterjemahkan: pasangan, sandhangan, pangkon, murda, rekan, pepet, taling, tedung, adeg-adeg, pamaéh.

**Glosarium**

| Istilah antarmuka | Kode | Arti |
|---|---|---|
| tulis | `transliterate` | Latin ke aksara |
| baca | `read` | Aksara ke Latin |
| periksa | `lint` | Memeriksa teks aksara |
| temuan | `finding` | Satu kesalahan beserta penjelasannya |
| perlu cek | `ambiguous` | Hasil yang ada pilihannya |
| pasti | `certain` | Hasil tanpa pilihan |
| papan | `sign` | Satu butir papan nama |
| proyek | `project` | Kumpulan papan untuk satu klien |
| ajukan / setujui / minta revisi | `submit` / `approve` / `request_changes` | Status tinjauan |

## 6. Base design (register hangat dan main-main: lontar dan batik)

Pemakai utamanya pemilik usaha, guru, dan siswa yang takut salah tulis aksara, jadi Nawala memakai register santai keluarga SCRIPTA: krem, garis tinta 2 px, bayangan offset keras, eyebrow mono. Supaya tidak menjadi salinan Jajanin, gagasan visual tunggalnya diambil dari bahannya sendiri: **lontar dan batik**. Panel utama adalah *bilah lontar* (daun panjang berwarna daun kering, garis tinta, dua lubang tali di ujung kepala) dengan bayangan **soga**, bukan hitam. Di belakang semuanya ada pola sangat samar dari kelopak kawung dan aksara ꦲ ꦤ ꦕ ꦫ ꦏ, awal hanacaraka.

| Token | Nilai | Alasan |
|---|---|---|
| Latar | `#F5EDDC` krem | Kertas hangat yang membuat bilah lontar menonjol tanpa garis tambahan |
| Daun (permukaan) | `#FBF5E6` | Warna lontar kering; kontras tinta tetap di atas 14:1 |
| Kepala daun | `#F2E5C4` dengan serat tipis | Membedakan kepala panel seperti ujung daun yang lebih tua |
| Garis | `#E0CFAB` 1 px | Garis baris di bawah aksara, seperti garis pada lontar |
| Tinta | `#231E19` | Teks dan garis 2 px; hitam hangat seperti jelaga pada lontar |
| Indigo wedel | `#1F4E79` | Tombol utama dan tautan; sama dengan ubin logo |
| Soga | `#7B4A26` | Bayangan offset dan eyebrow; cokelat batik yang membedakan Nawala dari bayangan hitam Jajanin |
| Kunyit | `#EDB42F`, lembut `#F8E2A6` | Sorotan suku kata, aksara terpilih, tab aktif, cincin fokus; kuning hangat dari pewarna batik yang tidak tertukar dengan warna status |
| Pasti | `#2E6A38` | Ditulis sebagai kata "pasti" (AA di daun dan latar) |
| Perlu cek | `#8C5A00` | Ditulis sebagai kata "perlu cek", garis bawah putus-putus |
| Salah | `#A13724` | Temuan pemeriksa, garis bergelombang |
| Radius | 6 px panel, 4 px tombol dan tag | Sudut kecil yang ramah, tidak kapsul |
| Bayangan | `3px 3px 0` tombol, `5px 5px 0` panel, warna soga, tanpa blur | Memberi rasa tempelan kertas yang bisa ditekan |
| Fokus | Garis tinta 2 px + cincin kunyit 3 px | Terlihat jelas di krem, sesuai warna sorotan |

- **Huruf:** **Young Serif** untuk judul, karena serif tebal berkarakter cetak papan ini hangat dan terbaca dari jauh tanpa meminjam huruf produk saudara. Hanken Grotesk untuk isi, IBM Plex Mono untuk eyebrow, kode aturan, dan Latin di bawah aksara, Noto Sans Javanese, Sundanese, dan Balinese untuk aksara (semuanya OFL, di-host sendiri lewat @fontsource).
- **Aksara adalah bintangnya:** hasil Tulis 52 px di web dan 40 px di ponsel, minimal dua kali teks Latin. Hasil baru "mengendap" (pudar naik 200 ms, tidak ada saat `prefers-reduced-motion`). Keadaan kosong menuliskan nama contoh dari kiri ke kanan.
- **Kamera:** setiap baris terbaca ditempel sebagai stiker lontar kecil yang buram penuh (isi daun, garis tinta, bayangan soga, dua lubang tali) agar terbaca di atas foto apa pun; "perlu cek" memakai garis putus-putus.
- **Judul** memakai satu kata kunci bergaris stabilo kunyit ("Tulis namamu, lihat *aksaranya*."). Eyebrow diawali belah ketupat kunyit, pusat logo kawung.
- **Status** ditulis sebagai kata di tempatnya. Tag di daftar bersudut 4 px tanpa titik. Tidak ada `rounded-full` selain tombol ikon bulat.
- **Ikon** dari Lucide. Doodle digambar sendiri dalam SVG. Tidak ada emoji, gradien, atau ilustrasi stok.
- **Daftar panjang** dipaginasi 5 baris. Panel yang berdampingan, misalnya Latin dan aksara, sama tinggi dan sejajar.
