//! Rovira Dev 0.10.0 (tahap 0.5-0.9 + poles tahap 6).
//! Rust memegang piksel, berkas, resep, batch, metadata, ekspor.
//! UI web hanya panel, overlay, dan pratinjau proxy.
//!
//! Perintah berat (buka, render, ekspor, pindai, gabung, belah,
//! histogram, tile, pratinjau batch, kolase, GIF, dialog) adalah
//! async dan berjalan di spawn_blocking, jadi thread utama UI
//! tidak membeku. Kunci AppState hanya dipegang sebentar untuk
//! mengambil/menyimpan Arc dokumen; kerja berat memegang kunci
//! dokumennya sendiri di thread blocking.

mod batch;
mod draw;
mod fonts;
mod layout;
mod metadata;
mod pipeline;
mod project;
mod recipe;
mod security;
mod viewer;
mod windows_ops;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use batch::{BatchOptions, BatchShared, SharedBatch};
use image::DynamicImage;
use pipeline::{
    decode_bytes, decode_path, encode_image, encode_with_icc, extension_for, format_note,
    hash_file, parse_format, parse_hex_color, proxy_data_url, sha256_hex, tile_data_url,
};
use recipe::{apply_recipe, Recipe};
use security::{safe_join, unique_path, validate_file_name, write_atomic};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{DragDropEvent, Manager, WindowEvent};

enum Source {
    Path(PathBuf),
    Bytes(Vec<u8>),
}

struct Document {
    name: String,
    source: Source,
    /// Piksel sumber sesudah orientasi EXIF diterapkan.
    decoded: DynamicImage,
    format: String,
    orig_hash: String,
    /// Profil ICC sumber untuk ekspor format sama.
    icc_profile: Option<Vec<u8>>,
    frame_count: Option<u32>,
    /// Cache render resep terakhir untuk tile dan proxy ulang.
    render_cache: Option<(String, DynamicImage)>,
}

type SharedDoc = Arc<Mutex<Document>>;

#[derive(Default)]
struct AppState {
    doc: Option<SharedDoc>,
    dropped: Vec<String>,
    log: Vec<String>,
    batch: SharedBatch,
    batch_cancel: Arc<AtomicBool>,
}

type SharedState = Arc<Mutex<AppState>>;

#[derive(Serialize)]
struct OpenResult {
    name: String,
    format: String,
    width: u32,
    height: u32,
    proxy: String,
    proxy_width: u32,
    proxy_height: u32,
    orig_hash: String,
    exif: metadata::ExifInfo,
    /// Jumlah frame GIF animasi; None untuk format lain.
    frame_count: Option<u32>,
    /// Catatan untuk pengguna, mis. GIF hanya frame pertama.
    note: Option<String>,
    ms: u128,
}

#[derive(Serialize)]
struct RenderResult {
    proxy: String,
    width: u32,
    height: u32,
    proxy_width: u32,
    proxy_height: u32,
    ms: u128,
}

#[derive(Serialize)]
struct ExportResult {
    path: String,
    bytes: usize,
    hash: String,
    orig_hash_before: String,
    orig_hash_after: String,
    has_gps: bool,
    /// Profil ICC sumber ikut tersalin (format sama).
    icc_copied: bool,
    /// Catatan jujur, mis. WebP lossless/ICC tersalin. Kosong
    /// bila tidak ada yang perlu dicatat.
    note: String,
    ms: u128,
}

fn lock_state(state: &SharedState) -> std::sync::MutexGuard<'_, AppState> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

fn lock_doc(doc: &SharedDoc) -> std::sync::MutexGuard<'_, Document> {
    doc.lock().unwrap_or_else(|e| e.into_inner())
}

/// Jalankan kerja berat di thread blocking Tauri.
async fn blocking<T, F>(work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| format!("pekerjaan latar gagal: {e}"))?
}

fn current_doc(state: &SharedState) -> Result<SharedDoc, String> {
    lock_state(state)
        .doc
        .clone()
        .ok_or_else(|| "belum ada gambar terbuka".to_string())
}

fn recipe_key(recipe: &Recipe) -> String {
    serde_json::to_string(recipe).unwrap_or_default()
}

/// Render resep dari sumber, memakai cache satu entri.
/// Pemanggil memegang kunci dokumen di thread blocking.
fn render_cached(doc: &mut Document, recipe: &Recipe) -> Result<DynamicImage, String> {
    let key = recipe_key(recipe);
    if let Some((k, img)) = &doc.render_cache {
        if *k == key {
            return Ok(img.clone());
        }
    }
    let rendered = apply_recipe(&doc.decoded, recipe)?;
    doc.render_cache = Some((key, rendered.clone()));
    Ok(rendered)
}

