# Rovira Dev 0.4.0

Rovira adalah alat foto lokal untuk Windows. Versi Dev ini
empat ruang kerja Jelajah, Edit, Massal, Buat, dibangun bertahap atas keputusan Agung
29 Desember 2026. Bukan rilis publik final. Repo publik atas
keputusan Agung 29 Desember 2026. Nama, ikon, teks, dan tata
letak orisinal.
Rovira tidak berafiliasi dan tidak kompatibel dengan PhotoScape X.

Keputusan yang berlaku: nama Rovira, MVP inti enam modul,
lisensi MIT, Windows dulu, simpan salinan, GPS hapus bawaan,
installer di bawah 10 MB, responsivitas utama.

## Delapan modul

- **Penampil**: buka berkas atau folder lewat path dan drag
  drop, grid thumbnail sampai 500 berkas, urut nama, tanggal,
  ukuran, dimensi, pratinjau, metadata EXIF terpilih, klik dua
  kali ke Editor, kirim pilihan ke Batch, Gabung, Belah, atau
  Pemilih Warna, filmstrip folder di bawah.
- **Editor**: kelompok Potong, Warna, Efek, Objek, Kuas.
  Rotate, flip, crop, resize, border. Exposure, brightness,
  contrast, saturation, temperature, tint, hue. Grayscale,
  sepia, negative, sharpen, blur, vignette. Teks dan bentuk
  sebagai objek resep, mosaic area, brush. Daftar resep bisa
  dimatikan per operasi, undo dan redo, histogram, before dan
  after tahan tombol, zoom dan pan, tile 512, ekspor salinan.
- **Batch**: antre banyak berkas, preset resize web dan
  marketplace, konversi format, rename urut pola `{name}` dan
  `{n:03}`, watermark teks, langkah bisa dimatikan, pratinjau
  satu berkas, status per item, batal, coba lagi yang gagal,
  laporan hasil, tabrakan nama diberi nomor, satu berkas gagal
  tidak menghentikan semua.
- **Gabung**: vertikal, horizontal, grid. Urutan naik dan
  turun, jarak, warna latar, label nama berkas, pratinjau dan
  ukuran hasil, peringatan hasil sangat panjang, ekspor.
- **Belah**: baris dan kolom, jarak, tumpang tindih, pratinjau
  garis petak bernomor, nama hasil berurutan, ekspor semua
  potongan dengan laporan.
- **Pemilih Warna**: pipet piksel asli, HEX, RGB, HSL, alpha,
  salin, riwayat warna lokal yang bisa dihapus, loupe piksel.
- **Kolase**: grid foto sel seragam potong tengah, kolom, jarak,
  latar, pratinjau, ekspor salinan.
- **GIF**: beberapa gambar menjadi GIF animasi, delay dan lebar
  maks diatur, tulis salinan atomik.

## Fondasi

- Rust memegang piksel, decode, encode, resep, batch, gabung,
  belah, metadata, dan ekspor. UI web hanya panel dan overlay.
- Format JPEG, PNG, WebP, BMP, TIFF, GIF lewat crate `image`
  dengan batas sisi 32768 piksel dan 200 megapiksel. Berkas
  rusak menjadi galat per item, bukan crash.
- Resep JSON berversi, render final dari sumber asli, ekspor
  deterministik dari resep yang sama. Proyek `.rovira` simpan
  dan buka resep. Autosave resep lokal sederhana.
- Ekspor bawaan tidak menulis metadata, jadi GPS tidak ikut.
  GPS tersembunyi di UI kecuali pengguna memilih tampil.
  Hash berkas asli sebelum dan sesudah ekspor ditampilkan.
  Berkas asli tidak ditimpa; hasil selalu salinan bernama aman.
- Bahasa Indonesia dan English, tema Obsidian rata terang dan
  gelap, keyboard, fokus terlihat, pesan galat manusia.
  Semua tombol punya handler dan pesan bila prasyarat belum ada.
