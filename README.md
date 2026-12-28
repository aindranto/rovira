# Rovira Dev 0.1.0 spike

Rovira adalah alat foto lokal untuk Windows yang sedang dibangun
bertahap. Tree ini adalah **spike fondasi**, bukan MVP dan bukan
rilis publik. Belum ada repo publik dan belum ada installer yang
terbukti di lapangan.

Keputusan Agung 29 Desember 2026: nama Rovira, spike dulu, MVP
inti enam modul (Viewer, Editor, Batch, Combine, Split, Color
Picker), batas angka usul rencana, lisensi MIT.

## Yang nyata di spike ini

- Rust membuka JPEG, PNG, WebP, BMP, TIFF, GIF lewat crate
  `image` dengan batas sisi 32768 piksel, 200 megapiksel, dan
  batas alokasi decoder. Format ditebak dari isi berkas.
  Berkas rusak menjadi galat per item, bukan crash.
- Proxy pratinjau sisi panjang maks 2048 dikirim ke UI sebagai
  data URL. Zoom dan pan di kanvas UI.
- Tile 512x512 diambil dari render ter-cache per permintaan.
  Ini belum piramida tile penuh; batas itu sengaja dicatat.
- Resep JSON berversi: rotate kelipatan 90, crop, resize,
  exposure, brightness, contrast, saturation, brush.
  Slider digeser memakai pratinjau CSS; lepas slider, Rust
  render final dari resep. Ekspor deterministik dari resep sama.
- Brush overlay mengirim titik koordinat gambar asli ke Rust.
  Undo dan redo menyimpan salinan resep.
- Batch antre di thread Rust: status per item, batal, satu
  gagal tidak menghentikan semua, tulis berkas sementara lalu
  rename, tabrakan nama diberi nomor, laporan teks hasil.
- EXIF dasar dibaca (kamera, tanggal, orientasi, ada GPS).
  Ekspor bawaan tidak menulis metadata apa pun, jadi GPS tidak
  ikut. Hash berkas asli sebelum dan sesudah ekspor ditampilkan.
- Drag and drop dari Explorer, paste clipboard sesudah perintah,
  salin HEX warna, keyboard dasar, fokus terlihat, bahasa
  Indonesia dan English, tema Obsidian rata terang dan gelap.
- Fixture sintetis dibuat `scripts/buat-fixture.py`: JPEG 24 MP,
  panorama, PNG transparan, WebP, BMP, TIFF, GIF animasi, EXIF
  GPS sintetis, berkas rusak, terpotong, dan batch 100 berkas
  kecil plus 2 rusak. Uji batch 1000 berkas untuk lapangan/CI.

## Yang belum ada

- Enam modul MVP penuh. Combine dan Split belum dibangun.
- Piramida tile dan cache tile penuh.
- Collage, GIF creator, Cut Out, Print, Screen Capture.
- RAW, HEIC, AVIF, JPEG XL, AI.
- Dialog buka berkas native; spike memakai path teks, drag
  drop, dan paste.
- Pengukuran RAM proses. Laporan spike mencatat waktu buka,
  render, tile, ekspor, dan batch. RAM diukur di lapangan.
- Resize proxy memakai `image` Triangle, belum
  `fast_image_resize`. Dinilai ulang dari hasil ukur spike.
- Batch berjalan satu worker berurutan, belum paralel rayon.

## Batas angka spike yang disetujui

- Shell tampil di bawah 1 detik di laptop Agung.
- Proxy 24 MP tampil di bawah 2 detik sesudah pilih berkas.
- Zoom dan pan tanpa hang terasa. Brush mengikuti kursor.
- RAM gambar 50 MP di bawah 1,5 GB. 100 MP dicatat dulu.
- Batch 1000 berkas selesai atau gagal per item, UI responsif.
- Installer Dev di bawah 10 MB.
- Hash berkas asli tidak berubah. Ekspor deterministik.
- GPS tidak ada di ekspor bawaan.

## Build

CI Windows adalah compile pertama; mesin pengembangan awal
tidak punya toolchain Rust lokal.

```text
npm install
npx tauri icon src-tauri/icons/icon.png
cargo test --manifest-path src-tauri/Cargo.toml
npx tauri build --bundles nsis
```

Workflow `.github/workflows/build.yml` menjalankan tes Rust dan
build NSIS di Windows, lalu mengunggah artifact. Workflow tidak
menerbitkan rilis.

## Privasi

Lokal tanpa akun, tanpa telemetry, tanpa unggah foto.
Clipboard hanya dibaca sesudah perintah pengguna.
Hasil disimpan sebagai salinan; berkas asli tidak ditimpa.
GPS disembunyikan secara bawaan dan tidak ikut ekspor.

Lisensi MIT. Lihat `LICENSE` dan `NOTICE`.
Rovira tidak berafiliasi dan tidak kompatibel dengan PhotoScape X.