fn gif_note(frame_count: Option<u32>) -> Option<String> {
    match frame_count {
        Some(n) if n > 1 => Some(format!(
            "GIF animasi {n} frame: yang ditampilkan dan diedit adalah frame pertama."
        )),
        _ => None,
    }
}


#[tauri::command]
async fn viewer_large_preview(
    path: String,
    max_side: u32,
    zoom_mode: String,
    generation: u64,
    tile_x: u32,
    tile_y: u32,
    tile_size: u32,
) -> Result<viewer::LargePreview, String> {
    blocking(move || {
        viewer::large_preview(
            &PathBuf::from(&path),
            max_side,
            &zoom_mode,
            generation,
            tile_x,
            tile_y,
            tile_size,
        )
    })
    .await
}

#[tauri::command]
async fn open_image(
    state: tauri::State<'_, SharedState>,
    path: String,
) -> Result<OpenResult, String> {
    let state = state.inner().clone();
    blocking(move || {
        let started = Instant::now();
        let path_buf = PathBuf::from(&path);
        let orig_hash = hash_file(&path_buf)?;
        let decoded = decode_path(&path_buf)?;
        let mut exif = metadata::read_exif_path(&path_buf);
        exif.frame_count = decoded.frame_count;
        exif.orientation_value = decoded.orientation;
        let (w, h) = image::GenericImageView::dimensions(&decoded.image);
        let (proxy, pw, ph) = proxy_data_url(&decoded.image)?;
        let name = path_buf
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        let format = decoded.format.clone();
        let frame_count = decoded.frame_count;
        let doc: SharedDoc = Arc::new(Mutex::new(Document {
            name: name.clone(),
            source: Source::Path(path_buf),
            decoded: decoded.image,
            format: format.clone(),
            orig_hash: orig_hash.clone(),
            icc_profile: decoded.icc_profile,
            frame_count,
            render_cache: None,
        }));
        let ms = started.elapsed().as_millis();
        {
            let mut s = lock_state(&state);
            s.doc = Some(doc);
            s.log.push(format!("buka {name} {w}x{h} {format} {ms} ms"));
        }
        Ok(OpenResult {
            name,
            format,
            width: w,
            height: h,
            proxy,
            proxy_width: pw,
            proxy_height: ph,
            orig_hash,
            exif,
            frame_count,
            note: gif_note(frame_count),
            ms,
        })
    })
    .await
}

/// Paste clipboard: UI mengirim byte gambar sesudah perintah
/// pengguna. Sumber disimpan di memori, tidak ditulis ke disk.
#[tauri::command]
async fn open_bytes(
    state: tauri::State<'_, SharedState>,
    name: String,
    base64_data: String,
) -> Result<OpenResult, String> {
    let state = state.inner().clone();
    blocking(move || {
        let started = Instant::now();
        let bytes = STANDARD
            .decode(base64_data.as_bytes())
            .map_err(|e| format!("data clipboard tidak valid: {e}"))?;
        if bytes.len() > 200_000_000 {
            return Err("data clipboard terlalu besar".to_string());
        }
        let orig_hash = sha256_hex(&bytes);
        let decoded = decode_bytes(&bytes)?;
        let mut exif = metadata::read_exif_bytes(&bytes);
        exif.frame_count = decoded.frame_count;
        exif.orientation_value = decoded.orientation;
        let (w, h) = image::GenericImageView::dimensions(&decoded.image);
        let (proxy, pw, ph) = proxy_data_url(&decoded.image)?;
        let format = decoded.format.clone();
        let frame_count = decoded.frame_count;
        let doc: SharedDoc = Arc::new(Mutex::new(Document {
            name: name.clone(),
            source: Source::Bytes(bytes),
            decoded: decoded.image,
            format: format.clone(),
            orig_hash: orig_hash.clone(),
            icc_profile: decoded.icc_profile,
            frame_count,
            render_cache: None,
        }));
        let ms = started.elapsed().as_millis();
        {
            let mut s = lock_state(&state);
            s.doc = Some(doc);
            s.log.push(format!("paste {name} {w}x{h} {format} {ms} ms"));
        }
        Ok(OpenResult {
            name,
            format,
            width: w,
            height: h,
            proxy,
            proxy_width: pw,
            proxy_height: ph,
            orig_hash,
            exif,
            frame_count,
            note: gif_note(frame_count),
            ms,
        })
    })
    .await
}

