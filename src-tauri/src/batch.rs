//! Antre batch Rust. Satu berkas gagal tidak menghentikan semua.
//! Status per item dibaca UI lewat polling. Batal lewat flag.

use crate::pipeline::{decode_path, encode_image, extension_for, parse_format, resize_max_side};
use crate::recipe::{apply_recipe, Recipe};
use crate::security::{safe_join, unique_path, validate_file_name, write_atomic};
use image::{DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};

/// Langkah batch yang dapat dimatikan UI. Hilang berarti aktif.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchSteps {
    pub resize: Option<bool>,
    pub format: Option<bool>,
    pub rename: Option<bool>,
    pub watermark: Option<bool>,
}

impl BatchSteps {
    fn on(value: Option<bool>) -> bool {
        value.unwrap_or(true)
    }
    pub fn resize_on(&self) -> bool {
        Self::on(self.resize)
    }
    pub fn format_on(&self) -> bool {
        Self::on(self.format)
    }
    pub fn rename_on(&self) -> bool {
        Self::on(self.rename)
    }
    pub fn watermark_on(&self) -> bool {
        Self::on(self.watermark)
    }
}

/// Opsi batch 0.2.0. Semua opsional supaya UI lama tetap jalan.
/// Preset ditangani UI dengan mengisi opsi dan resep ini.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatchOptions {
    /// Pola nama, mis. "{name}-{n:03}". Token {name}, {n},
    /// {n:03} dan lebar nol lain. Tanpa pola: nama asli.
    pub rename_pattern: Option<String>,
    pub watermark_text: Option<String>,
    /// 0..1, atau persen 0..100 bila di atas 1. Bawaan 0,8.
    pub watermark_opacity: Option<f32>,
    /// Sisi terpanjang maksimum hasil. Hanya mengecilkan.
    pub resize_max_side: Option<u32>,
    pub steps: Option<BatchSteps>,
}

impl BatchOptions {
    fn steps(&self) -> BatchSteps {
        self.steps.clone().unwrap_or_default()
    }
}

/// Terapkan pola rename. n mulai dari 1.
pub fn apply_rename_pattern(pattern: &str, stem: &str, n: usize) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('}') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let token = &rest[start + 1..start + end];
        if token == "name" {
            out.push_str(stem);
        } else if token == "n" {
            out.push_str(&n.to_string());
        } else if let Some(width) = token
            .strip_prefix("n:0")
            .and_then(|w| w.parse::<usize>().ok())
        {
            out.push_str(&format!("{n:0width$}", width = width.min(10)));
        } else {
            // Token tidak dikenal dibiarkan apa adanya.
            out.push_str(&rest[start..=start + end]);
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

/// Bersihkan hasil pola menjadi nama berkas polos yang aman.
fn sanitize_stem(raw: &str, fallback: &str) -> String {
    let mut cleaned: String = raw
        .chars()
        .map(|c| {
            if "/\\:*?\"<>|".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    // Pola yang ikut menulis ekstensi gambar tidak digandakan.
    if let Some(i) = cleaned.rfind('.') {
        let ext = cleaned[i + 1..].to_ascii_lowercase();
        if ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff", "gif"].contains(&ext.as_str()) {
            cleaned.truncate(i);
        }
    }
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        fallback.to_string()
    } else {
        cleaned
    }
}

/// Watermark teks bitmap pojok bawah kanan, putih berbayang gelap
/// supaya terbaca di foto terang dan gelap.
pub fn apply_watermark(img: DynamicImage, text: &str, opacity: f32) -> DynamicImage {
    let text = text.trim();
    if text.is_empty() {
        return img;
    }
    let opacity = if opacity > 1.0 {
        (opacity / 100.0).clamp(0.0, 1.0)
    } else {
        opacity.clamp(0.0, 1.0)
    };
    if opacity <= 0.0 {
        return img;
    }
    let (w, h) = img.dimensions();
    let scale = (w / 240).clamp(1, 8);
    let pad = 8 * scale;
    let shown = crate::draw::truncate_to_width(text, scale, w.saturating_sub(pad * 2).max(6));
    if shown.is_empty() {
        return img;
    }
    let (text_w, text_h) = crate::draw::text_size(&shown, scale);
    let x = (w as i32 - pad as i32 - text_w as i32).max(0);
    let y = (h as i32 - pad as i32 - text_h as i32).max(0);
    let mut rgba = img.to_rgba8();
    crate::draw::draw_text(
        &mut rgba,
        x + scale as i32,
        y + scale as i32,
        scale,
        [0, 0, 0, 255],
        opacity * 0.7,
        &shown,
    );
    crate::draw::draw_text(
        &mut rgba,
        x,
        y,
        scale,
        [255, 255, 255, 255],
        opacity,
        &shown,
    );
    DynamicImage::ImageRgba8(rgba)
}
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct BatchItem {
    pub source: String,
    /// waiting | processing | done | failed | cancelled
    pub status: String,
    pub message: String,
    pub output: Option<String>,
    pub ms: Option<u128>,
}

#[derive(Default)]
pub struct BatchShared {
    pub running: bool,
    pub items: Vec<BatchItem>,
    pub total_ms: Option<u128>,
    pub report_path: Option<String>,
}

pub type SharedBatch = Arc<Mutex<BatchShared>>;

pub fn run_batch(
    sources: Vec<PathBuf>,
    out_dir: PathBuf,
    recipe: Recipe,
    format_name: String,
    quality: u8,
    options: BatchOptions,
    cancel: Arc<AtomicBool>,
    shared: SharedBatch,
) {
    let started = Instant::now();
    {
        let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
        s.running = true;
        s.total_ms = None;
        s.report_path = None;
        s.items = sources
            .iter()
            .map(|p| BatchItem {
                source: p.to_string_lossy().to_string(),
                status: "waiting".to_string(),
                message: String::new(),
                output: None,
                ms: None,
            })
            .collect();
    }

    let format = match parse_format(&format_name) {
        Ok(f) => f,
        Err(e) => {
            finish(&shared, started, Some(e));
            return;
        }
    };
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        finish(
            &shared,
            started,
            Some(format!("folder tujuan tidak bisa dibuat: {e}")),
        );
        return;
    }

    for (i, source) in sources.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            set_item(&shared, i, "cancelled", "dibatalkan pengguna", None, None);
            continue;
        }
        set_item(&shared, i, "processing", "", None, None);
        let item_start = Instant::now();
        match process_one(
            source,
            &out_dir,
            &recipe,
            format,
            &format_name,
            quality,
            &options,
            i + 1,
        ) {
            Ok(out) => set_item(
                &shared,
                i,
                "done",
                "",
                Some(out.to_string_lossy().to_string()),
                Some(item_start.elapsed().as_millis()),
            ),
            Err(e) => set_item(
                &shared,
                i,
                "failed",
                &e,
                None,
                Some(item_start.elapsed().as_millis()),
            ),
        }
    }

    // Laporan hasil teks di folder tujuan.
    let report = build_report(&shared);
    let report_path = unique_path(&out_dir.join("laporan-batch-rovira.txt"));
    let saved = write_atomic(&report_path, report.as_bytes())
        .ok()
        .map(|_| report_path.to_string_lossy().to_string());
    {
        let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
        s.report_path = saved;
    }
    finish(&shared, started, None);
}

