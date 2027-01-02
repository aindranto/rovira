# Rovira Dev 0.12.0

Rovira adalah alat foto lokal untuk Windows. Empat ruang kerja:
Kelola, Edit, Massal, Buat. Dibangun bertahap atas keputusan
Agung 29 Desember 2026, termasuk gas semua tahap audit sampai
tahap 6 pada 29 Desember 2026 malam. Versi ini Dev 0.12.0,
bukan 1.0 final dan bukan rilis publik final. Vonis lapangan
Agung di laptop Windows tetap penentu sebelum label apa pun
naik. Repo publik atas keputusan Agung 29 Desember 2026.
Nama, ikon, teks, filter, stiker, frame, dan tata letak
orisinal. Rovira tidak berafiliasi dan tidak kompatibel
dengan PhotoScape X, dan tidak memakai asetnya.

Dev 0.12.0 adalah tahap satu adopsi mockup ikon dan audit
usability: token visual terang hangat aksen oranye dengan tema
gelap arang hangat, tombol aksi jelas menjadi ikon SVG orisinal
dengan tooltip, navigasi utama ikon plus label pendek, satu aksi
utama menonjol per ruang, aksi dobel konteks dikecilkan bobotnya,
istilah Kelola, Massal, Buat, Simpan Salinan, dan Mulai Proses
disamakan, label versi UI diperbaiki. Perilaku proses dan backend
tidak berubah pada tahap ini.

Riwayat: Dev 0.11.0 menambah Mode Lihat Besar di Kelola, foto
besar fokus, sebelum berikut, zoom persen slider Pas dan 1:1 tile,
panel folder dan deret foto, rating Alt+angka, tanda, kirim Edit,
tambah Massal, info metadata tanpa GPS, layar penuh.

Keputusan yang berlaku: nama Rovira, lisensi MIT, Windows
dulu, simpan salinan, GPS hapus bawaan, installer di bawah
10 MB, responsivitas utama.

## Isi per tahap

- **0.5 Cepat dan rapi**: cache thumbnail disk (kunci
  path+mtime+ukuran+sisi, batas 256 MB/5.000 berkas, bisa
  dibersihkan di Pengaturan), pindai metadata sampai 10.000
  berkas, grid virtual yang hanya meminta thumbnail baris
  terlihat, batch paralel worker terbatas CPU (maks 8, klaim
  nama keluaran anti tabrakan), path teks tersembunyi di
  belakang saklar akses lanjutan di Pengaturan (dialog native
  jadi jalan utama), menu konteks klik kanan di grid Kelola
  dan kanvas Edit.
- **0.6 Teks dan aset**: font sistem untuk teks dan watermark
  (enumerasi folder font Windows, tebal/miring asli atau
  sintetis, bayangan, garis tepi, opacity, posisi; font tidak
  terbaca jatuh ke huruf bitmap orisinal dengan catatan di
  UI), watermark logo gambar dengan posisi 9 titik, opacity,
  dan lebar persen, 8 stiker orisinal prosedural (bintang,
  hati, panah, balon kata, ledakan harga, centang, bunga,
  gunung), 7 frame orisinal (sederhana, ganda, putus-putus,
  gelombang, pita film, polaroid, sudut membulat), bentuk
  panah/balon/bintang/hati. Semua aset digambar kode sendiri,
  bukan berkas aset pihak lain.
- **0.7 Filter dan retouch**: 40 preset filter orisinal
  berpratinjau thumbnail dari foto yang sedang dibuka,
  kekuatan 0-100 monoton, level (titik hitam/putih/gamma),
  kurva bayangan/tengah/terang, clone stamp (klik sumber
  lalu seret), healing dasar (warna cincin sekitar plus
  tekstur lokal), red eye dasar (piksel merah dominan saja).
  Filter dan frame juga bisa diterapkan ke semua berkas di
  Massal.
- **0.8 Kolase dan GIF sungguhan**: templat kolase bebas
  Besar di Kiri, Besar di Atas, Strip Tegak, Mosaik Bebas,
  Polaroid Berserak (foto diputar kecil, bingkai polaroid),
  plus grid lama; teks per foto; foto berlebih dari sel
  templat dicatat di laporan, tidak hilang diam-diam. GIF
  dengan daftar frame yang bisa diatur urutannya (naik,
  turun, gandakan, hapus) dan durasi per frame, pilihan
  berulang atau sekali jalan.
