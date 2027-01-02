//! Penampil: pindai folder non-rekursif dan histogram dokumen.
//! Berkas rusak menjadi item galat, bukan gagal total.

use crate::pipeline::{decode_path, dimensions_path, scaled_data_url};
use image::DynamicImage;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

/// Batas metadata satu folder. Grid virtual di UI hanya meminta
/// thumbnail untuk baris yang terlihat, jadi batas ini jauh di
/// atas 500 lama tanpa decode semua berkas.
pub const SCAN_LIMIT_MAX: usize = 10_000;
pub const THUMB_MAX_SIDE: u32 = 192;
pub const HISTOGRAM_BINS: usize = 64;

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"];


/// Cache thumbnail Penampil: kunci path + mtime (nanos) + ukuran
/// berkas + sisi thumbnail. Berkas yang berubah di disk otomatis
/// tidak kena cache lama. Batas entri dengan eviksi FIFO.
pub const THUMB_CACHE_MAX: usize = 1024;

#[derive(Clone, PartialEq, Eq, Hash)]
struct ThumbKey {
    path: String,
    modified_nanos: u128,
    size: u64,
    max_side: u32,
}

#[derive(Clone)]
struct ThumbEntry {
    width: u32,
    height: u32,
    format: String,
    thumb: String,
}

#[derive(Default)]
struct ThumbCache {
    map: HashMap<ThumbKey, ThumbEntry>,
    order: VecDeque<ThumbKey>,
}

impl ThumbCache {
    fn get(&self, key: &ThumbKey) -> Option<ThumbEntry> {
        self.map.get(key).cloned()
    }

    fn put(&mut self, key: ThumbKey, entry: ThumbEntry) {
        if self.map.insert(key.clone(), entry).is_none() {
            self.order.push_back(key);
        }
        while self.map.len() > THUMB_CACHE_MAX {
            match self.order.pop_front() {
                Some(oldest) => {
                    self.map.remove(&oldest);
                }
                None => break,
            }
        }
    }
}

fn thumb_cache() -> &'static Mutex<ThumbCache> {
    static CACHE: OnceLock<Mutex<ThumbCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(ThumbCache::default()))
}

fn thumb_key(path: &Path, size: u64, max_side: u32) -> Option<ThumbKey> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let modified_nanos = modified.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(ThumbKey {
        path: path.to_string_lossy().to_string(),
        modified_nanos,
        size,
        max_side,
    })
}