/// Render final resep di Rust. Dipanggil saat transaksi slider
/// selesai atau operasi dikomit, bukan tiap gerakan slider.
#[tauri::command]
async fn render_recipe(
    state: tauri::State<'_, SharedState>,
    recipe: Recipe,
) -> Result<RenderResult, String> {
    let state = state.inner().clone();
    let doc = current_doc(&state)?;
    blocking(move || {
        let started = Instant::now();
        let rendered = {
            let mut doc = lock_doc(&doc);
            render_cached(&mut doc, &recipe)?
        };
        let (w, h) = image::GenericImageView::dimensions(&rendered);
        let (proxy, pw, ph) = proxy_data_url(&rendered)?;
        let ms = started.elapsed().as_millis();
        lock_state(&state)
            .log
            .push(format!("render resep {w}x{h} {ms} ms"));
        Ok(RenderResult {
            proxy,
            width: w,
            height: h,
            proxy_width: pw,
            proxy_height: ph,
            ms,
        })
    })
    .await
}

#[derive(Serialize)]
struct TileResult {
    tile: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    ms: u128,
}

#[tauri::command]
async fn get_tile(
    state: tauri::State<'_, SharedState>,
    recipe: Recipe,
    x: u32,
    y: u32,
) -> Result<TileResult, String> {
    let doc = current_doc(state.inner())?;
    blocking(move || {
        let started = Instant::now();
        let rendered = {
            let mut doc = lock_doc(&doc);
            render_cached(&mut doc, &recipe)?
        };
        let (tile, tw, th) = tile_data_url(&rendered, x, y)?;
        Ok(TileResult {
            tile,
            x,
            y,
            width: tw,
            height: th,
            ms: started.elapsed().as_millis(),
        })
    })
    .await
}

/// Tulis hasil ekspor dengan nama aman dan nomor bila tabrakan.
/// Berkas yang sudah ada, termasuk sumber, tidak pernah ditimpa.
fn write_export_file(
    bytes: &[u8],
    out_dir: &str,
    file_name: &str,
    format: image::ImageFormat,
) -> Result<PathBuf, String> {
    let stem = match file_name.rfind('.') {
        Some(i) if i > 0 => file_name[..i].to_string(),
        _ => file_name.to_string(),
    };
    let final_name = format!("{stem}.{}", extension_for(format));
    validate_file_name(&final_name)?;
    let dir = PathBuf::from(out_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("folder tujuan tidak bisa dibuat: {e}"))?;
    let target = unique_path(&safe_join(&dir, &final_name)?);
    write_atomic(&target, bytes)?;
    Ok(target)
}

/// Ekspor salinan. Folder dan nama dari UI divalidasi Rust.
/// Tabrakan nama diberi nomor. Berkas asli tidak pernah ditimpa:
/// bila tujuan sama dengan sumber, nama diberi nomor juga.
/// Piksel sudah tegak (orientasi diterapkan saat decode) dan
/// ekspor tidak membawa EXIF/GPS; profil ICC disalin hanya bila
/// format tujuan sama dengan format sumber.
#[tauri::command]
async fn export_image(
    state: tauri::State<'_, SharedState>,
    recipe: Recipe,
    out_dir: String,
    file_name: String,
    format: String,
    quality: u8,
) -> Result<ExportResult, String> {
    let state = state.inner().clone();
    let doc = current_doc(&state)?;
    blocking(move || {
        let started = Instant::now();
        let parsed = parse_format(&format)?;
        let (rendered, orig_before, source_path, source_format, icc) = {
            let mut doc = lock_doc(&doc);
            let rendered = render_cached(&mut doc, &recipe)?;
            let source_path = match &doc.source {
                Source::Path(p) => Some(p.clone()),
                Source::Bytes(_) => None,
            };
            (
                rendered,
                doc.orig_hash.clone(),
                source_path,
                doc.format.clone(),
                doc.icc_profile.clone(),
            )
        };
        let icc_ref = if format.eq_ignore_ascii_case(&source_format) {
            icc.as_deref()
        } else {
            None
        };
        let (bytes, icc_copied) = encode_with_icc(&rendered, &format, quality, icc_ref)?;
        let has_gps = metadata::bytes_have_gps(&bytes);
        let target = write_export_file(&bytes, &out_dir, &file_name, parsed)?;
        let orig_after = match &source_path {
            Some(p) => hash_file(p)?,
            None => orig_before.clone(),
        };
        let ms = started.elapsed().as_millis();
        lock_state(&state).log.push(format!(
            "ekspor {} {} byte {ms} ms gps={has_gps}",
            target.display(),
            bytes.len()
        ));
        let mut notes: Vec<String> = Vec::new();
        if let Some(note) = format_note(&format) {
            notes.push(note.to_string());
        }
        if icc_copied {
            notes.push("Profil ICC sumber disalin.".to_string());
        }
        Ok(ExportResult {
            path: target.to_string_lossy().to_string(),
            bytes: bytes.len(),
            hash: sha256_hex(&bytes),
            orig_hash_before: orig_before,
            orig_hash_after: orig_after,
            has_gps,
            icc_copied,
            note: notes.join(" "),
            ms,
        })
    })
    .await
}

