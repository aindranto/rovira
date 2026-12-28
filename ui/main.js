// Rovira Dev spike UI. Piksel penuh di Rust; UI memegang proxy,
// overlay brush, dan pratinjau CSS selama slider digeser.
(function () {
  "use strict";

  var invoke = function (cmd, args) {
    return window.__TAURI_INTERNALS__.invoke(cmd, args || {});
  };

  var STR = {
    id: {
      theme: "Tema", viewer: "Penampil", editor: "Editor", batch: "Batch",
      combine: "Gabung", split: "Belah", picker: "Pemilih Warna",
      railNote: "Spike fondasi. Modul penuh menyusul sesudah gerbang spike.",
      pathLabel: "Path gambar", open: "Buka", paste: "Tempel clipboard",
      dropHint: "atau seret berkas dari Explorer ke jendela ini",
      emptyTitle: "Belum ada gambar",
      emptyHint: "Buka berkas, seret dari Explorer, atau tempel dari clipboard.",
      fit: "Pas layar", tile: "Tile 512 tengah", editTitle: "Resep edit",
      rotate: "Putar 90", reset: "Reset", exposure: "Exposure",
      brightness: "Kecerahan", contrast: "Kontras", saturation: "Saturasi",
      sliderHint: "Geser: pratinjau CSS. Lepas: Rust render final.",
      cropW: "Crop lebar %", cropH: "Crop tinggi %",
      cropApply: "Terapkan crop tengah", resizeW: "Resize lebar",
      resizeH: "Resize tinggi", resizeApply: "Terapkan resize",
      brushTitle: "Kuas", brushMode: "Mode kuas", brushSize: "Ukuran kuas",
      brushOpacity: "Opacity", pickerTitle: "Pemilih warna",
      pickerMode: "Mode pipet", copy: "Salin",
      exportTitle: "Ekspor salinan", outDir: "Folder tujuan",
      fileName: "Nama berkas", format: "Format", quality: "Kualitas JPEG",
      export: "Ekspor",
      exportHint: "Berkas asli tidak ditimpa. GPS dan metadata tidak ikut.",
      batchTitle: "Batch antre", batchPaths: "Path berkas, satu per baris",
      batchOut: "Folder tujuan batch", batchRun: "Jalankan batch",
      batchCancel: "Batalkan",
      batchHint: "Resep dan format ekspor di atas dipakai untuk semua berkas.",
      metaTitle: "Metadata", showGps: "Tampilkan GPS",
      reportTitle: "Laporan spike", reportRefresh: "Muat laporan",
      ready: "Siap", opening: "Membuka...", rendering: "Rust render...",
      error: "Galat", copied: "HEX tersalin", noImage: "Belum ada gambar terbuka",
      waiting: "Menunggu", processing: "Proses", done: "Selesai",
      failed: "Gagal", cancelled: "Dibatalkan",
      origSame: "hash asli sama", origDiff: "HASH ASLI BERUBAH",
      gpsClean: "ekspor tanpa GPS", gpsDirty: "EKSPOR MEMBAWA GPS",
      batchDone: "Batch selesai", report: "Laporan",
      camera: "Kamera", datetime: "Tanggal", orientation: "Orientasi",
      hasGps: "Ada GPS di sumber", yes: "ya", no: "tidak", hash: "Hash asli"
    },
    en: {
      theme: "Theme", viewer: "Viewer", editor: "Editor", batch: "Batch",
      combine: "Combine", split: "Split", picker: "Color Picker",
      railNote: "Foundation spike. Full modules follow after the spike gate.",
      pathLabel: "Image path", open: "Open", paste: "Paste clipboard",
      dropHint: "or drag a file from Explorer into this window",
      emptyTitle: "No image yet",
      emptyHint: "Open a file, drag from Explorer, or paste from clipboard.",
      fit: "Fit", tile: "Center tile 512", editTitle: "Edit recipe",
      rotate: "Rotate 90", reset: "Reset", exposure: "Exposure",
      brightness: "Brightness", contrast: "Contrast", saturation: "Saturation",
      sliderHint: "Drag: CSS preview. Release: Rust final render.",
      cropW: "Crop width %", cropH: "Crop height %",
      cropApply: "Apply center crop", resizeW: "Resize width",
      resizeH: "Resize height", resizeApply: "Apply resize",
      brushTitle: "Brush", brushMode: "Brush mode", brushSize: "Brush size",
      brushOpacity: "Opacity", pickerTitle: "Color picker",
      pickerMode: "Picker mode", copy: "Copy",
      exportTitle: "Export copy", outDir: "Output folder",
      fileName: "File name", format: "Format", quality: "JPEG quality",
      export: "Export",
      exportHint: "Original is never overwritten. GPS and metadata are excluded.",
      batchTitle: "Batch queue", batchPaths: "File paths, one per line",
      batchOut: "Batch output folder", batchRun: "Run batch",
      batchCancel: "Cancel",
      batchHint: "The recipe and export format above apply to every file.",
      metaTitle: "Metadata", showGps: "Show GPS",
      reportTitle: "Spike report", reportRefresh: "Load report",
      ready: "Ready", opening: "Opening...", rendering: "Rust rendering...",
      error: "Error", copied: "HEX copied", noImage: "No image open",
      waiting: "Waiting", processing: "Processing", done: "Done",
      failed: "Failed", cancelled: "Cancelled",
      origSame: "original hash unchanged", origDiff: "ORIGINAL HASH CHANGED",
      gpsClean: "export has no GPS", gpsDirty: "EXPORT CARRIES GPS",
      batchDone: "Batch finished", report: "Report",
      camera: "Camera", datetime: "Date", orientation: "Orientation",
      hasGps: "Source has GPS", yes: "yes", no: "no", hash: "Original hash"
    }
  };

  var lang = "id";
  function t(key) { return (STR[lang] && STR[lang][key]) || STR.id[key] || key; }
  function applyLang() {
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      el.textContent = t(el.getAttribute("data-i18n"));
    });
  }

  var $ = function (id) { return document.getElementById(id); };
  var stage = $("stage"), viewport = $("viewport"), img = $("proxyImg"),
      overlay = $("overlay"), statusText = $("statusText"),
      statusRight = $("statusRight");

  var doc = null;            // {name, format, width, height, proxyW, proxyH}
  var recipe = { version: 1, ops: [] };
  var undoStack = [], redoStack = [];
  var zoom = 1, panX = 0, panY = 0;
  var mode = "pan";          // pan | brush | pick
  var pickedHex = "";

  function setStatus(msg, right) {
    statusText.textContent = msg;
    statusRight.textContent = right || "";
  }
  function fail(e) { setStatus(t("error") + ": " + String(e)); }

  function applyTransform() {
    viewport.style.transform =
      "translate(" + panX + "px," + panY + "px) scale(" + zoom + ")";
    $("zoomLabel").textContent = Math.round(zoom * 100) + "%";
  }
  function fitZoom() {
    if (!doc) return;
    var r = stage.getBoundingClientRect();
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

  function showProxy(dataUrl, pw, ph, w, h) {
    doc.proxyW = pw; doc.proxyH = ph; doc.width = w; doc.height = h;
    img.src = dataUrl;
    img.width = pw; img.height = ph;
    overlay.width = pw; overlay.height = ph;
    overlay.style.width = pw + "px"; overlay.style.height = ph + "px";
    viewport.hidden = false;
    $("emptyState").hidden = true;
    $("docInfo").textContent =
      doc.name + " · " + w + "x" + h + " · " + doc.format +
      " · proxy " + pw + "x" + ph;
  }

  function recipeSnapshot() { return JSON.parse(JSON.stringify(recipe)); }
  function renderRecipeList() {
    var list = $("recipeList");
    list.innerHTML = "";
    recipe.ops.forEach(function (op) {
      var li = document.createElement("li");
      li.textContent = op.type + " " + JSON.stringify(op).slice(0, 90);
      list.appendChild(li);
    });
  }

  function renderFinal() {
    if (!doc) return Promise.resolve();
    setStatus(t("rendering"));
    return invoke("render_recipe", { recipe: recipe }).then(function (r) {
      img.style.filter = "";
      showProxy(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
      renderRecipeList();
      setStatus(t("ready"), "render " + r.ms + " ms");
    }).catch(fail);
  }

  function commit(mutator) {
    undoStack.push(recipeSnapshot());
    redoStack = [];
    mutator(recipe);
    return renderFinal();
  }

  function openResult(r) {
    doc = { name: r.name, format: r.format, width: r.width, height: r.height,
            proxyW: r.proxy_width, proxyH: r.proxy_height };
    recipe = { version: 1, ops: [] };
    undoStack = []; redoStack = [];
    resetSliders();
    showProxy(r.proxy, r.proxy_width, r.proxy_height, r.width, r.height);
    fitZoom();
    renderRecipeList();
    showMeta(r);
    $("fileName").value = r.name.replace(/\.[^.]+$/, "") + "-rovira";
    setStatus(t("ready"), "buka " + r.ms + " ms");
  }

  function showMeta(r) {
    var dl = $("metaList");
    dl.innerHTML = "";
    var rows = [
      [t("camera"), r.exif.camera], [t("datetime"), r.exif.datetime],
      [t("orientation"), r.exif.orientation],
      [t("hasGps"), r.exif.has_gps ? t("yes") : t("no")],
      [t("hash"), r.orig_hash]
    ];
    rows.forEach(function (row) {
      if (!row[1]) return;
      var dt = document.createElement("dt"); dt.textContent = row[0];
      var dd = document.createElement("dd"); dd.textContent = row[1];
      dl.appendChild(dt); dl.appendChild(dd);
    });
    $("gpsText").textContent = r.exif.gps_text || "";
    $("gpsText").hidden = !$("showGps").checked;
  }
  $("showGps").addEventListener("change", function () {
    $("gpsText").hidden = !this.checked;
  });

  function openPath(path) {
    if (!path) return;
    setStatus(t("opening"));
    invoke("open_image", { path: path }).then(openResult).catch(fail);
  }
  $("openBtn").addEventListener("click", function () {
    openPath($("pathInput").value.trim());
  });
  $("pathInput").addEventListener("keydown", function (e) {
    if (e.key === "Enter") openPath(this.value.trim());
  });

  // Paste clipboard hanya sesudah perintah pengguna.
  function pasteBlob(blob) {
    blob.arrayBuffer().then(function (buf) {
      var bytes = new Uint8Array(buf), bin = "";
      for (var i = 0; i < bytes.length; i += 0x8000) {
        bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
      }
      setStatus(t("opening"));
      return invoke("open_bytes", {
        name: "clipboard.png", base64Data: btoa(bin)
      });
    }).then(openResult).catch(fail);
  }
  $("pasteBtn").addEventListener("click", function () {
    if (!navigator.clipboard || !navigator.clipboard.read) {
      fail("clipboard.read tidak tersedia, pakai Ctrl+V");
      return;
    }
    navigator.clipboard.read().then(function (items) {
      for (var i = 0; i < items.length; i++) {
        var type = items[i].types.filter(function (x) {
          return x.indexOf("image/") === 0;
        })[0];
        if (type) return items[i].getType(type).then(pasteBlob);
      }
      fail("tidak ada gambar di clipboard");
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
      $("pathInput").value = paths[0];
      if (paths.length > 1) {
        $("batchPaths").value = paths.join("\n");
      }
      openPath(paths[0]);
    }).catch(function () {});
  }, 600);

  // Zoom dan pan.
  $("zoomIn").addEventListener("click", function () { setZoom(zoom * 1.25); });
  $("zoomOut").addEventListener("click", function () { setZoom(zoom / 1.25); });
  $("zoomFit").addEventListener("click", fitZoom);
  stage.addEventListener("wheel", function (e) {
    if (!doc) return;
    e.preventDefault();
    var r = stage.getBoundingClientRect();
    setZoom(zoom * (e.deltaY < 0 ? 1.15 : 1 / 1.15),
            e.clientX - r.left, e.clientY - r.top);
  }, { passive: false });

  // Koordinat layar -> koordinat gambar hasil render saat ini.
  function toImageCoords(e) {
    var r = stage.getBoundingClientRect();
    var px = (e.clientX - r.left - panX) / zoom;   // proxy px
    var py = (e.clientY - r.top - panY) / zoom;
    return {
      proxyX: px, proxyY: py,
      x: px * (doc.width / doc.proxyW),
      y: py * (doc.height / doc.proxyH)
    };
  }

  var drag = null, stroke = null;
  stage.addEventListener("pointerdown", function (e) {
    if (!doc) return;
    stage.setPointerCapture(e.pointerId);
    if (mode === "brush") {
      stroke = [toImageCoords(e)];
      drawStrokePreview();
    } else if (mode === "pick") {
      pickColor(e);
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
  stage.addEventListener("pointerup", function () {
    if (stroke && stroke.length) {
      var pts = stroke.map(function (p) { return [p.x, p.y]; });
      var hex = $("brushColor").value;
      var color = [parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16),
                   parseInt(hex.slice(5, 7), 16)];
      var radius = Number($("brushSize").value) / 2 *
                   (doc.width / doc.proxyW);
      var opacity = Number($("brushOpacity").value) / 100;
      stroke = null;
      commit(function (r) {
        r.ops.push({ type: "brush", points: pts, radius: radius,
                     color: color, opacity: opacity });
      }).then(clearOverlay);
    }
    drag = null;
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

  function pickColor(e) {
    var p = toImageCoords(e);
    var c = document.createElement("canvas");
    c.width = doc.proxyW; c.height = doc.proxyH;
    var ctx = c.getContext("2d");
    ctx.drawImage(img, 0, 0);
    var x = Math.min(doc.proxyW - 1, Math.max(0, Math.floor(p.proxyX)));
    var y = Math.min(doc.proxyH - 1, Math.max(0, Math.floor(p.proxyY)));
    var d = ctx.getImageData(x, y, 1, 1).data;
    pickedHex = "#" + [d[0], d[1], d[2]].map(function (v) {
      return v.toString(16).padStart(2, "0");
    }).join("").toUpperCase();
    $("pickedHex").textContent = pickedHex +
      " rgb(" + d[0] + "," + d[1] + "," + d[2] + ") a=" + d[3];
    $("pickedSwatch").style.background = pickedHex;
  }
  $("copyHexBtn").addEventListener("click", function () {
    if (!pickedHex) return;
    var done = function () { setStatus(t("copied") + " " + pickedHex); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(pickedHex).then(done).catch(fail);
    } else {
      var ta = document.createElement("textarea");
      ta.value = pickedHex; document.body.appendChild(ta);
      ta.select(); document.execCommand("copy"); ta.remove(); done();
    }
  });

  function setMode(m) {
    mode = mode === m ? "pan" : m;
    $("brushToggle").setAttribute("aria-pressed", mode === "brush");
    $("pickerToggle").setAttribute("aria-pressed", mode === "pick");
    stage.classList.toggle("brush", mode !== "pan");
  }
  $("brushToggle").addEventListener("click", function () { setMode("brush"); });
  $("pickerToggle").addEventListener("click", function () { setMode("pick"); });
  $("brushSize").addEventListener("input", function () {
    $("brushSizeVal").textContent = this.value;
  });
  $("brushOpacity").addEventListener("input", function () {
    $("brushOpacityVal").textContent = this.value;
  });

  // Slider: input = pratinjau CSS saja, change = komit ke resep
  // dan Rust render final. Piksel penuh tidak lewat IPC.
  var sliders = ["exposure", "brightness", "contrast", "saturation"];
  function sliderValues() {
    return {
      exposure: Number($("exposure").value),
      brightness: Number($("brightness").value),
      contrast: Number($("contrast").value),
      saturation: Number($("saturation").value)
    };
  }
  function cssPreview() {
    var v = sliderValues();
    sliders.forEach(function (id) { $(id + "Val").textContent = $(id).value; });
    img.style.filter =
      "brightness(" + (Math.pow(2, v.exposure) * (1 + v.brightness / 255)) + ")" +
      " contrast(" + (1 + v.contrast / 100) + ")" +
      " saturate(" + (1 + v.saturation / 100) + ")";
  }
  function resetSliders() {
    sliders.forEach(function (id) { $(id).value = 0; $(id + "Val").textContent = "0"; });
    img.style.filter = "";
  }
  sliders.forEach(function (id) {
    $(id).addEventListener("input", cssPreview);
    $(id).addEventListener("change", function () {
      if (!doc) return;
      var v = sliderValues();
      commit(function (r) {
        r.ops = r.ops.filter(function (op) { return op.type !== "color"; });
        if (v.exposure || v.brightness || v.contrast || v.saturation) {
          r.ops.push({ type: "color", exposure: v.exposure,
                       brightness: v.brightness, contrast: v.contrast,
                       saturation: v.saturation });
        }
      });
    });
  });

  $("rotateBtn").addEventListener("click", function () {
    if (!doc) return fail(t("noImage"));
    commit(function (r) { r.ops.push({ type: "rotate", deg: 90 }); });
  });
  $("cropBtn").addEventListener("click", function () {
    if (!doc) return fail(t("noImage"));
    var w = Math.max(1, Math.round(doc.width * Number($("cropW").value) / 100));
    var h = Math.max(1, Math.round(doc.height * Number($("cropH").value) / 100));
    var x = Math.round((doc.width - w) / 2), y = Math.round((doc.height - h) / 2);
    commit(function (r) { r.ops.push({ type: "crop", x: x, y: y, w: w, h: h }); });
  });
  $("resizeBtn").addEventListener("click", function () {
    if (!doc) return fail(t("noImage"));
    var w = Number($("resizeW").value), h = Number($("resizeH").value);
    if (!w || !h) return fail("isi lebar dan tinggi resize");
    commit(function (r) { r.ops.push({ type: "resize", w: w, h: h }); });
  });
  $("undoBtn").addEventListener("click", function () {
    if (!undoStack.length) return;
    redoStack.push(recipeSnapshot());
    recipe = undoStack.pop();
    renderFinal();
  });
  $("redoBtn").addEventListener("click", function () {
    if (!redoStack.length) return;
    undoStack.push(recipeSnapshot());
    recipe = redoStack.pop();
    renderFinal();
  });
  $("resetBtn").addEventListener("click", function () {
    commit(function (r) { r.ops = []; });
    resetSliders();
  });

  $("tileBtn").addEventListener("click", function () {
    if (!doc) return fail(t("noImage"));
    var x = Math.max(0, Math.floor(doc.width / 2 - 256));
    var y = Math.max(0, Math.floor(doc.height / 2 - 256));
    invoke("get_tile", { recipe: recipe, x: x, y: y }).then(function (r) {
      $("tileBox").hidden = false;
      $("tileImg").src = r.tile;
      $("tileInfo").textContent =
        "tile " + r.width + "x" + r.height + " @ " + r.x + "," + r.y +
        " · " + r.ms + " ms";
    }).catch(fail);
  });

  $("exportBtn").addEventListener("click", function () {
    if (!doc) return fail(t("noImage"));
    invoke("export_image", {
      recipe: recipe,
      outDir: $("outDir").value.trim(),
      fileName: $("fileName").value.trim() || "hasil",
      format: $("exportFormat").value,
      quality: Number($("exportQuality").value) || 90
    }).then(function (r) {
      $("exportInfo").textContent =
        r.path + "\n" + r.bytes + " byte · " + r.ms + " ms\nsha256 " + r.hash +
        "\n" + (r.orig_hash_before === r.orig_hash_after ? t("origSame") : t("origDiff")) +
        " · " + (r.has_gps ? t("gpsDirty") : t("gpsClean"));
      setStatus(t("done"), r.ms + " ms");
    }).catch(fail);
  });

  // Batch antre dengan polling status.
  var batchTimer = null;
  function pollBatch() {
    invoke("batch_status").then(function (s) {
      var list = $("batchList");
      list.innerHTML = "";
      s.items.forEach(function (item) {
        var li = document.createElement("li");
        li.className = item.status;
        li.textContent = t(item.status) + " · " + item.source +
          (item.output ? " -> " + item.output : "") +
          (item.message ? " · " + item.message : "") +
          (item.ms != null ? " · " + item.ms + " ms" : "");
        list.appendChild(li);
      });
      if (!s.running && batchTimer) {
        clearInterval(batchTimer); batchTimer = null;
        $("batchInfo").textContent = t("batchDone") + " · " + s.total_ms +
          " ms" + (s.report_path ? "\n" + t("report") + ": " + s.report_path : "");
        setStatus(t("batchDone"), s.total_ms + " ms");
      }
    }).catch(fail);
  }
  $("batchStart").addEventListener("click", function () {
    var paths = $("batchPaths").value.split("\n")
      .map(function (p) { return p.trim(); }).filter(Boolean);
    invoke("batch_start", {
      paths: paths,
      outDir: $("batchOut").value.trim(),
      recipe: recipe,
      format: $("exportFormat").value,
      quality: Number($("exportQuality").value) || 90
    }).then(function () {
      if (batchTimer) clearInterval(batchTimer);
      batchTimer = setInterval(pollBatch, 400);
      pollBatch();
    }).catch(fail);
  });
  $("batchCancel").addEventListener("click", function () {
    invoke("batch_cancel").then(pollBatch).catch(fail);
  });

  $("reportBtn").addEventListener("click", function () {
    invoke("spike_report").then(function (lines) {
      var extra = "";
      if (performance && performance.memory) {
        extra = "\nJS heap " +
          Math.round(performance.memory.usedJSHeapSize / 1048576) +
          " MB (bukan RAM proses)";
      }
      $("reportBox").textContent = lines.join("\n") + extra;
    }).catch(fail);
  });

  $("langToggle").addEventListener("click", function () {
    lang = lang === "id" ? "en" : "id";
    applyLang();
  });
  $("themeToggle").addEventListener("click", function () {
    var html = document.documentElement;
    html.setAttribute("data-theme",
      html.getAttribute("data-theme") === "dark" ? "light" : "dark");
  });

  document.addEventListener("keydown", function (e) {
    var tag = (e.target.tagName || "").toLowerCase();
    if (e.ctrlKey && e.key.toLowerCase() === "o") {
      e.preventDefault(); $("pathInput").focus();
    } else if (e.ctrlKey && e.key.toLowerCase() === "z") {
      e.preventDefault(); $("undoBtn").click();
    } else if (e.ctrlKey && e.key.toLowerCase() === "y") {
      e.preventDefault(); $("redoBtn").click();
    } else if (e.ctrlKey && e.key.toLowerCase() === "e") {
      e.preventDefault(); $("exportBtn").click();
    } else if (tag !== "input" && tag !== "textarea" && tag !== "select") {
      if (e.key === "+" || e.key === "=") setZoom(zoom * 1.25);
      else if (e.key === "-") setZoom(zoom / 1.25);
      else if (e.key === "0") fitZoom();
      else if (e.key === "1" && doc) setZoom(doc.width / doc.proxyW);
      else if (e.key === "Escape") {
        mode = "pan";
        $("brushToggle").setAttribute("aria-pressed", "false");
        $("pickerToggle").setAttribute("aria-pressed", "false");
        stage.classList.remove("brush");
      }
    }
  });

  applyLang();
  invoke("app_info").then(function (info) {
    setStatus(t("ready"), info);
  }).catch(function () {});
})();
