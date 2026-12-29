# Rovira Dev 0.2.0 MVP

Rovira adalah alat foto lokal untuk Windows. Versi ini MVP Dev
enam modul, dibangun bertahap langsung atas keputusan Agung
29 Desember 2026, tanpa gerbang spike. Bukan rilis publik.
Repo masih privat. Nama, ikon, teks, dan tata letak orisinal.
Rovira tidak berafiliasi dan tidak kompatibel dengan PhotoScape X.

Keputusan yang berlaku: nama Rovira, MVP inti enam modul,
lisensi MIT, Windows dulu, simpan salinan, GPS hapus bawaan,
installer di bawah 10 MB, responsivitas utama.

## Enam modul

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
- **Pemilih Warna**: pipet pada gambar, HEX, RGB, HSL, alpha,
  salin, riwayat warna lokal yang bisa dihapus, loupe piksel.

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

## Batas jujur 0.2.0

- Belum dialog buka berkas native; memakai path teks, drag
  drop Explorer, dan paste clipboard.
- Scan folder men-decode berkas untuk thumbnail, maks 500,
  belum cache thumbnail. Folder foto sangat besar bisa lambat.
- Pipet membaca piksel proxy pratinjau, bukan resolusi asli.
- Teks dan watermark memakai huruf bitmap orisinal sederhana.
- Belum Collage, GIF creator, Cut Out, Print, Screen Capture.
- Belum RAW, HEIC, AVIF, JPEG XL, AI, plugin, makro bebas.
- Belum piramida tile penuh dan batch paralel.
- Installer belum ditandatangani; SmartScreen dapat muncul.
- Belum vonis lapangan MVP dan belum gerbang Floria untuk
  installer 0.2.0. CI hijau bukan lulus lapangan.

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