- **0.9 Kantor**: cetak lewat dialog cetak sistem Windows
  (WebView2) dengan gambar resolusi penuh dari resep aktif,
  screen capture Windows seluruh layar/jendela aktif/wilayah
  dengan konfirmasi eksplisit dan jeda (GDI, hasil lokal),
  integrasi Explorer opsional dari Pengaturan: menu klik
  kanan "Buka dengan Rovira" dan Rovira di daftar "Open
  with" gambar, per pengguna (HKCU), bisa dimatikan, tidak
  mengubah aplikasi bawaan pengguna. Berkas yang dibuka dari
  Explorer langsung terbuka di Editor.
- **Tahap 6 Poles akhir**: dokumen ini, NOTICE diperbarui,
  batas jujur di bawah. HEIC dan RAW belum didukung (alasan
  di bawah). Installer belum ditandatangani.

## Fondasi yang dipertahankan

- Rust memegang piksel, decode, encode, resep, batch,
  gabung, belah, kolase, GIF, metadata, ekspor, cache
  thumbnail, font, capture. UI web hanya panel dan overlay.
- Format JPEG, PNG, WebP, BMP, TIFF, GIF lewat crate
  `image` dengan batas sisi 32.768 piksel dan 200
  megapiksel. Berkas rusak menjadi galat per item.
- Orientasi EXIF 1-8 diterapkan saat decode semua modul,
  ekspor tegak tanpa EXIF/GPS. Profil ICC disalin hanya ke
  format yang sama bila valid.
- Resep JSON berversi non-destruktif, operasi bisa
  dimatikan per baris, render final dari sumber asli,
  ekspor deterministik. Konfirmasi sebelum edit belum
  diekspor hilang. Saklar resep Editor di Batch bawaan
  mati. Pratinjau Batch merender langkah sungguhan.
  Rename murni salin byte tanpa decode/encode.
- Berkas asli tidak pernah ditimpa; hasil selalu salinan
  bernama aman, tabrakan diberi nomor. Perintah berat
  async di thread blocking.
- Bahasa Indonesia dan English setara, tema terang/gelap.
  Lokal tanpa akun, tanpa telemetry, tanpa unggah foto.
  Clipboard dan screen capture hanya sesudah perintah dan
  persetujuan pengguna.

## Batas jujur 0.12.0

- Belum vonis lapangan. Tes otomatis dan CI hijau bukan
  lulus lapangan. Jangan pakai foto sungguhan satu-satunya
  sebelum Agung menguji di laptop.
- HEIC/HEIF dan RAW belum didukung. Alasan: codec HEVC
  membawa isu paten/lisensi dan pustaka yang tersedia
  umumnya membungkus pustaka native besar, bertabrakan
  dengan target installer di bawah 10 MB dan aturan audit
  lisensi; RAW butuh dekoder per merek kamera yang belum
  diaudit. Keduanya perlu audit codec dan paten tersendiri
  sebelum masuk, sesuai urutan audit.
- Installer belum ditandatangani karena belum ada
  sertifikat code signing. SmartScreen Windows dapat
  menampilkan peringatan. Ini tidak bisa diperbaiki dari
  kode saja.
- WebP hanya lossless dari encoder yang dipakai; kualitas
  WebP tidak berpengaruh dan hasil bisa lebih besar.
- Cut Out masih poligon manual tanpa AI dan tanpa feather;
  tepi mengikuti titik pengguna. Healing dan clone stamp
  dasar, bukan content-aware. Red eye dasar.
- Font sistem dibaca dari folder font Windows; font
  berwarna (emoji) dan aksara kompleks (shaping RTL/Indic)
  belum ditangani mesin teks ini. Font tidak terbaca jatuh
  ke huruf bitmap Latin dasar.
- Screen capture memakai GDI: jendela terlindungi DRM
  memang tidak bisa ditangkap dan akan gagal dengan pesan.
  Mode wilayah memakai angka X/Y/lebar/tinggi, belum seret
  kotak di layar. Cetak memakai dialog WebView2; tata letak
  kertas diatur di dialog sistem itu.
- Rating Kelola tersimpan lokal, tidak menulis ke berkas.
  Belum rotasi JPEG lossless, banding dua foto, cari dan
  saring rating, HSL per warna, denoise, AI cut out,
  video editor, akun/cloud, plugin.
- Ukuran installer sesudah penambahan font/filter belum
  diukur di build Windows lapangan; target tetap di bawah
  10 MB dan harus dibuktikan dari artifact CI.

## Build

```text
npm install
npx tauri icon src-tauri/icons/icon.png
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build --bundles nsis
```

Workflow `.github/workflows/build.yml` menjalankan tes Rust
dan build NSIS di Windows, lalu mengunggah artifact.
Workflow tidak menerbitkan rilis. Fixture uji sintetis
dibuat `scripts/buat-fixture.py`.

Lisensi MIT. Lihat `LICENSE` dan `NOTICE`.