#[allow(clippy::too_many_arguments)]
fn process_one(
    source: &Path,
    out_dir: &Path,
    recipe: &Recipe,
    format: image::ImageFormat,
    format_name: &str,
    quality: u8,
    options: &BatchOptions,
    index: usize,
) -> Result<PathBuf, String> {
    let steps = options.steps();
    let decoded = decode_path(source)?;
    let mut rendered = apply_recipe(&decoded.image, recipe)?;
    if steps.resize_on() {
        if let Some(max_side) = options.resize_max_side {
            if max_side > 0 {
                rendered = resize_max_side(&rendered, max_side);
            }
        }
    }
    if steps.watermark_on() {
        if let Some(text) = options.watermark_text.as_deref() {
            rendered = apply_watermark(rendered, text, options.watermark_opacity.unwrap_or(0.8));
        }
    }
    // Langkah format mati: format sumber dipertahankan.
    let (effective_format, effective_name) = if steps.format_on() {
        (format, format_name.to_string())
    } else {
        (parse_format(&decoded.format)?, decoded.format.clone())
    };
    let bytes = encode_image(&rendered, &effective_name, quality)?;
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "hasil".to_string());
    let stem = if steps.rename_on() {
        match options.rename_pattern.as_deref() {
            Some(pattern) if !pattern.trim().is_empty() => {
                sanitize_stem(&apply_rename_pattern(pattern, &stem, index), &stem)
            }
            _ => stem,
        }
    } else {
        stem
    };
    let file_name = format!("{stem}.{}", extension_for(effective_format));
    validate_file_name(&file_name)?;
    let target = unique_path(&safe_join(out_dir, &file_name)?);
    // Sumber tidak pernah ditimpa: unique_path sudah memberi nomor
    // bila target sama dengan berkas yang ada, termasuk sumber.
    write_atomic(&target, &bytes)?;
    Ok(target)
}

fn set_item(
    shared: &SharedBatch,
    index: usize,
    status: &str,
    message: &str,
    output: Option<String>,
    ms: Option<u128>,
) {
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(item) = s.items.get_mut(index) {
        item.status = status.to_string();
        item.message = message.to_string();
        item.output = output;
        item.ms = ms;
    }
}

