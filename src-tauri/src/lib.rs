//! Rovira Dev 0.1.0 spike fondasi.
//! Rust memegang piksel, berkas, resep, batch, metadata, ekspor.
//! UI web hanya panel, overlay, dan pratinjau proxy.

mod batch;
mod metadata;
mod pipeline;
mod recipe;
mod security;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use batch::{BatchShared, SharedBatch};
use image::DynamicImage;
use pipeline::{
    decode_bytes, decode_path, encode_image, extension_for, hash_file, parse_format,
    proxy_data_url, sha256_hex, tile_data_url,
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
    decoded: DynamicImage,
    format: String,
    orig_hash: String,
    /// Cache render resep terakhir untuk tile dan proxy ulang.
    render_cache: Option<(String, DynamicImage)>,
}

#[derive(Default)]
struct AppState {
    doc: Option<Document>,
    dropped: Vec<String>,
    log: Vec<String>,
    batch: SharedBatch,
    batch_cancel: Arc<AtomicBool>,
}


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
    ms: u128,
}

fn lock<'a>(state: &'a tauri::State<'_, Mutex<AppState>>) -> std::sync::MutexGuard<'a, AppState> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

fn recipe_key(recipe: &Recipe) -> String {
    serde_json::to_string(recipe).unwrap_or_default()
}

/// Render resep dari sumber, memakai cache satu entri.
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

#[tauri::command]
fn open_image(state: tauri::State<'_, Mutex<AppState>>, path: String) -> Result<OpenResult, String> {
    let started = Instant::now();
    let path_buf = PathBuf::from(&path);
    let orig_hash = hash_file(&path_buf)?;
    let decoded = decode_path(&path_buf)?;
    let exif = metadata::read_exif_path(&path_buf);
    let (w, h) = image::GenericImageView::dimensions(&decoded.image);
    let (proxy, pw, ph) = proxy_data_url(&decoded.image)?;
    let name = path_buf
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());
    let format = decoded.format.clone();
    let mut s = lock(&state);
    s.doc = Some(Document {
        name: name.clone(),
        source: Source::Path(path_buf),
        decoded: decoded.image,
        format: format.clone(),
        orig_hash: orig_hash.clone(),
        render_cache: None,
    });
    let ms = started.elapsed().as_millis();
    s.log.push(format!("buka {name} {w}x{h} {format} {ms} ms"));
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
        ms,
    })
}

/// Paste clipboard: UI mengirim byte gambar sesudah perintah
/// pengguna. Sumber disimpan di memori, tidak ditulis ke disk.
#[tauri::command]
fn open_bytes(state: tauri::State<'_, Mutex<AppState>>, name: String, base64_data: String) -> Result<OpenResult, String> {
    let started = Instant::now();
    let bytes = STANDARD
        .decode(base64_data.as_bytes())
        .map_err(|e| format!("data clipboard tidak valid: {e}"))?;
    if bytes.len() > 200_000_000 {
        return Err("data clipboard terlalu besar".to_string());
    }
    let orig_hash = sha256_hex(&bytes);
    let decoded = decode_bytes(&bytes)?;
    let exif = metadata::read_exif_bytes(&bytes);
    let (w, h) = image::GenericImageView::dimensions(&decoded.image);
    let (proxy, pw, ph) = proxy_data_url(&decoded.image)?;
    let format = decoded.format.clone();
    let mut s = lock(&state);
    s.doc = Some(Document {
        name: name.clone(),
        source: Source::Bytes(bytes),
        decoded: decoded.image,
        format: format.clone(),
        orig_hash: orig_hash.clone(),
        render_cache: None,
    });
    let ms = started.elapsed().as_millis();
    s.log.push(format!("paste {name} {w}x{h} {format} {ms} ms"));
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
        ms,
    })
}

