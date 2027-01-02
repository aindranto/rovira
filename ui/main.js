// Rovira Dev 0.12.0 UI. Piksel penuh diproses di backend; UI memegang
// pratinjau, daftar edit dengan flag enabled, dan pilihan area mouse.
(function () {
  "use strict";

  function invoke(cmd, args) {
    if (!window.__TAURI_INTERNALS__ || !window.__TAURI_INTERNALS__.invoke) {
      return Promise.reject(new Error("Tauri bridge tidak tersedia / Tauri bridge unavailable"));
    }
    return window.__TAURI_INTERNALS__.invoke(cmd, args || {});
  }

  var STR = {
    id: {
      theme: "Tema", settings: "Pengaturan", viewer: "Kelola", editor: "Edit",
      wsBrowse: "Kelola", wsEdit: "Edit", wsBatch: "Massal", wsCreate: "Buat",
      largeView: "Lihat Besar", backGrid: "Kembali ke grid", prevPhoto: "Foto sebelum",
      nextPhoto: "Foto berikut", panelToggle: "Panel folder dan deret foto",
      sendEdit: "Kirim ke Edit", addBatch: "Tambah ke Massal", infoMeta: "Info metadata",
      ratingAlt: "Rating, Alt tambah angka", zoomOut: "Perkecil", zoomIn: "Perbesar",
      undo: "Urungkan", redo: "Ulangi", saveCopy: "Simpan Salinan",
      folders: "Folder", parentFolder: "Folder atas", rating: "Rating",
      flag: "Tandai", fullscreen: "Layar penuh",
      ratingHint: "Rating dan tanda tersimpan lokal di aplikasi ini, berkas tidak diubah.",
      toolCrop: "Potong", toolAdjust: "Sesuaikan", toolFilter: "Filter",
      toolRetouch: "Retouch", toolAdd: "Tambahkan", toolCutout: "Cut Out",
      toolPicker: "Color Picker", straighten: "Luruskan (derajat)",
      straightenApply: "Terapkan luruskan",
      straightenHint: "Sudut kosong hasil putaran dipotong, ukuran kanvas tetap.",
      autoEnhance: "Perbaiki otomatis",
      cutoutHint: "Cut Out manual, bukan AI. Klik titik mengelilingi objek di gambar, lalu terapkan. Di luar garis jadi transparan, simpan sebagai PNG agar transparan awet.",
      cutoutStart: "Mulai titik", cutoutApply: "Terapkan Cut Out",
      cutoutClear: "Hapus titik", cutoutPoints: "titik",
      cutoutNeed: "Klik minimal 3 titik mengelilingi objek dulu.",
      presetName: "Nama preset saya", presetSave: "Simpan preset",
      presetDelete: "Hapus preset", presetSaved: "Preset tersimpan",
      presetDeleted: "Preset dihapus", presetNeedName: "Isi nama preset dulu.",
      op_straighten: "Luruskan", op_auto_enhance: "Perbaiki otomatis",
      op_cut_out: "Cut Out",
      batch: "Batch", combine: "Gabung", split: "Belah", picker: "Pemilih Warna",
      railNote: "Foto lokal. Hasil disimpan sebagai salinan. GPS ekspor dihapus.",
      viewerPath: "Berkas atau folder", openFile: "Buka berkas", openFolder: "Buka folder",
      paste: "Tempel clipboard", sort: "Urut", sortName: "Nama", sortDate: "Tanggal",
      sortSize: "Ukuran", sortDim: "Dimensi", toEditor: "Buka di Edit",
      viewerHint: "Klik memilih dan melihat metadata. Klik dua kali membuka Editor. Seret berkas dari Explorer juga bisa.",
      preview: "Pratinjau", noSelection: "Belum ada pilihan. Buka folder lalu klik thumbnail.",
      metaTitle: "Metadata", pathLabel: "Lokasi gambar", open: "Buka",
      dropHint: "atau seret berkas dari Explorer ke jendela ini", canvasLabel: "Kanvas gambar",
      emptyTitle: "Belum ada gambar",
      emptyHint: "Buka berkas, seret dari Explorer, atau tempel dari clipboard.",
      fit: "Pas layar", beforeAfter: "Tahan: sebelum", detail: "Detail tengah 512",
      reset: "Reset edit", groupCrop: "Potong", groupColor: "Warna", groupEffect: "Efek",
      groupObject: "Objek", groupBrush: "Kuas", rotateL: "Putar -90", rotateR: "Putar 90",
      flipH: "Balik mendatar", flipV: "Balik tegak", cropW: "Lebar potong %",
      cropH: "Tinggi potong %", cropApply: "Terapkan potong tengah", resizeW: "Lebar baru",
      resizeH: "Tinggi baru", resizeApply: "Terapkan ukuran baru", borderSize: "Bingkai px",
      borderColor: "Warna bingkai", borderApply: "Tambah bingkai", exposure: "Exposure",
      brightness: "Kecerahan", contrast: "Kontras", saturation: "Saturasi",
      temperature: "Temperatur", tint: "Tint", hue: "Hue", colorReset: "Nolkan warna",
      sliderHint: "Geser: pratinjau hasil akhir, diperbarui saat digeser.",
      histogram: "Histogram", histRefresh: "Muat histogram",
      effectAmount: "Kekuatan efek", fxGrayscale: "Grayscale", fxSepia: "Sepia",
      fxNegative: "Negatif", fxSharpen: "Tajamkan", fxBlur: "Blur", fxVignette: "Vignette",
      effectHint: "Efek masuk daftar edit dan bisa dimatikan per operasi.",
      textContent: "Teks", textSize: "Ukuran teks px", objColor: "Warna objek",
      posX: "Posisi X %", posY: "Posisi Y %", addText: "Tambah teks",
      shapeKind: "Bentuk", shapeRect: "Kotak", shapeEllipse: "Elips",
      shapeFilled: "Isi penuh", shapeW: "Lebar bentuk %", shapeH: "Tinggi bentuk %",
      addShape: "Tambah bentuk", mosaicArea: "Area mosaic %",
      mosaicBlock: "Blok mosaic px", mosaicApply: "Terapkan mosaic",
      brushMode: "Mode kuas", brushColor: "Warna kuas", brushSize: "Ukuran kuas",
      brushOpacity: "Opacity", brushHint: "Seret di gambar untuk menggores. Tahan Spasi untuk pan.",
      recipeTitle: "Riwayat edit",
      recipeEmpty: "Belum ada operasi. Centang untuk mengaktifkan atau mematikan operasi.",
      showGps: "Tampilkan GPS", exportTitle: "Ekspor salinan", outDir: "Folder tujuan",
      fileName: "Nama berkas", format: "Format", quality: "Kualitas", export: "Ekspor",
      exportHint: "Berkas asli tidak ditimpa. GPS dan metadata tidak ikut.",
      projectTitle: "Proyek .rovira", projectPath: "Lokasi proyek",
      projectSave: "Simpan proyek", projectOpen: "Buka proyek",
      projectHint: "Edit tersimpan otomatis per berkas dan dipulihkan saat berkas dibuka lagi.",
      batchPaths: "Daftar berkas, satu per baris", addSelected: "Tambah pilihan Kelola",
      addFolderAll: "Tambah semua folder", clearList: "Kosongkan daftar",
      previewOne: "Pratinjau satu", batchPreviewHint: "Pratinjau berkas pertama tampil di sini.",
      queueTitle: "Antre", presetTitle: "Preset", preset: "Preset",
      presetWeb: "Web, sisi maks 1920 JPEG", presetMarket: "Marketplace, sisi maks 1200 JPEG",
      presetConvert: "Konversi WebP (lossless)", presetRename: "Rename urut",
      presetWatermark: "Watermark teks", presetApply: "Pakai preset",
      stepsTitle: "Langkah", stepResize: "Ubah ukuran", stepFormat: "Format dan kualitas",
      stepRename: "Rename", stepWatermark: "Watermark",
      resizeMaxSide: "Sisi terpanjang maks px", renamePattern: "Pola rename",
      watermarkText: "Teks watermark", watermarkOpacity: "Opacity watermark %",
      batchOut: "Folder tujuan batch",
      batchRecipeHint: "Edit Editor tidak ikut kecuali saklar ini dinyalakan.",
      batchRun: "Mulai Proses", batchCancel: "Batalkan", batchRetry: "Coba lagi gagal",
      copyReport: "Salin laporan", combineListTitle: "Urutan gambar",
      combineEmpty: "Belum ada gambar. Tambah path atau kirim dari Kelola.",
      combinePreviewHint: "Pratinjau gabungan tampil di sini.", combinePath: "Lokasi gambar",
      add: "Tambah", combineMode: "Mode", modeVertical: "Vertikal",
      modeHorizontal: "Horizontal", modeGrid: "Grid", cols: "Kolom grid", gap: "Jarak px",
      bg: "Latar", labelName: "Label nama berkas",
      splitPreviewHint: "Pratinjau potongan tampil di sini.", useCurrent: "Pakai gambar terbuka",
      rows: "Baris", overlap: "Tumpang tindih px", baseName: "Nama dasar",
      useSelected: "Pakai pilihan Kelola",
      pickerHint: "Klik gambar untuk mengambil warna piksel asli. Gerakkan kursor untuk loupe.",
      pickerEmpty: "Belum ada gambar. Buka gambar dulu di Kelola atau Edit.",
      pickerTitle: "Pemilih warna", alpha: "Alpha", copyHex: "Salin HEX",
      copyRgb: "Salin RGB", copyHsl: "Salin HSL", colorHistory: "Riwayat warna",
      clearHistory: "Hapus riwayat warna", filmstrip: "Deret foto",
      filmstripEmpty: "Buka folder di Kelola untuk mengisi deret foto.",
      close: "Tutup", language: "Bahasa", themeDark: "Gelap", themeLight: "Terang",
      defaultOut: "Folder tujuan bawaan", gpsFixed: "GPS dihapus dari ekspor (tetap)",
      gpsFixedHint: "Pilihan ini tidak bisa dimatikan pada Dev 0.12.0.",
      recentPaths: "Riwayat lokasi", clearRecent: "Hapus riwayat lokasi",
      reportTitle: "Laporan teknis", reportRefresh: "Muat laporan",
      ready: "Siap", opening: "Membuka...", rendering: "Memproses...",
      scanning: "Memindai folder...", error: "Galat", copied: "Tersalin",
      noImage: "Belum ada gambar terbuka", waiting: "Menunggu", processing: "Proses",
      done: "Selesai", failed: "Gagal", cancelled: "Dibatalkan", skipped: "Dilewati",
      origSame: "berkas asli tidak berubah", origDiff: "BERKAS ASLI BERUBAH",
      gpsClean: "ekspor tanpa GPS", gpsDirty: "EKSPOR MEMBAWA GPS",
      batchDone: "Batch selesai", report: "Laporan", camera: "Kamera",
      datetime: "Tanggal", orientation: "Orientasi", hasGps: "Ada GPS di sumber",
      yes: "ya", no: "tidak",
      needPath: "Isi lokasi gambar dulu", needFolder: "Isi lokasi folder dulu",
      needOutDir: "Isi folder tujuan dulu", needBatchPaths: "Isi daftar berkas batch dulu",
      needBatchOut: "Isi folder tujuan batch dulu",
      nothingUndo: "Tidak ada yang bisa di-undo", nothingRedo: "Tidak ada yang bisa di-redo",
      noColor: "Pilih warna dengan pipet dulu", noGps: "Tidak ada GPS pada gambar ini",
      batchIdle: "Batch tidak sedang berjalan", batchStarted: "Batch berjalan",
      resetDone: "Edit direset", nothingReset: "Belum ada edit",
      cropInvalid: "Potong harus 10 sampai 100 persen", resizeInvalid: "Isi lebar dan tinggi baru",
      clipboardUnavailable: "Clipboard gambar tidak tersedia, pakai Ctrl+V",
      clipboardEmpty: "Tidak ada gambar di clipboard",
      brushOn: "Mode kuas aktif, seret di gambar", brushOff: "Mode kuas mati",
      langNow: "Bahasa Indonesia",
      reportEmpty: "Laporan masih kosong, buka atau ekspor gambar dulu",
      needSelection: "Pilih gambar di Kelola dulu", sentTo: "Dikirim ke",
      addedToBatch: "Ditambah ke Batch", addedToCombine: "Ditambah ke Gabung",
      folderEmpty: "Folder tidak berisi gambar yang didukung",
      itemsCount: "gambar", truncated: "daftar dipotong, persempit folder",
      needCombine: "Tambah minimal satu gambar Gabung dulu",
      needSplitPath: "Isi lokasi gambar Belah dulu",
      needProjectPath: "Isi lokasi proyek .rovira dulu",
      projectSaved: "Proyek tersimpan", projectOpened: "Proyek terbuka",
      autosaveRestored: "Edit tersimpan dipulihkan",
      historyCleared: "Riwayat warna dihapus", recentCleared: "Riwayat lokasi dihapus",
      reportCopied: "Laporan tersalin", noFailed: "Tidak ada berkas gagal untuk dicoba lagi",
      presetApplied: "Preset dipakai", previewReady: "Pratinjau siap",
      exportDone: "Ekspor selesai", resultSize: "Ukuran hasil", piecesCount: "potongan",
      filesWritten: "berkas ditulis", needText: "Isi teks objek dulu",
      invalidNumber: "Angka tidak valid", deleteOp: "Hapus", moveUp: "Naik",
      moveDown: "Turun", nameWord: "Nama", sizeWord: "Ukuran berkas",
      dateWord: "Diubah", dimWord: "Dimensi", formatWord: "Format", pathWord: "Lokasi",
      errorWord: "Galat berkas", enableOp: "Aktifkan operasi",
      histogramLocal: "histogram dari pratinjau lokal", settingsSaved: "Pengaturan tersimpan",
      dropAdded: "Berkas seretan masuk Batch dan gambar pertama dibuka",
      noCurrent: "Belum ada gambar terbuka untuk dipakai",
      browseFile: "Pilih berkas…",
      browseFolder: "Pilih folder…",
      browseSave: "Pilih berkas tujuan…",
      dialogCancelled: "Pemilihan dibatalkan",
      dialogUnavailable: "Dialog berkas tidak tersedia, ketik lokasinya manual",
      confirmReplace: "Edit pada gambar ini belum diekspor. Ganti gambar? Edit tetap tersimpan otomatis untuk berkas ini.",
      keepEdits: "Tetap di gambar ini, edit belum diganti",
      collage: "Kolase",
      gif: "GIF",
      selectCrop: "Pilih area potong dengan mouse",
      selectMosaic: "Pilih area mosaic dengan mouse",
      selectShape: "Pilih area bentuk dengan mouse",
      moveText: "Geser teks terakhir dengan mouse",
      selectHint: "Aktifkan pilihan area, lalu seret kotak di gambar.",
      selectActive: "Seret kotak di gambar untuk memilih area",
      selectTooSmall: "Area terlalu kecil, seret kotak yang lebih besar",
      needTextOp: "Tambah teks dulu, lalu geser",
      textMoved: "Posisi teks dipindah",
      batchUseRecipe: "Terapkan edit Editor ke semua berkas",
      batchRecipeOff: "Edit Editor tidak ikut. Hanya langkah Batch yang berjalan.",
      batchRecipeOnEmpty: "Saklar menyala, tetapi Editor belum punya edit aktif.",
      batchRecipeOn: "Edit Editor yang ikut: ",
      copyOnlyNote: "Rename saja: berkas disalin apa adanya tanpa kompres ulang.",
      exportStickyHint: "Simpan Salinan selalu terlihat. Folder tujuan diatur di bagian Ekspor salinan.",
      webpLossless: "WebP di Rovira selalu lossless, jadi kualitas tidak berpengaruh dan berkas bisa lebih besar.",
      gifFirstFrame: "GIF hasil ekspor hanya satu frame (frame pertama). Untuk animasi pakai modul GIF.",
      pickerExact: "warna piksel asli",
      pickerFallback: "warna dari pratinjau (piksel asli tidak terbaca)",
      needCollage: "Tambah minimal satu gambar Kolase dulu",
      needGif: "Tambah minimal dua gambar GIF dulu",
      needGifOut: "Isi berkas GIF tujuan dulu",
      collagePaths: "Daftar berkas kolase, satu per baris",
      gifPaths: "Daftar berkas GIF, satu per baris, sesuai urutan frame",
      collageHint: "Pratinjau kolase tampil di sini.",
      gifHint: "Tambah minimal dua gambar, atur jeda, lalu buat GIF.",
      gifDelay: "Jeda tiap frame (ms)",
      gifMaxWidth: "Lebar maks px (0 = ukuran asli)",
      gifOut: "Berkas GIF tujuan",
      gifCreate: "Buat GIF",
      addedToCollage: "Ditambah ke Kolase",
      addedToGif: "Ditambah ke GIF",
      batchPreviewNote: "Pratinjau hasil langkah Batch untuk berkas pertama. Dokumen Editor tidak berubah.",
      op_rotate: "Putar", op_crop: "Potong", op_resize: "Ubah ukuran", op_color: "Warna",
      op_brush: "Kuas", op_flip: "Balik", op_border: "Bingkai", op_effect: "Efek",
      op_text: "Teks", op_shape: "Bentuk", op_mosaic: "Mosaic",
      print: "Cetak", capture: "Tangkap layar",
      levelsTitle: "Level", levelBlack: "Titik hitam", levelWhite: "Titik putih",
      levelGamma: "Gamma", levelsApply: "Terapkan level",
      curvesTitle: "Kurva", curveShadow: "Bayangan", curveMid: "Tengah",
      curveHigh: "Terang", curvesApply: "Terapkan kurva",
      filterPresets: "Preset filter", filterLoad: "Muat pratinjau filter",
      filterHint: "Klik pratinjau untuk memakai filter. Kekuatan mengikuti slider di atas.",
      filterLoading: "Memuat pratinjau filter...",
      fontFamily: "Font sistem", fontDefault: "Bawaan sistem",
      fontFallback: "Font sistem tidak terbaca; teks memakai huruf bitmap orisinal.",
      fontCount: "font sistem terbaca",
      bold: "Tebal", italic: "Miring", shadow: "Bayangan",
      outlineWidth: "Garis tepi px", outlineColor: "Warna garis tepi",
      textOpacity: "Opacity teks %",
      shapeLine: "Garis", shapeArrow: "Panah", shapeBubble: "Balon kata",
      shapeStar: "Bintang", shapeHeart: "Hati",
      stickerTitle: "Stiker orisinal", stickerKind: "Stiker",
      stickerStar: "Bintang", stickerHeart: "Hati",
      stickerBurst: "Ledakan harga", stickerCheck: "Centang",
      stickerFlower: "Bunga", stickerMountain: "Gunung",
      stickerSize: "Ukuran stiker px", stickerRotation: "Putaran derajat",
      addSticker: "Tambah stiker",
      frameTitle: "Frame orisinal", frameKind: "Frame",
      frameSimple: "Sederhana", frameDouble: "Ganda",
      frameDashed: "Putus-putus", frameScallop: "Gelombang",
      frameFilm: "Pita film", framePolaroid: "Polaroid",
      frameRounded: "Sudut membulat", frameSize: "Lebar frame px",
      addFrame: "Tambah frame",
      retouchTitle: "Retouch", cloneMode: "Clone stamp",
      healingMode: "Healing", redEyeMode: "Red eye",
      retouchHint: "Clone: klik titik sumber dulu (atau Alt+klik), lalu seret di area tujuan. Healing: seret di noda. Red eye: klik mata merah. Ukuran dan opacity mengikuti slider kuas.",
      cloneSourceSet: "Titik sumber clone ditetapkan, seret di area tujuan",
      cloneOn: "Mode clone aktif", healingOn: "Mode healing aktif",
      redEyeOn: "Mode red eye aktif, klik mata merah",
      watermarkLogo: "Pilih logo watermark…",
      watermarkLogoPath: "Lokasi logo watermark",
      watermarkPosition: "Posisi watermark",
      watermarkScale: "Lebar logo % gambar",
      posBottomRight: "Bawah kanan", posBottomLeft: "Bawah kiri",
      posBottomCenter: "Bawah tengah", posTopRight: "Atas kanan",
      posTopLeft: "Atas kiri", posTopCenter: "Atas tengah",
      posCenter: "Tengah", posCenterLeft: "Tengah kiri",
      posCenterRight: "Tengah kanan",
      batchFilter: "Filter semua berkas", noFilter: "Tanpa filter",
      batchFrame: "Frame semua berkas", noFrame: "Tanpa frame",
      workers: "Worker paralel", workersAuto: "Otomatis (CPU, maks 8)",
      collageTemplate: "Templat kolase", templateGrid: "Grid seragam",
      templateHeroLeft: "Besar di kiri", templateHeroTop: "Besar di atas",
      templateStrip: "Strip tegak", templateMosaic: "Mosaik bebas",
      templatePolaroid: "Polaroid berserak",
      collageTexts: "Teks per foto, satu per baris",
      gifRepeat: "Berulang tanpa henti",
      gifFrameHint: "Atur urutan dan durasi tiap frame di daftar frame. Durasi kosong memakai jeda bawaan.",
      gifDelayFrame: "Durasi frame ms", duplicate: "Gandakan",
      showPaths: "Tampilkan lokasi berkas (akses lanjutan)",
      showPathsHint: "Bawaan mati: pilih berkas dan folder lewat dialog. Nyalakan hanya bila perlu mengetik lokasi manual.",
      cacheTitle: "Cache thumbnail", cacheRefresh: "Muat ukuran cache",
      cacheClear: "Bersihkan cache", cacheCleared: "Cache thumbnail dibersihkan",
      cacheInfo: "berkas cache",
      explorerTitle: "Integrasi Explorer (Windows)",
      explorerContext: "Menu klik kanan Buka dengan Rovira",
      explorerAssoc: "Rovira di daftar Open with gambar",
      explorerSaved: "Integrasi Explorer diperbarui",
      captureTitle: "Tangkap layar (Windows)", captureMode: "Mode tangkapan",
      captureScreen: "Seluruh layar", captureWindow: "Jendela aktif",
      captureRegion: "Wilayah", captureX: "X wilayah", captureY: "Y wilayah",
      captureW: "Lebar wilayah", captureH: "Tinggi wilayah",
      captureDelay: "Jeda sebelum tangkap (detik)",
      captureHint: "Tangkapan hanya sesudah kamu menekan tombol dan menyetujui. Hasil lokal, tidak diunggah.",
      captureConfirm: "Tangkap layar sekarang? Hasil hanya lokal di aplikasi ini dan tidak diunggah. Periksa isi layar yang sensitif sebelum melanjutkan.",
      captureDone: "Tangkapan layar terbuka di Editor",
      printPreparing: "Menyiapkan cetakan resolusi penuh...",
      ctxOpenEditor: "Buka di Editor", ctxAddBatch: "Tambah ke Massal",
      ctxAddCollage: "Tambah ke Kolase", ctxAddGif: "Tambah ke GIF",
      ctxAddCombine: "Tambah ke Gabung", ctxPrint: "Cetak",
      ctxCopyPath: "Salin lokasi", ctxFullscreen: "Layar penuh",
      ctxExport: "Ekspor salinan", ctxFit: "Pas layar",
      ctxReset: "Reset edit", ctxBefore: "Lihat sebelum (tahan tombol di toolbar)",
      thumbLoading: "Memuat…",
      op_filter: "Filter", op_levels: "Level", op_curves: "Kurva",
      op_clone_stamp: "Clone stamp", op_healing: "Healing",
      op_red_eye: "Red eye", op_sticker: "Stiker", op_frame: "Frame"
    },
    en: {
      theme: "Theme", settings: "Settings", viewer: "Manage", editor: "Edit",
      wsBrowse: "Manage", wsEdit: "Edit", wsBatch: "Batch", wsCreate: "Create",
      largeView: "Large View", backGrid: "Back to grid", prevPhoto: "Previous photo",
      nextPhoto: "Next photo", panelToggle: "Folder and photo strip panel",
      sendEdit: "Send to Edit", addBatch: "Add to Batch", infoMeta: "Metadata info",
      ratingAlt: "Rating, Alt plus number", zoomOut: "Zoom out", zoomIn: "Zoom in",
      undo: "Undo", redo: "Redo", saveCopy: "Save Copy",
      folders: "Folders", parentFolder: "Parent folder", rating: "Rating",
      flag: "Flag", fullscreen: "Full screen",
      ratingHint: "Ratings and flags are stored locally in this app, files are not changed.",
      toolCrop: "Crop", toolAdjust: "Adjust", toolFilter: "Filter",
      toolRetouch: "Retouch", toolAdd: "Add", toolCutout: "Cut Out",
      toolPicker: "Color Picker", straighten: "Straighten (degrees)",
      straightenApply: "Apply straighten",
      straightenHint: "Empty corners from rotation are cropped, canvas size stays.",
      autoEnhance: "Auto enhance",
      cutoutHint: "Manual Cut Out, not AI. Click points around the object, then apply. Outside the line becomes transparent, save as PNG to keep transparency.",
      cutoutStart: "Start points", cutoutApply: "Apply Cut Out",
      cutoutClear: "Clear points", cutoutPoints: "points",
      cutoutNeed: "Click at least 3 points around the object first.",
      presetName: "My preset name", presetSave: "Save preset",
      presetDelete: "Delete preset", presetSaved: "Preset saved",
      presetDeleted: "Preset deleted", presetNeedName: "Enter a preset name first.",
      op_straighten: "Straighten", op_auto_enhance: "Auto enhance",
      op_cut_out: "Cut Out",
      batch: "Batch", combine: "Combine", split: "Split", picker: "Color Picker",
      railNote: "Local photos. Results save as copies. Export GPS is removed.",
      viewerPath: "File or folder", openFile: "Open file", openFolder: "Open folder",
      paste: "Paste clipboard", sort: "Sort", sortName: "Name", sortDate: "Date",
      sortSize: "Size", sortDim: "Dimensions", toEditor: "Open in Edit",
      viewerHint: "Click to select and see metadata. Double-click opens the Editor. Dragging from Explorer also works.",
      preview: "Preview", noSelection: "Nothing selected. Open a folder, then click a thumbnail.",
      metaTitle: "Metadata", pathLabel: "Image location", open: "Open",
      dropHint: "or drag a file from Explorer into this window", canvasLabel: "Image canvas",
      emptyTitle: "No image yet",
      emptyHint: "Open a file, drag from Explorer, or paste from clipboard.",
      fit: "Fit", beforeAfter: "Hold: before", detail: "Center detail 512",
      reset: "Reset edits", groupCrop: "Crop", groupColor: "Color", groupEffect: "Effects",
      groupObject: "Objects", groupBrush: "Brush", rotateL: "Rotate -90", rotateR: "Rotate 90",
      flipH: "Flip horizontal", flipV: "Flip vertical", cropW: "Crop width %",
      cropH: "Crop height %", cropApply: "Apply center crop", resizeW: "Resize width",
      resizeH: "Resize height", resizeApply: "Apply resize", borderSize: "Border px",
      borderColor: "Border color", borderApply: "Add border", exposure: "Exposure",
      brightness: "Brightness", contrast: "Contrast", saturation: "Saturation",
      temperature: "Temperature", tint: "Tint", hue: "Hue", colorReset: "Zero color",
      sliderHint: "Drag: final-result preview updates as you drag.",
      histogram: "Histogram", histRefresh: "Load histogram",
      effectAmount: "Effect strength", fxGrayscale: "Grayscale", fxSepia: "Sepia",
      fxNegative: "Negative", fxSharpen: "Sharpen", fxBlur: "Blur", fxVignette: "Vignette",
      effectHint: "Effects enter the edit list and can be disabled per operation.",
      textContent: "Text", textSize: "Text size px", objColor: "Object color",
      posX: "Position X %", posY: "Position Y %", addText: "Add text",
      shapeKind: "Shape", shapeRect: "Rectangle", shapeEllipse: "Ellipse",
      shapeFilled: "Filled", shapeW: "Shape width %", shapeH: "Shape height %",
      addShape: "Add shape", mosaicArea: "Center mosaic area %",
      mosaicBlock: "Mosaic block px", mosaicApply: "Apply mosaic",
      brushMode: "Brush mode", brushColor: "Brush color", brushSize: "Brush size",
      brushOpacity: "Opacity", brushHint: "Drag on the image to paint. Hold Space to pan.",
      recipeTitle: "Edit history",
      recipeEmpty: "No operations yet. Use the checkbox to enable or disable an operation.",
      showGps: "Show GPS", exportTitle: "Export copy", outDir: "Output folder",
      fileName: "File name", format: "Format", quality: "Quality", export: "Export",
      exportHint: "The original is never overwritten. GPS and metadata are excluded.",
      projectTitle: "Project .rovira", projectPath: "Project location",
      projectSave: "Save project", projectOpen: "Open project",
      projectHint: "Edits autosave per file and are restored when the file is opened again.",
      batchPaths: "File list, one per line", addSelected: "Add Manage selection",
      addFolderAll: "Add whole folder", clearList: "Clear list",
      previewOne: "Preview one", batchPreviewHint: "The first file preview appears here.",
      queueTitle: "Queue", presetTitle: "Preset", preset: "Preset",
      presetWeb: "Web, max side 1920 JPEG", presetMarket: "Marketplace, max side 1200 JPEG",
      presetConvert: "Convert to WebP (lossless)", presetRename: "Sequential rename",
      presetWatermark: "Text watermark", presetApply: "Use preset",
      stepsTitle: "Steps", stepResize: "Resize", stepFormat: "Format and quality",
      stepRename: "Rename", stepWatermark: "Watermark",
      resizeMaxSide: "Max longest side px", renamePattern: "Rename pattern",
      watermarkText: "Watermark text", watermarkOpacity: "Watermark opacity %",
      batchOut: "Batch output folder",
      batchRecipeHint: "Editor edits stay out unless this switch is on.",
      batchRun: "Start Processing", batchCancel: "Cancel", batchRetry: "Retry failed",
      copyReport: "Copy report", combineListTitle: "Image order",
      combineEmpty: "No images yet. Add a path or send from Manage.",
      combinePreviewHint: "The combined preview appears here.", combinePath: "Image location",
      add: "Add", combineMode: "Mode", modeVertical: "Vertical",
      modeHorizontal: "Horizontal", modeGrid: "Grid", cols: "Grid columns", gap: "Gap px",
      bg: "Background", labelName: "File name labels",
      splitPreviewHint: "The piece preview appears here.", useCurrent: "Use open image",
      rows: "Rows", overlap: "Overlap px", baseName: "Base name",
      useSelected: "Use Manage selection",
      pickerHint: "Click the image to pick the original pixel color. Move the cursor for the loupe.",
      pickerEmpty: "No image yet. Open an image in Manage or Edit first.",
      pickerTitle: "Color picker", alpha: "Alpha", copyHex: "Copy HEX",
      copyRgb: "Copy RGB", copyHsl: "Copy HSL", colorHistory: "Color history",
      clearHistory: "Clear color history", filmstrip: "Photo strip",
      filmstripEmpty: "Open a folder in Manage to fill the photo strip.",
      close: "Close", language: "Language", themeDark: "Dark", themeLight: "Light",
      defaultOut: "Default output folder", gpsFixed: "GPS removed from exports (fixed)",
      gpsFixedHint: "This cannot be turned off in Dev 0.12.0.",
      recentPaths: "Location history", clearRecent: "Clear location history",
      reportTitle: "Technical report", reportRefresh: "Load report",
      ready: "Ready", opening: "Opening...", rendering: "Processing...",
      scanning: "Scanning folder...", error: "Error", copied: "Copied",
      noImage: "No image open", waiting: "Waiting", processing: "Processing",
      done: "Done", failed: "Failed", cancelled: "Cancelled", skipped: "Skipped",
      origSame: "original file unchanged", origDiff: "ORIGINAL FILE CHANGED",
      gpsClean: "export has no GPS", gpsDirty: "EXPORT CARRIES GPS",
      batchDone: "Batch finished", report: "Report", camera: "Camera",
      datetime: "Date", orientation: "Orientation", hasGps: "Source has GPS",
      yes: "yes", no: "no",
      needPath: "Enter an image location first", needFolder: "Enter a folder location first",
      needOutDir: "Enter the output folder first", needBatchPaths: "Enter the batch file list first",
      needBatchOut: "Enter the batch output folder first",
      nothingUndo: "Nothing to undo", nothingRedo: "Nothing to redo",
      noColor: "Pick a color first", noGps: "This image has no GPS",
      batchIdle: "No batch is running", batchStarted: "Batch running",
      resetDone: "Edits reset", nothingReset: "No edits yet",
      cropInvalid: "Crop must be 10 to 100 percent", resizeInvalid: "Enter resize width and height",
      clipboardUnavailable: "Image clipboard is unavailable, use Ctrl+V",
      clipboardEmpty: "No image in the clipboard",
      brushOn: "Brush mode on, drag on the image", brushOff: "Brush mode off",
      langNow: "English",
      reportEmpty: "Report is empty, open or export an image first",
      needSelection: "Select an image in Manage first", sentTo: "Sent to",
      addedToBatch: "Added to Batch", addedToCombine: "Added to Combine",
      folderEmpty: "The folder has no supported images",
      itemsCount: "images", truncated: "list truncated, narrow the folder",
      needCombine: "Add at least one Combine image first",
      needSplitPath: "Enter a Split image location first",
      needProjectPath: "Enter a .rovira project location first",
      projectSaved: "Project saved", projectOpened: "Project opened",
      autosaveRestored: "Saved edits restored",
      historyCleared: "Color history cleared", recentCleared: "Location history cleared",
      reportCopied: "Report copied", noFailed: "No failed files to retry",
      presetApplied: "Preset applied", previewReady: "Preview ready",
      exportDone: "Export done", resultSize: "Result size", piecesCount: "pieces",
      filesWritten: "files written", needText: "Enter object text first",
      invalidNumber: "Invalid number", deleteOp: "Delete", moveUp: "Up",
      moveDown: "Down", nameWord: "Name", sizeWord: "File size",
      dateWord: "Modified", dimWord: "Dimensions", formatWord: "Format", pathWord: "Location",
      errorWord: "File error", enableOp: "Enable operation",
      histogramLocal: "histogram from the local preview", settingsSaved: "Settings saved",
      dropAdded: "Dropped files added to Batch and the first image opened",
      noCurrent: "No open image to use",
      browseFile: "Choose file…",
      browseFolder: "Choose folder…",
      browseSave: "Choose destination file…",
      dialogCancelled: "Selection cancelled",
      dialogUnavailable: "File dialog unavailable, type the location manually",
      confirmReplace: "Edits on this image are not exported yet. Switch image? Edits stay autosaved for this file.",
      keepEdits: "Staying on this image, edits kept",
      collage: "Collage",
      gif: "GIF",
      selectCrop: "Select crop area with mouse",
      selectMosaic: "Select mosaic area with mouse",
      selectShape: "Select shape area with mouse",
      moveText: "Move last text with mouse",
      selectHint: "Turn on area selection, then drag a box on the image.",
      selectActive: "Drag a box on the image to select an area",
      selectTooSmall: "Area too small, drag a bigger box",
      needTextOp: "Add text first, then move it",
      textMoved: "Text position moved",
      batchUseRecipe: "Apply Editor edits to every file",
      batchRecipeOff: "Editor edits stay out. Only Batch steps run.",
      batchRecipeOnEmpty: "Switch is on, but the Editor has no active edits.",
      batchRecipeOn: "Editor edits included: ",
      copyOnlyNote: "Rename only: files are copied as-is without recompression.",
      exportStickyHint: "Save Copy stays visible. Set the output folder in the Export copy section.",
      webpLossless: "WebP in Rovira is always lossless, so quality has no effect and files can be larger.",
      gifFirstFrame: "Exported GIF holds a single frame (the first). Use the GIF module for animation.",
      pickerExact: "original pixel color",
      pickerFallback: "preview color (original pixel unreadable)",
      needCollage: "Add at least one Collage image first",
      needGif: "Add at least two GIF images first",
      needGifOut: "Enter the destination GIF file first",
      collagePaths: "Collage file list, one per line",
      gifPaths: "GIF file list, one per line, in frame order",
      collageHint: "The collage preview appears here.",
      gifHint: "Add at least two images, set the delay, then create the GIF.",
      gifDelay: "Delay per frame (ms)",
      gifMaxWidth: "Max width px (0 = original size)",
      gifOut: "Destination GIF file",
      gifCreate: "Create GIF",
      addedToCollage: "Added to Collage",
      addedToGif: "Added to GIF",
      batchPreviewNote: "Preview of the Batch steps on the first file. The Editor document is unchanged.",
      op_rotate: "Rotate", op_crop: "Crop", op_resize: "Resize", op_color: "Color",
      op_brush: "Brush", op_flip: "Flip", op_border: "Border", op_effect: "Effect",
      op_text: "Text", op_shape: "Shape", op_mosaic: "Mosaic",
      print: "Print", capture: "Screen capture",
      levelsTitle: "Levels", levelBlack: "Black point", levelWhite: "White point",
      levelGamma: "Gamma", levelsApply: "Apply levels",
      curvesTitle: "Curves", curveShadow: "Shadows", curveMid: "Midtones",
      curveHigh: "Highlights", curvesApply: "Apply curves",
      filterPresets: "Filter presets", filterLoad: "Load filter previews",
      filterHint: "Click a preview to use the filter. Strength follows the slider above.",
      filterLoading: "Loading filter previews...",
      fontFamily: "System font", fontDefault: "System default",
      fontFallback: "No system font could be read; text uses the original bitmap letters.",
      fontCount: "system fonts found",
      bold: "Bold", italic: "Italic", shadow: "Shadow",
      outlineWidth: "Outline px", outlineColor: "Outline color",
      textOpacity: "Text opacity %",
      shapeLine: "Line", shapeArrow: "Arrow", shapeBubble: "Speech bubble",
      shapeStar: "Star", shapeHeart: "Heart",
      stickerTitle: "Original stickers", stickerKind: "Sticker",
      stickerStar: "Star", stickerHeart: "Heart",
      stickerBurst: "Price burst", stickerCheck: "Check mark",
      stickerFlower: "Flower", stickerMountain: "Mountain",
      stickerSize: "Sticker size px", stickerRotation: "Rotation degrees",
      addSticker: "Add sticker",
      frameTitle: "Original frames", frameKind: "Frame",
      frameSimple: "Simple", frameDouble: "Double",
      frameDashed: "Dashed", frameScallop: "Scallop",
      frameFilm: "Film strip", framePolaroid: "Polaroid",
      frameRounded: "Rounded corners", frameSize: "Frame width px",
      addFrame: "Add frame",
      retouchTitle: "Retouch", cloneMode: "Clone stamp",
      healingMode: "Healing", redEyeMode: "Red eye",
      retouchHint: "Clone: click a source point first (or Alt+click), then drag on the target. Healing: drag over the spot. Red eye: click the red eye. Size and opacity follow the brush sliders.",
      cloneSourceSet: "Clone source set, drag on the target area",
      cloneOn: "Clone mode on", healingOn: "Healing mode on",
      redEyeOn: "Red eye mode on, click the red eye",
      watermarkLogo: "Choose watermark logo…",
      watermarkLogoPath: "Watermark logo location",
      watermarkPosition: "Watermark position",
      watermarkScale: "Logo width % of image",
      posBottomRight: "Bottom right", posBottomLeft: "Bottom left",
      posBottomCenter: "Bottom center", posTopRight: "Top right",
      posTopLeft: "Top left", posTopCenter: "Top center",
      posCenter: "Center", posCenterLeft: "Center left",
      posCenterRight: "Center right",
      batchFilter: "Filter for all files", noFilter: "No filter",
      batchFrame: "Frame for all files", noFrame: "No frame",
      workers: "Parallel workers", workersAuto: "Automatic (CPU, max 8)",
      collageTemplate: "Collage template", templateGrid: "Uniform grid",
      templateHeroLeft: "Large on the left", templateHeroTop: "Large on top",
      templateStrip: "Vertical strip", templateMosaic: "Free mosaic",
      templatePolaroid: "Scattered polaroid",
      collageTexts: "Text per photo, one per line",
      gifRepeat: "Loop forever",
      gifFrameHint: "Set frame order and duration in the frame list. Empty duration uses the default delay.",
      gifDelayFrame: "Frame duration ms", duplicate: "Duplicate",
      showPaths: "Show file locations (advanced access)",
      showPathsHint: "Off by default: choose files and folders with dialogs. Turn on only when you need to type a location manually.",
      cacheTitle: "Thumbnail cache", cacheRefresh: "Load cache size",
      cacheClear: "Clear cache", cacheCleared: "Thumbnail cache cleared",
      cacheInfo: "cache files",
      explorerTitle: "Explorer integration (Windows)",
      explorerContext: "Right-click menu Open with Rovira",
      explorerAssoc: "Rovira in the image Open with list",
      explorerSaved: "Explorer integration updated",
      captureTitle: "Screen capture (Windows)", captureMode: "Capture mode",
      captureScreen: "Whole screen", captureWindow: "Active window",
      captureRegion: "Region", captureX: "Region X", captureY: "Region Y",
      captureW: "Region width", captureH: "Region height",
      captureDelay: "Delay before capture (seconds)",
      captureHint: "Capture happens only after you press the button and confirm. The result stays local and is not uploaded.",
      captureConfirm: "Capture the screen now? The result stays local in this app and is not uploaded. Check for sensitive content first.",
      captureDone: "Screen capture opened in the Editor",
      printPreparing: "Preparing full-resolution print...",
      ctxOpenEditor: "Open in Editor", ctxAddBatch: "Add to Batch",
      ctxAddCollage: "Add to Collage", ctxAddGif: "Add to GIF",
      ctxAddCombine: "Add to Combine", ctxPrint: "Print",
      ctxCopyPath: "Copy location", ctxFullscreen: "Full screen",
      ctxExport: "Export copy", ctxFit: "Fit to screen",
      ctxReset: "Reset edits", ctxBefore: "See before (hold the toolbar button)",
      thumbLoading: "Loading…",
      op_filter: "Filter", op_levels: "Levels", op_curves: "Curves",
      op_clone_stamp: "Clone stamp", op_healing: "Healing",
      op_red_eye: "Red eye", op_sticker: "Sticker", op_frame: "Frame"
    }
  };

  var $ = function (id) { return document.getElementById(id); };
  var stage = $("stage"), viewport = $("viewport"), img = $("previewImg"),
      overlay = $("overlay"), statusText = $("statusText"),
      statusRight = $("statusRight");

  var settings = { lang: "id", theme: "dark", defaultOutDir: "", showPaths: false };
  try {
    var savedSettings = JSON.parse(localStorage.getItem("rovira.settings") || "null");
    if (savedSettings) settings = Object.assign(settings, savedSettings);
  } catch (e) { /* localStorage rusak: pakai bawaan */ }
  var lang = settings.lang === "en" ? "en" : "id";

  function t(key) { return (STR[lang] && STR[lang][key]) || STR.id[key] || key; }
  function setStatus(msg, right) {
    statusText.textContent = msg;
    statusRight.textContent = right || "";
  }
  function fail(e) { setStatus(t("error") + ": " + String(e && e.message ? e.message : e)); }
  function saveSettings() {
    settings.lang = lang;
    settings.theme = document.documentElement.getAttribute("data-theme") || "dark";
    settings.defaultOutDir = $("defaultOutDir").value.trim();
    settings.showPaths = !!$("showPaths").checked;
    try { localStorage.setItem("rovira.settings", JSON.stringify(settings)); } catch (e) {}
  }
  function fillDefaultOut(force) {
    var dir = $("defaultOutDir").value.trim();
    if (!dir) return;
    ["outDir", "batchOut", "combineOut", "splitOut", "collageOut"].forEach(function (id) {
      if (force || !$(id).value.trim()) $(id).value = dir;
    });
  }
  function applyLang() {
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      el.textContent = t(el.getAttribute("data-i18n"));
    });
    document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
      el.setAttribute("aria-label", t(el.getAttribute("data-i18n-aria")));
    });
    document.querySelectorAll("[data-i18n-title]").forEach(function (el) {
      el.setAttribute("title", t(el.getAttribute("data-i18n-title")));
    });
    $("langSelect").value = lang;
    if (typeof updateBatchRecipeSummary === "function") updateBatchRecipeSummary();
    if (typeof refreshFormatHints === "function") refreshFormatHints();
  }

  // Riwayat path lokal (bisa dihapus dari Pengaturan).
  function recentPaths() {
    try { return JSON.parse(localStorage.getItem("rovira.recentPaths") || "[]"); }
    catch (e) { return []; }
  }
  function pushRecent(path) {
    if (!path) return;
    var list = recentPaths().filter(function (p) { return p !== path; });
    list.unshift(path);
    try { localStorage.setItem("rovira.recentPaths", JSON.stringify(list.slice(0, 30))); } catch (e) {}
    renderRecent();
  }
  function renderRecent() {
    var ul = $("recentPathsList");
    ul.innerHTML = "";
    recentPaths().forEach(function (p) {
      var li = document.createElement("li");
      var span = document.createElement("span");
      span.className = "path-text"; span.textContent = p;
      li.appendChild(span); ul.appendChild(li);
    });
  }

  function copyText(text, doneMsg) {
    var done = function () { setStatus(doneMsg || (t("copied") + " " + text)); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(fail);
    } else {
      var ta = document.createElement("textarea");
      ta.value = text; document.body.appendChild(ta);
      ta.select(); document.execCommand("copy"); ta.remove(); done();
    }
  }
  function hexToRgb(hex) {
    return [parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16),
            parseInt(hex.slice(5, 7), 16)];
  }
  function fmtSize(n) {
    if (n == null || isNaN(n)) return "-";
    if (n < 1024) return n + " B";
    if (n < 1048576) return (n / 1024).toFixed(1) + " KB";
    return (n / 1048576).toFixed(2) + " MB";
  }
  function fmtDate(v) {
    if (v == null || v === "") return "-";
    var d = typeof v === "number" ? new Date(v < 1e12 ? v * 1000 : v) : new Date(v);
    return isNaN(d.getTime()) ? String(v) : d.toLocaleString(lang === "id" ? "id-ID" : "en-GB");
  }
  function baseName(path) {
    return String(path || "").split(/[\\/]/).pop() || String(path || "");
  }
  function needDoc() {
    if (!doc) { setStatus(t("noImage")); return false; }
    return true;
  }

  // ---- Keadaan bersama ----
  var doc = null; // {name, format, width, height, viewW, viewH, path, originalPreview, currentPreview, origW, origH, origViewW, origViewH}
  var recipe = { version: 1, ops: [] }; // op lokal boleh membawa enabled; ke backend hanya op aktif tanpa flag
  var undoStack = [], redoStack = [];
  var zoom = 1, panX = 0, panY = 0;
  var mode = "pan"; // pan | brush | clone | healing | redeye
  var cloneSource = null;
  var spacePan = false;
  var currentModule = "viewer";
  var viewerItems = [], selectedIndex = -1;
  var combinePaths = [];
  var picked = null; // {hex, rgb, hsl, alpha}
  var batchRunning = false, batchTimer = null, lastBatchItems = [];
  var gpsTextValue = "";
  var autosaveDirty = false;
  var exportedSignature = "";
  var selectMode = null; // crop | mosaic | shape | text
  var selectDrag = null, textDrag = null, beforeView = null;
  var pickerSource = null; // {path, width, height} piksel asli untuk pipet
  var splitSrcW = 0, splitSrcH = 0;

  function activeRecipe() {
    return {
      version: 1,
      ops: recipe.ops.filter(function (op) { return op.enabled !== false; })
        .map(function (op) {
          var copy = Object.assign({}, op);
          delete copy.enabled;
          return copy;
        })
    };
  }
  function recipeSnapshot() { return JSON.parse(JSON.stringify(recipe)); }
  function recipeSignature() { return JSON.stringify(activeRecipe()); }
  function hasUnexportedEdits() {
    return recipe.ops.some(function (op) { return op.enabled !== false; }) &&
      recipeSignature() !== exportedSignature;
  }
  function autosaveKey(path) {
    return "rovira.autosave." + encodeURIComponent(path || "clipboard");
  }
  function flushAutosave() {
    if (!doc) return;
    try {
      var p = doc.path || "";
      localStorage.setItem(autosaveKey(p), JSON.stringify({
        savedAt: new Date().toISOString(), sourcePath: p, recipe: recipe
      }));
      if (p) localStorage.setItem("rovira.autosave.last", p);
      autosaveDirty = false;
    } catch (e) {}
  }
  function loadAutosaveFor(path) {
    try {
      var s = JSON.parse(localStorage.getItem(autosaveKey(path)) || "null");
      return s && s.recipe && Array.isArray(s.recipe.ops) ? s.recipe.ops : null;
    } catch (e) { return null; }
  }
  // Konfirmasi sebelum dokumen diganti bila edit belum diekspor.
  function confirmReplaceDoc() {
    flushAutosave();
    if (!doc || !hasUnexportedEdits()) return true;
    if (window.confirm(t("confirmReplace"))) return true;
    setStatus(t("keepEdits"));
    return false;
  }

  function applyTransform() {
    viewport.style.transform =
      "translate(" + panX + "px," + panY + "px) scale(" + zoom + ")";
    $("zoomLabel").textContent = Math.round(zoom * 100) + "%";
  }
  function fitZoom() {
    if (!needDoc()) return;
    var r = stage.getBoundingClientRect();
    if (r.width < 10 || r.height < 10) return;
    zoom = Math.min(r.width / doc.viewW, r.height / doc.viewH, 1);
    if (!(zoom > 0)) zoom = 1;
    panX = (r.width - doc.viewW * zoom) / 2;
    panY = (r.height - doc.viewH * zoom) / 2;
    applyTransform();
  }
  function setZoom(z, cx, cy) {
    var r = stage.getBoundingClientRect();
    cx = cx == null ? r.width / 2 : cx;
    cy = cy == null ? r.height / 2 : cy;
    var nz = Math.min(16, Math.max(0.02, z));
    panX = cx - (cx - panX) * (nz / zoom);
    panY = cy - (cy - panY) * (nz / zoom);
    zoom = nz;
    applyTransform();
  }
  function zoomStep(f) {
    if (!needDoc()) return;
    setZoom(zoom * f);
  }

  function showPreview(dataUrl, pw, ph, w, h) {
    doc.viewW = pw; doc.viewH = ph; doc.width = w; doc.height = h;
    doc.currentPreview = dataUrl;
    img.src = dataUrl;
    img.width = pw; img.height = ph;
    overlay.width = pw; overlay.height = ph;
    overlay.style.width = pw + "px"; overlay.style.height = ph + "px";
    viewport.hidden = false;
    $("emptyState").hidden = true;
    $("docInfo").textContent =
      doc.name + " · " + w + "x" + h + " · " + doc.format;
    $("pickerImg").src = dataUrl;
    $("pickerEmpty").hidden = true;
    pickerCanvasCache = null;
  }

  function opLabel(op) {
    var label = t("op_" + op.type);
    var detail = "";
    if (op.type === "rotate") detail = op.deg + "°";
    else if (op.type === "crop" || op.type === "resize" || op.type === "shape" || op.type === "mosaic") {
      detail = op.w + "x" + op.h;
    } else if (op.type === "effect") detail = op.kind + " " + op.amount;
    else if (op.type === "text") detail = '"' + String(op.text).slice(0, 24) + '"';
    else if (op.type === "flip") detail = op.horizontal ? "H" : "V";
    else if (op.type === "border") detail = op.size + "px";
    else if (op.type === "brush") detail = (op.points || []).length + " pt";
    else if (op.type === "straighten") detail = op.angle + "°";
    else if (op.type === "filter") detail = op.preset + " " + op.amount;
    else if (op.type === "levels") detail = op.black + "-" + op.white + " g" + op.gamma;
    else if (op.type === "curves") detail = (op.points || []).length + " pt";
    else if (op.type === "clone_stamp" || op.type === "healing") {
      detail = (op.points || []).length + " pt";
    }
    else if (op.type === "sticker" || op.type === "frame") detail = op.kind;
    else if (op.type === "cut_out") detail = (op.points || []).length + " pt";
    else if (op.type === "color") {
      detail = ["exposure", "brightness", "contrast", "saturation", "temperature", "tint", "hue"]
        .filter(function (k) { return op[k]; })
        .map(function (k) { return k + " " + op[k]; }).join(", ");
    }
    return detail ? label + " · " + detail : label;
  }
  function renderRecipeList() {
    var list = $("recipeList");
    list.innerHTML = "";
    $("recipeEmpty").hidden = recipe.ops.length > 0;
    recipe.ops.forEach(function (op, i) {
      var li = document.createElement("li");
      if (op.enabled === false) li.className = "off";
      var check = document.createElement("input");
      check.type = "checkbox";
      check.checked = op.enabled !== false;
      check.setAttribute("aria-label", t("enableOp") + ": " + opLabel(op));
      check.addEventListener("change", function () {
        undoStack.push(recipeSnapshot()); redoStack = [];
        op.enabled = check.checked;
        autosaveDirty = true;
        renderRecipeList();
        renderFinal();
      });
      var span = document.createElement("span");
      span.className = "op-label";
      span.textContent = (i + 1) + ". " + opLabel(op);
      var del = document.createElement("button");
      del.type = "button";
      del.textContent = t("deleteOp");
      del.setAttribute("aria-label", t("deleteOp") + ": " + opLabel(op));
      del.addEventListener("click", function () {
        undoStack.push(recipeSnapshot()); redoStack = [];
        recipe.ops.splice(i, 1);
        autosaveDirty = true;
        syncColorSliders();
        renderRecipeList();
        renderFinal();
      });
      li.appendChild(check); li.appendChild(span); li.appendChild(del);
      list.appendChild(li);
    });
    if (typeof updateBatchRecipeSummary === "function") updateBatchRecipeSummary();
  }

  var histTimer = null;
  function renderFinal() {
    renderRecipeList();
    if (!doc) return Promise.resolve();
    setStatus(t("rendering"));
    return invoke("render_recipe", { recipe: activeRecipe() }).then(function (r) {
      img.style.filter = "";
      showPreview(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
      setStatus(t("ready"), "render " + (r.ms != null ? r.ms + " ms" : ""));
      if (histTimer) clearTimeout(histTimer);
      histTimer = setTimeout(function () { loadHistogram(true); }, 350);
    }).catch(fail);
  }
  function commit(mutator) {
    undoStack.push(recipeSnapshot());
    redoStack = [];
    mutator(recipe);
    autosaveDirty = true;
    return renderFinal();
  }

  function showMeta(r) {
    var dl = $("metaList");
    dl.innerHTML = "";
    var exif = r.exif || {};
    var rows = [
      [t("camera"), exif.camera], [t("datetime"), exif.datetime],
      [t("orientation"), exif.orientation],
      [t("hasGps"), exif.has_gps ? t("yes") : t("no")]
    ];
    rows.forEach(function (row) {
      if (row[1] == null || row[1] === "") return;
      var dt = document.createElement("dt"); dt.textContent = row[0];
      var dd = document.createElement("dd"); dd.textContent = row[1];
      dl.appendChild(dt); dl.appendChild(dd);
    });
    gpsTextValue = exif.gps_text || "";
    $("gpsText").textContent = gpsTextValue;
    $("gpsText").hidden = !$("showGps").checked || !gpsTextValue;
  }

  function openResult(r, opts) {
    opts = opts || {};
    doc = {
      name: r.name, format: r.format, width: r.width, height: r.height,
      viewW: r.proxy_width, viewH: r.proxy_height,
      origW: r.width, origH: r.height,
      origViewW: r.proxy_width, origViewH: r.proxy_height,
      path: opts.path || docPathGuess(r.name),
      originalPreview: r.proxy, currentPreview: r.proxy
    };
    if (!opts.preserveRecipe) {
      var savedOps = doc.path ? loadAutosaveFor(doc.path) : null;
      recipe = { version: 1, ops: savedOps || [] };
      undoStack = []; redoStack = [];
      exportedSignature = savedOps && savedOps.length ? "" : recipeSignature();
      syncColorSliders();
    }
    pickerSource = doc.path
      ? { path: doc.path, width: r.width, height: r.height } : null;
    showPreview(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
    if (doc.path) {
      $("editorPath").value = doc.path;
      if (!$("splitPath").value.trim()) $("splitPath").value = doc.path;
      pushRecent(doc.path);
    }
    $("fileName").value = r.name.replace(/\.[^.]+$/, "") + "-rovira";
    showMeta(r);
    renderRecipeList();
    if (currentModule === "editor") fitZoom();
    setStatus(t("ready"), r.name + " · " + r.width + "x" + r.height);
    autosaveDirty = true;
    if (recipe.ops.length) return renderFinal();
    return Promise.resolve();
  }
  function docPathGuess(name) {
    var v = $("editorPath").value.trim() || $("viewerPath").value.trim();
    return v && baseName(v) === name ? v : "";
  }
  function openPath(path, opts) {
    opts = opts || {};
    if (!path) { setStatus(t("needPath")); return Promise.resolve(false); }
    if (!opts.skipConfirm && !opts.preserveRecipe && !confirmReplaceDoc()) {
      return Promise.resolve(false);
    }
    setStatus(t("opening"));
    return invoke("open_image", { path: path })
      .then(function (r) { return openResult(r, Object.assign({}, opts, { path: path })); })
      .catch(fail);
  }

  // ---- Kelola ----
  function selectedItem() {
    return selectedIndex >= 0 ? viewerItems[selectedIndex] : null;
  }
  function selectedPath() {
    var item = selectedItem();
    if (item) return item.path;
    return doc && doc.path ? doc.path : "";
  }
  function sortItems(items, sort) {
    var arr = items.slice();
    arr.sort(function (a, b) {
      if (sort === "size") return (b.size || 0) - (a.size || 0);
      if (sort === "modified") {
        var bm = Number(b.modified), am = Number(a.modified);
        if (!isNaN(bm) && !isNaN(am)) return bm - am;
        return String(b.modified || "").localeCompare(String(a.modified || ""));
      }
      if (sort === "dimensions") {
        return ((b.width || 0) * (b.height || 0)) - ((a.width || 0) * (a.height || 0));
      }
      return String(a.name || "").localeCompare(String(b.name || ""));
    });
    return arr;
  }
  function renderViewerMeta(item) {
    var dl = $("viewerMeta");
    dl.innerHTML = "";
    if (!item) return;
    var rows = [
      [t("nameWord"), item.name],
      [t("pathWord"), settings.showPaths ? item.path : baseName(item.path)],
      [t("dimWord"), item.width && item.height ? item.width + "x" + item.height : "-"],
      [t("sizeWord"), fmtSize(item.size)],
      [t("dateWord"), fmtDate(item.modified)],
      [t("formatWord"), item.format || "-"]
    ];
    if (item.error) rows.push([t("errorWord"), item.error]);
    rows.forEach(function (row) {
      var dt = document.createElement("dt"); dt.textContent = row[0];
      var dd = document.createElement("dd"); dd.textContent = row[1];
      dl.appendChild(dt); dl.appendChild(dd);
    });
  }
  function selectViewerItem(index, announce) {
    selectedIndex = index;
    var item = selectedItem();
    document.querySelectorAll("#viewerGrid .thumb").forEach(function (el) {
      var i = Number(el.getAttribute("data-index"));
      el.classList.toggle("selected", i === index);
      el.setAttribute("aria-selected", i === index ? "true" : "false");
    });
    if (item && !item.thumb && !item.error) requestThumbs([index]);
    document.querySelectorAll("#filmstrip .film-item").forEach(function (el, i) {
      el.classList.toggle("selected", i === index);
    });
    if (!item) return;
    if (item.thumb) {
      $("viewerPreview").src = item.thumb;
      $("viewerPreviewEmpty").hidden = true;
    } else {
      $("viewerPreview").removeAttribute("src");
      $("viewerPreviewEmpty").hidden = false;
    }
    renderViewerMeta(item);
    if (announce !== false) {
      setStatus(item.name, (item.width ? item.width + "x" + item.height + " · " : "") +
        fmtSize(item.size) + (item.error ? " · " + item.error : ""));
    }
  }
  // Grid virtual 0.5: hanya baris terlihat yang ada di DOM,
  // thumbnail diminta per kelompok terlihat (cache disk Rust).
  var thumbPending = {};
  function requestThumbs(indexes) {
    var want = indexes.filter(function (i) {
      var item = viewerItems[i];
      return item && !item.thumb && !item.error && !thumbPending[item.path];
    });
    if (!want.length) return;
    want.forEach(function (i) { thumbPending[viewerItems[i].path] = true; });
    invoke("thumbnails_for", {
      paths: want.map(function (i) { return viewerItems[i].path; })
    }).then(function (items) {
      (items || []).forEach(function (got) {
        delete thumbPending[got.path];
        var idx = viewerItems.findIndex(function (it) { return it.path === got.path; });
        if (idx < 0) return;
        if (got.thumb) viewerItems[idx].thumb = got.thumb;
        if (got.error) viewerItems[idx].error = got.error;
        if (got.width) viewerItems[idx].width = got.width;
        if (got.height) viewerItems[idx].height = got.height;
      });
      paintViewerWindow();
      renderFilmstrip();
      if (selectedIndex >= 0 && viewerItems[selectedIndex] &&
          viewerItems[selectedIndex].thumb) {
        $("viewerPreview").src = viewerItems[selectedIndex].thumb;
        $("viewerPreviewEmpty").hidden = true;
      }
    }).catch(function () {
      want.forEach(function (i) {
        if (viewerItems[i]) delete thumbPending[viewerItems[i].path];
      });
    });
  }
  function viewerCols() {
    var grid = $("viewerGrid");
    return Math.max(1, Math.floor((grid.clientWidth - 8) / 142));
  }
  function thumbButton(item, i) {
    var btn = document.createElement("button");
    btn.type = "button";
    btn.className = "thumb" + (item.error ? " failed" : "") +
      (i === selectedIndex ? " selected" : "");
    btn.setAttribute("role", "option");
    btn.setAttribute("aria-selected", i === selectedIndex ? "true" : "false");
    btn.setAttribute("data-index", String(i));
    btn.title = settings.showPaths ? (item.path || item.name || "") : (item.name || "");
    if (item.thumb) {
      var im = document.createElement("img");
      im.src = item.thumb; im.alt = "";
      btn.appendChild(im);
    } else {
      var ph = document.createElement("span");
      ph.className = "thumb-placeholder";
      ph.textContent = item.error ? item.error : t("thumbLoading");
      btn.appendChild(ph);
    }
    var name = document.createElement("span");
    name.className = "thumb-name"; name.textContent = item.name || baseName(item.path);
    var sub = document.createElement("span");
    sub.className = "thumb-sub";
    sub.textContent = item.error ? item.error :
      ((item.width ? item.width + "x" + item.height + " · " : "") + fmtSize(item.size));
    btn.appendChild(name); btn.appendChild(sub);
    btn.addEventListener("click", function () { selectViewerItem(i); });
    btn.addEventListener("dblclick", function () {
      selectViewerItem(i, false);
      openInEditor(item.path);
    });
    btn.addEventListener("contextmenu", function (e) {
      e.preventDefault();
      selectViewerItem(i, false);
      showContextMenu(e.clientX, e.clientY, viewerMenuItems(item));
    });
    return btn;
  }
  var viewerPaintQueued = false;
  function paintViewerWindow() {
    var grid = $("viewerGrid");
    if (!grid.classList.contains("virtual")) return;
    var cols = viewerCols();
    var rowH = 152;
    var rows = Math.ceil(viewerItems.length / cols);
    var spacer = grid.firstChild;
    if (!spacer) return;
    spacer.style.height = (rows * rowH) + "px";
    var startRow = Math.max(0, Math.floor(grid.scrollTop / rowH) - 1);
    var endRow = Math.min(rows - 1,
      Math.ceil((grid.scrollTop + grid.clientHeight) / rowH) + 1);
    spacer.innerHTML = "";
    var want = [];
    for (var row = startRow; row <= endRow; row++) {
      for (var col = 0; col < cols; col++) {
        var i = row * cols + col;
        if (i >= viewerItems.length) break;
        var btn = thumbButton(viewerItems[i], i);
        btn.style.left = (col * 142 + 4) + "px";
        btn.style.top = (row * rowH + 4) + "px";
        spacer.appendChild(btn);
        if (!viewerItems[i].thumb && !viewerItems[i].error) want.push(i);
      }
    }
    if (want.length) requestThumbs(want.slice(0, 120));
  }
  function renderViewer() {
    var grid = $("viewerGrid");
    grid.classList.add("virtual");
    grid.innerHTML = "";
    var spacer = document.createElement("div");
    spacer.className = "thumb-spacer";
    grid.appendChild(spacer);
    paintViewerWindow();
    renderFilmstrip();
  }
  function renderFilmstrip() {
    var strip = $("filmstrip");
    strip.innerHTML = "";
    $("filmstripEmpty").hidden = viewerItems.length > 0;
    $("filmstripBar").hidden = viewerItems.length === 0;
    // Deret foto dibatasi jendela di sekitar pilihan agar folder
    // ribuan berkas tidak membuat ribuan tombol.
    var from = Math.max(0, Math.min(selectedIndex - 60,
      Math.max(0, viewerItems.length - 160)));
    var to = Math.min(viewerItems.length, from + 160);
    for (var i = from; i < to; i++) {
      (function (item, index) {
        var btn = document.createElement("button");
        btn.type = "button";
        btn.className = "film-item" + (index === selectedIndex ? " selected" : "");
        btn.title = settings.showPaths ? (item.path || item.name || "") : (item.name || "");
        if (item.thumb) {
          var im = document.createElement("img");
          im.src = item.thumb; im.alt = "";
          btn.appendChild(im);
        }
        var name = document.createElement("span");
        name.textContent = item.name || baseName(item.path);
        btn.appendChild(name);
        btn.addEventListener("click", function () {
          selectViewerItem(index);
          if (currentModule === "editor" || currentModule === "picker") {
            openPath(item.path);
          }
        });
        btn.addEventListener("dblclick", function () { openInEditor(item.path); });
        strip.appendChild(btn);
      })(viewerItems[i], i);
    }
  }
  function scanFolder(path) {
    if (!path) {
      setStatus(t("needFolder"));
      $("viewerPath").focus();
      return;
    }
    setStatus(t("scanning"));
    var sort = $("sortSelect").value;
    invoke("scan_folder_metadata", { path: path, sort: sort, limit: 10000 }).then(function (r) {
      var items = (r && r.items) || [];
      viewerItems = sortItems(items, sort);
      selectedIndex = -1;
      renderViewer();
      pushRecent(path);
      var total = r && r.total != null ? r.total : items.length;
      $("viewerCount").textContent = total + " " + t("itemsCount") +
        (r && r.truncated ? " · " + t("truncated") : "");
      if (!viewerItems.length) {
        setStatus(t("folderEmpty"));
        renderViewerMeta(null);
        $("viewerPreviewEmpty").hidden = false;
      } else {
        selectViewerItem(0);
      }
    }).catch(fail);
  }
  function openInEditor(path) {
    if (!path) { setStatus(t("needSelection")); return; }
    if (doc && doc.path === path) { switchModule("editor"); fitZoom(); return; }
    if (!confirmReplaceDoc()) return;
    switchModule("editor");
    openPath(path, { skipConfirm: true }).then(function () { fitZoom(); });
  }
  function requireSelected() {
    var path = selectedPath();
    if (!path) setStatus(t("needSelection"));
    return path;
  }

  $("openFileBtn").addEventListener("click", function () {
    var path = $("viewerPath").value.trim();
    if (!path) {
      pickFileInto("viewerPath", function (p) { openPath(p); });
      return;
    }
    openPath(path);
  });
  $("scanFolderBtn").addEventListener("click", function () {
    var path = $("viewerPath").value.trim();
    if (!path) {
      pickFolderInto("viewerPath", function (p) { scanFolder(p); });
      return;
    }
    scanFolder(path);
  });
  $("viewerPath").addEventListener("keydown", function (e) {
    if (e.key === "Enter") scanFolder(this.value.trim());
  });
  $("sortSelect").addEventListener("change", function () {
    if (viewerItems.length) {
      var keep = selectedPath();
      viewerItems = sortItems(viewerItems, this.value);
      renderViewer();
      var idx = viewerItems.findIndex(function (it) { return it.path === keep; });
      selectViewerItem(idx >= 0 ? idx : 0);
    } else if ($("viewerPath").value.trim()) {
      scanFolder($("viewerPath").value.trim());
    } else {
      setStatus(t("needFolder"));
    }
  });
  $("viewerGrid").addEventListener("keydown", function (e) {
    if (!viewerItems.length) return;
    if (e.key === "ArrowRight" || e.key === "ArrowDown") {
      e.preventDefault();
      selectViewerItem(Math.min(viewerItems.length - 1, selectedIndex + 1));
    } else if (e.key === "ArrowLeft" || e.key === "ArrowUp") {
      e.preventDefault();
      selectViewerItem(Math.max(0, selectedIndex - 1));
    } else if (e.key === "Enter" && selectedItem()) {
      openInEditor(selectedItem().path);
    }
    var grid = $("viewerGrid");
    var rowH = 152;
    var row = Math.floor(selectedIndex / viewerCols());
    if (row * rowH < grid.scrollTop) grid.scrollTop = row * rowH;
    else if ((row + 1) * rowH > grid.scrollTop + grid.clientHeight) {
      grid.scrollTop = (row + 1) * rowH - grid.clientHeight;
    }
    paintViewerWindow();
  });
  $("viewerGrid").addEventListener("scroll", function () {
    if (viewerPaintQueued) return;
    viewerPaintQueued = true;
    requestAnimationFrame(function () {
      viewerPaintQueued = false;
      paintViewerWindow();
    });
  });
  window.addEventListener("resize", function () { paintViewerWindow(); });
  $("openEditorBtn").addEventListener("click", function () {
    openInEditor(requireSelected());
  });

  // Tempel clipboard hanya sesudah perintah pengguna.
  function pasteBlob(blob) {
    if (!confirmReplaceDoc()) return;
    blob.arrayBuffer().then(function (buf) {
      var bytes = new Uint8Array(buf), bin = "";
      for (var i = 0; i < bytes.length; i += 0x8000) {
        bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
      }
      setStatus(t("opening"));
      return invoke("open_bytes", { name: "clipboard.png", base64Data: btoa(bin) });
    }).then(function (r) { return openResult(r, { path: "" }); }).catch(fail);
  }
  $("pasteBtn").addEventListener("click", function () {
    if (!navigator.clipboard || !navigator.clipboard.read) {
      fail(t("clipboardUnavailable"));
      return;
    }
    navigator.clipboard.read().then(function (items) {
      for (var i = 0; i < items.length; i++) {
        var type = items[i].types.filter(function (x) {
          return x.indexOf("image/") === 0;
        })[0];
        if (type) return items[i].getType(type).then(pasteBlob);
      }
      fail(t("clipboardEmpty"));
    }).catch(fail);
  });
  document.addEventListener("paste", function (e) {
    var items = (e.clipboardData || {}).items || [];
    for (var i = 0; i < items.length; i++) {
      if (items[i].type.indexOf("image/") === 0) {
        pasteBlob(items[i].getAsFile());
        e.preventDefault();
        return;
      }
    }
  });

  // Drag and drop Explorer: Rust menyimpan path, UI polling.
  setInterval(function () {
    invoke("take_dropped").then(function (paths) {
      if (!paths || !paths.length) return;
      if (!confirmReplaceDoc()) return;
      $("viewerPath").value = paths[0];
      $("editorPath").value = paths[0];
      if (paths.length > 1) addBatchPaths(paths);
      openPath(paths[0], { skipConfirm: true });
      setStatus(t("dropAdded"), paths.length + " " + t("itemsCount"));
    }).catch(function () {});
  }, 600);

  // ---- Modul dan Pengaturan ----
  function switchModule(name) {
    currentModule = name;
    document.querySelectorAll("[data-module]").forEach(function (b) {
      var active = b.getAttribute("data-module") === name;
      b.classList.toggle("active", active);
      if (active) b.setAttribute("aria-current", "true");
      else b.removeAttribute("aria-current");
    });
    ["viewer", "editor", "batch", "combine", "collage", "split", "gif", "picker"].forEach(function (m) {
      $("view-" + m).hidden = m !== name;
    });
    setStatus(t(name === "picker" ? "picker" : name),
      doc ? doc.name + " · " + doc.width + "x" + doc.height : "");
    if (name === "editor" && doc) fitZoom();
    if (name === "batch") updateBatchRecipeSummary();
    var ws = { viewer: "jelajah", editor: "edit", picker: "edit",
               batch: "massal", combine: "buat", split: "buat",
               collage: "buat", gif: "buat" }[name];
    document.querySelectorAll("[data-ws]").forEach(function (b) {
      var active = b.getAttribute("data-ws") === ws;
      b.classList.toggle("active", active);
      if (active) b.setAttribute("aria-current", "true");
      else b.removeAttribute("aria-current");
    });
    $("buatNav").hidden = ws !== "buat";
    seedSharedSelection(name);
  }
  // Satu pilihan bersama: foto terpilih di Kelola ikut ke ruang lain.
  function seedSharedSelection(name) {
    var path = selectedPath();
    if (!path) return;
    if (name === "split" && !$("splitPath").value.trim()) $("splitPath").value = path;
    if (name === "batch" && !$("batchPaths").value.trim()) addBatchPaths([path]);
    if (name === "combine" && !combinePaths.length) addCombinePaths([path]);
    if (name === "collage" && !$("collagePaths").value.trim()) {
      addPathsToTextarea("collagePaths", [path], "collageCount");
    }
    if (name === "gif" && !$("gifPaths").value.trim()) {
      addPathsToTextarea("gifPaths", [path], "gifCount");
    }
  }
  document.querySelectorAll("[data-module]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      switchModule(btn.getAttribute("data-module"));
    });
  });
  $("settingsBtn").addEventListener("click", function () {
    var panel = $("settingsPanel");
    panel.hidden = !panel.hidden;
    if (!panel.hidden) { renderRecent(); $("langSelect").focus(); }
  });
  $("closeSettingsBtn").addEventListener("click", function () {
    $("settingsPanel").hidden = true;
    $("settingsBtn").focus();
  });
  $("langToggle").addEventListener("click", function () {
    lang = lang === "id" ? "en" : "id";
    applyLang(); renderRecipeList(); renderCombine(); renderViewerMeta(selectedItem());
    saveSettings();
    setStatus(t("langNow"));
  });
  $("langSelect").addEventListener("change", function () {
    lang = this.value === "en" ? "en" : "id";
    applyLang(); renderRecipeList(); renderCombine(); renderViewerMeta(selectedItem());
    saveSettings();
    setStatus(t("langNow"));
  });
  function setTheme(next) {
    document.documentElement.setAttribute("data-theme", next);
    $("themeSelect").value = next;
    saveSettings();
    setStatus(t(next === "dark" ? "themeDark" : "themeLight"));
  }
  $("themeToggle").addEventListener("click", function () {
    setTheme(document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark");
  });
  $("themeSelect").addEventListener("change", function () { setTheme(this.value); });
  $("defaultOutDir").addEventListener("change", function () {
    fillDefaultOut(true);
    saveSettings();
    setStatus(t("settingsSaved"), this.value.trim());
  });
  $("clearRecentBtn").addEventListener("click", function () {
    try { localStorage.removeItem("rovira.recentPaths"); } catch (e) {}
    renderRecent();
    setStatus(t("recentCleared"));
  });
  $("reportBtn").addEventListener("click", function () {
    invoke("spike_report").then(function (lines) {
      $("reportBox").textContent =
        lines && lines.length ? lines.join("\n") : t("reportEmpty");
    }).catch(fail);
  });


  // ---- Dialog berkas native (path teks tetap jadi cadangan) ----
  function dialogPick(cmd, args, inputId, after) {
    return invoke(cmd, args).then(function (pickedPath) {
      if (!pickedPath) { setStatus(t("dialogCancelled")); return null; }
      if (inputId) $(inputId).value = pickedPath;
      pushRecent(pickedPath);
      if (after) after(pickedPath);
      return pickedPath;
    }).catch(function () {
      setStatus(t("dialogUnavailable"));
      if (inputId) $(inputId).focus();
      return null;
    });
  }
  function pickFileInto(inputId, after) {
    return dialogPick("dialog_open_file", { title: null }, inputId, after);
  }
  function pickFolderInto(inputId, after) {
    return dialogPick("dialog_open_folder", {}, inputId, after);
  }
  function pickSaveInto(inputId, defaultName, after) {
    return dialogPick("dialog_save_file", { defaultName: defaultName || null },
                      inputId, after);
  }
  function splitDirName(p) {
    var m = String(p).match(/^(.*[\\/])([^\\/]+)$/);
    return m ? { dir: m[1].replace(/[\\/]$/, ""), name: m[2] }
             : { dir: "", name: String(p) };
  }
  $("viewerBrowseFileBtn").addEventListener("click", function () {
    pickFileInto("viewerPath", function (p) { openPath(p); });
  });
  $("viewerBrowseFolderBtn").addEventListener("click", function () {
    pickFolderInto("viewerPath", function (p) { scanFolder(p); });
  });
  $("editorBrowseBtn").addEventListener("click", function () {
    pickFileInto("editorPath", function (p) {
      $("viewerPath").value = p;
      openPath(p).then(fitZoom);
    });
  });
  $("outDirBrowseBtn").addEventListener("click", function () { pickFolderInto("outDir"); });
  $("exportSaveBrowseBtn").addEventListener("click", function () {
    var ext = $("exportFormat").value === "jpeg" ? "jpg" : $("exportFormat").value;
    pickSaveInto(null, ($("fileName").value.trim() || "hasil") + "." + ext, function (p) {
      var parts = splitDirName(p);
      if (parts.dir) $("outDir").value = parts.dir;
      $("fileName").value = parts.name.replace(/\.[^.]+$/, "");
      var m = parts.name.match(/\.([^.]+)$/);
      if (m) {
        var f = m[1].toLowerCase();
        if (f === "jpg") f = "jpeg";
        if (["jpeg", "png", "webp", "bmp", "tiff", "gif"].indexOf(f) >= 0) {
          $("exportFormat").value = f;
          refreshFormatHints();
        }
      }
      setStatus(t("ready"), p);
    });
  });
  $("projectBrowseBtn").addEventListener("click", function () {
    pickSaveInto("projectPath", "edit.rovira");
  });
  $("batchBrowseBtn").addEventListener("click", function () {
    pickFileInto(null, function (p) {
      addBatchPaths([p]);
      setStatus(t("addedToBatch"), p);
    });
  });
  $("batchOutBrowseBtn").addEventListener("click", function () { pickFolderInto("batchOut"); });
  $("combineBrowseBtn").addEventListener("click", function () {
    pickFileInto(null, function (p) {
      addCombinePaths([p]);
      setStatus(t("addedToCombine"), p);
    });
  });
  $("combineOutBrowseBtn").addEventListener("click", function () { pickFolderInto("combineOut"); });
  $("combineSaveBrowseBtn").addEventListener("click", function () {
    var ext = $("combineFormat").value === "jpeg" ? "jpg" : $("combineFormat").value;
    pickSaveInto(null, ($("combineName").value.trim() || "gabungan") + "." + ext, function (p) {
      var parts = splitDirName(p);
      if (parts.dir) $("combineOut").value = parts.dir;
      $("combineName").value = parts.name.replace(/\.[^.]+$/, "");
      setStatus(t("ready"), p);
    });
  });
  $("splitBrowseBtn").addEventListener("click", function () {
    pickFileInto("splitPath", function () { previewSplit(); });
  });
  $("splitOutBrowseBtn").addEventListener("click", function () { pickFolderInto("splitOut"); });
  $("collageBrowseBtn").addEventListener("click", function () {
    pickFileInto(null, function (p) {
      addPathsToTextarea("collagePaths", [p], "collageCount");
      setStatus(t("addedToCollage"), p);
    });
  });
  $("collageOutBrowseBtn").addEventListener("click", function () { pickFolderInto("collageOut"); });
  $("gifBrowseBtn").addEventListener("click", function () {
    pickFileInto(null, function (p) {
      addPathsToTextarea("gifPaths", [p], "gifCount");
      setStatus(t("addedToGif"), p);
    });
  });
  $("gifOutBrowseBtn").addEventListener("click", function () {
    pickSaveInto("gifOut", "animasi.gif");
  });
  $("defaultOutBrowseBtn").addEventListener("click", function () {
    pickFolderInto("defaultOutDir", function () {
      fillDefaultOut(true);
      saveSettings();
    });
  });

  // ---- Editor ----
  $("openEditorPathBtn").addEventListener("click", function () {
    var path = $("editorPath").value.trim();
    if (!path) { $("editorBrowseBtn").click(); return; }
    $("viewerPath").value = path;
    openPath(path).then(fitZoom);
  });
  $("editorPath").addEventListener("keydown", function (e) {
    if (e.key === "Enter") $("openEditorPathBtn").click();
  });
  $("zoomIn").addEventListener("click", function () { zoomStep(1.25); });
  $("zoomOut").addEventListener("click", function () { zoomStep(1 / 1.25); });
  $("zoomFit").addEventListener("click", fitZoom);
  $("zoom100Btn").addEventListener("click", function () {
    if (!needDoc()) return;
    setZoom(doc.width / doc.viewW);
  });
  stage.addEventListener("wheel", function (e) {
    if (!doc) return;
    e.preventDefault();
    var r = stage.getBoundingClientRect();
    setZoom(zoom * (e.deltaY < 0 ? 1.15 : 1 / 1.15),
            e.clientX - r.left, e.clientY - r.top);
  }, { passive: false });

  function toImageCoords(e) {
    var r = stage.getBoundingClientRect();
    var px = (e.clientX - r.left - panX) / zoom;
    var py = (e.clientY - r.top - panY) / zoom;
    return {
      proxyX: px, proxyY: py,
      x: px * (doc.width / doc.viewW),
      y: py * (doc.height / doc.viewH)
    };
  }
  var drag = null, stroke = null;
  function setSelectMode(next) {
    selectMode = selectMode === next ? null : next;
    selectDrag = null; textDrag = null;
    [["cropSelectBtn", "crop"], ["mosaicSelectBtn", "mosaic"],
     ["shapeSelectBtn", "shape"], ["textMoveBtn", "text"]].forEach(function (pair) {
      $(pair[0]).setAttribute("aria-pressed", selectMode === pair[1] ? "true" : "false");
    });
    stage.classList.toggle("selecting", !!selectMode);
    if (selectMode) {
      if (mode === "brush") setBrushMode(false);
      if (!doc) setStatus(t("noImage"));
      else setStatus(t("selectActive"));
    } else {
      clearOverlay();
      setStatus(t("ready"));
    }
  }
  ["cropSelectBtn", "mosaicSelectBtn", "shapeSelectBtn", "textMoveBtn"]
    .forEach(function (id, i) {
      $(id).addEventListener("click", function () {
        setSelectMode(["crop", "mosaic", "shape", "text"][i]);
      });
    });
  function drawSelectOverlay(a, b) {
    var ctx = overlay.getContext("2d");
    ctx.clearRect(0, 0, overlay.width, overlay.height);
    var x = Math.min(a.proxyX, b.proxyX), y = Math.min(a.proxyY, b.proxyY);
    var w = Math.abs(b.proxyX - a.proxyX), h = Math.abs(b.proxyY - a.proxyY);
    ctx.fillStyle = "rgba(245,197,24,0.18)";
    ctx.strokeStyle = "#f5c518";
    ctx.lineWidth = Math.max(2, Math.round(overlay.width / 400));
    ctx.beginPath();
    if (selectMode === "shape" && $("shapeKind").value === "ellipse") {
      ctx.ellipse(x + w / 2, y + h / 2, w / 2, h / 2, 0, 0, Math.PI * 2);
    } else {
      ctx.rect(x, y, w, h);
    }
    ctx.fill(); ctx.stroke();
  }
  function finishSelection() {
    var a = selectDrag.start, b = selectDrag.cur;
    selectDrag = null;
    var sx = doc.width / doc.viewW, sy = doc.height / doc.viewH;
    var x = Math.max(0, Math.round(Math.min(a.proxyX, b.proxyX) * sx));
    var y = Math.max(0, Math.round(Math.min(a.proxyY, b.proxyY) * sy));
    var w = Math.round(Math.abs(b.proxyX - a.proxyX) * sx);
    var h = Math.round(Math.abs(b.proxyY - a.proxyY) * sy);
    w = Math.min(w, doc.width - x); h = Math.min(h, doc.height - y);
    var kind = selectMode;
    setSelectMode(kind); // matikan mode
    if (w < 4 || h < 4) { setStatus(t("selectTooSmall")); return; }
    if (kind === "crop") {
      pushOp({ type: "crop", x: x, y: y, w: w, h: h });
    } else if (kind === "mosaic") {
      var block = Number($("mosaicBlock").value);
      if (!block || block < 2) { setStatus(t("invalidNumber")); return; }
      pushOp({ type: "mosaic", x: x, y: y, w: w, h: h, block: Math.round(block) });
    } else if (kind === "shape") {
      pushOp({ type: "shape", kind: $("shapeKind").value, x: x, y: y, w: w, h: h,
               color: hexToRgb($("objColor").value),
               filled: $("shapeFilled").checked });
    }
  }
  function lastTextOpIndex() {
    for (var i = recipe.ops.length - 1; i >= 0; i--) {
      if (recipe.ops[i].type === "text") return i;
    }
    return -1;
  }
  stage.addEventListener("pointerdown", function (e) {
    if (!doc) { setStatus(t("noImage")); return; }
    stage.setPointerCapture(e.pointerId);
    if (selectMode && !spacePan) {
      if (selectMode === "text") {
        var idx = lastTextOpIndex();
        if (idx < 0) { setStatus(t("needTextOp")); setSelectMode("text"); return; }
        textDrag = { index: idx, cur: toImageCoords(e) };
      } else {
        var p = toImageCoords(e);
        selectDrag = { start: p, cur: p };
        drawSelectOverlay(p, p);
      }
    } else if ((mode === "clone" || mode === "healing" || mode === "redeye") && !spacePan) {
      var rp = toImageCoords(e);
      if (mode === "redeye") {
        var rr = Number($("brushSize").value) / 2 * (doc.width / doc.viewW);
        pushOp({ type: "red_eye", x: rp.x, y: rp.y, radius: Math.max(4, rr) });
      } else if (mode === "clone" && (e.altKey || !cloneSource)) {
        cloneSource = { x: rp.x, y: rp.y };
        setStatus(t("cloneSourceSet"), Math.round(rp.x) + "," + Math.round(rp.y));
      } else {
        stroke = [rp];
        drawStrokePreview();
      }
    } else if (mode === "brush" && !spacePan) {
      stroke = [toImageCoords(e)];
      drawStrokePreview();
    } else {
      drag = { x: e.clientX, y: e.clientY, panX: panX, panY: panY };
    }
  });
  stage.addEventListener("pointermove", function (e) {
    if (selectDrag) {
      selectDrag.cur = toImageCoords(e);
      drawSelectOverlay(selectDrag.start, selectDrag.cur);
    } else if (textDrag) {
      textDrag.cur = toImageCoords(e);
      var ctx = overlay.getContext("2d");
      ctx.clearRect(0, 0, overlay.width, overlay.height);
      ctx.fillStyle = "#f5c518";
      ctx.beginPath();
      ctx.arc(textDrag.cur.proxyX, textDrag.cur.proxyY,
              Math.max(5, overlay.width / 160), 0, Math.PI * 2);
      ctx.fill();
    } else if (stroke) {
      stroke.push(toImageCoords(e));
      drawStrokePreview();
    } else if (drag) {
      panX = drag.panX + (e.clientX - drag.x);
      panY = drag.panY + (e.clientY - drag.y);
      applyTransform();
    }
  });
  function endStroke() {
    if (selectDrag && doc) { finishSelection(); drag = null; return; }
    if (textDrag && doc) {
      var td = textDrag;
      textDrag = null;
      clearOverlay();
      setSelectMode("text");
      var nx = Math.max(0, Math.round(td.cur.x));
      var ny = Math.max(0, Math.round(td.cur.y));
      commit(function (r) {
        if (r.ops[td.index]) { r.ops[td.index].x = nx; r.ops[td.index].y = ny; }
      }).then(function () { setStatus(t("textMoved"), nx + "," + ny); });
      drag = null;
      return;
    }
    if (stroke && stroke.length && doc) {
      var pts = stroke.map(function (p) { return [p.x, p.y]; });
      var color = hexToRgb($("brushColor").value);
      var radius = Number($("brushSize").value) / 2 * (doc.width / doc.viewW);
      var opacity = Number($("brushOpacity").value) / 100;
      var strokeMode = mode;
      stroke = null;
      commit(function (r) {
        if (strokeMode === "clone" && cloneSource) {
          r.ops.push({ type: "clone_stamp", points: pts, radius: radius,
                       dx: cloneSource.x - pts[0][0],
                       dy: cloneSource.y - pts[0][1],
                       opacity: opacity, enabled: true });
        } else if (strokeMode === "healing") {
          r.ops.push({ type: "healing", points: pts, radius: radius,
                       opacity: opacity, enabled: true });
        } else {
          r.ops.push({ type: "brush", points: pts, radius: radius,
                       color: color, opacity: opacity, enabled: true });
        }
      }).then(clearOverlay);
    } else {
      stroke = null;
    }
    drag = null;
  }
  stage.addEventListener("pointerup", endStroke);
  stage.addEventListener("pointercancel", function () {
    selectDrag = null; textDrag = null; stroke = null; drag = null;
    clearOverlay();
  });
  function drawStrokePreview() {
    var ctx = overlay.getContext("2d");
    ctx.clearRect(0, 0, overlay.width, overlay.height);
    ctx.strokeStyle = $("brushColor").value;
    ctx.globalAlpha = Number($("brushOpacity").value) / 100;
    ctx.lineWidth = Number($("brushSize").value);
    ctx.lineCap = "round"; ctx.lineJoin = "round";
    ctx.beginPath();
    stroke.forEach(function (p, i) {
      if (i === 0) ctx.moveTo(p.proxyX, p.proxyY);
      else ctx.lineTo(p.proxyX, p.proxyY);
    });
    ctx.stroke();
    ctx.globalAlpha = 1;
  }
  function clearOverlay() {
    overlay.getContext("2d").clearRect(0, 0, overlay.width, overlay.height);
  }
  function setBrushMode(on) {
    mode = on ? "brush" : "pan";
    ["cloneToggle", "healingToggle", "redEyeToggle"].forEach(function (id) {
      if ($(id)) $(id).setAttribute("aria-pressed", "false");
    });
    $("brushToggle").setAttribute("aria-pressed", on ? "true" : "false");
    stage.classList.toggle("brush", on);
    setStatus(t(on ? "brushOn" : "brushOff"));
    if (on && !doc) setStatus(t("noImage"));
  }
  $("brushToggle").addEventListener("click", function () {
    setBrushMode(mode !== "brush");
  });
  $("brushSize").addEventListener("input", function () {
    $("brushSizeVal").textContent = this.value;
  });
  $("brushOpacity").addEventListener("input", function () {
    $("brushOpacityVal").textContent = this.value;
  });

  document.querySelectorAll("[data-group]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var group = btn.getAttribute("data-group");
      document.querySelectorAll("[data-group]").forEach(function (b) {
        b.classList.toggle("active", b === btn);
      });
      ["crop", "color", "effect", "object", "brush", "cutout"].forEach(function (g) {
        $("group-" + g).hidden = g !== group;
      });
      if (group === "brush") setBrushMode(true);
      else if (mode === "brush") setBrushMode(false);
      if (group === "color" && doc) loadHistogram(true);
    });
  });

  // Slider warna: input pratinjau render ter-debounce, change komit satu op color.
  var sliders = ["exposure", "brightness", "contrast", "saturation",
                 "temperature", "tint", "hue"];
  function sliderValues() {
    var v = {};
    sliders.forEach(function (id) { v[id] = Number($(id).value); });
    return v;
  }
  var colorPreviewTimer = null, colorPreviewSeq = 0;
  function previewRecipe() {
    var v = sliderValues();
    var ops = activeRecipe().ops;
    var any = sliders.some(function (id) { return v[id] !== 0; });
    var idx = -1;
    ops.forEach(function (op, i) { if (op.type === "color") idx = i; });
    if (!any) {
      if (idx >= 0) ops.splice(idx, 1);
    } else {
      var op = { type: "color" };
      sliders.forEach(function (id) { op[id] = v[id]; });
      if (idx >= 0) ops[idx] = op; else ops.push(op);
    }
    return { version: 1, ops: ops };
  }
  // Pratinjau warna = render backend ter-debounce, setara hasil ekspor
  // (tint dan temperatur dingin ikut terlihat, tanpa filter CSS).
  function scheduleColorPreview() {
    sliders.forEach(function (id) { $(id + "Val").textContent = $(id).value; });
    if (!doc) return;
    if (colorPreviewTimer) clearTimeout(colorPreviewTimer);
    var seq = ++colorPreviewSeq;
    colorPreviewTimer = setTimeout(function () {
      invoke("render_recipe", { recipe: previewRecipe() }).then(function (r) {
        if (seq !== colorPreviewSeq || !doc) return;
        img.style.filter = "";
        showPreview(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
      }).catch(function () { /* pratinjau gagal: gambar terakhir tetap */ });
    }, 180);
  }
  function syncColorSliders() {
    var op = recipe.ops.filter(function (o) { return o.type === "color"; }).pop();
    sliders.forEach(function (id) {
      $(id).value = op && op[id] != null ? op[id] : 0;
      $(id + "Val").textContent = $(id).value;
    });
    img.style.filter = "";
  }
  function commitColor() {
    colorPreviewSeq++;
    if (colorPreviewTimer) clearTimeout(colorPreviewTimer);
    if (!needDoc()) { syncColorSliders(); return; }
    var v = sliderValues();
    commit(function (r) {
      var existing = r.ops.filter(function (o) { return o.type === "color"; }).pop();
      var any = sliders.some(function (id) { return v[id] !== 0; });
      if (!any) {
        r.ops = r.ops.filter(function (o) { return o.type !== "color"; });
      } else if (existing) {
        sliders.forEach(function (id) { existing[id] = v[id]; });
      } else {
        var op = { type: "color", enabled: true };
        sliders.forEach(function (id) { op[id] = v[id]; });
        r.ops.push(op);
      }
    });
  }
  sliders.forEach(function (id) {
    $(id).addEventListener("input", scheduleColorPreview);
    $(id).addEventListener("change", commitColor);
  });
  $("colorResetBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    sliders.forEach(function (id) { $(id).value = 0; $(id + "Val").textContent = "0"; });
    commitColor();
  });

  function pushOp(op) {
    if (!needDoc()) return;
    op.enabled = true;
    commit(function (r) { r.ops.push(op); });
  }
  $("rotateRBtn").addEventListener("click", function () { pushOp({ type: "rotate", deg: 90 }); });
  $("rotateLBtn").addEventListener("click", function () { pushOp({ type: "rotate", deg: -90 }); });
  $("flipHBtn").addEventListener("click", function () { pushOp({ type: "flip", horizontal: true }); });
  $("flipVBtn").addEventListener("click", function () { pushOp({ type: "flip", horizontal: false }); });
  $("cropBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var cw = Number($("cropW").value), ch = Number($("cropH").value);
    if (!(cw >= 10 && cw <= 100) || !(ch >= 10 && ch <= 100)) {
      setStatus(t("cropInvalid")); return;
    }
    var w = Math.max(1, Math.round(doc.width * cw / 100));
    var h = Math.max(1, Math.round(doc.height * ch / 100));
    pushOp({ type: "crop", x: Math.round((doc.width - w) / 2),
             y: Math.round((doc.height - h) / 2), w: w, h: h });
  });
  $("resizeBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var w = Number($("resizeW").value), h = Number($("resizeH").value);
    if (!w || !h || w < 1 || h < 1) { setStatus(t("resizeInvalid")); return; }
    pushOp({ type: "resize", w: Math.round(w), h: Math.round(h) });
  });
  $("borderBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var size = Number($("borderSize").value);
    if (!size || size < 1) { setStatus(t("invalidNumber")); return; }
    pushOp({ type: "border", size: Math.round(size),
             color: hexToRgb($("borderColor").value) });
  });
  $("effectAmount").addEventListener("input", function () {
    $("effectAmountVal").textContent = this.value;
  });
  document.querySelectorAll("[data-effect]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      pushOp({ type: "effect", kind: btn.getAttribute("data-effect"),
               amount: Number($("effectAmount").value) });
    });
  });
  function pctX(id) { return Math.round(doc.width * Number($(id).value || 0) / 100); }
  function pctY(id) { return Math.round(doc.height * Number($(id).value || 0) / 100); }
  $("addTextBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var text = $("objText").value.trim();
    if (!text) { setStatus(t("needText")); $("objText").focus(); return; }
    var size = Number($("objTextSize").value);
    if (!size || size < 8) { setStatus(t("invalidNumber")); return; }
    var outlineW = Math.max(0, Math.round(Number($("objOutlineWidth").value) || 0));
    pushOp({ type: "text", text: text, x: pctX("objX"), y: pctY("objY"),
             size: Math.round(size), color: hexToRgb($("objColor").value),
             font_family: $("objFont").value || null,
             bold: $("objBold").checked, italic: $("objItalic").checked,
             opacity: (Number($("objOpacity").value) || 100) / 100,
             outline_color: outlineW > 0 ? hexToRgb($("objOutlineColor").value) : null,
             outline_width: outlineW,
             shadow_color: $("objShadow").checked ? [0, 0, 0] : null,
             shadow_dx: $("objShadow").checked ? Math.max(1, Math.round(size / 16)) : 0,
             shadow_dy: $("objShadow").checked ? Math.max(1, Math.round(size / 16)) : 0 });
  });
  $("addShapeBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var w = Math.max(1, Math.round(doc.width * Number($("shapeW").value || 0) / 100));
    var h = Math.max(1, Math.round(doc.height * Number($("shapeH").value || 0) / 100));
    pushOp({ type: "shape", kind: $("shapeKind").value,
             x: Math.round((doc.width - w) / 2), y: Math.round((doc.height - h) / 2),
             w: w, h: h, color: hexToRgb($("objColor").value),
             filled: $("shapeFilled").checked });
  });
  $("mosaicBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var area = Number($("mosaicArea").value), block = Number($("mosaicBlock").value);
    if (!(area >= 5 && area <= 100) || !block || block < 2) {
      setStatus(t("invalidNumber")); return;
    }
    var w = Math.max(1, Math.round(doc.width * area / 100));
    var h = Math.max(1, Math.round(doc.height * area / 100));
    pushOp({ type: "mosaic", x: Math.round((doc.width - w) / 2),
             y: Math.round((doc.height - h) / 2), w: w, h: h,
             block: Math.round(block) });
  });

  $("undoBtn").addEventListener("click", function () {
    if (!undoStack.length) { setStatus(t("nothingUndo")); return; }
    redoStack.push(recipeSnapshot());
    recipe = undoStack.pop();
    autosaveDirty = true;
    syncColorSliders();
    renderFinal();
  });
  $("redoBtn").addEventListener("click", function () {
    if (!redoStack.length) { setStatus(t("nothingRedo")); return; }
    undoStack.push(recipeSnapshot());
    recipe = redoStack.pop();
    autosaveDirty = true;
    syncColorSliders();
    renderFinal();
  });
  $("resetBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    if (!recipe.ops.length) { syncColorSliders(); setStatus(t("nothingReset")); return; }
    commit(function (r) { r.ops = []; }).then(function () {
      syncColorSliders();
      setStatus(t("resetDone"));
    });
  });

  // Sebelum/sesudah: tahan tombol menampilkan gambar asli dengan rasio
  // aslinya (ukuran elemen ikut gambar yang tampil, object-fit contain).
  function showBefore(on) {
    if (!needDoc()) return;
    img.style.filter = "";
    if (on) {
      if (!beforeView) {
        beforeView = { zoom: zoom, panX: panX, panY: panY };
        img.src = doc.originalPreview;
        img.width = doc.origViewW; img.height = doc.origViewH;
        overlay.width = doc.origViewW; overlay.height = doc.origViewH;
        overlay.style.width = doc.origViewW + "px";
        overlay.style.height = doc.origViewH + "px";
        var r = stage.getBoundingClientRect();
        if (r.width > 10 && r.height > 10) {
          zoom = Math.min(r.width / doc.origViewW, r.height / doc.origViewH, 1);
          panX = (r.width - doc.origViewW * zoom) / 2;
          panY = (r.height - doc.origViewH * zoom) / 2;
          applyTransform();
        }
      }
    } else if (beforeView) {
      img.src = doc.currentPreview;
      img.width = doc.viewW; img.height = doc.viewH;
      overlay.width = doc.viewW; overlay.height = doc.viewH;
      overlay.style.width = doc.viewW + "px";
      overlay.style.height = doc.viewH + "px";
      zoom = beforeView.zoom; panX = beforeView.panX; panY = beforeView.panY;
      beforeView = null;
      applyTransform();
    }
  }
  $("beforeAfterBtn").addEventListener("pointerdown", function () { showBefore(true); });
  ["pointerup", "pointerleave", "pointercancel"].forEach(function (ev) {
    $("beforeAfterBtn").addEventListener(ev, function () { if (doc) showBefore(false); });
  });
  $("beforeAfterBtn").addEventListener("keydown", function (e) {
    if (e.key === " " || e.key === "Enter") { e.preventDefault(); showBefore(true); }
  });
  $("beforeAfterBtn").addEventListener("keyup", function () { if (doc) showBefore(false); });

  $("detailBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var x = Math.max(0, Math.floor(doc.width / 2 - 256));
    var y = Math.max(0, Math.floor(doc.height / 2 - 256));
    invoke("get_tile", { recipe: activeRecipe(), x: x, y: y }).then(function (r) {
      $("detailBox").hidden = false;
      $("detailImg").src = r.tile;
      $("detailInfo").textContent =
        t("detail") + " " + r.width + "x" + r.height + " @ " + r.x + "," + r.y;
    }).catch(fail);
  });

  function drawHistogram(r, g, b) {
    var canvas = $("histCanvas"), ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    var max = 1;
    [r, g, b].forEach(function (arr) {
      (arr || []).forEach(function (v) { if (v > max) max = v; });
    });
    [["#e05d5d", r], ["#4cc38a", g], ["#5b8def", b]].forEach(function (pair) {
      var arr = pair[1] || [];
      if (!arr.length) return;
      ctx.strokeStyle = pair[0];
      ctx.beginPath();
      arr.forEach(function (v, i) {
        var x = i / (arr.length - 1 || 1) * canvas.width;
        var y = canvas.height - (v / max) * (canvas.height - 4) - 2;
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      });
      ctx.stroke();
    });
  }
  function localHistogram() {
    var c = document.createElement("canvas");
    c.width = doc.viewW; c.height = doc.viewH;
    var ctx = c.getContext("2d");
    ctx.drawImage(img, 0, 0);
    var data = ctx.getImageData(0, 0, c.width, c.height).data;
    var r = new Array(256).fill(0), g = new Array(256).fill(0), b = new Array(256).fill(0);
    for (var i = 0; i < data.length; i += 16) {
      r[data[i]]++; g[data[i + 1]]++; b[data[i + 2]]++;
    }
    drawHistogram(r, g, b);
  }
  function loadHistogram(quiet) {
    if (!doc) {
      if (!quiet) setStatus(t("noImage"));
      return;
    }
    invoke("histogram", {}).then(function (h) {
      if (h && (h.r || h.g || h.b)) drawHistogram(h.r, h.g, h.b);
      else localHistogram();
    }).catch(function () {
      try {
        localHistogram();
        if (!quiet) setStatus(t("histogramLocal"));
      } catch (e) { if (!quiet) fail(e); }
    });
  }
  $("histBtn").addEventListener("click", function () { loadHistogram(false); });

  $("showGps").addEventListener("change", function () {
    if (this.checked && !gpsTextValue) {
      $("gpsText").textContent = t("noGps");
      $("gpsText").hidden = false;
      setStatus(t("noGps"));
      return;
    }
    $("gpsText").textContent = gpsTextValue;
    $("gpsText").hidden = !this.checked;
  });


  // Label jujur WebP lossless / GIF satu frame; kualitas dimatikan bila tak berpengaruh.
  var FORMAT_PAIRS = [
    ["exportFormat", "exportQuality", "exportFormatHint"],
    ["batchFormat", "batchQuality", "batchFormatHint"],
    ["combineFormat", "combineQuality", "combineFormatHint"],
    ["splitFormat", "splitQuality", "splitFormatHint"],
    ["collageFormat", "collageQuality", "collageFormatHint"]
  ];
  function refreshFormatHints() {
    FORMAT_PAIRS.forEach(function (pair) {
      var f = $(pair[0]).value;
      if (f === "webp") {
        $(pair[1]).disabled = true;
        $(pair[2]).textContent = t("webpLossless");
      } else if (f === "gif") {
        $(pair[1]).disabled = true;
        $(pair[2]).textContent = t("gifFirstFrame");
      } else {
        $(pair[1]).disabled = false;
        $(pair[2]).textContent = "";
      }
    });
  }
  FORMAT_PAIRS.forEach(function (pair) {
    $(pair[0]).addEventListener("change", refreshFormatHints);
  });

  function doExport() {
    if (!needDoc()) return;
    if (!$("outDir").value.trim()) {
      setStatus(t("needOutDir")); $("outDir").focus(); return;
    }
    invoke("export_image", {
      recipe: activeRecipe(),
      outDir: $("outDir").value.trim(),
      fileName: $("fileName").value.trim() || "hasil",
      format: $("exportFormat").value,
      quality: Number($("exportQuality").value) || 90
    }).then(function (r) {
      $("exportInfo").textContent =
        r.path + "\n" + fmtSize(r.bytes) +
        (r.orig_hash_before != null
          ? "\n" + (r.orig_hash_before === r.orig_hash_after ? t("origSame") : t("origDiff")) +
            " · " + (r.has_gps ? t("gpsDirty") : t("gpsClean"))
          : "");
      pushRecent($("outDir").value.trim());
      exportedSignature = recipeSignature();
      setStatus(t("exportDone"), r.path);
    }).catch(fail);
  }
  $("exportBtn").addEventListener("click", doExport);
  $("exportBtnTop").addEventListener("click", doExport);

  // ---- Proyek dan autosave ----
  function projectObject() {
    return {
      app: "Rovira", version: 1, savedAt: new Date().toISOString(),
      sourcePath: doc && doc.path ? doc.path : $("editorPath").value.trim(),
      recipe: recipe,
      module: currentModule,
      settings: { lang: lang, theme: document.documentElement.getAttribute("data-theme"),
                  defaultOutDir: $("defaultOutDir").value.trim() },
      batch: { paths: batchPathsList(), outDir: $("batchOut").value.trim() },
      combine: { paths: combinePaths.slice(), mode: $("combineMode").value,
                 cols: Number($("combineCols").value), gap: Number($("combineGap").value),
                 bg: $("combineBg").value, label: $("combineLabel").checked },
      split: { path: $("splitPath").value.trim(), rows: Number($("splitRows").value),
               cols: Number($("splitCols").value), gap: Number($("splitGap").value),
               overlap: Number($("splitOverlap").value) },
      collage: { paths: pathsFromTextarea("collagePaths"),
                 cols: Number($("collageCols").value), gap: Number($("collageGap").value),
                 bg: $("collageBg").value, outDir: $("collageOut").value.trim(),
                 template: $("collageTemplate").value, texts: $("collageTexts").value },
      gif: { paths: pathsFromTextarea("gifPaths"),
             frames: (typeof gifFrames !== "undefined" ? gifFrames : []),
             repeat: $("gifRepeat").checked,
             delayMs: Number($("gifDelay").value),
             maxWidth: Number($("gifMaxWidth").value), outPath: $("gifOut").value.trim() }
    };
  }
  function applyProject(p) {
    if (!p || typeof p !== "object") throw new Error("proyek tidak valid / invalid project");
    if (p.recipe && Array.isArray(p.recipe.ops)) {
      recipe = { version: 1, ops: p.recipe.ops };
      undoStack = []; redoStack = [];
      syncColorSliders();
      renderRecipeList();
    }
    if (p.batch && Array.isArray(p.batch.paths)) {
      $("batchPaths").value = p.batch.paths.join("\n");
      if (p.batch.outDir) $("batchOut").value = p.batch.outDir;
      updateBatchCount();
    }
    if (p.combine && Array.isArray(p.combine.paths)) {
      combinePaths = p.combine.paths.slice();
      if (p.combine.mode) $("combineMode").value = p.combine.mode;
      if (p.combine.cols) $("combineCols").value = p.combine.cols;
      if (p.combine.gap != null) $("combineGap").value = p.combine.gap;
      if (p.combine.bg) $("combineBg").value = p.combine.bg;
      $("combineLabel").checked = !!p.combine.label;
      renderCombine();
    }
    if (p.split) {
      if (p.split.path) $("splitPath").value = p.split.path;
      if (p.split.rows) $("splitRows").value = p.split.rows;
      if (p.split.cols) $("splitCols").value = p.split.cols;
      if (p.split.gap != null) $("splitGap").value = p.split.gap;
      if (p.split.overlap != null) $("splitOverlap").value = p.split.overlap;
    }
    if (p.collage && Array.isArray(p.collage.paths)) {
      $("collagePaths").value = p.collage.paths.join("\n");
      if (p.collage.cols) $("collageCols").value = p.collage.cols;
      if (p.collage.gap != null) $("collageGap").value = p.collage.gap;
      if (p.collage.bg) $("collageBg").value = p.collage.bg;
      if (p.collage.outDir) $("collageOut").value = p.collage.outDir;
      if (p.collage.template) $("collageTemplate").value = p.collage.template;
      if (p.collage.texts != null) $("collageTexts").value = p.collage.texts;
      updateTextareaCount("collagePaths", "collageCount");
      refreshVisualLists();
    }
    if (p.gif && Array.isArray(p.gif.paths)) {
      $("gifPaths").value = p.gif.paths.join("\n");
      if (p.gif.delayMs) $("gifDelay").value = p.gif.delayMs;
      if (p.gif.maxWidth != null) $("gifMaxWidth").value = p.gif.maxWidth;
      if (p.gif.outPath) $("gifOut").value = p.gif.outPath;
      if (p.gif.repeat != null) $("gifRepeat").checked = !!p.gif.repeat;
      updateTextareaCount("gifPaths", "gifCount");
      if (Array.isArray(p.gif.frames) && p.gif.frames.length) {
        gifFrames = p.gif.frames;
        syncGifTextareaFromFrames();
        renderGifFrames();
      } else {
        syncGifFramesFromTextarea();
      }
    }
    autosaveDirty = true;
    if (p.sourcePath) {
      $("editorPath").value = p.sourcePath;
      $("viewerPath").value = p.sourcePath;
      return openPath(p.sourcePath, { preserveRecipe: true });
    }
    return Promise.resolve();
  }
  $("saveProjectBtn").addEventListener("click", function () {
    var path = $("projectPath").value.trim();
    if (!path) { $("projectBrowseBtn").click(); return; }
    invoke("save_project", { path: path, projectJson: JSON.stringify(projectObject(), null, 2) })
      .then(function () {
        pushRecent(path);
        exportedSignature = recipeSignature();
        setStatus(t("projectSaved"), path);
      }).catch(fail);
  });
  $("openProjectBtn").addEventListener("click", function () {
    var path = $("projectPath").value.trim();
    if (!path) { setStatus(t("needProjectPath")); $("projectPath").focus(); return; }
    if (!confirmReplaceDoc()) return;
    invoke("open_project", { path: path }).then(function (text) {
      var p = typeof text === "string" ? JSON.parse(text) : text;
      return applyProject(p);
    }).then(function () {
      pushRecent(path);
      switchModule("editor");
      setStatus(t("projectOpened"), path);
    }).catch(fail);
  });
  setInterval(function () {
    if (autosaveDirty) flushAutosave();
  }, 5000);
  window.addEventListener("beforeunload", flushAutosave);

  // ---- Batch ----
  function batchPathsList() {
    return $("batchPaths").value.split("\n")
      .map(function (p) { return p.trim(); }).filter(Boolean);
  }
  function updateBatchCount() {
    $("batchCount").textContent = batchPathsList().length + " " + t("itemsCount");
  }
  function addBatchPaths(paths) {
    var existing = batchPathsList();
    paths.forEach(function (p) {
      if (p && existing.indexOf(p) < 0) existing.push(p);
    });
    $("batchPaths").value = existing.join("\n");
    updateBatchCount();
  }
  $("batchPaths").addEventListener("input", updateBatchCount);
  $("addViewerBatchBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addBatchPaths([path]);
    setStatus(t("addedToBatch"), path);
  });
  $("addFolderBatchBtn").addEventListener("click", function () {
    if (!viewerItems.length) { setStatus(t("needSelection")); return; }
    addBatchPaths(viewerItems.filter(function (it) { return !it.error; })
      .map(function (it) { return it.path; }));
    setStatus(t("addedToBatch"), batchPathsList().length + " " + t("itemsCount"));
  });
  $("clearBatchBtn").addEventListener("click", function () {
    $("batchPaths").value = "";
    updateBatchCount();
    setStatus(t("ready"));
  });
  $("batchPreviewBtn").addEventListener("click", function () {
    var paths = batchPathsList();
    if (!paths.length) { setStatus(t("needBatchPaths")); $("batchPaths").focus(); return; }
    setStatus(t("rendering"), paths[0]);
    // Pratinjau langkah Batch sungguhan; dokumen Editor tidak diganti.
    invoke("batch_preview", {
      path: paths[0],
      options: batchOptions(),
      recipe: $("batchUseRecipe").checked ? activeRecipe() : null
    }).then(function (r) {
      var src = r.data_url || r.dataUrl || r.proxy;
      if (src) $("batchPreview").src = src;
      $("batchPreviewInfo").textContent =
        baseName(paths[0]) + " · " + r.width + "x" + r.height +
        (r.format ? " · " + r.format : "") +
        (r.note ? " · " + r.note : "") + " — " + t("batchPreviewNote");
      setStatus(t("previewReady"), baseName(paths[0]));
    }).catch(fail);
  });
  var PRESETS = {
    web: { resize: true, format: true, rename: false, watermark: false,
           maxSide: 1920, formatValue: "jpeg", quality: 82 },
    marketplace: { resize: true, format: true, rename: false, watermark: false,
           maxSide: 1200, formatValue: "jpeg", quality: 85 },
    convert: { resize: false, format: true, rename: false, watermark: false,
           maxSide: 1920, formatValue: "webp", quality: 85 },
    rename: { resize: false, format: false, rename: true, watermark: false,
           maxSide: 1920, formatValue: "jpeg", quality: 90 },
    watermark: { resize: false, format: true, rename: false, watermark: true,
           maxSide: 1920, formatValue: "jpeg", quality: 88 }
  };
  $("applyPresetBtn").addEventListener("click", function () {
    var p = PRESETS[$("batchPreset").value];
    if (!p) { setStatus(t("invalidNumber")); return; }
    $("stepResize").checked = p.resize;
    $("stepFormat").checked = p.format;
    $("stepRename").checked = p.rename;
    $("stepWatermark").checked = p.watermark;
    $("resizeMaxSide").value = p.maxSide;
    $("batchFormat").value = p.formatValue;
    $("batchQuality").value = p.quality;
    if (p.watermark && !$("watermarkText").value.trim()) $("watermarkText").value = "Rovira";
    refreshFormatHints();
    updateBatchRecipeSummary();
    setStatus(t("presetApplied"), $("batchPreset").selectedOptions[0].textContent);
  });
  function isCopyOnlyBatch() {
    // Rename saja tanpa langkah lain dan tanpa edit Editor = salin apa adanya.
    return $("stepRename").checked && !$("stepResize").checked &&
      !$("stepFormat").checked && !$("stepWatermark").checked &&
      !$("batchUseRecipe").checked;
  }
  function batchOptions() {
    var copyOnly = isCopyOnlyBatch();
    return {
      renamePattern: $("renamePattern").value.trim(),
      watermarkText: $("watermarkText").value.trim(),
      watermarkOpacity: (Number($("watermarkOpacity").value) || 35) / 100,
      resizeMaxSide: Number($("resizeMaxSide").value) || 0,
      format: $("batchFormat").value,
      quality: Number($("batchQuality").value) || 85,
      copyOnly: copyOnly,
      copy_only: copyOnly,
      workers: Number($("batchWorkers").value) || 0,
      watermarkImagePath: $("watermarkLogoPath").value.trim() || null,
      watermarkPosition: $("watermarkPosition").value,
      watermarkScalePercent: Number($("watermarkScale").value) || 22,
      watermarkFontFamily: $("watermarkFont").value || null,
      watermarkBold: $("watermarkBold").checked,
      filterPreset: $("batchFilter").value || null,
      filterAmount: Number($("effectAmount").value) || 80,
      frameKind: $("batchFrame").value || null,
      frameSize: 24,
      frameColor: "#ffffff",
      steps: {
        resize: $("stepResize").checked,
        format: $("stepFormat").checked,
        rename: $("stepRename").checked,
        watermark: $("stepWatermark").checked
      }
    };
  }
  function updateBatchRecipeSummary() {
    var el = $("batchRecipeSummary");
    if (!el) return;
    var text;
    if (!$("batchUseRecipe").checked) {
      text = t("batchRecipeOff");
    } else {
      var active = recipe.ops.filter(function (op) { return op.enabled !== false; });
      text = active.length
        ? t("batchRecipeOn") + active.map(opLabel).join("; ")
        : t("batchRecipeOnEmpty");
    }
    if (isCopyOnlyBatch()) text += " " + t("copyOnlyNote");
    el.textContent = text;
  }
  $("batchUseRecipe").addEventListener("change", updateBatchRecipeSummary);
  ["stepResize", "stepFormat", "stepRename", "stepWatermark"].forEach(function (id) {
    $(id).addEventListener("change", updateBatchRecipeSummary);
  });
  function startBatch(paths) {
    if (!paths.length) {
      setStatus(t("needBatchPaths")); $("batchPaths").focus(); return;
    }
    if (!$("batchOut").value.trim()) {
      setStatus(t("needBatchOut")); $("batchOut").focus(); return;
    }
    invoke("batch_start", {
      paths: paths,
      outDir: $("batchOut").value.trim(),
      recipe: $("batchUseRecipe").checked
        ? activeRecipe() : { version: 1, ops: [] },
      format: $("batchFormat").value,
      quality: Number($("batchQuality").value) || 85,
      options: batchOptions()
    }).then(function () {
      batchRunning = true;
      pushRecent($("batchOut").value.trim());
      setStatus(t("batchStarted"), paths.length + " " + t("itemsCount"));
      if (batchTimer) clearInterval(batchTimer);
      batchTimer = setInterval(pollBatch, 400);
      pollBatch();
    }).catch(fail);
  }
  function pollBatch() {
    invoke("batch_status", {}).then(function (s) {
      lastBatchItems = (s && s.items) || [];
      var list = $("batchList");
      list.innerHTML = "";
      lastBatchItems.forEach(function (item) {
        var li = document.createElement("li");
        li.className = item.status || "";
        li.textContent = t(item.status || "waiting") + " · " + item.source +
          (item.output ? " -> " + item.output : "") +
          (item.message ? " · " + item.message : "") +
          (item.ms != null ? " · " + item.ms + " ms" : "");
        list.appendChild(li);
      });
      batchRunning = !!(s && s.running);
      if (!batchRunning && batchTimer) {
        clearInterval(batchTimer); batchTimer = null;
        var counts = {};
        lastBatchItems.forEach(function (it) {
          counts[it.status] = (counts[it.status] || 0) + 1;
        });
        var summary = Object.keys(counts).map(function (k) {
          return t(k) + " " + counts[k];
        }).join(" · ");
        $("batchInfo").textContent = t("batchDone") + " · " + summary +
          (s.total_ms != null ? " · " + s.total_ms + " ms" : "") +
          (s.report_path ? "\n" + t("report") + ": " + s.report_path : "") +
          (s.report ? "\n" + s.report : "");
        setStatus(t("batchDone"), summary);
      }
    }).catch(fail);
  }
  $("batchStart").addEventListener("click", function () { startBatch(batchPathsList()); });
  $("batchCancel").addEventListener("click", function () {
    if (!batchRunning) { setStatus(t("batchIdle")); return; }
    invoke("batch_cancel", {}).then(pollBatch).catch(fail);
  });
  $("batchRetryBtn").addEventListener("click", function () {
    var failed = lastBatchItems
      .filter(function (it) { return it.status === "failed"; })
      .map(function (it) { return it.source; });
    if (!failed.length) { setStatus(t("noFailed")); return; }
    startBatch(failed);
  });
  $("copyReportBtn").addEventListener("click", function () {
    var text = $("batchInfo").textContent.trim();
    if (!text) {
      text = lastBatchItems.map(function (it) {
        return it.status + " " + it.source + (it.message ? " " + it.message : "");
      }).join("\n");
    }
    if (!text) { setStatus(t("reportEmpty")); return; }
    copyText(text, t("reportCopied"));
  });


  // Laporan hasil bahasa manusia (bukan JSON mentah).
  function layoutReportText(r, fallbackName) {
    if (r == null) return t("exportDone") + (fallbackName ? ": " + fallbackName : "");
    if (typeof r === "string") return r;
    var lines = [t("exportDone")];
    var out = r.path || r.output || r.out_path || r.file || fallbackName;
    if (out) lines.push(out);
    if (r.width && r.height) lines.push(t("resultSize") + ": " + r.width + "x" + r.height);
    if (r.bytes != null) lines.push(t("sizeWord") + ": " + fmtSize(r.bytes));
    var files = r.files || r.outputs || [];
    var count = r.count != null ? r.count : files.length;
    if (count) lines.push(count + " " + t("filesWritten"));
    files.forEach(function (f) { lines.push(typeof f === "string" ? f : (f.path || f.output || "")); });
    if (r.warning) lines.push(r.warning);
    if (r.note) lines.push(r.note);
    if (r.message) lines.push(r.message);
    if (r.report) lines.push(r.report);
    return lines.filter(Boolean).join("\n");
  }
  function pathsFromTextarea(id) {
    return $(id).value.split("\n").map(function (p) { return p.trim(); }).filter(Boolean);
  }
  function updateTextareaCount(textareaId, countId) {
    $(countId).textContent = pathsFromTextarea(textareaId).length + " " + t("itemsCount");
  }
  function addPathsToTextarea(textareaId, paths, countId) {
    var existing = pathsFromTextarea(textareaId);
    paths.forEach(function (p) {
      if (p && existing.indexOf(p) < 0) existing.push(p);
    });
    $(textareaId).value = existing.join("\n");
    updateTextareaCount(textareaId, countId);
  }

  // ---- Gabung ----
  function renderCombine() {
    var list = $("combineList");
    list.innerHTML = "";
    $("combineEmpty").hidden = combinePaths.length > 0;
    combinePaths.forEach(function (path, i) {
      var li = document.createElement("li");
      var known = viewerItems.filter(function (it) { return it.path === path; })[0];
      if (known && known.thumb) {
        var im = document.createElement("img");
        im.className = "list-thumb";
        im.src = known.thumb; im.alt = "";
        li.appendChild(im);
      } else {
        var ph = document.createElement("span");
        ph.className = "list-thumb placeholder";
        ph.textContent = String(i + 1);
        li.appendChild(ph);
      }
      var span = document.createElement("span");
      span.className = "path-text";
      span.textContent = (i + 1) + ". " + baseName(path);
      span.title = path;
      li.appendChild(span);
      [["moveUp", -1], ["moveDown", 1], ["deleteOp", 0]].forEach(function (pair) {
        var btn = document.createElement("button");
        btn.type = "button";
        btn.textContent = t(pair[0]);
        btn.setAttribute("aria-label", t(pair[0]) + ": " + baseName(path));
        btn.addEventListener("click", function () {
          if (pair[1] === 0) {
            combinePaths.splice(i, 1);
          } else {
            var j = i + pair[1];
            if (j < 0 || j >= combinePaths.length) {
              setStatus(t("ready"), baseName(path));
              return;
            }
            var tmp = combinePaths[i];
            combinePaths[i] = combinePaths[j];
            combinePaths[j] = tmp;
          }
          renderCombine();
        });
        li.appendChild(btn);
      });
      list.appendChild(li);
    });
  }
  function addCombinePaths(paths) {
    paths.forEach(function (p) { if (p) combinePaths.push(p); });
    renderCombine();
  }
  function combineArgs() {
    return {
      paths: combinePaths.slice(),
      mode: $("combineMode").value,
      cols: Math.max(1, Number($("combineCols").value) || 1),
      gap: Math.max(0, Number($("combineGap").value) || 0),
      bg: $("combineBg").value,
      label: $("combineLabel").checked
    };
  }
  $("addCombineBtn").addEventListener("click", function () {
    var path = $("combinePath").value.trim();
    if (!path) { setStatus(t("needPath")); $("combinePath").focus(); return; }
    addCombinePaths([path]);
    $("combinePath").value = "";
    setStatus(t("addedToCombine"), path);
  });
  $("combinePath").addEventListener("keydown", function (e) {
    if (e.key === "Enter") $("addCombineBtn").click();
  });
  $("addViewerCombineBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addCombinePaths([path]);
    setStatus(t("addedToCombine"), path);
  });
  $("clearCombineBtn").addEventListener("click", function () {
    combinePaths = [];
    renderCombine();
    setStatus(t("ready"));
  });
  $("combinePreviewBtn").addEventListener("click", function () {
    if (!combinePaths.length) { setStatus(t("needCombine")); return; }
    setStatus(t("rendering"));
    invoke("combine_preview", combineArgs()).then(function (r) {
      if (r.proxy || r.data_url) {
        $("combinePreview").src = r.proxy || r.data_url;
        $("combinePreviewEmpty").hidden = true;
      }
      $("combineInfo").textContent =
        t("resultSize") + ": " + r.width + "x" + r.height +
        (r.warning ? "\n" + r.warning : "");
      setStatus(t("previewReady"), r.width + "x" + r.height +
        (r.warning ? " · " + r.warning : ""));
    }).catch(fail);
  });
  $("combineExportBtn").addEventListener("click", function () {
    if (!combinePaths.length) { setStatus(t("needCombine")); return; }
    if (!$("combineOut").value.trim()) {
      setStatus(t("needOutDir")); $("combineOut").focus(); return;
    }
    var args = combineArgs();
    args.outDir = $("combineOut").value.trim();
    args.fileName = $("combineName").value.trim() || "gabungan";
    args.format = $("combineFormat").value;
    args.quality = Number($("combineQuality").value) || 90;
    invoke("combine_export", args).then(function (r) {
      $("combineExportInfo").textContent = layoutReportText(r, args.fileName);
      pushRecent(args.outDir);
      setStatus(t("exportDone"), args.fileName);
    }).catch(fail);
  });

  // ---- Belah ----
  function splitArgs() {
    return {
      path: $("splitPath").value.trim(),
      rows: Math.max(1, Number($("splitRows").value) || 1),
      cols: Math.max(1, Number($("splitCols").value) || 1),
      gap: Math.max(0, Number($("splitGap").value) || 0),
      overlap: Math.max(0, Number($("splitOverlap").value) || 0)
    };
  }
  function drawSplitGrid(rows, cols, gap, overlap) {
    var canvas = $("splitOverlay"), im = $("splitPreview");
    var w = im.naturalWidth || 600, h = im.naturalHeight || 400;
    canvas.width = w; canvas.height = h;
    var ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = "#f5c518";
    ctx.lineWidth = Math.max(2, Math.round(w / 300));
    ctx.fillStyle = "#f5c518";
    ctx.font = "bold " + Math.max(14, Math.round(w / 28)) + "px sans-serif";
    // Jarak/tumpang dalam px gambar asli diskalakan ke pratinjau.
    var sx = splitSrcW ? w / splitSrcW : 1;
    var sy = splitSrcH ? h / splitSrcH : 1;
    var gapX = (gap || 0) * sx, gapY = (gap || 0) * sy;
    var ovX = (overlap || 0) * sx, ovY = (overlap || 0) * sy;
    var pitchX = w / cols, pitchY = h / rows;
    var n = 1;
    for (var r = 0; r < rows; r++) {
      for (var c = 0; c < cols; c++) {
        var x = c * pitchX + gapX / 2 - ovX / 2;
        var y = r * pitchY + gapY / 2 - ovY / 2;
        var tw = pitchX - gapX + ovX;
        var th = pitchY - gapY + ovY;
        ctx.strokeRect(x, y, tw, th);
        ctx.fillText(String(n), Math.max(0, x) + 8,
                     Math.max(0, y) + Math.max(20, Math.round(w / 24)));
        n++;
      }
    }
  }
  function redrawSplitGrid() {
    if ($("splitWrap").hidden) return;
    drawSplitGrid(Math.max(1, Number($("splitRows").value) || 1),
                  Math.max(1, Number($("splitCols").value) || 1),
                  Math.max(0, Number($("splitGap").value) || 0),
                  Math.max(0, Number($("splitOverlap").value) || 0));
  }
  function previewSplit() {
    var args = splitArgs();
    if (!args.path) { setStatus(t("needSplitPath")); $("splitPath").focus(); return; }
    setStatus(t("rendering"));
    invoke("split_preview", args).then(function (r) {
      if (r.proxy) {
        $("splitPreview").src = r.proxy;
        $("splitWrap").hidden = false;
        $("splitPreviewEmpty").hidden = true;
        splitSrcW = r.width || 0; splitSrcH = r.height || 0;
        $("splitPreview").onload = redrawSplitGrid;
        if ($("splitPreview").complete) redrawSplitGrid();
      }
      var pieces = r.pieces != null ? r.pieces : args.rows * args.cols;
      $("splitInfo").textContent =
        t("resultSize") + ": " + r.width + "x" + r.height + " · " +
        pieces + " " + t("piecesCount");
      setStatus(t("previewReady"), pieces + " " + t("piecesCount"));
    }).catch(fail);
  }
  $("splitPreviewBtn").addEventListener("click", previewSplit);
  ["splitRows", "splitCols", "splitGap", "splitOverlap"].forEach(function (id) {
    $(id).addEventListener("input", redrawSplitGrid);
    $(id).addEventListener("change", redrawSplitGrid);
  });
  $("splitUseCurrentBtn").addEventListener("click", function () {
    if (!doc || !doc.path) { setStatus(t("noCurrent")); return; }
    $("splitPath").value = doc.path;
    previewSplit();
  });
  $("splitExportBtn").addEventListener("click", function () {
    var args = splitArgs();
    if (!args.path) { setStatus(t("needSplitPath")); $("splitPath").focus(); return; }
    if (!$("splitOut").value.trim()) {
      setStatus(t("needOutDir")); $("splitOut").focus(); return;
    }
    args.outDir = $("splitOut").value.trim();
    args.baseName = $("splitBase").value.trim() || "belah";
    args.format = $("splitFormat").value;
    args.quality = Number($("splitQuality").value) || 90;
    invoke("split_export", args).then(function (r) {
      var files = (r && r.files) || [];
      var count = r && r.count != null ? r.count : files.length;
      $("splitResult").textContent = layoutReportText(r, args.baseName);
      pushRecent(args.outDir);
      setStatus(t("exportDone"), count + " " + t("filesWritten"));
    }).catch(fail);
  });


  // ---- Kolase ----
  $("collagePaths").addEventListener("input", function () {
    updateTextareaCount("collagePaths", "collageCount");
  });
  $("addViewerCollageBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addPathsToTextarea("collagePaths", [path], "collageCount");
    setStatus(t("addedToCollage"), path);
  });
  $("clearCollageBtn").addEventListener("click", function () {
    $("collagePaths").value = "";
    updateTextareaCount("collagePaths", "collageCount");
    setStatus(t("ready"));
  });
  function collageArgs() {
    return {
      paths: pathsFromTextarea("collagePaths"),
      cols: Math.max(1, Number($("collageCols").value) || 1),
      gap: Math.max(0, Number($("collageGap").value) || 0),
      background: $("collageBg").value,
      template: $("collageTemplate").value,
      texts: $("collageTexts").value.split("\n")
    };
  }
  function collagePreviewInvoke(args) {
    if (args.template && args.template !== "grid") {
      return invoke("collage_template_preview", {
        paths: args.paths, template: args.template, gap: args.gap,
        background: args.background, texts: args.texts
      });
    }
    return invoke("collage_preview", args);
  }
  $("collagePreviewBtn").addEventListener("click", function () {
    var args = collageArgs();
    if (!args.paths.length) {
      setStatus(t("needCollage")); $("collagePaths").focus(); return;
    }
    setStatus(t("rendering"));
    collagePreviewInvoke(args).then(function (r) {
      var src = r.proxy || r.data_url || r.dataUrl;
      if (src) $("collagePreview").src = src;
      $("collagePreviewInfo").textContent =
        t("resultSize") + ": " + r.width + "x" + r.height +
        (r.warning ? " · " + r.warning : "") + (r.note ? " · " + r.note : "");
      $("collageInfo").textContent = args.paths.length + " " + t("itemsCount");
      setStatus(t("previewReady"), r.width + "x" + r.height);
    }).catch(fail);
  });
  $("collageExportBtn").addEventListener("click", function () {
    var args = collageArgs();
    if (!args.paths.length) {
      setStatus(t("needCollage")); $("collagePaths").focus(); return;
    }
    if (!$("collageOut").value.trim()) {
      setStatus(t("needOutDir")); $("collageOut").focus(); return;
    }
    args.outDir = $("collageOut").value.trim();
    args.format = $("collageFormat").value;
    args.quality = Number($("collageQuality").value) || 90;
    setStatus(t("rendering"));
    var collageExportCall = args.template && args.template !== "grid"
      ? invoke("collage_template_export", {
          paths: args.paths, template: args.template, gap: args.gap,
          background: args.background, texts: args.texts,
          outDir: args.outDir, format: args.format, quality: args.quality
        })
      : invoke("collage_export", args);
    collageExportCall.then(function (r) {
      $("collageExportInfo").textContent = layoutReportText(r, "kolase");
      pushRecent(args.outDir);
      setStatus(t("exportDone"), args.outDir);
    }).catch(fail);
  });

  // ---- GIF ----
  $("gifPaths").addEventListener("input", function () {
    updateTextareaCount("gifPaths", "gifCount");
  });
  $("addViewerGifBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addPathsToTextarea("gifPaths", [path], "gifCount");
    setStatus(t("addedToGif"), path);
  });
  $("clearGifBtn").addEventListener("click", function () {
    $("gifPaths").value = "";
    updateTextareaCount("gifPaths", "gifCount");
    setStatus(t("ready"));
  });
  $("gifCreateBtn").addEventListener("click", function () {
    var paths = pathsFromTextarea("gifPaths");
    if (paths.length < 2) {
      setStatus(t("needGif")); $("gifPaths").focus(); return;
    }
    var delay = Number($("gifDelay").value);
    var maxWidth = Number($("gifMaxWidth").value);
    if (!delay || delay < 20 || isNaN(maxWidth) || maxWidth < 0) {
      setStatus(t("invalidNumber")); return;
    }
    if (!$("gifOut").value.trim()) {
      setStatus(t("needGifOut")); $("gifOut").focus(); return;
    }
    setStatus(t("rendering"));
    syncGifFramesFromTextarea();
    invoke("gif_create_frames", {
      frames: gifFrames.map(function (f) {
        return { path: f.path, delayMs: f.delayMs || null };
      }),
      outPath: $("gifOut").value.trim(),
      delayMs: Math.round(delay),
      maxWidth: Math.round(maxWidth),
      repeat: $("gifRepeat").checked
    }).then(function (r) {
      $("gifInfo").textContent = layoutReportText(r, $("gifOut").value.trim());
      var src = r && (r.proxy || r.data_url || r.dataUrl);
      if (src) {
        $("gifPreview").src = src;
        $("gifPreviewInfo").textContent = t("exportDone");
      }
      pushRecent($("gifOut").value.trim());
      setStatus(t("exportDone"), $("gifOut").value.trim());
    }).catch(fail);
  });

  // ---- Pemilih Warna ----
  var pickerCanvasCache = null;
  function pickerCanvas() {
    var im = $("pickerImg");
    if (!im.src || !im.naturalWidth) return null;
    if (pickerCanvasCache && pickerCanvasCache.src === im.src) return pickerCanvasCache;
    var c = document.createElement("canvas");
    c.width = im.naturalWidth; c.height = im.naturalHeight;
    c.getContext("2d").drawImage(im, 0, 0);
    pickerCanvasCache = { src: im.src, canvas: c };
    return pickerCanvasCache;
  }
  function rgbToHsl(r, g, b) {
    r /= 255; g /= 255; b /= 255;
    var max = Math.max(r, g, b), min = Math.min(r, g, b);
    var h = 0, s = 0, l = (max + min) / 2;
    if (max !== min) {
      var d = max - min;
      s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
      if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
      else if (max === g) h = (b - r) / d + 2;
      else h = (r - g) / d + 4;
      h *= 60;
    }
    return [Math.round(h), Math.round(s * 100), Math.round(l * 100)];
  }
  function colorHistory() {
    try { return JSON.parse(localStorage.getItem("rovira.colorHistory") || "[]"); }
    catch (e) { return []; }
  }
  function renderColorHistory() {
    var box = $("colorHistory");
    box.innerHTML = "";
    colorHistory().forEach(function (hex) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.style.background = hex;
      btn.title = hex;
      btn.setAttribute("aria-label", hex);
      btn.addEventListener("click", function () { copyText(hex); });
      box.appendChild(btn);
    });
  }
  function pickerPoint(e) {
    var im = $("pickerImg");
    var rect = im.getBoundingClientRect();
    if (!rect.width || !im.naturalWidth) return null;
    // object-fit contain: hitung kotak gambar yang benar-benar tampil.
    var scale = Math.min(rect.width / im.naturalWidth,
                         rect.height / im.naturalHeight);
    var dw = im.naturalWidth * scale, dh = im.naturalHeight * scale;
    var ox = rect.left + (rect.width - dw) / 2;
    var oy = rect.top + (rect.height - dh) / 2;
    var fx = (e.clientX - ox) / dw, fy = (e.clientY - oy) / dh;
    if (fx < 0 || fy < 0 || fx >= 1 || fy >= 1) return null;
    return {
      x: Math.floor(fx * im.naturalWidth),
      y: Math.floor(fy * im.naturalHeight),
      fx: fx, fy: fy
    };
  }
  function displayPicked(r, g, b, a, hex, exact) {
    hex = (hex || ("#" + [r, g, b].map(function (v) {
      return v.toString(16).padStart(2, "0");
    }).join(""))).toUpperCase();
    if (hex.charAt(0) !== "#") hex = "#" + hex;
    var hsl = rgbToHsl(r, g, b);
    picked = {
      hex: hex,
      rgb: "rgb(" + r + ", " + g + ", " + b + ")",
      hsl: "hsl(" + hsl[0] + ", " + hsl[1] + "%, " + hsl[2] + "%)",
      alpha: a
    };
    $("pickedHex").textContent = hex;
    $("pickedRgb").textContent = picked.rgb;
    $("pickedHsl").textContent = picked.hsl;
    $("pickedAlpha").textContent = a + " / 255";
    $("pickedSwatch").style.background = hex;
    var history = colorHistory().filter(function (h) { return h !== hex; });
    history.unshift(hex);
    try {
      localStorage.setItem("rovira.colorHistory", JSON.stringify(history.slice(0, 24)));
    } catch (err) {}
    renderColorHistory();
    setStatus(hex, picked.rgb + " · " + picked.hsl + " · " +
      t(exact ? "pickerExact" : "pickerFallback"));
  }
  function pickFromPreview(point) {
    var cache = pickerCanvas();
    if (!cache || !point) { setStatus(t("noImage")); return; }
    var d = cache.canvas.getContext("2d").getImageData(point.x, point.y, 1, 1).data;
    displayPicked(d[0], d[1], d[2], d[3], null, false);
  }
  $("pickerImg").addEventListener("click", function (e) {
    var point = pickerPoint(e);
    if (!point) { setStatus(t("noImage")); return; }
    var hasEdits = recipe.ops.some(function (op) { return op.enabled !== false; });
    if (pickerSource && pickerSource.path && !hasEdits) {
      // Piksel asli sesudah orientasi, bukan pratinjau terkompresi.
      var ox = Math.min(pickerSource.width - 1,
                        Math.floor(point.fx * pickerSource.width));
      var oy = Math.min(pickerSource.height - 1,
                        Math.floor(point.fy * pickerSource.height));
      invoke("pick_pixel", { path: pickerSource.path, x: ox, y: oy })
        .then(function (px) {
          displayPicked(px.r, px.g, px.b, px.a == null ? 255 : px.a, px.hex, true);
        })
        .catch(function () { pickFromPreview(point); });
    } else {
      pickFromPreview(point);
    }
  });
  $("pickerImg").addEventListener("pointermove", function (e) {
    var cache = pickerCanvas(), point = pickerPoint(e);
    var loupe = $("pickerLoupe");
    if (!cache || !point) { loupe.hidden = true; return; }
    loupe.hidden = false;
    var ctx = loupe.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.clearRect(0, 0, 150, 150);
    ctx.drawImage(cache.canvas, point.x - 7, point.y - 7, 15, 15, 0, 0, 150, 150);
    ctx.strokeStyle = "#f5c518";
    ctx.lineWidth = 2;
    ctx.strokeRect(70, 70, 10, 10);
  });
  $("pickerImg").addEventListener("pointerleave", function () {
    $("pickerLoupe").hidden = true;
  });
  $("pickerUseCurrentBtn").addEventListener("click", function () {
    if (!doc) { setStatus(t("noCurrent")); return; }
    pickerSource = doc.path
      ? { path: doc.path, width: doc.origW, height: doc.origH } : null;
    $("pickerImg").src = doc.currentPreview;
    $("pickerEmpty").hidden = true;
    pickerCanvasCache = null;
    setStatus(t("pickerHint"), doc.name);
  });
  $("pickerUseSelectedBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    if (doc && doc.path !== path && !confirmReplaceDoc()) return;
    if (!doc || doc.path !== path) openPath(path, { skipConfirm: true });
    setStatus(t("sentTo") + " " + t("picker"), path);
  });
  $("copyHexBtn").addEventListener("click", function () {
    if (!picked) { setStatus(t("noColor")); return; }
    copyText(picked.hex);
  });
  $("copyRgbBtn").addEventListener("click", function () {
    if (!picked) { setStatus(t("noColor")); return; }
    copyText(picked.rgb);
  });
  $("copyHslBtn").addEventListener("click", function () {
    if (!picked) { setStatus(t("noColor")); return; }
    copyText(picked.hsl);
  });
  $("clearColorHistoryBtn").addEventListener("click", function () {
    try { localStorage.removeItem("rovira.colorHistory"); } catch (e) {}
    renderColorHistory();
    setStatus(t("historyCleared"));
  });

  // ---- Keyboard ----
  document.addEventListener("keydown", function (e) {
    var tag = (e.target.tagName || "").toLowerCase();
    var typing = tag === "input" || tag === "textarea" || tag === "select" ||
      e.target.isContentEditable;
    // Kolom teks tidak dibajak: Ctrl+Z/Y dan pintasan lain tetap milik kolom.
    if (typing) {
      if (e.key === "Escape") {
        if (!$("settingsPanel").hidden) $("settingsPanel").hidden = true;
        else e.target.blur();
      }
      return;
    }
    var key = e.key.toLowerCase();
    if (e.altKey && ["1", "2", "3", "4", "5", "6", "7", "8"].indexOf(e.key) >= 0) {
      e.preventDefault();
      switchModule(["viewer", "editor", "batch", "combine", "collage",
                    "split", "gif", "picker"][Number(e.key) - 1]);
    } else if (e.ctrlKey && e.shiftKey && key === "o") {
      e.preventDefault();
      switchModule("viewer");
      $("viewerPath").focus();
      $("viewerPath").select();
    } else if (e.ctrlKey && key === "o") {
      e.preventDefault();
      switchModule("editor");
      $("editorPath").focus();
      $("editorPath").select();
    } else if (e.ctrlKey && e.shiftKey && key === "s") {
      e.preventDefault();
      switchModule("editor");
      $("projectPath").focus();
      $("projectPath").select();
    } else if (e.ctrlKey && key === "s") {
      e.preventDefault();
      switchModule("editor");
      if ($("projectPath").value.trim()) $("saveProjectBtn").click();
      else $("projectPath").focus();
    } else if (e.ctrlKey && key === "e") {
      e.preventDefault();
      switchModule("editor");
      $("exportBtn").click();
    } else if (e.ctrlKey && (key === "z" && !e.shiftKey)) {
      e.preventDefault(); $("undoBtn").click();
    } else if (e.ctrlKey && (key === "y" || (key === "z" && e.shiftKey))) {
      e.preventDefault(); $("redoBtn").click();
    } else if (e.ctrlKey && (e.key === "+" || e.key === "=")) {
      e.preventDefault(); zoomStep(1.25);
    } else if (e.ctrlKey && e.key === "-") {
      e.preventDefault(); zoomStep(1 / 1.25);
    } else if (e.ctrlKey && e.key === "0") {
      e.preventDefault(); fitZoom();
    } else if (e.ctrlKey && e.key === "1") {
      e.preventDefault(); $("zoom100Btn").click();
    } else if (e.key === " ") {
      spacePan = true;
      stage.classList.remove("brush");
    } else if (e.key === "Escape") {
      if (!$("settingsPanel").hidden) {
        $("settingsPanel").hidden = true;
      } else if (selectMode) {
        setSelectMode(selectMode);
      } else if (mode === "brush") {
        setBrushMode(false);
      }
    }
  });
  document.addEventListener("keyup", function (e) {
    if (e.key === " ") {
      spacePan = false;
      stage.classList.toggle("brush", mode === "brush");
    }
  });

  // ---- Mulai ----
  document.documentElement.setAttribute("data-theme",
    settings.theme === "light" ? "light" : "dark");
  $("themeSelect").value = settings.theme === "light" ? "light" : "dark";
  $("defaultOutDir").value = settings.defaultOutDir || "";
  applyLang();
  fillDefaultOut(false);
  renderRecent();
  renderRecipeList();
  renderCombine();
  renderColorHistory();
  renderFilmstrip();
  updateBatchCount();
  updateTextareaCount("collagePaths", "collageCount");
  updateTextareaCount("gifPaths", "gifCount");
  updateBatchRecipeSummary();
  refreshFormatHints();
  setStatus(t("ready"), "Dev 0.12.0");

  var lastPath = "";
  try { lastPath = localStorage.getItem("rovira.autosave.last") || ""; } catch (e) {}
  if (!lastPath) {
    // Cadangan format lama satu slot.
    try {
      var legacy = JSON.parse(localStorage.getItem("rovira.autosave") || "null");
      if (legacy && legacy.sourcePath) {
        lastPath = legacy.sourcePath;
        if (legacy.recipe && Array.isArray(legacy.recipe.ops) &&
            !loadAutosaveFor(lastPath)) {
          localStorage.setItem(autosaveKey(lastPath), JSON.stringify(legacy));
        }
      }
    } catch (e) {}
  }
  if (lastPath) {
    $("editorPath").value = lastPath;
    $("viewerPath").value = lastPath;
    openPath(lastPath, { skipConfirm: true }).then(function (ok) {
      if (ok !== false && recipe.ops.length) {
        setStatus(t("autosaveRestored"), lastPath);
      }
    });
  }
  invoke("app_info", {}).then(function (info) {
    if (info) statusRight.textContent = String(info);
  }).catch(function () {});

  // ---- Empat ruang kerja 0.4.0 ----
  document.querySelectorAll("[data-ws]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var ws = btn.getAttribute("data-ws");
      if (ws === "jelajah") switchModule("viewer");
      else if (ws === "edit") {
        var path = selectedPath();
        if (path && (!doc || doc.path !== path)) openInEditor(path);
        else switchModule("editor");
      } else if (ws === "massal") switchModule("batch");
      else switchModule(["combine", "split", "collage", "gif"].indexOf(currentModule) >= 0
        ? currentModule : "combine");
    });
  });
  $("topOpenBtn").addEventListener("click", function () {
    pickFileInto("editorPath", function (p) { openInEditor(p); });
  });
  $("topUndoBtn").addEventListener("click", function () { $("undoBtn").click(); });
  $("topRedoBtn").addEventListener("click", function () { $("redoBtn").click(); });
  $("topSaveBtn").addEventListener("click", function () {
    if (currentModule !== "editor") switchModule("editor");
    $("exportBtn").click();
  });
  // Rel alat Edit: panel kanan hanya alat aktif.
  function activateTool(tool) {
    document.querySelectorAll("[data-tool]").forEach(function (b) {
      b.classList.toggle("active", b.getAttribute("data-tool") === tool);
    });
    if (tool === "picker") { switchModule("picker"); return; }
    if (currentModule !== "editor") switchModule("editor");
    ["crop", "color", "effect", "object", "brush", "cutout"].forEach(function (g) {
      $("group-" + g).hidden = g !== tool;
    });
    if (tool === "brush") setBrushMode(true);
    else if (mode === "brush") setBrushMode(false);
    if (tool === "color" && doc) loadHistogram(true);
  }
  document.querySelectorAll("[data-tool]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      activateTool(btn.getAttribute("data-tool"));
    });
  });
  // Luruskan dan perbaiki otomatis.
  $("straighten").addEventListener("input", function () {
    $("straightenVal").textContent = this.value;
  });
  $("straightenBtn").addEventListener("click", function () {
    var angle = Number($("straighten").value);
    if (!angle) { setStatus(t("invalidNumber")); return; }
    pushOp({ type: "straighten", angle: angle });
  });
  $("autoEnhanceBtn").addEventListener("click", function () {
    pushOp({ type: "auto_enhance", amount: 80 });
  });
  // Cut Out manual poligon.
  var cutoutMode = false, cutoutPoints = [];
  function paintCutout() {
    $("cutoutCount").textContent = cutoutPoints.length + " " + t("cutoutPoints");
    $("cutoutModeBtn").setAttribute("aria-pressed", cutoutMode ? "true" : "false");
    var ctx = overlay.getContext("2d");
    ctx.clearRect(0, 0, overlay.width, overlay.height);
    if (!doc || !cutoutPoints.length) return;
    var sx = doc.viewW / doc.width, sy = doc.viewH / doc.height;
    ctx.strokeStyle = "#0f766e"; ctx.fillStyle = "#0f766e"; ctx.lineWidth = 2;
    ctx.beginPath();
    cutoutPoints.forEach(function (pt, i) {
      var x = pt[0] * sx, y = pt[1] * sy;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    if (cutoutPoints.length > 2) ctx.closePath();
    ctx.stroke();
    cutoutPoints.forEach(function (pt) {
      ctx.beginPath(); ctx.arc(pt[0] * sx, pt[1] * sy, 4, 0, Math.PI * 2); ctx.fill();
    });
  }
  $("cutoutModeBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    cutoutMode = !cutoutMode;
    if (cutoutMode && mode === "brush") setBrushMode(false);
    setStatus(cutoutMode ? t("cutoutHint") : t("ready"));
    paintCutout();
  });
  $("cutoutClearBtn").addEventListener("click", function () {
    cutoutPoints = []; paintCutout();
  });
  $("cutoutApplyBtn").addEventListener("click", function () {
    if (cutoutPoints.length < 3) { setStatus(t("cutoutNeed")); return; }
    pushOp({ type: "cut_out", points: cutoutPoints.slice() });
    cutoutPoints = []; cutoutMode = false; paintCutout();
  });
  stage.addEventListener("pointerdown", function (e) {
    if (!cutoutMode || !doc) return;
    var p = toImageCoords(e);
    cutoutPoints.push([p.x, p.y]);
    paintCutout();
  }, true);
  // Rating dan tanda lokal per path.
  function loadMarks() {
    try { return JSON.parse(localStorage.getItem("rovira.marks") || "{}"); }
    catch (e) { return {}; }
  }
  function saveMarks(m) {
    try { localStorage.setItem("rovira.marks", JSON.stringify(m)); return true; }
    catch (e) {
      setStatus("Rating/tanda gagal disimpan / Rating or mark could not be saved", String(e));
      return false;
    }
  }
  function paintRating() {
    var path = selectedPath();
    var mark = path ? (loadMarks()[path] || {}) : {};
    var box = $("ratingStars");
    box.innerHTML = "";
    for (var i = 1; i <= 5; i++) {
      (function (star) {
        var b = document.createElement("button");
        b.type = "button";
        b.className = "star" + (mark.rating >= star ? " on" : "");
        b.textContent = "★";
        b.setAttribute("aria-label", t("rating") + " " + star);
        b.addEventListener("click", function () {
          var p2 = selectedPath(); if (!p2) { setStatus(t("needSelection")); return; }
          var marks = loadMarks();
          marks[p2] = marks[p2] || {};
          marks[p2].rating = marks[p2].rating === star ? 0 : star;
          saveMarks(marks); paintRating();
        });
        box.appendChild(b);
      })(i);
    }
    $("flagBtn").setAttribute("aria-pressed", mark.flag ? "true" : "false");
  }
  $("flagBtn").addEventListener("click", function () {
    var path = selectedPath(); if (!path) { setStatus(t("needSelection")); return; }
    var marks = loadMarks();
    marks[path] = marks[path] || {};
    marks[path].flag = !marks[path].flag;
    saveMarks(marks); paintRating();
  });
  $("fullscreenBtn").addEventListener("click", function () {
    var el = $("viewerPreview");
    if (!el.getAttribute("src")) { setStatus(t("needSelection")); return; }
    if (el.requestFullscreen) el.requestFullscreen();
  });
  var origSelect = selectViewerItem;
  selectViewerItem = function (index, announce) {
    origSelect(index, announce);
    paintRating();
  };
  paintRating();
  // Pohon folder Kelola.
  var currentDir = "", parentDir = "";
  function folderButton(entry) {
    var b = document.createElement("button");
    b.type = "button"; b.className = "folder-item";
    b.textContent = entry.name;
    b.title = entry.path;
    if (entry.path === currentDir) b.classList.add("active");
    b.addEventListener("click", function () {
      $("viewerPath").value = entry.path;
      loadDirs(entry.path);
      scanFolder(entry.path);
    });
    return b;
  }
  function loadDirs(path) {
    invoke("list_dirs", { path: path || "" }).then(function (r) {
      currentDir = r.path; parentDir = r.parent || "";
      $("currentFolder").textContent = r.path;
      var quick = $("quickFolders"); quick.innerHTML = "";
      (r.quick || []).forEach(function (e) { quick.appendChild(folderButton(e)); });
      var sub = $("subFolders"); sub.innerHTML = "";
      (r.dirs || []).forEach(function (e) { sub.appendChild(folderButton(e)); });
    }).catch(function () {});
  }
  $("parentFolderBtn").addEventListener("click", function () {
    if (!parentDir) return;
    $("viewerPath").value = parentDir;
    loadDirs(parentDir);
    scanFolder(parentDir);
  });
  loadDirs("");
  // Preset Massal tersimpan lokal.
  function loadCustomPresets() {
    try { return JSON.parse(localStorage.getItem("rovira.presets") || "{}"); }
    catch (e) { return {}; }
  }
  function refreshPresetOptions() {
    var sel = $("batchPreset");
    sel.querySelectorAll("option[data-custom]").forEach(function (o) { o.remove(); });
    Object.keys(loadCustomPresets()).forEach(function (name) {
      var o = document.createElement("option");
      o.value = "custom:" + name; o.textContent = name;
      o.setAttribute("data-custom", "1");
      sel.appendChild(o);
    });
  }
  $("savePresetBtn").addEventListener("click", function () {
    var name = $("presetName").value.trim();
    if (!name) { setStatus(t("presetNeedName")); return; }
    var all = loadCustomPresets();
    all[name] = {
      resize: $("stepResize").checked, format: $("stepFormat").checked,
      rename: $("stepRename").checked, watermark: $("stepWatermark").checked,
      maxSide: Number($("resizeMaxSide").value) || 1920,
      formatValue: $("batchFormat").value,
      quality: Number($("batchQuality").value) || 85,
      renamePattern: $("renamePattern").value,
      watermarkText: $("watermarkText").value,
      watermarkPosition: $("watermarkPosition").value,
      watermarkScale: $("watermarkScale").value,
      batchFilter: $("batchFilter").value,
      batchFrame: $("batchFrame").value,
      workers: $("batchWorkers").value
    };
    try { localStorage.setItem("rovira.presets", JSON.stringify(all)); } catch (e) {}
    refreshPresetOptions();
    $("batchPreset").value = "custom:" + name;
    setStatus(t("presetSaved"), name);
  });
  $("deletePresetBtn").addEventListener("click", function () {
    var v = $("batchPreset").value;
    if (v.indexOf("custom:") !== 0) { setStatus(t("presetNeedName")); return; }
    var all = loadCustomPresets();
    delete all[v.slice(7)];
    try { localStorage.setItem("rovira.presets", JSON.stringify(all)); } catch (e) {}
    refreshPresetOptions();
    setStatus(t("presetDeleted"));
  });
  var origApplyPreset = $("applyPresetBtn").onclick;
  $("applyPresetBtn").addEventListener("click", function () {
    var v = $("batchPreset").value;
    if (v.indexOf("custom:") !== 0) return;
    var p = loadCustomPresets()[v.slice(7)];
    if (!p) return;
    $("stepResize").checked = !!p.resize;
    $("stepFormat").checked = !!p.format;
    $("stepRename").checked = !!p.rename;
    $("stepWatermark").checked = !!p.watermark;
    $("resizeMaxSide").value = p.maxSide;
    $("batchFormat").value = p.formatValue;
    $("batchQuality").value = p.quality;
    if (p.renamePattern) $("renamePattern").value = p.renamePattern;
    if (p.watermarkText) $("watermarkText").value = p.watermarkText;
    if (p.watermarkPosition) $("watermarkPosition").value = p.watermarkPosition;
    if (p.watermarkScale) $("watermarkScale").value = p.watermarkScale;
    if (p.batchFilter != null) $("batchFilter").value = p.batchFilter;
    if (p.batchFrame != null) $("batchFrame").value = p.batchFrame;
    if (p.workers != null) $("batchWorkers").value = p.workers;
    refreshFormatHints(); updateBatchRecipeSummary();
    setStatus(t("presetApplied"), v.slice(7));
  });
  refreshPresetOptions();
  // Filmstrip bisa disembunyikan.
  $("filmstripToggle").addEventListener("click", function () {
    var strip = $("filmstrip");
    strip.hidden = !strip.hidden;
    this.setAttribute("aria-expanded", strip.hidden ? "false" : "true");
  });


  // ---- 0.5-0.10: menu konteks, font, filter, retouch, cetak,
  // tangkap layar, cache, Explorer, daftar visual ----

  function hideContextMenu() { $("contextMenu").hidden = true; }
  function showContextMenu(x, y, items) {
    var menu = $("contextMenu");
    menu.innerHTML = "";
    items.forEach(function (item) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.setAttribute("role", "menuitem");
      btn.textContent = item.label;
      btn.addEventListener("click", function () {
        hideContextMenu();
        item.action();
      });
      menu.appendChild(btn);
    });
    menu.hidden = false;
    menu.style.left = Math.min(x, window.innerWidth - 230) + "px";
    menu.style.top = Math.min(y, window.innerHeight - items.length * 38 - 16) + "px";
  }
  document.addEventListener("click", function (e) {
    if (!$("contextMenu").contains(e.target)) hideContextMenu();
  });
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") hideContextMenu();
  });
  function viewerMenuItems(item) {
    return [
      { label: t("ctxOpenEditor"), action: function () { openInEditor(item.path); } },
      { label: t("ctxAddBatch"), action: function () {
          addBatchPaths([item.path]); setStatus(t("addedToBatch"), item.name); } },
      { label: t("ctxAddCollage"), action: function () {
          addPathsToTextarea("collagePaths", [item.path], "collageCount");
          renderPathList("collageList", pathsFromTextarea("collagePaths"));
          setStatus(t("addedToCollage"), item.name); } },
      { label: t("ctxAddGif"), action: function () {
          addPathsToTextarea("gifPaths", [item.path], "gifCount");
          syncGifFramesFromTextarea();
          setStatus(t("addedToGif"), item.name); } },
      { label: t("ctxAddCombine"), action: function () {
          addCombinePaths([item.path]); setStatus(t("addedToCombine"), item.name); } },
      { label: t("ctxPrint"), action: function () { printPath(item.path); } },
      { label: t("ctxFullscreen"), action: function () { $("fullscreenBtn").click(); } },
      { label: t("ctxCopyPath"), action: function () { copyText(item.path); } }
    ];
  }
  stage.addEventListener("contextmenu", function (e) {
    e.preventDefault();
    if (!doc) { setStatus(t("noImage")); return; }
    showContextMenu(e.clientX, e.clientY, [
      { label: t("ctxExport"), action: function () { doExport(); } },
      { label: t("ctxPrint"), action: function () { printCurrent(); } },
      { label: t("ctxFit"), action: function () { fitZoom(); } },
      { label: t("detail"), action: function () { $("detailBtn").click(); } },
      { label: t("ctxReset"), action: function () { $("resetBtn").click(); } },
      { label: t("ctxCopyPath"), action: function () {
          if (doc.path) copyText(doc.path); else setStatus(t("noCurrent")); } }
    ]);
  });

  // Daftar visual nama berkas (path teks tersembunyi).
  function renderPathList(listId, paths) {
    var list = $(listId);
    if (!list) return;
    list.innerHTML = "";
    paths.forEach(function (path, i) {
      var li = document.createElement("li");
      var known = viewerItems.filter(function (it) { return it.path === path; })[0];
      if (known && known.thumb) {
        var im = document.createElement("img");
        im.className = "list-thumb"; im.src = known.thumb; im.alt = "";
        li.appendChild(im);
      }
      var span = document.createElement("span");
      span.className = "path-text";
      span.textContent = (i + 1) + ". " + baseName(path);
      span.title = settings.showPaths ? path : baseName(path);
      li.appendChild(span);
      list.appendChild(li);
    });
  }
  function refreshVisualLists() {
    renderPathList("batchFileList", batchPathsList());
    renderPathList("collageList", pathsFromTextarea("collagePaths"));
  }
  ["batchPaths", "collagePaths"].forEach(function (id) {
    $(id).addEventListener("input", refreshVisualLists);
  });
  var origAddBatchPaths = addBatchPaths;
  addBatchPaths = function (paths) {
    origAddBatchPaths(paths);
    refreshVisualLists();
  };
  var origAddPathsToTextarea = addPathsToTextarea;
  addPathsToTextarea = function (textareaId, paths, countId) {
    origAddPathsToTextarea(textareaId, paths, countId);
    refreshVisualLists();
    if (textareaId === "gifPaths") syncGifFramesFromTextarea();
  };
  $("clearBatchBtn").addEventListener("click", refreshVisualLists);
  $("clearCollageBtn").addEventListener("click", refreshVisualLists);

  // Font sistem ke pilihan teks dan watermark.
  function loadFonts() {
    invoke("list_fonts", {}).then(function (fonts) {
      var families = [];
      (fonts || []).forEach(function (f) {
        if (families.indexOf(f.family) < 0) families.push(f.family);
      });
      ["objFont", "watermarkFont"].forEach(function (id) {
        var sel = $(id);
        var keep = sel.value;
        sel.innerHTML = "";
        var def = document.createElement("option");
        def.value = "";
        def.textContent = t("fontDefault");
        sel.appendChild(def);
        families.forEach(function (family) {
          var opt = document.createElement("option");
          opt.value = family;
          opt.textContent = family;
          sel.appendChild(opt);
        });
        sel.value = keep;
      });
      $("fontNote").textContent = families.length
        ? families.length + " " + t("fontCount")
        : t("fontFallback");
    }).catch(function () {
      $("fontNote").textContent = t("fontFallback");
    });
  }

  // Preset filter: daftar untuk Batch + pratinjau thumbnail Editor.
  function loadFilterList() {
    invoke("filter_list", {}).then(function (filters) {
      var sel = $("batchFilter");
      var keep = sel.value;
      sel.innerHTML = "";
      var none = document.createElement("option");
      none.value = "";
      none.textContent = t("noFilter");
      sel.appendChild(none);
      (filters || []).forEach(function (f) {
        var opt = document.createElement("option");
        opt.value = f.id;
        opt.textContent = lang === "en" ? f.name_en : f.name_id;
        sel.appendChild(opt);
      });
      sel.value = keep;
    }).catch(function () {});
  }
  $("filterPreviewBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    setStatus(t("filterLoading"));
    invoke("filter_previews", {
      recipe: activeRecipe(),
      amount: Number($("effectAmount").value) || 80
    }).then(function (previews) {
      var grid = $("filterGrid");
      grid.innerHTML = "";
      (previews || []).forEach(function (preview) {
        var btn = document.createElement("button");
        btn.type = "button";
        var im = document.createElement("img");
        im.src = preview.thumb; im.alt = "";
        var span = document.createElement("span");
        span.textContent = lang === "en" ? preview.name_en : preview.name_id;
        btn.appendChild(im);
        btn.appendChild(span);
        btn.addEventListener("click", function () {
          var amount = Number($("effectAmount").value) || 80;
          commit(function (r) {
            var existing = r.ops.filter(function (o) { return o.type === "filter"; }).pop();
            if (existing) {
              existing.preset = preview.id;
              existing.amount = amount;
              existing.enabled = true;
            } else {
              r.ops.push({ type: "filter", preset: preview.id,
                           amount: amount, enabled: true });
            }
          });
        });
        grid.appendChild(btn);
      });
      setStatus(t("previewReady"), (previews || []).length + " filter");
    }).catch(fail);
  });

  // Level dan kurva.
  [["levelBlack", "levelBlackVal"], ["levelWhite", "levelWhiteVal"],
   ["levelGamma", "levelGammaVal"], ["curveShadow", "curveShadowVal"],
   ["curveMid", "curveMidVal"], ["curveHigh", "curveHighVal"]
  ].forEach(function (pair) {
    $(pair[0]).addEventListener("input", function () {
      $(pair[1]).textContent = this.value;
    });
  });
  $("levelsBtn").addEventListener("click", function () {
    pushOp({
      type: "levels",
      black: Math.round(Number($("levelBlack").value) || 0),
      white: Math.round(Number($("levelWhite").value) || 255),
      gamma: Number($("levelGamma").value) || 1,
      out_black: 0, out_white: 255
    });
  });
  $("curvesBtn").addEventListener("click", function () {
    var clamp = function (v) { return Math.max(0, Math.min(255, v)); };
    pushOp({
      type: "curves",
      points: [
        [0, 0],
        [64, clamp(64 + Number($("curveShadow").value || 0))],
        [128, clamp(128 + Number($("curveMid").value || 0))],
        [192, clamp(192 + Number($("curveHigh").value || 0))],
        [255, 255]
      ]
    });
  });

  // Stiker dan frame.
  $("addStickerBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var size = Number($("stickerSize").value);
    if (!size || size < 16) { setStatus(t("invalidNumber")); return; }
    pushOp({
      type: "sticker", kind: $("stickerKind").value,
      x: Math.round(doc.width * Number($("objX").value || 50) / 100),
      y: Math.round(doc.height * Number($("objY").value || 50) / 100),
      size: Math.round(size), color: hexToRgb($("objColor").value),
      opacity: (Number($("objOpacity").value) || 100) / 100,
      rotation: Number($("stickerRotation").value) || 0
    });
  });
  $("addFrameBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var size = Number($("frameSize").value);
    if (!size || size < 2) { setStatus(t("invalidNumber")); return; }
    pushOp({
      type: "frame", kind: $("frameKind").value,
      size: Math.round(size), color: hexToRgb($("objColor").value),
      opacity: (Number($("objOpacity").value) || 100) / 100
    });
  });

  // Mode retouch.
  function setRetouchMode(next) {
    mode = mode === next ? "pan" : next;
    if (mode !== "clone") cloneSource = null;
    $("brushToggle").setAttribute("aria-pressed", "false");
    [["cloneToggle", "clone"], ["healingToggle", "healing"],
     ["redEyeToggle", "redeye"]].forEach(function (pair) {
      $(pair[0]).setAttribute("aria-pressed", mode === pair[1] ? "true" : "false");
    });
    stage.classList.toggle("brush", mode !== "pan");
    if (!doc) setStatus(t("noImage"));
    else if (mode === "clone") setStatus(t("cloneOn"));
    else if (mode === "healing") setStatus(t("healingOn"));
    else if (mode === "redeye") setStatus(t("redEyeOn"));
    else setStatus(t("ready"));
  }
  $("cloneToggle").addEventListener("click", function () { setRetouchMode("clone"); });
  $("healingToggle").addEventListener("click", function () { setRetouchMode("healing"); });
  $("redEyeToggle").addEventListener("click", function () { setRetouchMode("redeye"); });

  // Watermark logo Batch.
  $("watermarkLogoBrowseBtn").addEventListener("click", function () {
    pickFileInto("watermarkLogoPath", function (p) {
      $("watermarkLogoName").textContent = baseName(p);
      $("stepWatermark").checked = true;
      updateBatchRecipeSummary();
    });
  });
  $("watermarkLogoClearBtn").addEventListener("click", function () {
    $("watermarkLogoPath").value = "";
    $("watermarkLogoName").textContent = "";
    setStatus(t("ready"));
  });

  // GIF: model frame dengan urutan dan durasi per frame.
  var gifFrames = [];
  function syncGifFramesFromTextarea() {
    var paths = pathsFromTextarea("gifPaths");
    var byPath = {};
    gifFrames.forEach(function (f) { byPath[f.path] = f; });
    gifFrames = paths.map(function (path) {
      return byPath[path] || { path: path, delayMs: null };
    });
    renderGifFrames();
  }
  function syncGifTextareaFromFrames() {
    $("gifPaths").value = gifFrames.map(function (f) { return f.path; }).join("\n");
    updateTextareaCount("gifPaths", "gifCount");
  }
  function renderGifFrames() {
    var list = $("gifFrameList");
    list.innerHTML = "";
    gifFrames.forEach(function (frame, i) {
      var li = document.createElement("li");
      var known = viewerItems.filter(function (it) { return it.path === frame.path; })[0];
      if (known && known.thumb) {
        var im = document.createElement("img");
        im.className = "list-thumb"; im.src = known.thumb; im.alt = "";
        li.appendChild(im);
      }
      var span = document.createElement("span");
      span.className = "path-text";
      span.textContent = (i + 1) + ". " + baseName(frame.path);
      span.title = settings.showPaths ? frame.path : baseName(frame.path);
      li.appendChild(span);
      var delay = document.createElement("input");
      delay.type = "number";
      delay.className = "gif-delay-input";
      delay.min = "20"; delay.max = "10000";
      delay.placeholder = $("gifDelay").value;
      delay.value = frame.delayMs || "";
      delay.setAttribute("aria-label", t("gifDelayFrame") + " " + (i + 1));
      delay.addEventListener("change", function () {
        frame.delayMs = delay.value ? Math.round(Number(delay.value)) : null;
      });
      li.appendChild(delay);
      [[t("moveUp"), -1], [t("moveDown"), 1], [t("duplicate"), 2],
       [t("deleteOp"), 0]].forEach(function (pair) {
        var btn = document.createElement("button");
        btn.type = "button";
        btn.textContent = pair[0];
        btn.addEventListener("click", function () {
          if (pair[1] === 0) gifFrames.splice(i, 1);
          else if (pair[1] === 2) {
            gifFrames.splice(i + 1, 0, { path: frame.path, delayMs: frame.delayMs });
          } else {
            var j = i + pair[1];
            if (j < 0 || j >= gifFrames.length) return;
            var tmp = gifFrames[i];
            gifFrames[i] = gifFrames[j];
            gifFrames[j] = tmp;
          }
          syncGifTextareaFromFrames();
          renderGifFrames();
        });
        li.appendChild(btn);
      });
      list.appendChild(li);
    });
  }
  $("gifPaths").addEventListener("input", syncGifFramesFromTextarea);
  $("clearGifBtn").addEventListener("click", function () {
    gifFrames = [];
    renderGifFrames();
  });
  $("gifDelay").addEventListener("change", renderGifFrames);

  // Cetak lewat dialog sistem WebView2, gambar resolusi penuh.
  function printCurrent() {
    if (!needDoc()) return;
    setStatus(t("printPreparing"));
    invoke("print_data_url", { recipe: activeRecipe() }).then(function (dataUrl) {
      var area = $("printArea");
      area.innerHTML = "";
      var im = document.createElement("img");
      im.src = dataUrl;
      im.alt = doc.name;
      area.appendChild(im);
      area.hidden = false;
      var done = function () { area.hidden = true; area.innerHTML = ""; };
      im.onload = function () {
        window.print();
        setTimeout(done, 500);
        setStatus(t("ready"), doc.name);
      };
      if (im.complete && im.naturalWidth) im.onload();
    }).catch(fail);
  }
  function printPath(path) {
    if (!path) { setStatus(t("needSelection")); return; }
    if (doc && doc.path === path) { printCurrent(); return; }
    if (!confirmReplaceDoc()) return;
    switchModule("editor");
    openPath(path, { skipConfirm: true }).then(function () { printCurrent(); });
  }
  $("printBtn").addEventListener("click", printCurrent);
  $("printBtnTop").addEventListener("click", function () {
    if (doc) printCurrent();
    else printPath(requireSelected());
  });
  $("viewerPrintBtn").addEventListener("click", function () {
    printPath(requireSelected());
  });
  document.addEventListener("keydown", function (e) {
    var tag = (e.target.tagName || "").toLowerCase();
    if (tag === "input" || tag === "textarea" || tag === "select") return;
    if (e.ctrlKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      printCurrent();
    }
  });

  // Tangkap layar: konfirmasi eksplisit dulu.
  function doCapture() {
    if (!window.confirm(t("captureConfirm"))) {
      setStatus(t("dialogCancelled"));
      return;
    }
    if (!confirmReplaceDoc()) return;
    var mode = $("captureMode").value;
    setStatus(t("rendering"));
    invoke("capture_screen", {
      mode: mode,
      x: Math.round(Number($("captureX").value) || 0),
      y: Math.round(Number($("captureY").value) || 0),
      width: Math.round(Number($("captureW").value) || 0),
      height: Math.round(Number($("captureH").value) || 0),
      delayMs: Math.round((Number($("captureDelay").value) || 0) * 1000)
    }).then(function (r) {
      return invoke("open_bytes", {
        name: "tangkapan-layar.png",
        base64Data: r.base64_png
      }).then(function (opened) {
        switchModule("editor");
        return openResult(opened, { path: "" }).then(function () {
          fitZoom();
          setStatus(t("captureDone"), r.width + "x" + r.height);
        });
      });
    }).catch(fail);
  }
  $("captureBtn").addEventListener("click", doCapture);
  $("captureBtnTop").addEventListener("click", function () {
    $("settingsPanel").hidden = false;
    $("captureMode").focus();
    setStatus(t("captureHint"));
  });

  // Pengaturan: path lanjutan, cache, Explorer.
  function applyShowPaths() {
    document.body.classList.toggle("show-paths", !!settings.showPaths);
    $("showPaths").checked = !!settings.showPaths;
    renderViewerMeta(selectedItem());
    refreshVisualLists();
    renderGifFrames();
  }
  $("showPaths").addEventListener("change", function () {
    settings.showPaths = this.checked;
    applyShowPaths();
    saveSettings();
    setStatus(t("settingsSaved"));
  });
  function refreshCacheStats() {
    invoke("thumb_cache_stats", {}).then(function (stats) {
      $("cacheStats").textContent =
        stats.files + " " + t("cacheInfo") + " · " + fmtSize(stats.bytes) +
        " / " + fmtSize(stats.max_bytes) +
        (settings.showPaths ? " · " + stats.dir : "");
    }).catch(fail);
  }
  $("cacheStatsBtn").addEventListener("click", refreshCacheStats);
  $("cacheClearBtn").addEventListener("click", function () {
    invoke("clear_thumb_cache", {}).then(function () {
      viewerItems.forEach(function (item) { item.thumb = null; });
      paintViewerWindow();
      renderFilmstrip();
      refreshCacheStats();
      setStatus(t("cacheCleared"));
    }).catch(fail);
  });
  function refreshExplorer() {
    invoke("explorer_status", {}).then(function (status) {
      $("explorerContext").checked = !!status.context_menu;
      $("explorerAssoc").checked = !!status.file_assoc;
      $("explorerContext").disabled = !status.supported;
      $("explorerAssoc").disabled = !status.supported;
      $("explorerNote").textContent = status.note || "";
    }).catch(function () {});
  }
  function saveExplorer() {
    invoke("set_explorer_integration", {
      contextMenu: $("explorerContext").checked,
      fileAssoc: $("explorerAssoc").checked
    }).then(function (status) {
      $("explorerNote").textContent = status.note || "";
      setStatus(t("explorerSaved"));
    }).catch(function (e) {
      fail(e);
      refreshExplorer();
    });
  }
  $("explorerContext").addEventListener("change", saveExplorer);
  $("explorerAssoc").addEventListener("change", saveExplorer);
  $("settingsBtn").addEventListener("click", function () {
    if (!$("settingsPanel").hidden) {
      refreshCacheStats();
      refreshExplorer();
    }
  });

  // Bahasa berganti: label dinamis ikut.
  var origApplyLang = applyLang;
  applyLang = function () {
    origApplyLang();
    loadFilterList();
    refreshVisualLists();
    renderGifFrames();
    paintViewerWindow();
  };


  // Mode Lihat Besar A: panel tertutup bawaan, tanpa panel B,
  // rating/tanda aksi, Edit/Massal aksi pada commit ini.
  var largeOpen = false, largeGeneration = 0, largeZoomPct = 100;
  var largeSavedScroll = 0, largePanX = 0, largePanY = 0, largeDrag = null;
  function largeItem() { return selectedItem(); }
  function largePaintStatus(item, extra) {
    var pos = viewerItems.length ? (selectedIndex + 1) + " / " + viewerItems.length : "0 / 0";
    $("largePosition").textContent = pos;
    $("largeZoomLabel").textContent = largeZoomPct + "%";
    $("largeZoom").value = String(largeZoomPct);
    if (!item) { $("largeStatus").textContent = pos; return; }
    $("largeTitle").textContent = item.name;
    $("largeStatus").textContent = [item.name,
      item.width && item.height ? item.width + " × " + item.height : "",
      fmtSize(item.size), fmtDate(item.modified), extra || item.error || ""]
      .filter(Boolean).join(" · ");
    $("largeInfo").textContent = [item.name,
      item.width && item.height ? item.width + " × " + item.height : "",
      fmtSize(item.size), fmtDate(item.modified), item.format || ""]
      .filter(Boolean).join("\n");
  }
  function largeLoad(mode) {
    var item = largeItem(); if (!item) return;
    var gen = ++largeGeneration;
    largePaintStatus(item, "Memuat… / Loading…");
    $("largeError").hidden = true;
    var tileSize = 512;
    var tileX = Math.max(0, Math.floor((item.width || tileSize) / 2 - tileSize / 2 + largePanX));
    var tileY = Math.max(0, Math.floor((item.height || tileSize) / 2 - tileSize / 2 + largePanY));
    invoke("viewer_large_preview", {
      path: item.path, maxSide: 2048, zoomMode: mode, generation: gen,
      tileX: tileX, tileY: tileY, tileSize: tileSize
    }).then(function (r) {
      if (!largeOpen || gen !== largeGeneration || r.generation !== gen) return;
      $("largeImg").src = r.dataUrl;
      $("largeImg").style.transform = "scale(" + (largeZoomPct / 100) + ")";
      item.width = r.originalWidth; item.height = r.originalHeight; item.format = r.format;
      largePaintStatus(item);
    }).catch(function (e) {
      if (!largeOpen || gen !== largeGeneration) return;
      $("largeImg").removeAttribute("src");
      $("largeError").hidden = false;
      $("largeError").textContent = String(e);
      largePaintStatus(item, String(e));
    });
  }
  function largeGo(index) {
    if (!viewerItems.length) return;
    selectViewerItem(Math.max(0, Math.min(viewerItems.length - 1, index)), false);
    largePanX = 0; largePanY = 0;
    largeLoad(largeZoomPct >= 100 ? "actual" : "fit");
  }
  function openLargeViewer() {
    if (!selectedItem()) { setStatus(t("needSelection")); return; }
    largeSavedScroll = $("viewerGrid").scrollTop;
    largeOpen = true; largeZoomPct = 100; largePanX = 0; largePanY = 0;
    $("largeViewer").hidden = false;
    largeLoad("fit");
    $("largeCanvas").focus();
  }
  function closeLargeViewer() {
    largeOpen = false; largeGeneration++;
    if (document.fullscreenElement) document.exitFullscreen();
    $("largeViewer").hidden = true;
    $("viewerGrid").scrollTop = largeSavedScroll;
    paintViewerWindow();
    $("viewerGrid").focus();
  }
  function largeSetZoom(pct, mode) {
    largeZoomPct = Math.max(10, Math.min(200, pct));
    largeLoad(mode || (largeZoomPct >= 100 ? "actual" : "fit"));
  }
  $("largeOpenBtn").addEventListener("click", openLargeViewer);
  $("largeBackBtn").addEventListener("click", closeLargeViewer);
  $("largePrevBtn").addEventListener("click", function () { largeGo(selectedIndex - 1); });
  $("largeNextBtn").addEventListener("click", function () { largeGo(selectedIndex + 1); });
  $("largeFitBtn").addEventListener("click", function () { largeSetZoom(100, "fit"); });
  $("largeActualBtn").addEventListener("click", function () { largeSetZoom(100, "actual"); });
  $("largeZoom").addEventListener("input", function () { largeSetZoom(Number(this.value)); });
  $("largeInfoBtn").addEventListener("click", function () {
    var box = $("largeInfo"); box.hidden = !box.hidden;
    this.setAttribute("aria-expanded", box.hidden ? "false" : "true");
  });
  $("largeFullscreenBtn").addEventListener("click", function () {
    var el = $("largeViewer");
    if (document.fullscreenElement) document.exitFullscreen();
    else if (el.requestFullscreen) el.requestFullscreen();
  });
  $("largeCanvas").addEventListener("pointerdown", function (e) {
    largeDrag = { x: e.clientX, y: e.clientY, panX: largePanX, panY: largePanY };
  });
  $("largeCanvas").addEventListener("pointermove", function (e) {
    if (!largeDrag) return;
    largePanX = largeDrag.panX + (largeDrag.x - e.clientX);
    largePanY = largeDrag.panY + (largeDrag.y - e.clientY);
  });
  $("largeCanvas").addEventListener("pointerup", function () {
    if (!largeDrag) return; largeDrag = null;
    if (largeZoomPct >= 100) largeLoad("actual");
  });
  var largeHideTimer = null;
  $("largeViewer").addEventListener("pointermove", function () {
    this.classList.remove("bars-hidden");
    clearTimeout(largeHideTimer);
    var el = this;
    largeHideTimer = setTimeout(function () {
      if (document.fullscreenElement) el.classList.add("bars-hidden");
    }, 2500);
  });
  document.addEventListener("keydown", function (e) {
    if (!largeOpen) return;
    if (e.key === "Escape") {
      e.preventDefault();
      if (document.fullscreenElement) document.exitFullscreen();
      else closeLargeViewer();
    } else if (e.key === "ArrowLeft") { e.preventDefault(); largeGo(selectedIndex - 1); }
    else if (e.key === "ArrowRight") { e.preventDefault(); largeGo(selectedIndex + 1); }
    else if (e.key === "Home") { e.preventDefault(); largeGo(0); }
    else if (e.key === "End") { e.preventDefault(); largeGo(viewerItems.length - 1); }
    else if (e.key === "0") largeSetZoom(100, "fit");
    else if (e.key === "1") largeSetZoom(100, "actual");
    else if (e.key === "+" || e.key === "=") largeSetZoom(largeZoomPct + 10);
    else if (e.key === "-") largeSetZoom(largeZoomPct - 10);
    else if (e.key === "F11") { e.preventDefault(); $("largeFullscreenBtn").click(); }
  });
  $("viewerGrid").addEventListener("keydown", function (e) {
    if (e.key === "Enter" && selectedItem()) {
      e.preventDefault(); e.stopImmediatePropagation(); openLargeViewer();
    }
  }, true);


  function largeMark() {
    var item = largeItem(); if (!item) return {};
    return loadMarks()[item.path] || {};
  }
  function largePaintMark() {
    var mark = largeMark();
    $("largeRatingValue").textContent = String(mark.rating || 0);
    $("largeFlagBtn").setAttribute("aria-pressed", mark.flag ? "true" : "false");
    $("largeFlagBtn").classList.toggle("active", !!mark.flag);
  }
  function largeSetRating(rating) {
    var item = largeItem(); if (!item) return;
    var marks = loadMarks(); marks[item.path] = marks[item.path] || {};
    marks[item.path].rating = rating;
    if (saveMarks(marks)) { paintRating(); largePaintMark(); largePaintStatus(item); }
  }
  function largeToggleFlag() {
    var item = largeItem(); if (!item) return;
    var marks = loadMarks(); marks[item.path] = marks[item.path] || {};
    marks[item.path].flag = !marks[item.path].flag;
    if (saveMarks(marks)) { paintRating(); largePaintMark(); largePaintStatus(item); }
  }
  function largePaintPanel() {
    var item = largeItem();
    $("largeFolderName").textContent = item ? baseName(item.path.replace(/[\\/][^\\/]*$/, "")) : "";
    var strip = $("largeStrip"); strip.innerHTML = "";
    var from = Math.max(0, selectedIndex - 30);
    var to = Math.min(viewerItems.length, selectedIndex + 31);
    for (var i = from; i < to; i++) {
      (function (index) {
        var b = document.createElement("button"); b.type = "button";
        b.textContent = (index + 1) + ". " + viewerItems[index].name;
        b.className = index === selectedIndex ? "selected" : "";
        b.title = viewerItems[index].name;
        b.addEventListener("click", function () { largeGo(index); });
        strip.appendChild(b);
      })(i);
    }
  }
  $("largePanelBtn").addEventListener("click", function () {
    var panel = $("largePanel"); panel.hidden = !panel.hidden;
    this.setAttribute("aria-expanded", panel.hidden ? "false" : "true");
    if (!panel.hidden) largePaintPanel();
  });
  $("largeRatingBtn").addEventListener("click", function () {
    largeSetRating(((largeMark().rating || 0) + 1) % 6);
  });
  $("largeFlagBtn").addEventListener("click", largeToggleFlag);
  $("largeEditBtn").addEventListener("click", function () {
    var item = largeItem(); if (item) openInEditor(item.path);
  });
  $("largeBatchBtn").addEventListener("click", function () {
    var item = largeItem(); if (!item) return;
    addBatchPaths([item.path]); setStatus(t("addedToBatch"), item.name);
  });
  document.addEventListener("keydown", function (e) {
    if (!largeOpen) return;
    var tag = e.target && e.target.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || (e.target && e.target.isContentEditable)) return;
    if (e.altKey && /^[0-5]$/.test(e.key)) { e.preventDefault(); largeSetRating(Number(e.key)); }
    else if (e.key.toLowerCase() === "t" && !e.altKey && !e.ctrlKey && !e.metaKey) largeToggleFlag();
    else if (e.key.toLowerCase() === "e" && !e.altKey && !e.ctrlKey && !e.metaKey) $("largeEditBtn").click();
    else if (e.key.toLowerCase() === "m" && !e.altKey && !e.ctrlKey && !e.metaKey) $("largeBatchBtn").click();
  });
  var origLargeLoad = largeLoad;
  largeLoad = function (mode) {
    origLargeLoad(mode); largePaintMark();
    if (!$("largePanel").hidden) largePaintPanel();
  };

  applyShowPaths();
  loadFonts();
  loadFilterList();
  refreshVisualLists();
  syncGifFramesFromTextarea();

})();