#[derive(Serialize)]
pub struct ScanItem {
    pub path: String,
    pub name: String,
    pub size: u64,
    /// Detik sejak epoch Unix, bila terbaca.
    pub modified: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub format: Option<String>,
    /// Data URL thumbnail sisi maks 192 piksel.
    pub thumb: Option<String>,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub struct ScanResult {
    pub items: Vec<ScanItem>,
    pub total: usize,
    pub truncated: bool,
}

/// Pindai satu folder, tidak rekursif. Hanya ekstensi gambar inti.
/// sort: "name" naik, "date" terbaru dulu, "size" terbesar dulu.
/// limit dijepit 1..500.
pub fn scan_folder(path: &Path, sort: &str, limit: usize) -> Result<ScanResult, String> {
    scan_folder_inner(path, sort, limit, true)
}

fn scan_folder_inner(
    path: &Path,
    sort: &str,
    limit: usize,
    with_thumbs: bool,
) -> Result<ScanResult, String> {
    if !path.is_dir() {
        return Err(format!("folder {} tidak ditemukan", path.display()));
    }
    let limit = limit.clamp(1, SCAN_LIMIT_MAX);
    let entries = std::fs::read_dir(path).map_err(|e| format!("folder tidak bisa dibaca: {e}"))?;
    let mut found: Vec<(std::path::PathBuf, String, u64, Option<u64>)> = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let file_path = entry.path();
        let is_file = entry
            .file_type()
            .map(|t| t.is_file())
            .unwrap_or_else(|_| file_path.is_file());
        if !is_file {
            continue;
        }
        let ext = file_path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let meta = entry.metadata().ok();
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs());
        found.push((file_path, name, size, modified));
    }
    match sort {
        "date" => found.sort_by(|a, b| {
            b.3.cmp(&a.3)
                .then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
        }),
        "size" => found.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
        }),
        // Dimensi diurut UI sesudah metadata terbaca; di sini nama
        // sebagai urutan stabil awal.
        "dimensions" => {
            found.sort_by(|a, b| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
        }
        _ => found.sort_by(|a, b| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())),
    }
    let total = found.len();
    let truncated = total > limit;
    let mut items = Vec::with_capacity(total.min(limit));
    for (file_path, name, size, modified) in found.into_iter().take(limit) {
        let mut item = ScanItem {
            path: file_path.to_string_lossy().to_string(),
            name,
            size,
            modified,
            width: None,
            height: None,
            format: None,
            thumb: None,
            error: None,
        };
        if !with_thumbs {
            match dimensions_path(&file_path) {
                Ok((w, h, format)) => {
                    item.width = Some(w);
                    item.height = Some(h);
                    item.format = Some(format);
                }
                Err(e) => item.error = Some(e),
            }
            items.push(item);
            continue;
        }
        // Cache thumbnail memori lalu disk: berkas sama
        // (path+mtime+ukuran) tidak di-decode ulang.
        let key = thumb_key(&file_path, size, THUMB_MAX_SIDE);
        if let Some(entry) = key.as_ref().and_then(|k| {
            thumb_cache()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(k)
                .or_else(|| disk_cache_get(k))
        }) {
            item.width = Some(entry.width);
            item.height = Some(entry.height);
            item.format = Some(entry.format);
            item.thumb = Some(entry.thumb);
            items.push(item);
            continue;
        }
        match dimensions_path(&file_path) {
            Ok((w, h, format)) => {
                item.width = Some(w);
                item.height = Some(h);
                item.format = Some(format);
            }
            Err(e) => {
                item.error = Some(e);
                items.push(item);
                continue;
            }
        }
        match decode_path(&file_path) {
            Ok(decoded) => match scaled_data_url(&decoded.image, THUMB_MAX_SIDE) {
                Ok((thumb, _, _)) => {
                    if let (Some(k), Some(w), Some(h), Some(format)) =
                        (key, item.width, item.height, item.format.clone())
                    {
                        let entry = ThumbEntry {
                            width: w,
                            height: h,
                            format,
                            thumb: thumb.clone(),
                        };
                        thumb_cache()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .put(k.clone(), entry.clone());
                        disk_cache_put(&k, &entry);
                    }
                    item.thumb = Some(thumb);
                }
                Err(e) => item.error = Some(e),
            },
            Err(e) => item.error = Some(e),
        }
        items.push(item);
    }
    Ok(ScanResult {
        items,
        total,
        truncated,
    })
}


// ---------- Cache thumbnail disk 0.5 ----------

/// Batas cache disk: 256 MB atau 5.000 berkas, yang tercapai dulu.
/// Eviksi berkas tertua (mtime cache) saat melewati batas.
pub const THUMB_DISK_MAX_BYTES: u64 = 256 * 1024 * 1024;
pub const THUMB_DISK_MAX_FILES: usize = 5_000;