/// Mulai batch. recipe opsional: null/kosong berarti batch tanpa
/// resep Editor (saklar resep mati di UI); objek resep berarti
/// resep itu diterapkan ke tiap berkas. options.copyOnly true
/// berarti rename murni salin byte. Coba lagi berkas gagal
/// dilakukan UI dengan mengirim ulang path yang gagal.
#[tauri::command]
async fn batch_start(
    state: tauri::State<'_, SharedState>,
    paths: Vec<String>,
    out_dir: String,
    recipe: Option<Recipe>,
    format: String,
    quality: u8,
    options: Option<BatchOptions>,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("daftar batch kosong".to_string());
    }
    if paths.len() > 10_000 {
        return Err("batch dibatasi 10000 berkas".to_string());
    }
    let (shared, cancel) = {
        let s = lock_state(state.inner());
        if s.batch.lock().unwrap_or_else(|e| e.into_inner()).running {
            return Err("batch lain masih berjalan".to_string());
        }
        (s.batch.clone(), s.batch_cancel.clone())
    };
    cancel.store(false, Ordering::Relaxed);
    let sources: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let options = options.unwrap_or_default();
    std::thread::spawn(move || {
        batch::run_batch(
            sources,
            PathBuf::from(out_dir),
            recipe,
            format,
            quality,
            options,
            cancel,
            shared,
        );
    });
    Ok(())
}

#[derive(Serialize)]
struct BatchStatus {
    running: bool,
    items: Vec<batch::BatchItem>,
    total_ms: Option<u128>,
    report_path: Option<String>,
}

#[tauri::command]
fn batch_status(state: tauri::State<'_, SharedState>) -> BatchStatus {
    let shared = {
        let s = lock_state(state.inner());
        s.batch.clone()
    };
    let b = shared.lock().unwrap_or_else(|e| e.into_inner());
    BatchStatus {
        running: b.running,
        items: b.items.clone(),
        total_ms: b.total_ms,
        report_path: b.report_path.clone(),
    }
}

#[tauri::command]
fn batch_cancel(state: tauri::State<'_, SharedState>) {
    let s = lock_state(state.inner());
    s.batch_cancel.store(true, Ordering::Relaxed);
}

/// Pratinjau satu berkas batch dengan langkah batch sungguhan
/// (resep bila dikirim, resize, watermark, format dari
/// options.format). Tidak mengubah dokumen Editor.
#[tauri::command]
async fn batch_preview(
    path: String,
    options: BatchOptions,
    recipe: Option<Recipe>,
) -> Result<batch::BatchPreview, String> {
    blocking(move || batch::batch_preview(&PathBuf::from(path), &options, recipe.as_ref())).await
}

#[derive(Serialize)]
struct PixelPick {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
    /// "#RRGGBB", atau "#RRGGBBAA" bila alpha di bawah 255.
    hex: String,
}

/// Pipet piksel asli: koordinat piksel sesudah orientasi EXIF,
/// dibaca dari decode penuh, bukan dari proxy pratinjau.
#[tauri::command]
async fn pick_pixel(path: String, x: u32, y: u32) -> Result<PixelPick, String> {
    blocking(move || {
        let decoded = decode_path(&PathBuf::from(path))?;
        let (w, h) = image::GenericImageView::dimensions(&decoded.image);
        if x >= w || y >= h {
            return Err(format!("koordinat pipet {x},{y} di luar gambar {w}x{h}"));
        }
        let p = decoded.image.to_rgba8();
        let px = p.get_pixel(x, y).0;
        let hex = if px[3] == 255 {
            format!("#{:02X}{:02X}{:02X}", px[0], px[1], px[2])
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", px[0], px[1], px[2], px[3])
        };
        Ok(PixelPick {
            r: px[0],
            g: px[1],
            b: px[2],
            a: px[3],
            hex,
        })
    })
    .await
}

