//! Penampil: pindai folder non-rekursif dan histogram dokumen.
//! Berkas rusak menjadi item galat, bukan gagal total.

use crate::pipeline::{decode_path, dimensions_path, scaled_data_url};
use image::DynamicImage;
use serde::Serialize;
use std::path::Path;
use std::time::UNIX_EPOCH;

pub const SCAN_LIMIT_MAX: usize = 500;
pub const THUMB_MAX_SIDE: u32 = 192;
pub const HISTOGRAM_BINS: usize = 64;

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"];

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
                Ok((thumb, _, _)) => item.thumb = Some(thumb),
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
}