/// Folder cache thumbnail. ROVIRA_CACHE_DIR menimpa (uji/portabel);
/// Windows %LOCALAPPDATA%\RoviraDev\thumb-cache, selain itu
/// $XDG_CACHE_HOME/rovira/thumb-cache atau ~/.cache/rovira.
pub fn thumb_cache_dir() -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("ROVIRA_CACHE_DIR") {
        if !dir.trim().is_empty() {
            return std::path::PathBuf::from(dir).join("thumb-cache");
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return std::path::PathBuf::from(local)
                .join("RoviraDev")
                .join("thumb-cache");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.trim().is_empty() {
            return std::path::PathBuf::from(xdg).join("rovira").join("thumb-cache");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return std::path::PathBuf::from(home)
            .join(".cache")
            .join("rovira")
            .join("thumb-cache");
    }
    std::env::temp_dir().join("rovira-thumb-cache")
}

fn disk_cache_key(key: &ThumbKey) -> String {
    crate::pipeline::sha256_hex(
        format!(
            "{}\0{}\0{}\0{}",
            key.path, key.modified_nanos, key.size, key.max_side
        )
        .as_bytes(),
    )
}

#[derive(Clone, Debug, Serialize)]
pub struct ThumbCacheStats {
    pub dir: String,
    pub files: usize,
    pub bytes: u64,
    pub max_bytes: u64,
    pub max_files: usize,
}

fn disk_cache_entries(dir: &Path) -> Vec<(std::path::PathBuf, u64, std::time::SystemTime)> {
    let mut entries = Vec::new();
    if let Ok(read) = std::fs::read_dir(dir) {
        for entry in read.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            if let Ok(meta) = entry.metadata() {
                entries.push((
                    path,
                    meta.len(),
                    meta.modified().unwrap_or(UNIX_EPOCH),
                ));
            }
        }
    }
    entries
}

pub fn thumb_cache_stats() -> ThumbCacheStats {
    let dir = thumb_cache_dir();
    let entries = disk_cache_entries(&dir);
    ThumbCacheStats {
        dir: dir.to_string_lossy().to_string(),
        files: entries.len(),
        bytes: entries.iter().map(|e| e.1).sum(),
        max_bytes: THUMB_DISK_MAX_BYTES,
        max_files: THUMB_DISK_MAX_FILES,
    }
}

/// Kosongkan cache disk dan memori. Hanya folder cache Rovira
/// sendiri yang dihapus isinya, bukan folder pengguna.
pub fn clear_thumb_cache() -> Result<ThumbCacheStats, String> {
    {
        let mut cache = thumb_cache().lock().unwrap_or_else(|e| e.into_inner());
        cache.map.clear();
        cache.order.clear();
    }
    let dir = thumb_cache_dir();
    if dir.is_dir() {
        let read = std::fs::read_dir(&dir)
            .map_err(|e| format!("cache thumbnail tidak bisa dibaca: {e}"))?;
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_file() {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    Ok(thumb_cache_stats())
}

fn prune_disk_cache(dir: &Path) {
    let mut entries = disk_cache_entries(dir);
    let mut total: u64 = entries.iter().map(|e| e.1).sum();
    if total <= THUMB_DISK_MAX_BYTES && entries.len() <= THUMB_DISK_MAX_FILES {
        return;
    }
    entries.sort_by_key(|e| e.2);
    for (path, size, _) in entries {
        if total <= THUMB_DISK_MAX_BYTES && disk_cache_entries(dir).len() <= THUMB_DISK_MAX_FILES {
            break;
        }
        let meta = path.with_extension("json");
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
            let _ = std::fs::remove_file(meta);
        }
    }
}

fn disk_cache_get(key: &ThumbKey) -> Option<ThumbEntry> {
    let dir = thumb_cache_dir();
    let stem = disk_cache_key(key);
    let png_path = dir.join(format!("{stem}.png"));
    let meta_path = dir.join(format!("{stem}.json"));
    let meta_text = std::fs::read_to_string(&meta_path).ok()?;
    let meta: serde_json::Value = serde_json::from_str(&meta_text).ok()?;
    let png = std::fs::read(&png_path).ok()?;
    if png.is_empty() || png.len() > 8 * 1024 * 1024 {
        return None;
    }
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    Some(ThumbEntry {
        width: meta.get("width")?.as_u64()? as u32,
        height: meta.get("height")?.as_u64()? as u32,
        format: meta.get("format")?.as_str()?.to_string(),
        thumb: format!("data:image/png;base64,{}", STANDARD.encode(&png)),
    })
}

fn disk_cache_put(key: &ThumbKey, entry: &ThumbEntry) {
    // Data URL hasil scaled_data_url adalah PNG.
    let Some(b64) = entry.thumb.split(',').nth(1) else {
        return;
    };
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let Ok(png) = STANDARD.decode(b64.as_bytes()) else {
        return;
    };
    let dir = thumb_cache_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stem = disk_cache_key(key);
    let meta = serde_json::json!({
        "width": entry.width, "height": entry.height, "format": entry.format
    });
    // Tulis atomik lewat helper keamanan yang sama dengan ekspor.
    let _ = crate::security::write_atomic(&dir.join(format!("{stem}.png")), &png);
    let _ = crate::security::write_atomic(
        &dir.join(format!("{stem}.json")),
        meta.to_string().as_bytes(),
    );
    prune_disk_cache(&dir);
}

/// Satu thumbnail (memori -> disk -> decode). Dipakai grid virtual
/// untuk baris yang terlihat saja.
pub fn thumbnail_for(path: &Path) -> Result<ScanItem, String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("berkas tidak bisa dibaca: {e}"))?;
    let size = meta.len();
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let mut item = ScanItem {
        path: path.to_string_lossy().to_string(),
        name: path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default(),
        size,
        modified,
        width: None,
        height: None,
        format: None,
        thumb: None,
        error: None,
    };
    let key = thumb_key(path, size, THUMB_MAX_SIDE);
    if let Some(entry) = key.as_ref().and_then(|k| {
        thumb_cache()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(k)
            .or_else(|| disk_cache_get(k))
    }) {
        item.width = Some(entry.width);
        item.height = Some(entry.height);
        item.format = Some(entry.format);
        item.thumb = Some(entry.thumb);
        return Ok(item);
    }
    let (w, h, format) = dimensions_path(path)?;
    item.width = Some(w);
    item.height = Some(h);
    item.format = Some(format.clone());
    let decoded = decode_path(path)?;
    let (thumb, _, _) = scaled_data_url(&decoded.image, THUMB_MAX_SIDE)?;
    if let Some(k) = key {
        let entry = ThumbEntry {
            width: w,
            height: h,
            format,
            thumb: thumb.clone(),
        };
        thumb_cache()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(k.clone(), entry.clone());
        disk_cache_put(&k, &entry);
    }
    item.thumb = Some(thumb);
    Ok(item)
}

