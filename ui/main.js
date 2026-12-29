// Rovira Dev 0.2.0 UI. Piksel penuh di Rust; UI memegang proxy,
// resep dengan flag enabled, dan pratinjau CSS selama slider digeser.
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
      theme: "Tema", settings: "Pengaturan", viewer: "Penampil", editor: "Editor",
      batch: "Batch", combine: "Gabung", split: "Belah", picker: "Pemilih Warna",
      railNote: "Foto lokal. Hasil disimpan sebagai salinan. GPS ekspor dihapus.",
      viewerPath: "Path berkas atau folder", openFile: "Buka berkas", openFolder: "Buka folder",
      paste: "Tempel clipboard", sort: "Urut", sortName: "Nama", sortDate: "Tanggal",
      sortSize: "Ukuran", sortDim: "Dimensi", toEditor: "Buka di Editor",
      toBatch: "Kirim ke Batch", toCombine: "Kirim ke Gabung", toSplit: "Kirim ke Belah",
      toPicker: "Kirim ke Pemilih",
      viewerHint: "Klik memilih dan melihat metadata. Klik dua kali membuka Editor. Seret berkas dari Explorer juga bisa.",
      preview: "Pratinjau", noSelection: "Belum ada pilihan. Buka folder lalu klik thumbnail.",
      metaTitle: "Metadata", pathLabel: "Path gambar", open: "Buka",
      dropHint: "atau seret berkas dari Explorer ke jendela ini", canvasLabel: "Kanvas gambar",
      emptyTitle: "Belum ada gambar",
      emptyHint: "Buka berkas, seret dari Explorer, atau tempel dari clipboard.",
      fit: "Pas layar", beforeAfter: "Tahan: sebelum", tile: "Tile 512 tengah",
      reset: "Reset resep", groupCrop: "Potong", groupColor: "Warna", groupEffect: "Efek",
      groupObject: "Objek", groupBrush: "Kuas", rotateL: "Putar -90", rotateR: "Putar 90",
      flipH: "Balik mendatar", flipV: "Balik tegak", cropW: "Crop lebar %",
      cropH: "Crop tinggi %", cropApply: "Terapkan crop tengah", resizeW: "Resize lebar",
      resizeH: "Resize tinggi", resizeApply: "Terapkan resize", borderSize: "Bingkai px",
      borderColor: "Warna bingkai", borderApply: "Tambah bingkai", exposure: "Exposure",
      brightness: "Kecerahan", contrast: "Kontras", saturation: "Saturasi",
      temperature: "Temperatur", tint: "Tint", hue: "Hue", colorReset: "Nolkan warna",
      sliderHint: "Geser: pratinjau CSS. Lepas: Rust render final.",
      histogram: "Histogram", histRefresh: "Muat histogram",
      effectAmount: "Kekuatan efek", fxGrayscale: "Grayscale", fxSepia: "Sepia",
      fxNegative: "Negatif", fxSharpen: "Tajamkan", fxBlur: "Blur", fxVignette: "Vignette",
      effectHint: "Efek masuk daftar resep dan bisa dimatikan per operasi.",
      textContent: "Teks", textSize: "Ukuran teks px", objColor: "Warna objek",
      posX: "Posisi X %", posY: "Posisi Y %", addText: "Tambah teks",
      shapeKind: "Bentuk", shapeRect: "Kotak", shapeEllipse: "Elips",
      shapeFilled: "Isi penuh", shapeW: "Lebar bentuk %", shapeH: "Tinggi bentuk %",
      addShape: "Tambah bentuk", mosaicArea: "Area mosaic tengah %",
      mosaicBlock: "Blok mosaic px", mosaicApply: "Terapkan mosaic tengah",
      brushMode: "Mode kuas", brushColor: "Warna kuas", brushSize: "Ukuran kuas",
      brushOpacity: "Opacity", brushHint: "Seret di gambar untuk menggores. Tahan Spasi untuk pan.",
      recipeTitle: "Daftar resep",
      recipeEmpty: "Belum ada operasi. Centang untuk mengaktifkan atau mematikan operasi.",
      showGps: "Tampilkan GPS", exportTitle: "Ekspor salinan", outDir: "Folder tujuan",
      fileName: "Nama berkas", format: "Format", quality: "Kualitas", export: "Ekspor",
      exportHint: "Berkas asli tidak ditimpa. GPS dan metadata tidak ikut.",
      projectTitle: "Proyek .rovira", projectPath: "Path proyek",
      projectSave: "Simpan proyek", projectOpen: "Buka proyek",
      projectHint: "Resep tersimpan otomatis di aplikasi ini dan dipulihkan saat mulai.",
      batchPaths: "Path berkas, satu per baris", addSelected: "Tambah pilihan Penampil",
      addFolderAll: "Tambah semua folder", clearList: "Kosongkan daftar",
      previewOne: "Pratinjau satu", batchPreviewHint: "Pratinjau berkas pertama tampil di sini.",
      queueTitle: "Antre", presetTitle: "Preset", preset: "Preset",
      presetWeb: "Web, sisi maks 1920 JPEG", presetMarket: "Marketplace, sisi maks 1200 JPEG",
      presetConvert: "Konversi WebP", presetRename: "Rename urut",
      presetWatermark: "Watermark teks", presetApply: "Pakai preset",
      stepsTitle: "Langkah", stepResize: "Resize", stepFormat: "Format dan kualitas",
      stepRename: "Rename", stepWatermark: "Watermark",
      resizeMaxSide: "Sisi terpanjang maks px", renamePattern: "Pola rename",
      watermarkText: "Teks watermark", watermarkOpacity: "Opacity watermark %",
      batchOut: "Folder tujuan batch",
      batchRecipeHint: "Resep Editor yang aktif ikut diterapkan ke semua berkas.",
      batchRun: "Jalankan batch", batchCancel: "Batalkan", batchRetry: "Coba lagi gagal",
      copyReport: "Salin laporan", combineListTitle: "Urutan gambar",
      combineEmpty: "Belum ada gambar. Tambah path atau kirim dari Penampil.",
      combinePreviewHint: "Pratinjau gabungan tampil di sini.", combinePath: "Path gambar",
      add: "Tambah", combineMode: "Mode", modeVertical: "Vertikal",
      modeHorizontal: "Horizontal", modeGrid: "Grid", cols: "Kolom grid", gap: "Jarak px",
      bg: "Latar", labelName: "Label nama berkas",
      splitPreviewHint: "Pratinjau petak tampil di sini.", useCurrent: "Pakai gambar terbuka",
      rows: "Baris", overlap: "Tumpang tindih px", baseName: "Nama dasar",
      useSelected: "Pakai pilihan Penampil",
      pickerHint: "Klik gambar untuk mengambil warna. Gerakkan kursor untuk loupe.",
      pickerEmpty: "Belum ada gambar. Buka gambar dulu di Penampil atau Editor.",
      pickerTitle: "Pemilih warna", alpha: "Alpha", copyHex: "Salin HEX",
      copyRgb: "Salin RGB", copyHsl: "Salin HSL", colorHistory: "Riwayat warna",
      clearHistory: "Hapus riwayat warna", filmstrip: "Filmstrip",
      filmstripEmpty: "Buka folder di Penampil untuk mengisi filmstrip.",
      close: "Tutup", language: "Bahasa", themeDark: "Gelap", themeLight: "Terang",
      defaultOut: "Folder tujuan bawaan", gpsFixed: "GPS dihapus dari ekspor (tetap)",
      gpsFixedHint: "Pilihan ini tidak bisa dimatikan pada Dev 0.2.0.",
      recentPaths: "Riwayat path", clearRecent: "Hapus riwayat path",
      reportTitle: "Laporan spike", reportRefresh: "Muat laporan",
      ready: "Siap", opening: "Membuka...", rendering: "Rust render...",
      scanning: "Memindai folder...", error: "Galat", copied: "Tersalin",
      noImage: "Belum ada gambar terbuka", waiting: "Menunggu", processing: "Proses",
      done: "Selesai", failed: "Gagal", cancelled: "Dibatalkan", skipped: "Dilewati",
      origSame: "hash asli sama", origDiff: "HASH ASLI BERUBAH",
      gpsClean: "ekspor tanpa GPS", gpsDirty: "EKSPOR MEMBAWA GPS",
      batchDone: "Batch selesai", report: "Laporan", camera: "Kamera",
      datetime: "Tanggal", orientation: "Orientasi", hasGps: "Ada GPS di sumber",
      yes: "ya", no: "tidak", hash: "Hash asli",
      needPath: "Isi path gambar dulu", needFolder: "Isi path folder dulu",
      needOutDir: "Isi folder tujuan dulu", needBatchPaths: "Isi path berkas batch dulu",
      needBatchOut: "Isi folder tujuan batch dulu",
      nothingUndo: "Tidak ada yang bisa di-undo", nothingRedo: "Tidak ada yang bisa di-redo",
      noColor: "Pilih warna dengan pipet dulu", noGps: "Tidak ada GPS pada gambar ini",
      batchIdle: "Batch tidak sedang berjalan", batchStarted: "Batch berjalan",
      resetDone: "Resep direset", nothingReset: "Resep sudah kosong",
      cropInvalid: "Crop harus 10 sampai 100 persen", resizeInvalid: "Isi lebar dan tinggi resize",
      clipboardUnavailable: "Clipboard gambar tidak tersedia, pakai Ctrl+V",
      clipboardEmpty: "Tidak ada gambar di clipboard",
      brushOn: "Mode kuas aktif, seret di gambar", brushOff: "Mode kuas mati",
      langNow: "Bahasa Indonesia",
      reportEmpty: "Laporan masih kosong, buka atau ekspor gambar dulu",
      needSelection: "Pilih gambar di Penampil dulu", sentTo: "Dikirim ke",
      addedToBatch: "Ditambah ke Batch", addedToCombine: "Ditambah ke Gabung",
      folderEmpty: "Folder tidak berisi gambar yang didukung",
      itemsCount: "gambar", truncated: "daftar dipotong, persempit folder",
      needCombine: "Tambah minimal satu gambar Gabung dulu",
      needSplitPath: "Isi path gambar Belah dulu",
      needProjectPath: "Isi path proyek .rovira dulu",
      projectSaved: "Proyek tersimpan", projectOpened: "Proyek terbuka",
      autosaveRestored: "Resep autosave dipulihkan",
      historyCleared: "Riwayat warna dihapus", recentCleared: "Riwayat path dihapus",
      reportCopied: "Laporan tersalin", noFailed: "Tidak ada berkas gagal untuk dicoba lagi",
      presetApplied: "Preset dipakai", previewReady: "Pratinjau siap",
      exportDone: "Ekspor selesai", resultSize: "Ukuran hasil", piecesCount: "potongan",
      filesWritten: "berkas ditulis", needText: "Isi teks objek dulu",
      invalidNumber: "Angka tidak valid", deleteOp: "Hapus", moveUp: "Naik",
      moveDown: "Turun", nameWord: "Nama", sizeWord: "Ukuran berkas",
      dateWord: "Diubah", dimWord: "Dimensi", formatWord: "Format", pathWord: "Path",
      errorWord: "Galat berkas", enableOp: "Aktifkan operasi",
      histogramLocal: "histogram dari proxy lokal", settingsSaved: "Pengaturan tersimpan",
      dropAdded: "Berkas seretan masuk Batch dan gambar pertama dibuka",
      noCurrent: "Belum ada gambar terbuka untuk dipakai",
      op_rotate: "Putar", op_crop: "Crop", op_resize: "Resize", op_color: "Warna",
      op_brush: "Kuas", op_flip: "Balik", op_border: "Bingkai", op_effect: "Efek",
      op_text: "Teks", op_shape: "Bentuk", op_mosaic: "Mosaic"
    },
    en: {
      theme: "Theme", settings: "Settings", viewer: "Viewer", editor: "Editor",
      batch: "Batch", combine: "Combine", split: "Split", picker: "Color Picker",
      railNote: "Local photos. Results save as copies. Export GPS is removed.",
      viewerPath: "File or folder path", openFile: "Open file", openFolder: "Open folder",
      paste: "Paste clipboard", sort: "Sort", sortName: "Name", sortDate: "Date",
      sortSize: "Size", sortDim: "Dimensions", toEditor: "Open in Editor",
      toBatch: "Send to Batch", toCombine: "Send to Combine", toSplit: "Send to Split",
      toPicker: "Send to Picker",
      viewerHint: "Click to select and see metadata. Double-click opens the Editor. Dragging from Explorer also works.",
      preview: "Preview", noSelection: "Nothing selected. Open a folder, then click a thumbnail.",
      metaTitle: "Metadata", pathLabel: "Image path", open: "Open",
      dropHint: "or drag a file from Explorer into this window", canvasLabel: "Image canvas",
      emptyTitle: "No image yet",
      emptyHint: "Open a file, drag from Explorer, or paste from clipboard.",
      fit: "Fit", beforeAfter: "Hold: before", tile: "Center tile 512",
      reset: "Reset recipe", groupCrop: "Crop", groupColor: "Color", groupEffect: "Effects",
      groupObject: "Objects", groupBrush: "Brush", rotateL: "Rotate -90", rotateR: "Rotate 90",
      flipH: "Flip horizontal", flipV: "Flip vertical", cropW: "Crop width %",
      cropH: "Crop height %", cropApply: "Apply center crop", resizeW: "Resize width",
      resizeH: "Resize height", resizeApply: "Apply resize", borderSize: "Border px",
      borderColor: "Border color", borderApply: "Add border", exposure: "Exposure",
      brightness: "Brightness", contrast: "Contrast", saturation: "Saturation",
      temperature: "Temperature", tint: "Tint", hue: "Hue", colorReset: "Zero color",
      sliderHint: "Drag: CSS preview. Release: Rust final render.",
      histogram: "Histogram", histRefresh: "Load histogram",
      effectAmount: "Effect strength", fxGrayscale: "Grayscale", fxSepia: "Sepia",
      fxNegative: "Negative", fxSharpen: "Sharpen", fxBlur: "Blur", fxVignette: "Vignette",
      effectHint: "Effects enter the recipe list and can be disabled per operation.",
      textContent: "Text", textSize: "Text size px", objColor: "Object color",
      posX: "Position X %", posY: "Position Y %", addText: "Add text",
      shapeKind: "Shape", shapeRect: "Rectangle", shapeEllipse: "Ellipse",
      shapeFilled: "Filled", shapeW: "Shape width %", shapeH: "Shape height %",
      addShape: "Add shape", mosaicArea: "Center mosaic area %",
      mosaicBlock: "Mosaic block px", mosaicApply: "Apply center mosaic",
      brushMode: "Brush mode", brushColor: "Brush color", brushSize: "Brush size",
      brushOpacity: "Opacity", brushHint: "Drag on the image to paint. Hold Space to pan.",
      recipeTitle: "Recipe list",
      recipeEmpty: "No operations yet. Use the checkbox to enable or disable an operation.",
      showGps: "Show GPS", exportTitle: "Export copy", outDir: "Output folder",
      fileName: "File name", format: "Format", quality: "Quality", export: "Export",
      exportHint: "The original is never overwritten. GPS and metadata are excluded.",
      projectTitle: "Project .rovira", projectPath: "Project path",
      projectSave: "Save project", projectOpen: "Open project",
      projectHint: "The recipe autosaves in this app and is restored on start.",
      batchPaths: "File paths, one per line", addSelected: "Add Viewer selection",
      addFolderAll: "Add whole folder", clearList: "Clear list",
      previewOne: "Preview one", batchPreviewHint: "The first file preview appears here.",
      queueTitle: "Queue", presetTitle: "Preset", preset: "Preset",
      presetWeb: "Web, max side 1920 JPEG", presetMarket: "Marketplace, max side 1200 JPEG",
      presetConvert: "Convert to WebP", presetRename: "Sequential rename",
      presetWatermark: "Text watermark", presetApply: "Use preset",
      stepsTitle: "Steps", stepResize: "Resize", stepFormat: "Format and quality",
      stepRename: "Rename", stepWatermark: "Watermark",
      resizeMaxSide: "Max longest side px", renamePattern: "Rename pattern",
      watermarkText: "Watermark text", watermarkOpacity: "Watermark opacity %",
      batchOut: "Batch output folder",
      batchRecipeHint: "Active Editor recipe operations apply to every file.",
      batchRun: "Run batch", batchCancel: "Cancel", batchRetry: "Retry failed",
      copyReport: "Copy report", combineListTitle: "Image order",
      combineEmpty: "No images yet. Add a path or send from the Viewer.",
      combinePreviewHint: "The combined preview appears here.", combinePath: "Image path",
      add: "Add", combineMode: "Mode", modeVertical: "Vertical",
      modeHorizontal: "Horizontal", modeGrid: "Grid", cols: "Grid columns", gap: "Gap px",
      bg: "Background", labelName: "File name labels",
      splitPreviewHint: "The tile preview appears here.", useCurrent: "Use open image",
      rows: "Rows", overlap: "Overlap px", baseName: "Base name",
      useSelected: "Use Viewer selection",
      pickerHint: "Click the image to pick a color. Move the cursor for the loupe.",
      pickerEmpty: "No image yet. Open an image in the Viewer or Editor first.",
      pickerTitle: "Color picker", alpha: "Alpha", copyHex: "Copy HEX",
      copyRgb: "Copy RGB", copyHsl: "Copy HSL", colorHistory: "Color history",
      clearHistory: "Clear color history", filmstrip: "Filmstrip",
      filmstripEmpty: "Open a folder in the Viewer to fill the filmstrip.",
      close: "Close", language: "Language", themeDark: "Dark", themeLight: "Light",
      defaultOut: "Default output folder", gpsFixed: "GPS removed from exports (fixed)",
      gpsFixedHint: "This cannot be turned off in Dev 0.2.0.",
      recentPaths: "Path history", clearRecent: "Clear path history",
      reportTitle: "Spike report", reportRefresh: "Load report",
      ready: "Ready", opening: "Opening...", rendering: "Rust rendering...",
      scanning: "Scanning folder...", error: "Error", copied: "Copied",
      noImage: "No image open", waiting: "Waiting", processing: "Processing",
      done: "Done", failed: "Failed", cancelled: "Cancelled", skipped: "Skipped",
      origSame: "original hash unchanged", origDiff: "ORIGINAL HASH CHANGED",
      gpsClean: "export has no GPS", gpsDirty: "EXPORT CARRIES GPS",
      batchDone: "Batch finished", report: "Report", camera: "Camera",
      datetime: "Date", orientation: "Orientation", hasGps: "Source has GPS",
      yes: "yes", no: "no", hash: "Original hash",
      needPath: "Enter an image path first", needFolder: "Enter a folder path first",
      needOutDir: "Enter the output folder first", needBatchPaths: "Enter batch file paths first",
      needBatchOut: "Enter the batch output folder first",
      nothingUndo: "Nothing to undo", nothingRedo: "Nothing to redo",
      noColor: "Pick a color first", noGps: "This image has no GPS",
      batchIdle: "No batch is running", batchStarted: "Batch running",
      resetDone: "Recipe reset", nothingReset: "Recipe is already empty",
      cropInvalid: "Crop must be 10 to 100 percent", resizeInvalid: "Enter resize width and height",
      clipboardUnavailable: "Image clipboard is unavailable, use Ctrl+V",
      clipboardEmpty: "No image in the clipboard",
      brushOn: "Brush mode on, drag on the image", brushOff: "Brush mode off",
      langNow: "English",
      reportEmpty: "Report is empty, open or export an image first",
      needSelection: "Select an image in the Viewer first", sentTo: "Sent to",
      addedToBatch: "Added to Batch", addedToCombine: "Added to Combine",
      folderEmpty: "The folder has no supported images",
      itemsCount: "images", truncated: "list truncated, narrow the folder",
      needCombine: "Add at least one Combine image first",
      needSplitPath: "Enter a Split image path first",
      needProjectPath: "Enter a .rovira project path first",
      projectSaved: "Project saved", projectOpened: "Project opened",
      autosaveRestored: "Autosaved recipe restored",
      historyCleared: "Color history cleared", recentCleared: "Path history cleared",
      reportCopied: "Report copied", noFailed: "No failed files to retry",
      presetApplied: "Preset applied", previewReady: "Preview ready",
      exportDone: "Export done", resultSize: "Result size", piecesCount: "pieces",
      filesWritten: "files written", needText: "Enter object text first",
      invalidNumber: "Invalid number", deleteOp: "Delete", moveUp: "Up",
      moveDown: "Down", nameWord: "Name", sizeWord: "File size",
      dateWord: "Modified", dimWord: "Dimensions", formatWord: "Format", pathWord: "Path",
      errorWord: "File error", enableOp: "Enable operation",
      histogramLocal: "histogram from local proxy", settingsSaved: "Settings saved",
      dropAdded: "Dropped files added to Batch and the first image opened",
      noCurrent: "No open image to use",
      op_rotate: "Rotate", op_crop: "Crop", op_resize: "Resize", op_color: "Color",
      op_brush: "Brush", op_flip: "Flip", op_border: "Border", op_effect: "Effect",
      op_text: "Text", op_shape: "Shape", op_mosaic: "Mosaic"
    }
  };

  var $ = function (id) { return document.getElementById(id); };
  var stage = $("stage"), viewport = $("viewport"), img = $("proxyImg"),
      overlay = $("overlay"), statusText = $("statusText"),
      statusRight = $("statusRight");

  var settings = { lang: "id", theme: "dark", defaultOutDir: "" };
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
    try { localStorage.setItem("rovira.settings", JSON.stringify(settings)); } catch (e) {}
  }
  function fillDefaultOut(force) {
    var dir = $("defaultOutDir").value.trim();
    if (!dir) return;
    ["outDir", "batchOut", "combineOut", "splitOut"].forEach(function (id) {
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
    $("langSelect").value = lang;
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
  var doc = null; // {name, format, width, height, proxyW, proxyH, path, originalProxy, currentProxy}
  var recipe = { version: 1, ops: [] }; // op lokal boleh membawa enabled; ke Rust hanya op aktif tanpa flag
  var undoStack = [], redoStack = [];
  var zoom = 1, panX = 0, panY = 0;
  var mode = "pan"; // pan | brush
  var spacePan = false;
  var currentModule = "viewer";
  var viewerItems = [], selectedIndex = -1;
  var combinePaths = [];
  var picked = null; // {hex, rgb, hsl, alpha}
  var batchRunning = false, batchTimer = null, lastBatchItems = [];
  var gpsTextValue = "";
  var autosaveDirty = false;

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

  function applyTransform() {
    viewport.style.transform =
      "translate(" + panX + "px," + panY + "px) scale(" + zoom + ")";
    $("zoomLabel").textContent = Math.round(zoom * 100) + "%";
  }
  function fitZoom() {
    if (!needDoc()) return;
    var r = stage.getBoundingClientRect();
    if (r.width < 10 || r.height < 10) return;
    zoom = Math.min(r.width / doc.proxyW, r.height / doc.proxyH, 1);
    if (!(zoom > 0)) zoom = 1;
    panX = (r.width - doc.proxyW * zoom) / 2;
    panY = (r.height - doc.proxyH * zoom) / 2;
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

  function showProxy(dataUrl, pw, ph, w, h) {
    doc.proxyW = pw; doc.proxyH = ph; doc.width = w; doc.height = h;
    doc.currentProxy = dataUrl;
    img.src = dataUrl;
    img.width = pw; img.height = ph;
    overlay.width = pw; overlay.height = ph;
    overlay.style.width = pw + "px"; overlay.style.height = ph + "px";
    viewport.hidden = false;
    $("emptyState").hidden = true;
    $("docInfo").textContent =
      doc.name + " · " + w + "x" + h + " · " + doc.format + " · proxy " + pw + "x" + ph;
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
  }

  var histTimer = null;
  function renderFinal() {
    renderRecipeList();
    if (!doc) return Promise.resolve();
    setStatus(t("rendering"));
    return invoke("render_recipe", { recipe: activeRecipe() }).then(function (r) {
      img.style.filter = "";
      showProxy(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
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
      [t("hasGps"), exif.has_gps ? t("yes") : t("no")],
      [t("hash"), r.orig_hash]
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
      proxyW: r.proxy_width, proxyH: r.proxy_height,
      path: opts.path || docPathGuess(r.name),
      originalProxy: r.proxy, currentProxy: r.proxy
    };
    if (!opts.preserveRecipe) {
      recipe = { version: 1, ops: [] };
      undoStack = []; redoStack = [];
      syncColorSliders();
    }
    showProxy(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
    if (doc.path) {
      $("editorPath").value = doc.path;
      if (!$("splitPath").value.trim()) $("splitPath").value = doc.path;
      pushRecent(doc.path);
    }
    $("fileName").value = r.name.replace(/\.[^.]+$/, "") + "-rovira";
    showMeta(r);
    renderRecipeList();
    if (currentModule === "editor") fitZoom();
    setStatus(t("ready"), r.name + " · " + r.width + "x" + r.height +
      (r.ms != null ? " · " + r.ms + " ms" : ""));
    autosaveDirty = true;
    if (opts.preserveRecipe && recipe.ops.length) return renderFinal();
    return Promise.resolve();
  }
  function docPathGuess(name) {
    var v = $("editorPath").value.trim() || $("viewerPath").value.trim();
    return v && baseName(v) === name ? v : "";
  }
  function openPath(path, opts) {
    if (!path) { setStatus(t("needPath")); return Promise.resolve(); }
    setStatus(t("opening"));
    return invoke("open_image", { path: path })
      .then(function (r) { return openResult(r, Object.assign({}, opts, { path: path })); })
      .catch(fail);
  }

  // ---- Penampil ----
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
      [t("pathWord"), item.path],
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
    document.querySelectorAll("#viewerGrid .thumb").forEach(function (el, i) {
      el.classList.toggle("selected", i === index);
      el.setAttribute("aria-selected", i === index ? "true" : "false");
    });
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
  function renderViewer() {
    var grid = $("viewerGrid");
    grid.innerHTML = "";
    viewerItems.forEach(function (item, i) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "thumb" + (item.error ? " failed" : "");
      btn.setAttribute("role", "option");
      btn.setAttribute("aria-selected", "false");
      btn.title = item.path || item.name || "";
      if (item.thumb) {
        var im = document.createElement("img");
        im.src = item.thumb; im.alt = "";
        btn.appendChild(im);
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
      grid.appendChild(btn);
    });
    renderFilmstrip();
  }
  function renderFilmstrip() {
    var strip = $("filmstrip");
    strip.innerHTML = "";
    $("filmstripEmpty").hidden = viewerItems.length > 0;
    viewerItems.forEach(function (item, i) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "film-item";
      btn.title = item.path || item.name || "";
      if (item.thumb) {
        var im = document.createElement("img");
        im.src = item.thumb; im.alt = "";
        btn.appendChild(im);
      }
      var name = document.createElement("span");
      name.textContent = item.name || baseName(item.path);
      btn.appendChild(name);
      btn.addEventListener("click", function () {
        selectViewerItem(i);
        if (currentModule === "editor" || currentModule === "picker") {
          openPath(item.path);
        }
      });
      btn.addEventListener("dblclick", function () { openInEditor(item.path); });
      strip.appendChild(btn);
    });
    if (selectedIndex >= 0) selectViewerItem(selectedIndex, false);
  }
  function scanFolder(path) {
    if (!path) {
      setStatus(t("needFolder"));
      $("viewerPath").focus();
      return;
    }
    setStatus(t("scanning"));
    var sort = $("sortSelect").value;
    invoke("scan_folder", { path: path, sort: sort, limit: 500 }).then(function (r) {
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
    switchModule("editor");
    openPath(path).then(function () { fitZoom(); });
  }
  function requireSelected() {
    var path = selectedPath();
    if (!path) setStatus(t("needSelection"));
    return path;
  }

  $("openFileBtn").addEventListener("click", function () {
    var path = $("viewerPath").value.trim();
    if (!path) { setStatus(t("needPath")); $("viewerPath").focus(); return; }
    openPath(path);
  });
  $("scanFolderBtn").addEventListener("click", function () {
    scanFolder($("viewerPath").value.trim());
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
  });
  $("openEditorBtn").addEventListener("click", function () {
    openInEditor(requireSelected());
  });
  $("sendBatchBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addBatchPaths([path]);
    switchModule("batch");
    setStatus(t("addedToBatch"), path);
  });
  $("sendCombineBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    addCombinePaths([path]);
    switchModule("combine");
    setStatus(t("addedToCombine"), path);
  });
  $("sendSplitBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    $("splitPath").value = path;
    switchModule("split");
    setStatus(t("sentTo") + " " + t("split"), path);
    previewSplit();
  });
  $("sendPickerBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    switchModule("picker");
    if (!doc || doc.path !== path) openPath(path);
    setStatus(t("sentTo") + " " + t("picker"), path);
  });

  // Tempel clipboard hanya sesudah perintah pengguna.
  function pasteBlob(blob) {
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
      $("viewerPath").value = paths[0];
      $("editorPath").value = paths[0];
      if (paths.length > 1) addBatchPaths(paths);
      openPath(paths[0]);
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
    ["viewer", "editor", "batch", "combine", "split", "picker"].forEach(function (m) {
      $("view-" + m).hidden = m !== name;
    });
    setStatus(t(name === "picker" ? "picker" : name),
      doc ? doc.name + " · " + doc.width + "x" + doc.height : "");
    if (name === "editor" && doc) fitZoom();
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
      var extra = "";
      if (performance && performance.memory) {
        extra = "\nJS heap " +
          Math.round(performance.memory.usedJSHeapSize / 1048576) +
          " MB (bukan RAM proses / not process RAM)";
      }
      $("reportBox").textContent =
        (lines && lines.length ? lines.join("\n") : t("reportEmpty")) + extra;
    }).catch(fail);
  });

  // ---- Editor ----
  $("openEditorPathBtn").addEventListener("click", function () {
    var path = $("editorPath").value.trim();
    if (!path) { setStatus(t("needPath")); $("editorPath").focus(); return; }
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
    setZoom(doc.width / doc.proxyW);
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
      x: px * (doc.width / doc.proxyW),
      y: py * (doc.height / doc.proxyH)
    };
  }
  var drag = null, stroke = null;
  stage.addEventListener("pointerdown", function (e) {
    if (!doc) { setStatus(t("noImage")); return; }
    stage.setPointerCapture(e.pointerId);
    if (mode === "brush" && !spacePan) {
      stroke = [toImageCoords(e)];
      drawStrokePreview();
    } else {
      drag = { x: e.clientX, y: e.clientY, panX: panX, panY: panY };
    }
  });
  stage.addEventListener("pointermove", function (e) {
    if (stroke) {
      stroke.push(toImageCoords(e));
      drawStrokePreview();
    } else if (drag) {
      panX = drag.panX + (e.clientX - drag.x);
      panY = drag.panY + (e.clientY - drag.y);
      applyTransform();
    }
  });
  function endStroke() {
    if (stroke && stroke.length && doc) {
      var pts = stroke.map(function (p) { return [p.x, p.y]; });
      var color = hexToRgb($("brushColor").value);
      var radius = Number($("brushSize").value) / 2 * (doc.width / doc.proxyW);
      var opacity = Number($("brushOpacity").value) / 100;
      stroke = null;
      commit(function (r) {
        r.ops.push({ type: "brush", points: pts, radius: radius,
                     color: color, opacity: opacity, enabled: true });
      }).then(clearOverlay);
    } else {
      stroke = null;
    }
    drag = null;
  }
  stage.addEventListener("pointerup", endStroke);
  stage.addEventListener("pointercancel", endStroke);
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
      ["crop", "color", "effect", "object", "brush"].forEach(function (g) {
        $("group-" + g).hidden = g !== group;
      });
      if (group === "brush") setBrushMode(true);
      else if (mode === "brush") setBrushMode(false);
      if (group === "color" && doc) loadHistogram(true);
    });
  });

  // Slider warna: input pratinjau CSS, change komit satu op color.
  var sliders = ["exposure", "brightness", "contrast", "saturation",
                 "temperature", "tint", "hue"];
  function sliderValues() {
    var v = {};
    sliders.forEach(function (id) { v[id] = Number($(id).value); });
    return v;
  }
  function cssPreview() {
    var v = sliderValues();
    sliders.forEach(function (id) { $(id + "Val").textContent = $(id).value; });
    if (!doc) return;
    img.style.filter =
      "brightness(" + (Math.pow(2, v.exposure) * (1 + v.brightness / 255)) + ")" +
      " contrast(" + (1 + v.contrast / 100) + ")" +
      " saturate(" + (1 + v.saturation / 100) + ")" +
      " hue-rotate(" + v.hue + "deg)" +
      " sepia(" + Math.max(0, v.temperature) / 250 + ")";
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
    $(id).addEventListener("input", cssPreview);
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
    pushOp({ type: "text", text: text, x: pctX("objX"), y: pctY("objY"),
             size: Math.round(size), color: hexToRgb($("objColor").value) });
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

  // Before/after: tahan tombol menampilkan proxy asli.
  function showBefore(on) {
    if (!needDoc()) return;
    img.src = on ? doc.originalProxy : doc.currentProxy;
    img.style.filter = "";
  }
  $("beforeAfterBtn").addEventListener("pointerdown", function () { showBefore(true); });
  ["pointerup", "pointerleave", "pointercancel"].forEach(function (ev) {
    $("beforeAfterBtn").addEventListener(ev, function () { if (doc) showBefore(false); });
  });
  $("beforeAfterBtn").addEventListener("keydown", function (e) {
    if (e.key === " " || e.key === "Enter") { e.preventDefault(); showBefore(true); }
  });
  $("beforeAfterBtn").addEventListener("keyup", function () { if (doc) showBefore(false); });

  $("tileBtn").addEventListener("click", function () {
    if (!needDoc()) return;
    var x = Math.max(0, Math.floor(doc.width / 2 - 256));
    var y = Math.max(0, Math.floor(doc.height / 2 - 256));
    invoke("get_tile", { recipe: activeRecipe(), x: x, y: y }).then(function (r) {
      $("tileBox").hidden = false;
      $("tileImg").src = r.tile;
      $("tileInfo").textContent =
        "tile " + r.width + "x" + r.height + " @ " + r.x + "," + r.y +
        (r.ms != null ? " · " + r.ms + " ms" : "");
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
    c.width = doc.proxyW; c.height = doc.proxyH;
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

  $("exportBtn").addEventListener("click", function () {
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
        r.path + "\n" + r.bytes + " byte" + (r.ms != null ? " · " + r.ms + " ms" : "") +
        (r.hash ? "\nsha256 " + r.hash : "") +
        (r.orig_hash_before != null
          ? "\n" + (r.orig_hash_before === r.orig_hash_after ? t("origSame") : t("origDiff")) +
            " · " + (r.has_gps ? t("gpsDirty") : t("gpsClean"))
          : "");
      pushRecent($("outDir").value.trim());
      setStatus(t("exportDone"), r.path);
    }).catch(fail);
  });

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
               overlap: Number($("splitOverlap").value) }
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
    if (!path) { setStatus(t("needProjectPath")); $("projectPath").focus(); return; }
    invoke("save_project", { path: path, projectJson: JSON.stringify(projectObject(), null, 2) })
      .then(function () {
        pushRecent(path);
        setStatus(t("projectSaved"), path);
      }).catch(fail);
  });
  $("openProjectBtn").addEventListener("click", function () {
    var path = $("projectPath").value.trim();
    if (!path) { setStatus(t("needProjectPath")); $("projectPath").focus(); return; }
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
    if (!autosaveDirty) return;
    try {
      localStorage.setItem("rovira.autosave", JSON.stringify({
        savedAt: new Date().toISOString(),
        sourcePath: doc && doc.path ? doc.path : $("editorPath").value.trim(),
        recipe: recipe
      }));
      autosaveDirty = false;
    } catch (e) {}
  }, 5000);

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
    setStatus(t("opening"), paths[0]);
    invoke("open_image", { path: paths[0] }).then(function (r) {
      $("batchPreview").src = r.proxy;
      $("batchPreviewInfo").textContent =
        r.name + " · " + r.width + "x" + r.height + " · " + r.format;
      openResult(r, { path: paths[0], preserveRecipe: true });
      setStatus(t("previewReady"), r.name);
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
    setStatus(t("presetApplied"), $("batchPreset").selectedOptions[0].textContent);
  });
  function batchOptions() {
    return {
      renamePattern: $("renamePattern").value.trim(),
      watermarkText: $("watermarkText").value.trim(),
      watermarkOpacity: (Number($("watermarkOpacity").value) || 35) / 100,
      resizeMaxSide: Number($("resizeMaxSide").value) || 0,
      steps: {
        resize: $("stepResize").checked,
        format: $("stepFormat").checked,
        rename: $("stepRename").checked,
        watermark: $("stepWatermark").checked
      }
    };
  }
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
      recipe: activeRecipe(),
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

  // ---- Gabung ----
  function renderCombine() {
    var list = $("combineList");
    list.innerHTML = "";
    $("combineEmpty").hidden = combinePaths.length > 0;
    combinePaths.forEach(function (path, i) {
      var li = document.createElement("li");
      var span = document.createElement("span");
      span.className = "path-text";
      span.textContent = (i + 1) + ". " + path;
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
      if (r.proxy) {
        $("combinePreview").src = r.proxy;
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
      $("combineExportInfo").textContent =
        typeof r === "string" ? r : JSON.stringify(r);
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
  function drawSplitGrid(rows, cols) {
    var canvas = $("splitOverlay"), im = $("splitPreview");
    var w = im.naturalWidth || 600, h = im.naturalHeight || 400;
    canvas.width = w; canvas.height = h;
    var ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = "#f5c518";
    ctx.lineWidth = Math.max(2, Math.round(w / 300));
    ctx.fillStyle = "#f5c518";
    ctx.font = "bold " + Math.max(14, Math.round(w / 28)) + "px sans-serif";
    var n = 1;
    for (var r = 0; r < rows; r++) {
      for (var c = 0; c < cols; c++) {
        var x = c * w / cols, y = r * h / rows;
        ctx.strokeRect(x, y, w / cols, h / rows);
        ctx.fillText(String(n), x + 8, y + Math.max(20, Math.round(w / 24)));
        n++;
      }
    }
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
        $("splitPreview").onload = function () { drawSplitGrid(args.rows, args.cols); };
        if ($("splitPreview").complete) drawSplitGrid(args.rows, args.cols);
      }
      var pieces = r.pieces != null ? r.pieces : args.rows * args.cols;
      $("splitInfo").textContent =
        t("resultSize") + ": " + r.width + "x" + r.height + " · " +
        pieces + " " + t("piecesCount");
      setStatus(t("previewReady"), pieces + " " + t("piecesCount"));
    }).catch(fail);
  }
  $("splitPreviewBtn").addEventListener("click", previewSplit);
  ["splitRows", "splitCols"].forEach(function (id) {
    $(id).addEventListener("change", function () {
      if (!$("splitWrap").hidden) {
        drawSplitGrid(Math.max(1, Number($("splitRows").value) || 1),
                      Math.max(1, Number($("splitCols").value) || 1));
      }
    });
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
      $("splitResult").textContent =
        count + " " + t("filesWritten") +
        (files.length ? "\n" + files.join("\n") : "") +
        (r && r.report ? "\n" + r.report : "");
      pushRecent(args.outDir);
      setStatus(t("exportDone"), count + " " + t("filesWritten"));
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
    var x = Math.floor((e.clientX - rect.left) / rect.width * im.naturalWidth);
    var y = Math.floor((e.clientY - rect.top) / rect.height * im.naturalHeight);
    if (x < 0 || y < 0 || x >= im.naturalWidth || y >= im.naturalHeight) return null;
    return { x: x, y: y };
  }
  $("pickerImg").addEventListener("click", function (e) {
    var cache = pickerCanvas(), point = pickerPoint(e);
    if (!cache || !point) { setStatus(t("noImage")); return; }
    var d = cache.canvas.getContext("2d").getImageData(point.x, point.y, 1, 1).data;
    var hex = "#" + [d[0], d[1], d[2]].map(function (v) {
      return v.toString(16).padStart(2, "0");
    }).join("").toUpperCase();
    var hsl = rgbToHsl(d[0], d[1], d[2]);
    picked = {
      hex: hex,
      rgb: "rgb(" + d[0] + ", " + d[1] + ", " + d[2] + ")",
      hsl: "hsl(" + hsl[0] + ", " + hsl[1] + "%, " + hsl[2] + "%)",
      alpha: d[3]
    };
    $("pickedHex").textContent = hex;
    $("pickedRgb").textContent = picked.rgb;
    $("pickedHsl").textContent = picked.hsl;
    $("pickedAlpha").textContent = d[3] + " / 255";
    $("pickedSwatch").style.background = hex;
    var history = colorHistory().filter(function (h) { return h !== hex; });
    history.unshift(hex);
    try {
      localStorage.setItem("rovira.colorHistory", JSON.stringify(history.slice(0, 24)));
    } catch (err) {}
    renderColorHistory();
    setStatus(hex, picked.rgb + " · " + picked.hsl);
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
    $("pickerImg").src = doc.currentProxy;
    $("pickerEmpty").hidden = true;
    pickerCanvasCache = null;
    setStatus(t("pickerHint"), doc.name);
  });
  $("pickerUseSelectedBtn").addEventListener("click", function () {
    var path = requireSelected();
    if (!path) return;
    if (!doc || doc.path !== path) openPath(path);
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
    var typing = tag === "input" || tag === "textarea" || tag === "select";
    var key = e.key.toLowerCase();
    if (e.altKey && ["1", "2", "3", "4", "5", "6"].indexOf(e.key) >= 0) {
      e.preventDefault();
      switchModule(["viewer", "editor", "batch", "combine", "split", "picker"][Number(e.key) - 1]);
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
    } else if (!typing && e.key === " ") {
      spacePan = true;
      stage.classList.remove("brush");
    } else if (e.key === "Escape") {
      if (!$("settingsPanel").hidden) {
        $("settingsPanel").hidden = true;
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
  updateBatchCount();
  setStatus(t("ready"), "Dev 0.2.0");

  var restored = null;
  try { restored = JSON.parse(localStorage.getItem("rovira.autosave") || "null"); }
  catch (e) { restored = null; }
  if (restored && restored.recipe && Array.isArray(restored.recipe.ops) &&
      (restored.recipe.ops.length || restored.sourcePath)) {
    recipe = { version: 1, ops: restored.recipe.ops };
    syncColorSliders();
    renderRecipeList();
    if (restored.sourcePath) {
      $("editorPath").value = restored.sourcePath;
      $("viewerPath").value = restored.sourcePath;
      openPath(restored.sourcePath, { preserveRecipe: true }).then(function () {
        setStatus(t("autosaveRestored"), restored.sourcePath);
      });
    } else {
      setStatus(t("autosaveRestored"));
    }
  }
  invoke("app_info", {}).then(function (info) {
    if (info) statusRight.textContent = String(info);
  }).catch(function () {});
})();