/// Dialog native Buka berkas (rfd). None bila dibatalkan.
#[tauri::command]
async fn dialog_open_file(title: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().add_filter(
            "Gambar",
            &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"],
        );
        if let Some(title) = title.as_deref() {
            if !title.trim().is_empty() {
                dialog = dialog.set_title(title);
            }
        }
        dialog
            .pick_file()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Dialog native Buka folder (rfd). None bila dibatalkan.
#[tauri::command]
async fn dialog_open_folder() -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        rfd::FileDialog::new()
            .pick_folder()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Dialog native Simpan berkas (rfd). None bila dibatalkan.
/// Tanpa filter supaya ekstensi tidak diubah dialog.
#[tauri::command]
async fn dialog_save_file(default_name: Option<String>) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new();
        if let Some(name) = default_name.as_deref() {
            if !name.trim().is_empty() {
                dialog = dialog.set_file_name(name);
            }
        }
        dialog
            .save_file()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .ok()
    .flatten()
}

/// Path hasil drag and drop dari Explorer, diambil UI lewat
/// polling. Pola sama dengan take_pending_message di Blitzeur.
#[tauri::command]
fn take_dropped(state: tauri::State<'_, SharedState>) -> Vec<String> {
    let mut s = lock_state(state.inner());
    std::mem::take(&mut s.dropped)
}

/// Pindai folder non-rekursif untuk Penampil dengan thumbnail.
/// Untuk folder besar UI memakai scan_folder_metadata + grid
/// virtual; perintah ini tetap untuk kompatibilitas.
#[tauri::command]
async fn scan_folder(
    path: String,
    sort: Option<String>,
    limit: Option<usize>,
) -> Result<viewer::ScanResult, String> {
    blocking(move || {
        viewer::scan_folder(
            &PathBuf::from(path),
            sort.as_deref().unwrap_or("name"),
            limit.unwrap_or(viewer::SCAN_LIMIT_MAX),
        )
    })
    .await
}

#[tauri::command]
async fn list_dirs(path: Option<String>) -> Result<viewer::DirListing, String> {
    blocking(move || viewer::list_dirs(path.as_deref().unwrap_or(""))).await
}

#[tauri::command]
async fn combine_preview(
    paths: Vec<String>,
    mode: String,
    cols: Option<u32>,
    gap: Option<u32>,
    bg: Option<String>,
    label: Option<bool>,
) -> Result<layout::CombinePreview, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let bg = parse_hex_color(bg.as_deref().unwrap_or("#ffffff"))?;
        layout::combine_preview(
            &paths,
            &mode,
            cols.unwrap_or(0),
            gap.unwrap_or(0),
            bg,
            label.unwrap_or(false),
        )
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn combine_export(
    paths: Vec<String>,
    mode: String,
    cols: Option<u32>,
    gap: Option<u32>,
    bg: Option<String>,
    label: Option<bool>,
    out_dir: String,
    file_name: String,
    format: String,
    quality: u8,
) -> Result<ExportResult, String> {
    blocking(move || {
        let started = Instant::now();
        let parsed = parse_format(&format)?;
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let combined_hash = |paths: &[PathBuf]| -> Result<String, String> {
            let mut joined = String::new();
            for path in paths {
                joined.push_str(&hash_file(path)?);
            }
            Ok(sha256_hex(joined.as_bytes()))
        };
        let orig_before = combined_hash(&paths)?;
        let bg = parse_hex_color(bg.as_deref().unwrap_or("#ffffff"))?;
        let (img, _, _, _) = layout::combine_render(
            &paths,
            &mode,
            cols.unwrap_or(0),
            gap.unwrap_or(0),
            bg,
            label.unwrap_or(false),
            None,
        )?;
        // Format tanpa alpha diratakan ke latar pilihan saat encode.
        // Gabungan banyak sumber tidak membawa ICC sumber mana pun.
        let bytes = if parsed == image::ImageFormat::Jpeg {
            let flat = pipeline::flatten_to_color(&img, bg);
            encode_image(&flat, &format, quality)?
        } else {
            encode_image(&img, &format, quality)?
        };
        let has_gps = metadata::bytes_have_gps(&bytes);
        let target = write_export_file(&bytes, &out_dir, &file_name, parsed)?;
        let orig_after = combined_hash(&paths)?;
        Ok(ExportResult {
            path: target.to_string_lossy().to_string(),
            bytes: bytes.len(),
            hash: sha256_hex(&bytes),
            orig_hash_before: orig_before,
            orig_hash_after: orig_after,
            has_gps,
            icc_copied: false,
            note: format_note(&format).unwrap_or_default().to_string(),
            ms: started.elapsed().as_millis(),
        })
    })
    .await
}