- Pengaturan: bahasa, tema, folder tujuan bawaan, GPS hapus
  bawaan tetap, riwayat path lokal bisa dihapus.
- Lokal tanpa akun, tanpa telemetry, tanpa unggah foto.
  Clipboard hanya dibaca sesudah perintah pengguna.

## Perbaikan audit 0.3.0

- Orientasi EXIF 1-8 diterapkan saat decode semua modul, ekspor
  tegak tanpa EXIF dan GPS. Skala slider efek 0-100 monoton.
- Konfirmasi sebelum edit belum diekspor hilang, autosave per
  berkas. Saklar edit Editor di Batch bawaan mati. Pratinjau
  Batch merender langkah sungguhan. Rename murni salin byte.
- Perintah berat async, cache thumbnail, dialog native Buka dan
  Simpan, tombol Ekspor tetap terlihat, pintasan tidak membajak
  kolom teks.
- Seleksi crop, mosaic, bentuk, dan teks dengan mouse.
  Pratinjau warna dari render Rust. Sebelum dan sesudah rasio
  benar. Garis Belah ikut jarak dan tumpang. Gabung hasil
  terbaca manusia dan urutan ber-thumbnail. Kontras dan jendela
  kecil diperbaiki, istilah pengguna.
- WebP lossless diberi label jujur. Pipet piksel asli. Teks
  huruf kecil dan aksen Latin dasar. Profil ICC disalin ke
  format sama bila valid. GIF animasi dibuka frame pertama dan
  diberi catatan jumlah frame.

## Batas jujur 0.3.0

- Belum Cut Out, Print, Screen Capture, healing.
- Belum RAW, HEIC, AVIF, JPEG XL, AI, plugin, makro bebas.
- WebP hanya lossless dari encoder yang dipakai, hasil bisa
  lebih besar dari JPEG sumber. Kualitas WebP tidak berlaku.
- Teks memakai huruf bitmap orisinal, bukan font sistem.
  Aksara di luar Latin dasar belum didukung.
- Belum piramida tile penuh dan batch paralel.
- Installer belum ditandatangani; SmartScreen dapat muncul.
- Belum vonis lapangan 0.3.0. CI hijau bukan lulus lapangan.
  Jangan pakai foto sungguhan sebelum uji lapangan lulus.

## Build

```text
npm install
npx tauri icon src-tauri/icons/icon.png
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build --bundles nsis
```

Workflow `.github/workflows/build.yml` menjalankan tes Rust dan
build NSIS di Windows, lalu mengunggah artifact. Workflow tidak
menerbitkan rilis. Fixture uji sintetis dibuat
`scripts/buat-fixture.py`.

Lisensi MIT. Lihat `LICENSE` dan `NOTICE`.


## Empat ruang kerja 0.4.0

- Tab atas Jelajah, Edit, Massal, Buat. Satu ruang tampil pada
  satu waktu, kanvas foto paling besar, filmstrip bisa
  disembunyikan. Gaya visual tenang teal, logo gunung.
- Jelajah: pohon folder dan folder cepat, grid, info berkas,
  rating bintang dan tanda tersimpan lokal, layar penuh.
- Edit: rel alat Potong, Sesuaikan, Filter, Retouch,
  Tambahkan, Cut Out, Color Picker. Panel kanan hanya alat
  aktif. Riwayat edit bahasa sehari-hari, sebelum dan sesudah,
  luruskan sudut kecil, perbaiki otomatis. Cut Out manual
  poligon titik, bukan AI, di luar garis transparan.
- Massal: sumber, langkah, pratinjau, hasil, preset bawaan
  dan preset tersimpan lokal.
- Buat: Gabung, Belah, Kolase, GIF.
- Satu pilihan foto bersama ikut pindah antar ruang. Tombol
  Kirim ke dihapus.
- Batas: belum vonis lapangan 0.4.0, Cut Out tepi mengikuti
  titik pengguna, healing belum ada, rating tidak menulis ke
  berkas. Jangan pakai foto sungguhan sebelum lulus lapangan.