fn finish(shared: &SharedBatch, started: Instant, error: Option<String>) {
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    s.running = false;
    s.total_ms = Some(started.elapsed().as_millis());
    if let Some(e) = error {
        for item in s.items.iter_mut() {
            if item.status == "waiting" || item.status == "processing" {
                item.status = "failed".to_string();
                item.message = e.clone();
            }
        }
    }
}

fn build_report(shared: &SharedBatch) -> String {
    let s = shared.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = String::from("Laporan batch Rovira Dev\n");
    let (mut done, mut failed, mut cancelled) = (0, 0, 0);
    for item in &s.items {
        match item.status.as_str() {
            "done" => done += 1,
            "failed" => failed += 1,
            "cancelled" => cancelled += 1,
            _ => {}
        }
        out.push_str(&format!(
            "[{}] {} -> {} {}\n",
            item.status,
            item.source,
            item.output.clone().unwrap_or_default(),
            item.message
        ));
    }
    out.push_str(&format!(
        "Selesai {done}, gagal {failed}, dibatalkan {cancelled}, total {} berkas.\n",
        s.items.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageBuffer, Rgba};

    #[test]
    fn batch_satu_rusak_tidak_hentikan_semua() {
        let base = std::env::temp_dir().join(format!("rovira-batch-{}", std::process::id()));
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        let mut buf = ImageBuffer::new(32, 24);
        for p in buf.pixels_mut() {
            *p = Rgba([10, 120, 200, 255]);
        }
        let good = src.join("baik.png");
        DynamicImage::ImageRgba8(buf).save(&good).unwrap();
        let bad = src.join("rusak.jpg");
        std::fs::write(&bad, b"bukan jpeg").unwrap();
        // Nama sama untuk uji tabrakan nomor.
        let good2 = src.join("baik.jpg");
        std::fs::copy(&good, &good2).unwrap();

        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![good, bad, good2],
            out.clone(),
            Recipe::default(),
            "png".to_string(),
            90,
            BatchOptions::default(),
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let s = shared.lock().unwrap();
        let statuses: Vec<&str> = s.items.iter().map(|i| i.status.as_str()).collect();
        assert_eq!(statuses, vec!["done", "failed", "done"]);
        assert!(out.join("baik.png").exists());
        assert!(out.join("baik (1).png").exists());
        assert!(s.report_path.is_some());
        drop(s);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn pola_rename_dan_watermark() {
        assert_eq!(apply_rename_pattern("{name}-{n:03}", "foto", 7), "foto-007");
        assert_eq!(apply_rename_pattern("produk-{n}", "foto", 12), "produk-12");
        assert_eq!(apply_rename_pattern("{name}", "foto", 1), "foto");
        assert_eq!(sanitize_stem("../jahat", "aman"), ".._jahat");
        assert_eq!(sanitize_stem("nama.png", "aman"), "nama");

        let base =
            DynamicImage::ImageRgba8(ImageBuffer::from_pixel(240, 120, Rgba([30, 30, 30, 255])));
        let marked = apply_watermark(base.clone(), "ROVIRA", 0.9).to_rgba8();
        let plain = base.to_rgba8();
        assert_ne!(marked.as_raw(), plain.as_raw());
        // Watermark di pojok bawah kanan: piksel terang di sana.
        let corner_bright = (80..120)
            .flat_map(|y| (120..240).map(move |x| (x, y)))
            .any(|(x, y)| marked.get_pixel(x, y)[0] > 150);
        assert!(corner_bright);
    }

    #[test]
    fn batch_options_rename_resize_watermark() {
        // Opsi camelCase sebagian, gaya invoke UI baru.
        let options: BatchOptions = serde_json::from_value(serde_json::json!({
            "renamePattern": "produk-{n:03}",
            "watermarkText": "TOKO",
            "watermarkOpacity": 80,
            "resizeMaxSide": 40,
            "steps": {"resize": true, "format": true, "rename": true, "watermark": true}
        }))
        .unwrap();

        let base = std::env::temp_dir().join(format!("rovira-batch-opt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("sumber");
        let out = base.join("tujuan");
        std::fs::create_dir_all(&src).unwrap();
        let img =
            DynamicImage::ImageRgba8(ImageBuffer::from_pixel(80, 60, Rgba([200, 200, 200, 255])));
        let a = src.join("satu.png");
        let b = src.join("dua.png");
        img.save(&a).unwrap();
        img.save(&b).unwrap();

        let shared: SharedBatch = Arc::new(Mutex::new(BatchShared::default()));
        run_batch(
            vec![a, b],
            out.clone(),
            Recipe::default(),
            "png".to_string(),
            90,
            options,
            Arc::new(AtomicBool::new(false)),
            shared.clone(),
        );
        let first = out.join("produk-001.png");
        assert!(first.exists());
        assert!(out.join("produk-002.png").exists());
        let decoded = decode_path(&first).unwrap();
        assert_eq!(decoded.image.dimensions(), (40, 30));
        let _ = std::fs::remove_dir_all(&base);
    }
}