#[tauri::command]
async fn split_preview(
    path: String,
    rows: u32,
    cols: u32,
    gap: Option<u32>,
    overlap: Option<u32>,
) -> Result<layout::SplitPreview, String> {
    blocking(move || {
        layout::split_preview(
            &PathBuf::from(path),
            rows,
            cols,
            gap.unwrap_or(0),
            overlap.unwrap_or(0),
        )
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn split_export(
    path: String,
    rows: u32,
    cols: u32,
    gap: Option<u32>,
    overlap: Option<u32>,
    out_dir: String,
    base_name: String,
    format: String,
    quality: u8,
) -> Result<layout::SplitExport, String> {
    blocking(move || {
        layout::split_export(
            &PathBuf::from(path),
            rows,
            cols,
            gap.unwrap_or(0),
            overlap.unwrap_or(0),
            &PathBuf::from(out_dir),
            &base_name,
            &format,
            quality,
        )
    })
    .await
}

/// Pratinjau kolase grid: sel seragam potong tengah, jarak dan
/// warna latar dari UI.
#[tauri::command]
async fn collage_preview(
    paths: Vec<String>,
    cols: u32,
    gap: u32,
    background: String,
) -> Result<layout::LayoutPreview, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let bg = parse_hex_color(&background)?;
        layout::collage_preview(&paths, cols, gap, bg)
    })
    .await
}

/// Ekspor kolase ke folder tujuan (kolase.<format>, nomor bila
/// tabrakan).
#[tauri::command]
async fn collage_export(
    paths: Vec<String>,
    cols: u32,
    gap: u32,
    background: String,
    out_dir: String,
    format: String,
    quality: u8,
) -> Result<layout::LayoutReport, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let bg = parse_hex_color(&background)?;
        layout::collage_export(&paths, cols, gap, bg, &PathBuf::from(out_dir), &format, quality)
    })
    .await
}

/// Buat GIF animasi dari beberapa gambar ke out_path (.gif).
#[tauri::command]
async fn gif_create(
    paths: Vec<String>,
    out_path: String,
    delay_ms: u32,
    max_width: u32,
) -> Result<layout::LayoutReport, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        layout::gif_create(&paths, &PathBuf::from(out_path), delay_ms, max_width)
    })
    .await
}

#[tauri::command]
async fn save_project(path: String, project_json: String) -> Result<(), String> {
    blocking(move || project::save_project(&PathBuf::from(path), &project_json)).await
}

#[tauri::command]
async fn open_project(path: String) -> Result<String, String> {
    blocking(move || project::open_project(&PathBuf::from(path))).await
}

/// Histogram dokumen terbuka: render resep terakhir bila ada,
/// selain itu sumber. 64 bin per kanal, termasuk luma.
#[tauri::command]
async fn histogram(
    state: tauri::State<'_, SharedState>,
) -> Result<viewer::Histogram, String> {
    let doc = current_doc(state.inner())?;
    blocking(move || {
        let img = {
            let doc = lock_doc(&doc);
            match &doc.render_cache {
                Some((_, rendered)) => rendered.clone(),
                None => doc.decoded.clone(),
            }
        };
        Ok(viewer::histogram(&img))
    })
    .await
}


/// Pindai metadata saja (tanpa decode thumbnail) sampai 10.000
/// berkas. Grid virtual meminta thumbnail baris terlihat lewat
/// thumbnails_for.
#[tauri::command]
async fn scan_folder_metadata(
    path: String,
    sort: Option<String>,
    limit: Option<usize>,
) -> Result<viewer::ScanResult, String> {
    blocking(move || {
        viewer::scan_folder_metadata(
            &PathBuf::from(path),
            sort.as_deref().unwrap_or("name"),
            limit.unwrap_or(viewer::SCAN_LIMIT_MAX),
        )
    })
    .await
}

/// Thumbnail untuk daftar path (maks 120 per panggilan), dari
/// cache memori/disk bila ada. Item gagal jadi item galat.
#[tauri::command]
async fn thumbnails_for(paths: Vec<String>) -> Result<Vec<viewer::ScanItem>, String> {
    blocking(move || {
        let mut items = Vec::new();
        for path in paths.into_iter().take(120) {
            match viewer::thumbnail_for(&PathBuf::from(&path)) {
                Ok(item) => items.push(item),
                Err(e) => items.push(viewer::ScanItem {
                    path: path.clone(),
                    name: PathBuf::from(&path)
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    size: 0,
                    modified: None,
                    width: None,
                    height: None,
                    format: None,
                    thumb: None,
                    error: Some(e),
                }),
            }
        }
        Ok(items)
    })
    .await
}

