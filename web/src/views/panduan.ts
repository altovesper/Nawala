// Panduan: what Nawala is for, who uses which surface, and what is not built yet.
import { h } from '../dom';

const SECTIONS: [string, string][] = [
  ['untuk-apa', 'Untuk apa Nawala'],
  ['siapa', 'Siapa memakai apa'],
  ['satu-hari', 'Satu hari dengan Nawala'],
  ['cara-kerja', 'Cara kerjanya'],
  ['belum-ada', 'Belum ada di demo'],
];

export function panduanView(): { el: HTMLElement } {
  const section = (id: string, ...children: (HTMLElement | string)[]) =>
    h('section', { id: `panduan-${id}`, 'aria-labelledby': `h-${id}` }, h('h2', { id: `h-${id}` }, SECTIONS.find(([k]) => k === id)![1]), ...children);

  const el = h(
    'div',
    { class: 'view', id: 'view-panduan' },
    h(
      'header',
      { class: 'view-head' },
      h(
        'div',
        {},
        h('span', { class: 'eyebrow' }, 'Panduan · mulai dari sini'),
        h('h1', {}, 'Kenalan dulu dengan ', h('em', {}, 'Nawala'), '.'),
        h('p', { class: 'lede' }, 'Proyek SCRIPTA Team. Untuk apa Nawala dibuat, siapa memakai bagian yang mana, dan apa yang belum ada. Nama usaha dan orang di sini karangan; pedoman yang dirujuk pedoman resmi.'),
      ),
    ),
    h(
      'div',
      { class: 'guide' },
      h('nav', { class: 'guide-toc', 'aria-label': 'Isi panduan' }, SECTIONS.map(([id, title]) => h('a', { href: `#panduan-${id}`, 'data-local': 'true' }, title))),
      h(
        'div',
        { class: 'guide-body' },
        section(
          'untuk-apa',
          h('p', {}, 'Beberapa daerah mewajibkan aksara daerah di papan nama, ditulis di atas huruf Latin. Orang yang harus menulisnya, seperti pemilik usaha, percetakan, dan guru, sering tidak menguasai kaidahnya, dan alat yang ada menebak diam-diam.'),
          h('p', {}, 'Nawala menulis Latin menjadi aksara sesuai pedoman, menandai setiap pilihan yang tidak bisa ditentukan dari ejaan sebagai “perlu cek”, dan menyebut pedoman yang diikuti di setiap hasil. Nawala tidak menggantikan penyuluh bahasa; tahap tinjauan tetap ada.'),
        ),
        section(
          'siapa',
          h(
            'div',
            { class: 'panel' },
            h(
              'table',
              { class: 'table' },
              h('thead', {}, h('tr', {}, h('th', {}, 'Permukaan'), h('th', {}, 'Dipakai oleh'), h('th', {}, 'Untuk'))),
              h(
                'tbody',
                {},
                h('tr', {}, h('td', {}, 'Playground web'), h('td', {}, 'Pemilik usaha, guru, siswa, penyuluh bahasa, di meja atau laptop'), h('td', {}, 'Tulis, Baca, dan Periksa nama atau kalimat dalam aksara Jawa, Sunda, atau Bali, lalu salin aksaranya.')),
                h('tr', {}, h('td', {}, 'Kamera di ponsel'), h('td', {}, 'Petugas lapangan, pemilik usaha di depan tokonya'), h('td', {}, 'Melihat aksara langsung di atas papan Latin, lalu membuka satu baris di Tulis. Bisa dipasang sebagai aplikasi dari browser.')),
                h('tr', {}, h('td', {}, 'CLI'), h('td', {}, 'Percetakan papan nama, pengembang'), h('td', {}, 'Mengubah daftar nama sekaligus dari berkas, misalnya ', h('code', {}, 'nawala tulis "Pura Desa"'), '.')),
              ),
            ),
          ),
        ),
        section(
          'satu-hari',
          h(
            'ol',
            {},
            h('li', {}, 'Pagi, Mas Dimas dari percetakan papan nama di Yogyakarta memotret papan lama pelanggannya dengan Kamera. Aksara Jawa muncul di atas tulisan “Laundry Sari Bersih”.'),
            h('li', {}, 'Ia mengetuk baris itu. Tulis terbuka dengan teksnya; kata “Bersih” ditandai perlu cek karena bunyi e-nya bisa pepet atau taling.'),
            h('li', {}, 'Ia memilih pepet, statusnya berubah menjadi pasti, lalu menyalin aksaranya ke berkas desain papan.'),
            h('li', {}, 'Siang, pesanan 40 papan dari kantor kecamatan ia jalankan sekaligus lewat CLI, lalu beberapa hasilnya ia baca ulang dengan Baca sebelum dicetak.'),
            h('li', {}, 'Sore, Bu Rini, guru bahasa Jawa, menempel tugas menulis siswanya ke Periksa. Taling yang diketik sebelum hurufnya ditandai JW-ORD-02, disorot di teks, dan diperbaiki sekaligus dengan Terapkan semua perbaikan aman.'),
          ),
        ),
        section(
          'cara-kerja',
          h('p', {}, 'Inti Nawala ditulis dalam Rust dan dikompilasi ke WebAssembly. Inti yang sama dipakai CLI. Aturan setiap aksara disimpan sebagai data (berkas TOML) yang bisa ditinjau ahli bahasa tanpa membaca kode.'),
          h('p', {}, 'Cara kami mengukur ketepatannya, termasuk set uji, hasil per kategori, dan galat yang tersisa, ditulis di ', h('a', { href: '#riset' }, 'laporan penelitian'), '.'),
          h(
            'pre',
            { class: 'flow' },
            'Latin  → normalisasi → suku kata → pilih bentuk (pasangan, sandhangan) → aksara + peta asal\n' +
              'Kamera → bingkai tiap 0,7 detik → OCR Latin (Web Worker) → Tulis → aksara di atas baris',
          ),
          h(
            'ul',
            {},
            h('li', {}, 'Setiap suku kata aksara tahu rentang Latin asalnya. Itu sebabnya menyorot satu sisi menyorot pasangannya di sisi lain.'),
            h('li', {}, 'Mesin berjalan di Web Worker sehingga mengetik tidak pernah tersendat. Pembaca tulisan untuk Kamera (Tesseract, Apache-2.0) juga berjalan di Web Worker.'),
            h('li', {}, 'Tidak ada yang dikirim ke server. Teks, foto, dan bingkai kamera diproses di perangkat. Setelah dibuka sekali, Nawala tetap jalan tanpa internet; data pembaca tulisan (sekitar 8 MB) disimpan saat Kamera pertama kali dipakai.'),
          ),
        ),
        section(
          'belum-ada',
          h(
            'ul',
            { class: 'later-list' },
            h('li', {}, h('strong', {}, 'Membaca aksara lewat kamera.'), ' Kamera saat ini hanya membaca tulisan Latin. Model OCR aksara dengan lisensi terbuka belum ada.'),
            h('li', {}, h('strong', {}, 'Aplikasi Papan.'), ' Unggah daftar nama, tinjauan penyuluh, dan ekspor lembar cetak belum dibuat.'),
            h('li', {}, h('strong', {}, 'Kata serapan dan murda.'), ' Nama asing seperti “laundry” belum ditandai, dan huruf murda untuk nama belum dipilih otomatis.'),
          ),
        ),
      ),
    ),
  );

  return { el };
}