/// Pindai metadata saja (tanpa decode thumbnail) untuk folder
/// besar. Dimensi dibaca dari header; berkas rusak jadi item
/// galat. limit dijepit 1..10000.
pub fn scan_folder_metadata(path: &Path, sort: &str, limit: usize) -> Result<ScanResult, String> {
    scan_folder_inner(path, sort, limit, false)
}

#[derive(Serialize)]
pub struct Histogram {
    pub bins: usize,
    pub r: Vec<u64>,
    pub g: Vec<u64>,
    pub b: Vec<u64>,
    pub luma: Vec<u64>,
}

/// Histogram 64 bin per kanal. Gambar besar disampel merata
/// sampai sekitar satu juta piksel supaya tetap ringan.
pub fn histogram(img: &DynamicImage) -> Histogram {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let total = w as u64 * h as u64;
    let stride = if total > 1_000_000 {
        ((total as f64 / 1_000_000.0).sqrt().ceil() as u32).max(1)
    } else {
        1
    };
    let mut hist = Histogram {
        bins: HISTOGRAM_BINS,
        r: vec![0; HISTOGRAM_BINS],
        g: vec![0; HISTOGRAM_BINS],
        b: vec![0; HISTOGRAM_BINS],
        luma: vec![0; HISTOGRAM_BINS],
    };
    let bin = |v: u8| (v as usize * HISTOGRAM_BINS / 256).min(HISTOGRAM_BINS - 1);
    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            let p = rgba.get_pixel(x, y);
            hist.r[bin(p[0])] += 1;
            hist.g[bin(p[1])] += 1;
            hist.b[bin(p[2])] += 1;
            let luma = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32)
                .round()
                .clamp(0.0, 255.0) as u8;
            hist.luma[bin(luma)] += 1;
            x += stride;
        }
        y += stride;
    }
    hist
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    #[test]
    fn pindai_folder_fixture() {
        let dir = std::env::temp_dir().join(format!("rovira-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(20, 10, Rgba([9, 9, 9, 255])));
        img.save(dir.join("b.png")).unwrap();
        img.save(dir.join("a.png")).unwrap();
        std::fs::write(dir.join("rusak.jpg"), b"bukan jpeg").unwrap();
        std::fs::write(dir.join("catatan.txt"), b"abaikan").unwrap();
        img.save(dir.join("sub").join("dalam.png")).unwrap();

        let result = scan_folder(&dir, "name", 500).unwrap();
        assert_eq!(result.total, 3);
        assert!(!result.truncated);
        let names: Vec<&str> = result.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, vec!["a.png", "b.png", "rusak.jpg"]);
        assert_eq!(result.items[0].width, Some(20));
        assert!(result.items[0].thumb.is_some());
        assert!(result.items[0].error.is_none());
        // Berkas rusak: item galat, pindai tetap berhasil.
        assert!(result.items[2].error.is_some());
        assert!(result.items[2].thumb.is_none());

        let limited = scan_folder(&dir, "name", 2).unwrap();
        assert_eq!(limited.items.len(), 2);
        assert_eq!(limited.total, 3);
        assert!(limited.truncated);

        assert!(scan_folder(&dir.join("tidak-ada"), "name", 10).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn histogram_bin_benar() {
        let img =
            DynamicImage::ImageRgba8(ImageBuffer::from_pixel(10, 10, Rgba([255, 0, 128, 255])));
        let hist = histogram(&img);
        assert_eq!(hist.bins, 64);
        assert_eq!(hist.r.len(), 64);
        assert_eq!(hist.r[63], 100);
        assert_eq!(hist.g[0], 100);
        assert_eq!(hist.luma.iter().sum::<u64>(), 100);
    }

    #[test]
    fn cache_thumbnail_kunci_mtime_dan_ukuran() {
        let dir = std::env::temp_dir().join(format!("rovira-thumbcache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("foto.png");
        let red = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(
            30,
            20,
            Rgba([255, 0, 0, 255]),
        ));
        red.save(&path).unwrap();
        let first = scan_folder(&dir, "name", 10).unwrap();
        let thumb1 = first.items[0].thumb.clone().unwrap();
        // Pindai ulang tanpa perubahan: thumbnail sama persis.
        let second = scan_folder(&dir, "name", 10).unwrap();
        assert_eq!(second.items[0].thumb.as_deref(), Some(thumb1.as_str()));
        assert_eq!(second.items[0].width, Some(30));
        // Berkas diganti (ukuran dan isi beda): cache lama tidak
        // dipakai, dimensi dan thumbnail mengikuti berkas baru.
        let blue = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(
            12,
            40,
            Rgba([0, 0, 255, 255]),
        ));
        blue.save(&path).unwrap();
        let third = scan_folder(&dir, "name", 10).unwrap();
        assert_eq!(third.items[0].width, Some(12));
        assert_eq!(third.items[0].height, Some(40));
        assert_ne!(third.items[0].thumb.as_deref(), Some(thumb1.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_thumbnail_batas_entri() {
        let mut cache = ThumbCache::default();
        for i in 0..(THUMB_CACHE_MAX + 50) {
            cache.put(
                ThumbKey {
                    path: format!("foto-{i}.png"),
                    modified_nanos: i as u128,
                    size: 1,
                    max_side: THUMB_MAX_SIDE,
                },
                ThumbEntry {
                    width: 1,
                    height: 1,
                    format: "png".to_string(),
                    thumb: "data:,".to_string(),
                },
            );
        }
        assert_eq!(cache.map.len(), THUMB_CACHE_MAX);
        // Entri tertua tereviksi, terbaru tetap ada.
        assert!(cache
            .get(&ThumbKey {
                path: "foto-0.png".to_string(),
                modified_nanos: 0,
                size: 1,
                max_side: THUMB_MAX_SIDE,
            })
            .is_none());
    }
    #[test]
    fn cache_disk_dan_pindai_metadata_besar() {
        // Folder cache khusus uji lewat variabel lingkungan proses
        // ini; tes lain yang memakai cache memakai folder yang sama
        // tetapi kunci berbeda per path, jadi tidak saling ganggu.
        let cache_base = std::env::temp_dir().join(format!("rovira-cache-uji-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache_base);
        std::env::set_var("ROVIRA_CACHE_DIR", &cache_base);

        let dir = std::env::temp_dir().join(format!("rovira-scan-besar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(24, 16, Rgba([80, 160, 40, 255])));
        for i in 0..620 {
            img.save(dir.join(format!("foto-{i:04}.png"))).unwrap();
        }
        // Metadata: 620 > batas lama 500, tanpa thumbnail.
        let meta = scan_folder_metadata(&dir, "name", 10_000).unwrap();
        assert_eq!(meta.total, 620);
        assert_eq!(meta.items.len(), 620);
        assert!(!meta.truncated);
        assert!(meta.items.iter().all(|i| i.thumb.is_none()));
        assert_eq!(meta.items[0].width, Some(24));

        // Thumbnail satu berkas menulis cache disk.
        let one = thumbnail_for(&dir.join("foto-0001.png")).unwrap();
        assert!(one.thumb.is_some());
        let stats = thumb_cache_stats();
        assert!(stats.files >= 1 && stats.bytes > 0, "cache disk harus terisi: {stats:?}");
        assert_eq!(stats.max_bytes, THUMB_DISK_MAX_BYTES);

        // Bersihkan: cache kosong lagi.
        let cleared = clear_thumb_cache().unwrap();
        assert_eq!(cleared.files, 0);
        assert_eq!(cleared.bytes, 0);

        // Sesudah dibersihkan thumbnail tetap bisa dibuat ulang.
        let again = thumbnail_for(&dir.join("foto-0002.png")).unwrap();
        assert!(again.thumb.is_some());
        let _ = clear_thumb_cache();
        std::env::remove_var("ROVIRA_CACHE_DIR");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&cache_base);
    }
}


#[derive(Serialize)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct DirListing {
    pub path: String,
    pub parent: Option<String>,
    pub dirs: Vec<DirEntry>,
    pub quick: Vec<DirEntry>,
}

/// Daftar subfolder untuk pohon Jelajah + folder cepat pengguna.
/// Hanya nama dan path folder, tidak membaca isi berkas.
pub fn list_dirs(path: &str) -> Result<DirListing, String> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    let mut quick = Vec::new();
    if !home.is_empty() {
        for name in ["Pictures", "Desktop", "Documents", "Downloads"] {
            let p = Path::new(&home).join(name);
            if p.is_dir() {
                quick.push(DirEntry { name: name.to_string(), path: p.to_string_lossy().to_string() });
            }
        }
    }
    let base = if path.is_empty() {
        if home.is_empty() { return Err("folder awal tidak diketahui".to_string()); }
        Path::new(&home).join("Pictures")
    } else {
        Path::new(path).to_path_buf()
    };
    if !base.is_dir() { return Err(format!("folder tidak ditemukan: {}", base.display())); }
    let mut dirs = Vec::new();
    let read = std::fs::read_dir(&base).map_err(|e| e.to_string())?;
    for entry in read.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if let Some(name) = p.file_name() {
                let name = name.to_string_lossy().to_string();
                if !name.starts_with('.') {
                    dirs.push(DirEntry { name, path: p.to_string_lossy().to_string() });
                }
            }
        }
        if dirs.len() >= 500 { break; }
    }
    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(DirListing {
        parent: base.parent().map(|p| p.to_string_lossy().to_string()),
        path: base.to_string_lossy().to_string(),
        dirs,
        quick,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LargePreview {
    pub data_url: String,
    pub width: u32,
    pub height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub orientation_applied: u16,
    pub format: String,
    pub generation: u64,
    pub tile_x: Option<u32>,
    pub tile_y: Option<u32>,
    pub tile_width: Option<u32>,
    pub tile_height: Option<u32>,
}

/// Pratinjau besar Jelajah, stateless dan hanya baca. Tidak
/// mengganti dokumen Edit, tidak menulis berkas asli, tidak
/// mengubah rating/tanda, tidak memakai recipe Edit, tidak
/// membuat cache baru. GPS tidak dikembalikan ke UI.
pub fn large_preview(
    path: &Path,
    max_side: u32,
    zoom_mode: &str,
    generation: u64,
    tile_x: u32,
    tile_y: u32,
    tile_size: u32,
) -> Result<LargePreview, String> {
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| format!("berkas tidak ditemukan: {e}"))?;
    if meta.file_type().is_symlink() {
        return Err("tautan simbolik tidak diikuti untuk pratinjau besar".to_string());
    }
    if !meta.is_file() {
        return Err("path bukan berkas foto".to_string());
    }
    let decoded = decode_path(path)?;
    let (ow, oh) = image::GenericImageView::dimensions(&decoded.image);
    crate::pipeline::check_limits(ow, oh)?;
    if zoom_mode == "actual" {
        let size = tile_size.clamp(64, 1024);
        if tile_x >= ow || tile_y >= oh {
            return Err("tile di luar gambar".to_string());
        }
        let tw = size.min(ow - tile_x);
        let th = size.min(oh - tile_y);
        let tile = decoded.image.crop_imm(tile_x, tile_y, tw, th);
        let (data_url, width, height) = scaled_data_url(&tile, size)?;
        Ok(LargePreview {
            data_url,
            width,
            height,
            original_width: ow,
            original_height: oh,
            orientation_applied: decoded.orientation,
            format: decoded.format,
            generation,
            tile_x: Some(tile_x),
            tile_y: Some(tile_y),
            tile_width: Some(tw),
            tile_height: Some(th),
        })
    } else if zoom_mode == "fit" {
        let side = max_side.clamp(192, 4096);
        let (data_url, width, height) = scaled_data_url(&decoded.image, side)?;
        Ok(LargePreview {
            data_url,
            width,
            height,
            original_width: ow,
            original_height: oh,
            orientation_applied: decoded.orientation,
            format: decoded.format,
            generation,
            tile_x: None,
            tile_y: None,
            tile_width: None,
            tile_height: None,
        })
    } else {
        Err("zoomMode harus fit atau actual".to_string())
    }
}

#[cfg(test)]
mod large_preview_tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    fn temp_png(name: &str, w: u32, h: u32) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("rovira-large-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(w, h, Rgba([40, 90, 160, 255])));
        img.save(&path).unwrap();
        path
    }

    #[test]
    fn large_preview_fit_dan_tile_tepi() {
        let path = temp_png("fit.png", 800, 600);
        let before = std::fs::read(&path).unwrap();
        let fit = large_preview(&path, 400, "fit", 7, 0, 0, 512).unwrap();
        assert_eq!(fit.generation, 7);
        assert_eq!((fit.original_width, fit.original_height), (800, 600));
        assert!(fit.width <= 400 && fit.height <= 400);
        assert!(fit.data_url.starts_with("data:image/"));
        let tile = large_preview(&path, 400, "actual", 8, 700, 500, 512).unwrap();
        assert_eq!((tile.tile_width, tile.tile_height), (Some(100), Some(100)));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn large_preview_galat_per_item() {
        assert!(large_preview(Path::new("tidak-ada-rovira.png"), 400, "fit", 1, 0, 0, 512).is_err());
        let dir = std::env::temp_dir().join(format!("rovira-large-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bad = dir.join("rusak.png");
        std::fs::write(&bad, b"bukan gambar").unwrap();
        assert!(large_preview(&bad, 400, "fit", 1, 0, 0, 512).is_err());
        let path = temp_png("mode.png", 32, 32);
        assert!(large_preview(&path, 400, "salah", 1, 0, 0, 512).is_err());
        assert!(large_preview(&path, 400, "actual", 1, 99, 0, 512).is_err());
    }
}
