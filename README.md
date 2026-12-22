# Nawala: Nusantara Script Engine

Mesin transliterasi Latin ke aksara Jawa, Sunda, dan Bali, dan sebaliknya, dengan pemeriksa yang menjelaskan kesalahan tulis dalam bahasa Indonesia. Satu inti Rust untuk CLI, web (WASM), dan API.

Proyek SCRIPTA Team.

## Masalah

Bali mewajibkan aksara Bali di papan nama usaha dan kantor dengan tenggat April 2027 (Pergub Bali 80/2018). DIY dan Jawa Barat punya aturan serupa untuk aksara Jawa dan Sunda. Kajian di Tabanan menemukan 14 dari 20 papan nama sekolah salah tulis. Alat yang ada menebak diam-diam dan tidak bisa memeriksa teks aksara yang sudah jadi.

## Yang dilakukan Nawala

- **Tulis:** Latin ke aksara sesuai pedoman, dengan pilihan ambigu yang ditandai dan bisa diganti.
- **Periksa:** temukan kesalahan di teks aksara yang sudah ada, lengkap dengan alasan dan perbaikannya.
- **Papan:** dari daftar nama (CSV) ke pratinjau papan nama dengan aksara di atas huruf Latin, lalu tinjauan penyuluh bahasa.

## Status

Tahap 0 (fondasi) selesai: riset, fondasi, ERD, dan workspace Rust. Mesin inti sedang dikerjakan; urutannya ada di [AGENTS.md](AGENTS.md#6-urutan-kerja).

## Menjalankan

```
cargo test --workspace
cargo run -p nawala-cli
```

## Dokumen

- [AGENTS.md](AGENTS.md): fitur, aturan produk, teknologi, struktur
- [docs/RISET_PASAR.md](docs/RISET_PASAR.md): masalah, regulasi, pembanding
- [docs/FONDASI.md](docs/FONDASI.md): persona, alur, mesin, desain
- [docs/ERD.md](docs/ERD.md): model data aplikasi Papan

## Lisensi

MIT. Huruf Noto Sans Javanese, Sundanese, dan Balinese berlisensi SIL Open Font License 1.1.