#[tauri::command]
async fn thumb_cache_stats() -> Result<viewer::ThumbCacheStats, String> {
    blocking(|| Ok(viewer::thumb_cache_stats())).await
}

#[tauri::command]
async fn clear_thumb_cache() -> Result<viewer::ThumbCacheStats, String> {
    blocking(viewer::clear_thumb_cache).await
}

/// Daftar font sistem untuk teks/watermark. Kosong berarti UI
/// menampilkan fallback huruf bitmap jujur.
#[tauri::command]
async fn list_fonts() -> Result<Vec<fonts::FontInfo>, String> {
    blocking(|| Ok(fonts::list_system_fonts())).await
}

#[derive(Serialize)]
struct FilterInfo {
    id: String,
    name_id: String,
    name_en: String,
}

/// Daftar preset filter (untuk pilihan Batch tanpa dokumen).
#[tauri::command]
fn filter_list() -> Vec<FilterInfo> {
    recipe::FILTER_PRESETS
        .iter()
        .map(|(id, name_id, name_en, _)| FilterInfo {
            id: id.to_string(),
            name_id: name_id.to_string(),
            name_en: name_en.to_string(),
        })
        .collect()
}

#[derive(Serialize)]
struct FilterPreview {
    id: String,
    name_id: String,
    name_en: String,
    thumb: String,
}

/// Pratinjau thumbnail semua preset filter pada dokumen terbuka
/// (resep aktif diterapkan dulu, lalu preset di atasnya).
#[tauri::command]
async fn filter_previews(
    state: tauri::State<'_, SharedState>,
    recipe: Recipe,
    amount: Option<f32>,
) -> Result<Vec<FilterPreview>, String> {
    let doc = current_doc(state.inner())?;
    blocking(move || {
        let rendered = {
            let mut doc = lock_doc(&doc);
            render_cached(&mut doc, &recipe)?
        };
        let small = pipeline::resize_max_side(&rendered, 192);
        let amount = amount.unwrap_or(80.0);
        let mut previews = Vec::new();
        for (id, name_id, name_en, _) in recipe::FILTER_PRESETS {
            let filtered = recipe::apply_filter_preset(small.clone(), id, amount)?;
            let (thumb, _, _) = pipeline::scaled_data_url(&filtered, 192)?;
            previews.push(FilterPreview {
                id: id.to_string(),
                name_id: name_id.to_string(),
                name_en: name_en.to_string(),
                thumb,
            });
        }
        Ok(previews)
    })
    .await
}

/// Kolase templat bebas (hero-left, mosaic, polaroid-scatter,
/// dan lain-lain) atau grid lama.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn collage_template_preview(
    paths: Vec<String>,
    template: String,
    gap: u32,
    background: String,
    texts: Option<Vec<String>>,
) -> Result<layout::LayoutPreview, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let bg = parse_hex_color(&background)?;
        layout::collage_template_preview(&paths, &template, gap, bg, &texts.unwrap_or_default())
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn collage_template_export(
    paths: Vec<String>,
    template: String,
    gap: u32,
    background: String,
    texts: Option<Vec<String>>,
    out_dir: String,
    format: String,
    quality: u8,
) -> Result<layout::LayoutReport, String> {
    blocking(move || {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let bg = parse_hex_color(&background)?;
        layout::collage_template_export(
            &paths,
            &template,
            gap,
            bg,
            &texts.unwrap_or_default(),
            &PathBuf::from(out_dir),
            &format,
            quality,
        )
    })
    .await
}

/// GIF durasi per frame; urutan frames adalah urutan tampil.
#[tauri::command]
async fn gif_create_frames(
    frames: Vec<layout::GifFrameSpec>,
    out_path: String,
    delay_ms: u32,
    max_width: u32,
    repeat: Option<bool>,
) -> Result<layout::LayoutReport, String> {
    blocking(move || {
        layout::gif_create_frames(
            &frames,
            &PathBuf::from(out_path),
            delay_ms,
            max_width,
            repeat.unwrap_or(true),
        )
    })
    .await
}

/// Gambar resolusi penuh (PNG data URL) untuk dialog cetak sistem
/// lewat WebView2. Resep aktif ikut tercetak; GPS tidak ikut
/// karena encode dari piksel saja.
#[tauri::command]
async fn print_data_url(
    state: tauri::State<'_, SharedState>,
    recipe: Recipe,
) -> Result<String, String> {
    let doc = current_doc(state.inner())?;
    blocking(move || {
        let rendered = {
            let mut doc = lock_doc(&doc);
            render_cached(&mut doc, &recipe)?
        };
        let (w, h) = image::GenericImageView::dimensions(&rendered);
        // Batas wajar data URL cetak: sisi maks 6000 piksel.
        let img = if w.max(h) > 6000 {
            pipeline::resize_max_side(&rendered, 6000)
        } else {
            rendered
        };
        let bytes = encode_image(&img, "png", 100)?;
        Ok(format!(
            "data:image/png;base64,{}",
            STANDARD.encode(&bytes)
        ))
    })
    .await
}