/// Render final resep di Rust. Dipanggil saat transaksi slider
/// selesai atau operasi dikomit, bukan tiap gerakan slider.
#[tauri::command]
fn render_recipe(state: tauri::State<'_, Mutex<AppState>>, recipe: Recipe) -> Result<RenderResult, String> {
    let started = Instant::now();
    let mut s = lock(&state);
    let doc = s.doc.as_mut().ok_or("belum ada gambar terbuka")?;
    let rendered = render_cached(doc, &recipe)?;
    let (w, h) = image::GenericImageView::dimensions(&rendered);
    let (proxy, pw, ph) = proxy_data_url(&rendered)?;
    let ms = started.elapsed().as_millis();
    s.log.push(format!("render resep {w}x{h} {ms} ms"));
    Ok(RenderResult {
        proxy,
        width: w,
        height: h,
        proxy_width: pw,
        proxy_height: ph,
        ms,
    })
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
fn get_tile(state: tauri::State<'_, Mutex<AppState>>, recipe: Recipe, x: u32, y: u32) -> Result<TileResult, String> {
    let started = Instant::now();
    let mut s = lock(&state);
    let doc = s.doc.as_mut().ok_or("belum ada gambar terbuka")?;
    let rendered = render_cached(doc, &recipe)?;
    let (tile, tw, th) = tile_data_url(&rendered, x, y)?;
    Ok(TileResult {
        tile,
        x,
        y,
        width: tw,
        height: th,
        ms: started.elapsed().as_millis(),
    })
}

/// Ekspor salinan. Folder dan nama dari UI divalidasi Rust.
/// Tabrakan nama diberi nomor. Berkas asli tidak pernah ditimpa:
/// bila tujuan sama dengan sumber, nama diberi nomor juga.
#[tauri::command]
fn export_image(
    state: tauri::State<'_, Mutex<AppState>>,
    recipe: Recipe,
    out_dir: String,
    file_name: String,
    format: String,
    quality: u8,
) -> Result<ExportResult, String> {
    let started = Instant::now();
    let parsed = parse_format(&format)?;
    let mut s = lock(&state);
    let doc = s.doc.as_mut().ok_or("belum ada gambar terbuka")?;
    let orig_before = doc.orig_hash.clone();
    let source_path = match &doc.source {
        Source::Path(p) => Some(p.clone()),
        Source::Bytes(_) => None,
    };
    let rendered = render_cached(doc, &recipe)?;
    let bytes = encode_image(&rendered, &format, quality)?;
    let has_gps = metadata::bytes_have_gps(&bytes);
    let stem = match file_name.rfind('.') {
        Some(i) if i > 0 => file_name[..i].to_string(),
        _ => file_name.clone(),
    };
    let final_name = format!("{stem}.{}", extension_for(parsed));
    validate_file_name(&final_name)?;
    let dir = PathBuf::from(&out_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("folder tujuan tidak bisa dibuat: {e}"))?;
    let mut target = unique_path(&safe_join(&dir, &final_name)?);
    if let Some(src) = &source_path {
        if &target == src {
            target = unique_path(&dir.join(format!("{stem} (salinan).{}", extension_for(parsed))));
        }
    }
    write_atomic(&target, &bytes)?;
    let orig_after = match &source_path {
        Some(p) => hash_file(p)?,
        None => orig_before.clone(),
    };
    let ms = started.elapsed().as_millis();
    s.log.push(format!(
        "ekspor {} {} byte {ms} ms gps={has_gps}",
        target.display(),
        bytes.len()
    ));
    Ok(ExportResult {
        path: target.to_string_lossy().to_string(),
        bytes: bytes.len(),
        hash: sha256_hex(&bytes),
        orig_hash_before: orig_before,
        orig_hash_after: orig_after,
        has_gps,
        ms,
    })
}

#[tauri::command]
fn batch_start(
    state: tauri::State<'_, Mutex<AppState>>,
    paths: Vec<String>,
    out_dir: String,
    recipe: Recipe,
    format: String,
    quality: u8,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("daftar batch kosong".to_string());
    }
    if paths.len() > 10_000 {
        return Err("batch spike dibatasi 10000 berkas".to_string());
    }
    let (shared, cancel) = {
        let s = lock(&state);
        if s.batch.lock().unwrap_or_else(|e| e.into_inner()).running {
            return Err("batch lain masih berjalan".to_string());
        }
        (s.batch.clone(), s.batch_cancel.clone())
    };
    cancel.store(false, Ordering::Relaxed);
    let sources: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    std::thread::spawn(move || {
        batch::run_batch(
            sources,
            PathBuf::from(out_dir),
            recipe,
            format,
            quality,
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
fn batch_status(state: tauri::State<'_, Mutex<AppState>>) -> BatchStatus {
    let shared = {
        let s = lock(&state);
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
fn batch_cancel(state: tauri::State<'_, Mutex<AppState>>) {
    let s = lock(&state);
    s.batch_cancel.store(true, Ordering::Relaxed);
}

/// Path hasil drag and drop dari Explorer, diambil UI lewat
/// polling. Pola sama dengan take_pending_message di Blitzeur.
#[tauri::command]
fn take_dropped(state: tauri::State<'_, Mutex<AppState>>) -> Vec<String> {
    let mut s = lock(&state);
    std::mem::take(&mut s.dropped)
}

#[tauri::command]
fn spike_report(state: tauri::State<'_, Mutex<AppState>>) -> Vec<String> {
    let s = lock(&state);
    let mut lines = s.log.clone();
    if let Some(doc) = &s.doc {
        lines.push(format!(
            "dokumen {} format {} hash asli {}",
            doc.name, doc.format, doc.orig_hash
        ));
    }
    lines
}

#[tauri::command]
fn app_info() -> String {
    "Rovira Dev 0.1.0 spike".to_string()
}

pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(AppState {
            doc: None,
            dropped: Vec::new(),
            log: Vec::new(),
            batch: Arc::new(Mutex::new(BatchShared::default())),
            batch_cancel: Arc::new(AtomicBool::new(false)),
        }))
        .invoke_handler(tauri::generate_handler![
            open_image,
            open_bytes,
            render_recipe,
            get_tile,
            export_image,
            batch_start,
            batch_status,
            batch_cancel,
            take_dropped,
            spike_report,
            app_info
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) = event {
                if let Some(state) = window.try_state::<Mutex<AppState>>() {
                    let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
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
