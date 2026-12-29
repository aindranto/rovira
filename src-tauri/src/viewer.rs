//! Penampil: pindai folder non-rekursif dan histogram dokumen.
//! Berkas rusak menjadi item galat, bukan gagal total.

use crate::pipeline::{decode_path, dimensions_path, scaled_data_url};
use image::DynamicImage;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

pub const SCAN_LIMIT_MAX: usize = 500;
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
        // Cache thumbnail: berkas sama (path+mtime+ukuran) tidak
        // di-decode ulang pada pindai berikutnya.
        let key = thumb_key(&file_path, size, THUMB_MAX_SIDE);
        if let Some(entry) = key.as_ref().and_then(|k| {
            thumb_cache()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(k)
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
                        thumb_cache()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .put(
                                k,
                                ThumbEntry {
                                    width: w,
                                    height: h,
                                    format,
                                    thumb: thumb.clone(),
                                },
                            );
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