/// Screen capture Windows (screen|window|region). UI meminta
/// konfirmasi pengguna sebelum memanggil perintah ini.
#[tauri::command]
async fn capture_screen(
    mode: String,
    x: Option<i32>,
    y: Option<i32>,
    width: Option<u32>,
    height: Option<u32>,
    delay_ms: Option<u32>,
) -> Result<windows_ops::CaptureResult, String> {
    blocking(move || {
        windows_ops::capture_screen(
            &mode,
            x.unwrap_or(0),
            y.unwrap_or(0),
            width.unwrap_or(0),
            height.unwrap_or(0),
            delay_ms.unwrap_or(0),
        )
    })
    .await
}

#[tauri::command]
async fn explorer_status() -> Result<windows_ops::ExplorerStatus, String> {
    blocking(|| Ok(windows_ops::explorer_status())).await
}

/// Integrasi Explorer opsional dari Pengaturan. Tidak memaksa:
/// menu konteks HKCU dan daftar Open with saja.
#[tauri::command]
async fn set_explorer_integration(
    context_menu: bool,
    file_assoc: bool,
) -> Result<windows_ops::ExplorerStatus, String> {
    blocking(move || windows_ops::set_explorer_integration(context_menu, file_assoc)).await
}

#[tauri::command]
fn spike_report(state: tauri::State<'_, SharedState>) -> Vec<String> {
    let (mut lines, doc) = {
        let s = lock_state(state.inner());
        (s.log.clone(), s.doc.clone())
    };
    if let Some(doc) = doc {
        let doc = lock_doc(&doc);
        let source_desc = match &doc.source {
            Source::Path(p) => p.to_string_lossy().to_string(),
            Source::Bytes(bytes) => format!("clipboard {} byte", bytes.len()),
        };
        lines.push(format!(
            "dokumen {} format {} hash asli {} sumber {} frame {:?}",
            doc.name, doc.format, doc.orig_hash, source_desc, doc.frame_count
        ));
    }
    lines
}

#[tauri::command]
fn app_info() -> String {
    "Rovira Dev 0.10.0".to_string()
}

pub fn run() {
    // Berkas dari menu konteks Explorer / Open with: argumen
    // pertama yang berupa berkas gambar masuk antre drop, UI
    // membukanya lewat polling take_dropped yang sama.
    let initial_dropped: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| {
            let path = PathBuf::from(arg);
            path.is_file()
                && path
                    .extension()
                    .map(|e| {
                        matches!(
                            e.to_string_lossy().to_ascii_lowercase().as_str(),
                            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "tif" | "tiff" | "gif"
                        )
                    })
                    .unwrap_or(false)
        })
        .take(1)
        .collect();
    tauri::Builder::default()
        .manage(Arc::new(Mutex::new(AppState {
            doc: None,
            dropped: initial_dropped,
            log: Vec::new(),
            batch: Arc::new(Mutex::new(BatchShared::default())),
            batch_cancel: Arc::new(AtomicBool::new(false)),
        })))
        .invoke_handler(tauri::generate_handler![
            open_image,
            open_bytes,
            render_recipe,
            get_tile,
            export_image,
            batch_start,
            batch_status,
            batch_cancel,
            batch_preview,
            pick_pixel,
            dialog_open_file,
            dialog_open_folder,
            dialog_save_file,
            take_dropped,
            scan_folder,
            list_dirs,
            combine_preview,
            combine_export,
            split_preview,
            split_export,
            collage_preview,
            collage_export,
            gif_create,
            save_project,
            open_project,
            histogram,
            scan_folder_metadata,
            thumbnails_for,
            viewer_large_preview,
            thumb_cache_stats,
            clear_thumb_cache,
            list_fonts,
            filter_list,
            filter_previews,
            collage_template_preview,
            collage_template_export,
            gif_create_frames,
            print_data_url,
            capture_screen,
            explorer_status,
            set_explorer_integration,
            spike_report,
            app_info
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                if let Some(state) = window.try_state::<SharedState>() {
                    let mut s = lock_state(state.inner());
                    s.dropped = paths
                        .iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Rovira Dev");
}
