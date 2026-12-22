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

## 6. Base design (register formal, tenang)

Nawala dipakai untuk urusan resmi (papan kantor, tinjauan dinas), jadi register-nya formal: tenang, garis halus, tanpa doodle dan tanpa bayangan keras. Gagasan visual tunggalnya: **halaman naskah lontar**, yaitu bidang memanjang dengan garis tipis horizontal, tempat aksara selalu tampil lebih besar dan berada di atas huruf Latin, persis seperti di papan nama.

| Token | Nilai | Alasan |
|---|---|---|
| Latar | `#F7F3EA` daun lontar kering | Hangat, kontras tinggi dengan tinta |
| Permukaan | `#FFFDF8` | Kartu dan panel |
| Tinta | `#1E2433` | Teks utama, kontras AA di kedua latar |
| Garis | `#D9D1C0`, 1 px | Pemisah halus, seperti garis lontar |
| Aksen | `#1F4E79` biru nila | Tautan, fokus, tombol utama |
| Pasti | `#2F6B3A` | Ditulis sebagai kata "pasti" |
| Perlu cek | `#9A6400` | Ditulis sebagai kata "perlu cek", garis bawah putus-putus |
| Salah | `#A23B2A` | Temuan pemeriksa |
| Radius | 4 px (kartu dan tombol) | Formal, tidak kapsul |
| Bayangan | tidak ada | Batas memakai garis 1 px |

- **Huruf:** Source Serif 4 untuk judul, Hanken Grotesk untuk isi, IBM Plex Mono untuk kode aturan dan teks Latin di bawah aksara, Noto Sans Javanese, Sundanese, dan Balinese untuk aksara (semuanya OFL).
- **Ukuran aksara** minimal 1,6 kali teks Latin di sampingnya, dengan tinggi baris longgar karena pasangan dan sandhangan bertumpuk ke atas dan ke bawah.
- **Status** ditulis sebagai kata di tempatnya. Tag di daftar bersudut 4 px tanpa titik. Tidak ada `rounded-full` selain tombol ikon bulat.
- **Ikon** dari Lucide. Tidak ada emoji, gradien, atau ilustrasi stok.
- **Daftar panjang** dipaginasi 5 baris. Panel yang berdampingan, misalnya Latin dan aksara, sama tinggi dan sejajar.
